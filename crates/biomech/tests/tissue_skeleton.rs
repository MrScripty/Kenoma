//! Tissue bound to a moving skeleton: reactions on the bones, virtual work,
//! speed, contact with a bone carried by a link, and the scheme that steps
//! skeleton and tissue together.
//!
//! The scene is a block of muscle across a hinge. The upper bone is fixed;
//! the forearm turns about the z axis through the origin and hangs straight
//! down at angle zero. The block runs from 0.20 m up the upper bone to
//! 0.04 m down the forearm, 0.03 m in front of both, and a ball fixed to the
//! forearm just below and in front of the hinge stands 3 mm inside the
//! block's back face when the arm is straight.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::muscle::curves::{active_force_length, force_velocity};
use biomech::tissue::attached::Attachment;
use biomech::tissue::contact::ContactSettings;
use biomech::tissue::coupled::{
    points_away_from_nodes, CoupledError, CoupledTissue, CouplingSettings, LinkObstacle,
    TissueBody, TissueLoad, TouchSurface,
};
use biomech::tissue::extension::Aggregation;
use biomech::tissue::fibre::MuscleFibre;
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::motion::Drive;
use biomech::tissue::rate::RateMuscleFibre;
use biomech::tissue::solid::{Material, NewtonOptions};
use nalgebra::{DVector, Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

const PEAK_STRESS: f64 = 3.0e5;
const SHEAR: f64 = 3.0e3;
const BULK: f64 = 1.0e8;
/// Fibre length in the block's reference shape over optimal length: below 1,
/// so the fibres stay on the rising side of the force–length curve as the
/// hinge flexes.
const REFERENCE_NORM_LENGTH: f64 = 0.95;
const MAX_VELOCITY: f64 = 10.0;
const SPACING: f64 = 0.006;
/// Side of the block's square cross-section.
const SIDE: f64 = 0.012;
/// How far in front of the bones the block's axis runs.
const FORWARD: f64 = 0.03;
const ORIGIN_HEIGHT: f64 = 0.20;
const INSERTION_DEPTH: f64 = 0.04;
/// The ball on the forearm: centre in the forearm's frame and radius. Its
/// front reaches x = 0.027, 3 mm inside the block's back face (x = 0.024).
const BALL_CENTRE: [f64; 3] = [0.012, -0.010, 0.0];
const BALL_RADIUS: f64 = 0.015;
/// Activation of the block "at rest". With none at all the block, a little
/// shorter than its fibres' optimal length, is slack between its pins, and a
/// slack string has no definite shape.
const RESTING: f64 = 0.05;
/// Force tolerance of the searches with two bodies in contact, in newtons.
const PAIR_TOLERANCE: f64 = 1e-3;
/// Mass of the forearm and its distance from the hinge.
const FOREARM_MASS: f64 = 1.5;
const FOREARM_COM: f64 = 0.15;

fn pose(angle: f64) -> DVector<f64> {
    DVector::from_element(1, angle)
}

/// A fixed upper bone and a forearm on a hinge about z at the origin. With
/// `gravity` the forearm's weight pulls along −y.
fn hinge(gravity: f64) -> Result<Multibody, Box<dyn Error>> {
    let link = |name: &str, parent, joint| LinkSpec {
        name: name.into(),
        parent,
        joint,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::zeros(),
        mass: FOREARM_MASS,
        com: Vector3::new(0.0, -FOREARM_COM, 0.0),
        inertia_about_com: Matrix3::identity() * 0.005,
    };
    Ok(Multibody::new(
        &[
            link("upper", None, Joint::Fixed),
            link("fore", Some(0), Joint::Revolute { axis: Vector3::z() }),
        ],
        Vector3::new(0.0, -gravity, 0.0),
    )?)
}

fn muscle_tissue() -> Material {
    Material {
        shear_modulus: SHEAR,
        bulk_modulus: BULK,
        fibre_law: Some(Box::new(RateMuscleFibre {
            fibre: MuscleFibre {
                peak_stress: PEAK_STRESS,
                reference_norm_length: REFERENCE_NORM_LENGTH,
                passive_strain_at_peak: 0.6,
                velocity_multiplier: 1.0,
            },
            max_shortening_velocity: MAX_VELOCITY,
        })),
    }
}

/// Stiff tissue without fibres for the block's two end layers, standing in
/// for tendon: it spreads the pull of the attachment over the cross-section.
fn cap() -> Material {
    Material {
        shear_modulus: 5.0e6,
        bulk_modulus: 5.0e8,
        fibre_law: None,
    }
}

/// Length of the block between its two end layers when the arm is straight.
const BELLY: f64 = ORIGIN_HEIGHT + INSERTION_DEPTH - 2.0 * SPACING;

/// A block of muscle with fibres along y whose axis is at `(forward, z)`,
/// bound at its top to the upper bone and at its bottom to the forearm (the
/// skeleton being straight). Each end is bound along one line of nodes
/// parallel to the hinge axis, which cannot pass on a bending moment in the
/// plane of motion, so the block stays straight between its ends unless
/// something presses on it.
fn block(forward: f64, z: f64) -> Result<TissueBody, Box<dyn Error>> {
    block_widened(forward, z, 0.0, false)
}

/// As [`block`], widened by `widen` metres on its front (+x) and +z sides,
/// so that a width that is no whole number of cubes leaves cubes there that
/// its surface cuts; with `tie`, the outer nodes of those cubes follow the
/// whole cubes beside them ([`Aggregation::of`]).
fn block_widened(
    forward: f64,
    z: f64,
    widen: f64,
    tie: bool,
) -> Result<TissueBody, Box<dyn Error>> {
    let min = Vector3::new(forward - SIDE / 2.0, -INSERTION_DEPTH, z - SIDE / 2.0);
    let size = Vector3::new(SIDE + widen, ORIGIN_HEIGHT + INSERTION_DEPTH, SIDE + widen);
    let divisions = [0, 1, 2].map(|axis| (size[axis] / SPACING - 1e-9).ceil() as usize * 2);
    let mesh = tissue_shapes::box_surface(min, size, divisions)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(SPACING))?;
    let last_layer = lattice.cells_per_axis()[1] - 1;
    let solid = lattice.solid(vec![muscle_tissue(), cap()], |cell| {
        let layer = lattice.cells()[cell].index[1];
        CellTissue {
            material: usize::from(layer == 0 || layer == last_layer),
            fibre: Vector3::y(),
            activation_group: 0,
        }
    })?;
    let surface = lattice.embed_surface(&mesh)?;
    // Both link frames coincide with the world when the arm is straight.
    let mut attachments = Vec::new();
    for (node, position) in lattice.nodes().iter().enumerate() {
        if (position.x - forward).abs() > 1e-9 {
            continue;
        }
        let link = if (position.y - ORIGIN_HEIGHT).abs() < 1e-9 {
            0
        } else if (position.y + INSERTION_DEPTH).abs() < 1e-9 {
            1
        } else {
            continue;
        };
        attachments.push(Attachment {
            node,
            link,
            location: *position,
        });
    }
    let active = points_away_from_nodes(
        &lattice,
        &surface,
        attachments.iter().map(|attachment| attachment.node),
        0,
    );
    let distance = SignedDistanceGrid::build(
        &mesh,
        &SdfSettings {
            spacing: 0.002,
            padding: 2.0 * SPACING,
            narrow_band: None,
        },
    )?;
    let start = lattice.nodes().to_vec();
    let solid = if tie {
        let bound: Vec<usize> = attachments.iter().map(|a| a.node).collect();
        solid.with_extension(Aggregation::of(&lattice, &bound)?.extension)?
    } else {
        solid
    };
    Ok(TissueBody {
        solid,
        attachments,
        touch: Some(TouchSurface {
            lattice,
            surface,
            active,
            triangles: Vec::new(),
            distance: Some(distance),
        }),
        start,
    })
}

/// The ball carried by the forearm.
fn ball() -> Result<LinkObstacle, Box<dyn Error>> {
    let mesh = tissue_shapes::sphere(BALL_RADIUS, 24, 48)?.transformed(
        &Matrix3::identity(),
        &Vector3::new(BALL_CENTRE[0], BALL_CENTRE[1], BALL_CENTRE[2]),
    )?;
    Ok(LinkObstacle {
        link: 1,
        distance: SignedDistanceGrid::build(
            &mesh,
            &SdfSettings {
                spacing: 0.001,
                padding: 0.006,
                narrow_band: None,
            },
        )?,
    })
}

fn settings() -> CouplingSettings {
    settings_to(1e-5)
}

/// Settings whose equilibrium searches stop at `force_tolerance` newtons.
fn settings_to(force_tolerance: f64) -> CouplingSettings {
    let penalty = ContactSettings::for_pressure(2.0e5, SPACING).stiffness;
    CouplingSettings {
        newton: NewtonOptions {
            force_tolerance,
            // A search with the fibres held still that starts from a moving
            // state can need well over a hundred iterations.
            max_iterations: 200,
            linear_tolerance: 1e-10,
            max_linear_iterations: 20_000,
        },
        obstacle_stiffness: penalty,
        body_stiffness: penalty,
        // A tie carries the whole pull of a body through a small area.
        tie_stiffness: 10.0 * penalty,
        max_halvings: 4,
    }
}

/// The block across the hinge, with the ball when `with_ball`.
fn scene(with_ball: bool) -> Result<CoupledTissue, Box<dyn Error>> {
    let obstacles = if with_ball { vec![ball()?] } else { Vec::new() };
    Ok(CoupledTissue::new(
        vec![block(FORWARD, 0.0)?],
        obstacles,
        &[],
        &[],
        settings(),
    )?)
}

/// Total force and total moment about the world origin that the tissue
/// applies to the skeleton, from the loads of every body.
fn resultant(
    skeleton: &Multibody,
    tissue: &CoupledTissue,
    q: &DVector<f64>,
    load: &TissueLoad,
) -> Result<(Vector3<f64>, Vector3<f64>), Box<dyn Error>> {
    let kinematics = skeleton.kinematics(q)?;
    let (mut force, mut moment) = (Vector3::zeros(), Vector3::zeros());
    for body in &load.bodies {
        for entry in &body.attachments {
            force += entry.force;
            moment += entry.moment + kinematics.origin(entry.link)?.cross(&entry.force);
        }
        for entry in &body.obstacles {
            let link = tissue.obstacles()[entry.obstacle].link;
            force += entry.force;
            moment += entry.moment + kinematics.origin(link)?.cross(&entry.force);
        }
    }
    Ok((force, moment))
}

/// Carries the tissue from its current state to hinge angle `to` and
/// activation `activation` in `steps` equal time steps of `time_step`
/// seconds, starting from angle `from` and activation `from_activation`.
/// Large changes are made this way, as they are in a simulation: a single
/// solve far from the last equilibrium is slow, because away from balance
/// the tangent stiffness of active tissue this soft in shear is indefinite.
fn approach(
    tissue: &mut CoupledTissue,
    skeleton: &Multibody,
    (from, from_activation): (f64, f64),
    (to, activation): (f64, f64),
    steps: usize,
    time_step: f64,
) -> Result<TissueLoad, Box<dyn Error>> {
    let mut load = None;
    for step in 1..=steps {
        let share = step as f64 / steps as f64;
        load = Some(tissue.step(
            skeleton,
            &pose(from + (to - from) * share),
            &[vec![
                from_activation + (activation - from_activation) * share,
            ]],
            time_step,
        )?);
    }
    load.ok_or_else(|| "no step was taken".into())
}

#[test]
fn a_starting_overlap_with_a_bone_is_ramped_out_and_the_bone_carries_the_block() -> TestResult {
    // The ball stands 3 mm inside the block when the arm is straight. The
    // overlap is measured, tolerated, and removed over four solves; after
    // that the block lies on the ball to within a twentieth of a cube (the
    // penalty's design depth) and pushes it back.
    let skeleton = hinge(0.0)?;
    let mut tissue = scene(true)?;
    let q = pose(0.0);
    let (in_obstacle, in_body, load) = tissue.settle(&skeleton, &q, &[vec![RESTING]], 4)?;
    assert!(
        (in_obstacle - 0.003).abs() < 2e-4,
        "starting overlap measured as {in_obstacle} m"
    );
    assert_eq!(in_body, 0.0);
    let on_ball = load.bodies[0].obstacles[0];
    assert!(on_ball.touching > 0);
    assert!(
        load.deepest_in_obstacle < 0.05 * SPACING,
        "left {} m inside the ball",
        load.deepest_in_obstacle
    );
    assert!(
        on_ball.force.x < -0.01,
        "force on the ball {:?}",
        on_ball.force
    );
    // Nothing is crushed or turned inside out on the way.
    let volume = tissue.volumes(&[vec![RESTING]])?[0];
    assert!(volume.element_range.0 > 0.97 && volume.element_range.1 < 1.03);
    assert!((volume.total - 1.0).abs() < 1e-3, "{volume:?}");
    println!(
        "overlap {:.2} mm removed; {} points touch, deepest {:.3} mm, force on the ball {:.3?} N",
        1e3 * in_obstacle,
        on_ball.touching,
        1e3 * load.deepest_in_obstacle,
        on_ball.force.as_slice()
    );
    Ok(())
}

#[test]
fn what_the_tissue_does_to_the_skeleton_adds_up_to_nothing() -> TestResult {
    // Action and reaction: the tissue has no mass, so the forces it applies
    // to the bones through its attachments and through contact sum to zero,
    // and so do their moments, whatever the pose, activation and speed.
    // Checked slightly overextended, where the active block is bent over
    // the ball, and flexed, where it clears it.
    let skeleton = hinge(0.0)?;
    let mut tissue = scene(true)?;
    tissue.settle(&skeleton, &pose(0.0), &[vec![RESTING]], 4)?;
    let mut last = (0.0, RESTING);
    for (angle, activation, steps, touches) in [(-0.05, 0.6, 6, true), (0.6, 1.0, 13, false)] {
        let q = pose(angle);
        let load = approach(
            &mut tissue,
            &skeleton,
            last,
            (angle, activation),
            steps,
            0.02,
        )?;
        last = (angle, activation);
        let (force, moment) = resultant(&skeleton, &tissue, &q, &load)?;
        let pull = load.bodies[0].attachments[0].force.norm();
        assert!(pull > 5.0, "attachment force {pull} N");
        assert!(
            force.norm() < 2e-4 * pull && moment.norm() < 2e-4 * pull,
            "angle {angle}: net force {force:?} N, net moment {moment:?} N·m (pull {pull} N)"
        );
        let on_ball = load.bodies[0].obstacles[0];
        assert_eq!(on_ball.touching > 0, touches, "angle {angle}: {on_ball:?}");
        if touches {
            // The ball is on the moving link, so pressing on it turns the joint.
            assert!(load.contact_joint_forces[0].abs() > 1e-3);
        } else {
            assert_eq!(load.contact_joint_forces[0], 0.0);
        }
        // The joint force is the moment of what acts on the forearm about
        // the hinge axis.
        let forearm = load.bodies[0]
            .attachments
            .iter()
            .find(|entry| entry.link == 1)
            .ok_or("no attachment to the forearm")?;
        let expected = forearm.moment.z + on_ball.moment.z;
        assert!(
            (load.joint_forces[0] - expected).abs() < 1e-9 * (1.0 + expected.abs()),
            "joint force {} against {expected}",
            load.joint_forces[0]
        );
        println!(
            "angle {angle:.2} rad, activation {activation}: pull {pull:.2} N, joint force {:.4} N·m \
             of which contact {:.4} N·m; net force {:.1e} N, net moment {:.1e} N·m",
            load.joint_forces[0],
            load.contact_joint_forces[0],
            force.norm(),
            moment.norm()
        );
    }
    Ok(())
}

#[test]
fn the_joint_force_is_minus_the_slope_of_the_stored_energy() -> TestResult {
    // Virtual work with the fibres held still: turning the hinge by ±δ and
    // letting the tissue find its balance again changes the stored energy
    // (tissue and contact) by minus the joint force times the turn. Checked
    // by a central difference where the block lies on the ball and where it
    // does not.
    let skeleton = hinge(0.0)?;
    let mut tissue = scene(true)?;
    tissue.settle(&skeleton, &pose(0.0), &[vec![RESTING]], 4)?;
    let turn = 1e-4;
    let mut last = (0.0, RESTING);
    for (angle, activation, steps) in [(-0.05, 0.6, 6), (0.3, 1.0, 8)] {
        approach(
            &mut tissue,
            &skeleton,
            last,
            (angle, activation),
            steps,
            0.02,
        )?;
        last = (angle, activation);
        let activations = [vec![activation]];
        let load = tissue.hold(&skeleton, &pose(angle), &activations)?;
        let above = tissue.hold(&skeleton, &pose(angle + turn), &activations)?;
        let below = tissue.hold(&skeleton, &pose(angle - turn), &activations)?;
        let slope = (above.energy - below.energy) / (2.0 * turn);
        let force = load.joint_forces[0];
        assert!(
            (force + slope).abs() < 2e-5 * force.abs().max(0.1),
            "angle {angle}: joint force {force} N·m, energy slope {slope} J/rad"
        );
        println!(
            "angle {angle:.2} rad: joint force {force:.6} N·m ({:.6} from contact), minus energy \
             slope {:.6} N·m",
            load.contact_joint_forces[0], -slope
        );
    }
    Ok(())
}

#[test]
fn with_tied_outer_nodes_the_tissue_still_balances_on_the_skeleton_by_virtual_work() -> TestResult {
    // The block widened by 2.4 mm on its front and on one side, so that its
    // surface cuts a layer of cubes there, and the outer nodes of those cubes
    // tied to the whole cubes beside them (`biomech::tissue::extension`).
    // The reactions on the bones are the forces on the bound nodes carried
    // from the tied ones: they still add up to nothing with the contact, and
    // the joint force is still minus the slope of the stored energy.
    let skeleton = hinge(0.0)?;
    let body = block_widened(FORWARD, 0.0, 0.4 * SPACING, true)?;
    let tied = body.solid.extension().map_or(0, |e| e.tied().len());
    assert!(tied > 50, "{tied} nodes tied");
    let mut tissue = CoupledTissue::new(vec![body], vec![ball()?], &[], &[], settings())?;
    tissue.settle(&skeleton, &pose(0.0), &[vec![RESTING]], 4)?;
    let turn = 1e-4;
    let mut last = (0.0, RESTING);
    for (angle, activation, steps) in [(-0.05, 0.6, 6), (0.3, 1.0, 8)] {
        approach(
            &mut tissue,
            &skeleton,
            last,
            (angle, activation),
            steps,
            0.02,
        )?;
        last = (angle, activation);
        let activations = [vec![activation]];
        let q = pose(angle);
        let load = tissue.hold(&skeleton, &q, &activations)?;
        let (force, moment) = resultant(&skeleton, &tissue, &q, &load)?;
        let pull = load.bodies[0].attachments[0].force.norm();
        assert!(
            force.norm() < 2e-4 * pull && moment.norm() < 2e-4 * pull,
            "angle {angle}: net force {force:?} N, net moment {moment:?} N·m (pull {pull} N)"
        );
        let above = tissue.hold(&skeleton, &pose(angle + turn), &activations)?;
        let below = tissue.hold(&skeleton, &pose(angle - turn), &activations)?;
        let slope = (above.energy - below.energy) / (2.0 * turn);
        let joint = load.joint_forces[0];
        assert!(
            (joint + slope).abs() < 2e-5 * joint.abs().max(0.1),
            "angle {angle}: joint force {joint} N·m, energy slope {slope} J/rad"
        );
        println!(
            "tied ({tied} nodes), angle {angle:.2} rad: pull {pull:.2} N, joint force {joint:.6} \
             N·m, minus energy slope {:.6} N·m; net force {:.1e} N",
            -slope,
            force.norm()
        );
    }
    Ok(())
}

#[test]
fn over_a_time_step_the_joint_force_is_minus_the_slope_of_the_step_potential() -> TestResult {
    // The same statement with speed: from one starting shape, steps of
    // 10 ms that end at angles ±δ about a target differ in the step's
    // potential by minus the joint force at the target times the turn.
    let skeleton = hinge(0.0)?;
    let mut tissue = scene(true)?;
    tissue.settle(&skeleton, &pose(0.0), &[vec![RESTING]], 4)?;
    let activations = [vec![0.8]];
    approach(&mut tissue, &skeleton, (0.0, RESTING), (0.02, 0.8), 6, 0.02)?;
    let start = tissue.shape();
    let (target, turn, time_step) = (0.06, 1e-4, 0.01);
    let mut ending_at = |angle: f64| -> Result<TissueLoad, CoupledError> {
        tissue.set_shape(&start)?;
        tissue.step(&skeleton, &pose(angle), &activations, time_step)
    };
    let load = ending_at(target)?;
    let slope =
        (ending_at(target + turn)?.energy - ending_at(target - turn)?.energy) / (2.0 * turn);
    let force = load.joint_forces[0];
    assert!(
        (force + slope).abs() < 2e-5 * force.abs(),
        "joint force {force} N·m, slope of the step potential {slope} J/rad"
    );
    Ok(())
}

/// Length of the straight line along the block's axis at hinge angle
/// `angle`, and its distance from the hinge (the line's moment arm).
fn axis_line(angle: f64) -> (f64, f64) {
    let insertion = Vector3::new(
        FORWARD * angle.cos() + INSERTION_DEPTH * angle.sin(),
        FORWARD * angle.sin() - INSERTION_DEPTH * angle.cos(),
        0.0,
    );
    let origin = Vector3::new(FORWARD, ORIGIN_HEIGHT, 0.0);
    let along = insertion - origin;
    (along.norm(), origin.cross(&along.normalize()).norm())
}

/// Mean stretch of the block's muscle fibres (the end layers left out) in
/// the tissue's current shape.
fn mean_fibre_stretch(tissue: &CoupledTissue) -> Result<f64, Box<dyn Error>> {
    let body = tissue.body(0).ok_or("no body")?;
    let history = body.solid.fibre_history(tissue.positions(0), 1.0)?;
    let (mut sum, mut count) = (0.0, 0.0);
    for (element, stretches) in body.solid.elements().iter().zip(history.stretches()) {
        if element.material == 0 {
            sum += stretches.iter().sum::<f64>();
            count += 8.0;
        }
    }
    Ok(sum / count)
}

#[test]
fn a_slow_step_gives_the_static_force_and_a_fast_shortening_step_less() -> TestResult {
    // The fully active block flexes the hinge, which shortens its fibres.
    // A small turn taken over a very long time ends with the force of the
    // fibres held still. A turn from 0.3 to 0.4 rad taken in 20 ms shortens
    // the fibres at a rate that the one-dimensional model turns into a
    // force–velocity factor; the block is nearly uniform, so its joint
    // force falls by about that factor from the static value at 0.4 rad.
    // (Each static value is reached by small steps: a single solve far
    // from the last balance can end in a different, uneven one.)
    let skeleton = hinge(0.0)?;
    let mut tissue = scene(false)?;
    let activations = [vec![1.0]];
    approach(&mut tissue, &skeleton, (0.0, RESTING), (0.3, 1.0), 8, 0.02)?;
    tissue.hold(&skeleton, &pose(0.3), &activations)?;
    let start = tissue.shape();
    let began = mean_fibre_stretch(&tissue)?;
    approach(&mut tissue, &skeleton, (0.3, 1.0), (0.39, 1.0), 6, 0.02)?;
    tissue.hold(&skeleton, &pose(0.39), &activations)?;
    let slow = tissue.step(&skeleton, &pose(0.4), &activations, 1e7)?;
    let held_still = tissue
        .hold(&skeleton, &pose(0.4), &activations)?
        .joint_forces[0];
    assert!(
        (slow.joint_forces[0] - held_still).abs() < 1e-6 * held_still.abs(),
        "slow step {} N·m, held still {held_still} N·m",
        slow.joint_forces[0]
    );

    tissue.set_shape(&start)?;
    let time_step = 0.02;
    let fast = tissue.step(&skeleton, &pose(0.4), &activations, time_step)?;
    // The fibres' rate is taken from the solution itself, because the stiff
    // end layers stretch a little under the pull and give some of it back
    // when the force falls. The ground substance and the passive fibres add
    // a force that does not depend on speed; it is under a hundredth of the
    // active force here and is left in.
    let rate = REFERENCE_NORM_LENGTH * (mean_fibre_stretch(&tissue)? - began) / time_step;
    let factor = force_velocity(rate / MAX_VELOCITY).0;
    assert!(
        factor > 0.5 && factor < 0.95,
        "force–velocity factor {factor}"
    );
    let found = fast.joint_forces[0] / held_still;
    assert!(
        (found - factor).abs() < 0.01,
        "joint force fell to {found} of its static value; the line model's factor is {factor}"
    );
    println!(
        "held still {held_still:.4} N·m, after a 20 ms step {:.4} N·m: ×{found:.4}; \
         force–velocity factor of the fibres' own shortening rate {factor:.4}",
        fast.joint_forces[0]
    );
    Ok(())
}

#[test]
fn bodies_that_do_not_touch_are_solved_apart_and_paired_bodies_keep_each_other_out() -> TestResult {
    let skeleton = hinge(0.0)?;
    let (angle, steps) = (0.2, 4);

    // Two blocks side by side, 3 mm apart, not paired: two separate solves,
    // each as if the other were not there.
    let apart = 0.5 * SIDE + 0.0015;
    let mut alone = CoupledTissue::new(
        vec![block(FORWARD, -apart)?],
        Vec::new(),
        &[],
        &[],
        settings(),
    )?;
    let mut both = CoupledTissue::new(
        vec![block(FORWARD, -apart)?, block(FORWARD, apart)?],
        Vec::new(),
        &[],
        &[],
        settings(),
    )?;
    assert_eq!(both.group_count(), 2);
    let (mut single, mut pair) = (None, None);
    for step in 1..=steps {
        let share = f64::from(step) / f64::from(steps);
        let q = pose(angle * share);
        single = Some(alone.step(&skeleton, &q, &[vec![0.7 * share]], 0.02)?);
        pair = Some(both.step(&skeleton, &q, &[vec![0.7 * share], vec![0.3 * share]], 0.02)?);
    }
    let (single, pair) = (single.ok_or("no step")?, pair.ok_or("no step")?);
    for (a, b) in alone.positions(0).iter().zip(both.positions(0)) {
        assert_eq!(a, b);
    }
    assert!(pair.joint_forces[0] > single.joint_forces[0]);

    // The same blocks drawn overlapping by 2 mm and paired: one solve. The
    // overlap is ramped out, the active blocks bulge against each other,
    // and the forces on the skeleton still add up to nothing.
    let overlapping = 0.5 * SIDE - 0.001;
    let mut touching = CoupledTissue::new(
        vec![block(FORWARD, -overlapping)?, block(FORWARD, overlapping)?],
        Vec::new(),
        &[(0, 1)],
        &[],
        // Contact between two bodies has small jumps in its force where a
        // point passes from one cube of the other body to the next
        // (`tissue::contact`), which can stop the search a little short of
        // the tolerance used elsewhere in this file.
        settings_to(PAIR_TOLERANCE),
    )?;
    assert_eq!(touching.group_count(), 1);
    let (_, in_body, _) =
        touching.settle(&skeleton, &pose(0.0), &[vec![RESTING], vec![RESTING]], 4)?;
    assert!(
        (in_body - 0.002).abs() < 2e-4,
        "starting overlap measured as {in_body} m"
    );
    let mut load = None;
    for step in 1..=steps {
        let share = f64::from(step) / f64::from(steps);
        load = Some(touching.step(
            &skeleton,
            &pose(angle * share),
            &[vec![0.7 * share], vec![0.3 * share]],
            0.02,
        )?);
    }
    let load = load.ok_or("no step")?;
    assert!(load.bodies[0].bodies[0].touching > 0 && load.bodies[1].bodies[0].touching > 0);
    assert!(
        load.deepest_in_body < 0.05 * SPACING,
        "left {} m inside each other",
        load.deepest_in_body
    );
    // Each pushes the other away from itself, along z.
    assert!(load.bodies[0].bodies[0].force.z > 0.01);
    assert!(load.bodies[1].bodies[0].force.z < -0.01);
    let (force, moment) = resultant(&skeleton, &touching, &pose(angle), &load)?;
    assert!(
        force.norm() < 100.0 * PAIR_TOLERANCE && moment.norm() < 100.0 * PAIR_TOLERANCE,
        "net force {force:?} N, net moment {moment:?} N·m"
    );
    Ok(())
}

#[test]
fn a_body_tied_to_another_pulls_through_it() -> TestResult {
    // A second block lies beside the first, bound to the upper bone at its
    // top but not to the forearm: its two lowest layers are tied to the first
    // block, as the short head of a two-headed muscle is to the long head.
    // Activated alone, it turns the hinge through the first block: the tie
    // carries its whole pull, the tied surfaces stay together, and the
    // forces on the skeleton add up to nothing.
    let skeleton = hinge(0.0)?;
    let first = block(FORWARD, 0.0)?;
    let mut second = block(FORWARD, SIDE)?;
    second.attachments.retain(|attachment| attachment.link == 0);
    let mut points = Vec::new();
    {
        let (Some(from), Some(into)) = (&second.touch, &first.touch) else {
            return Err("the blocks have surfaces".into());
        };
        // The face of the second block that lies on the first, within its
        // lowest layer of cubes.
        for (index, point) in from.surface.points.iter().enumerate() {
            let position = from.lattice.position(point, from.lattice.nodes());
            let on_face = (position.z - 0.5 * SIDE).abs() < 1e-9;
            if on_face && position.y < -INSERTION_DEPTH + 2.0 * SPACING + 1e-9 {
                let place = into
                    .lattice
                    .embed(&position)
                    .ok_or("the first block has no cube there")?;
                points.push((*point, place, from.surface.areas[index]));
            }
        }
    }
    assert!(points.len() >= 6, "{} tied points", points.len());
    let tie = biomech::tissue::coupled::BodyTie {
        from: 1,
        into: 0,
        points,
    };
    let mut tissue = CoupledTissue::new(vec![first, second], Vec::new(), &[], &[tie], settings())?;
    assert_eq!(tissue.group_count(), 1);
    let mut load = None;
    let steps = 5;
    for step in 1..=steps {
        let share = f64::from(step) / f64::from(steps);
        load = Some(tissue.step(
            &skeleton,
            &pose(0.1 * share),
            &[vec![RESTING], vec![RESTING + (0.8 - RESTING) * share]],
            0.02,
        )?);
    }
    let load = load.ok_or("no step")?;
    let through_tie = load.bodies[1].ties[0];
    let pull = load.bodies[1].attachments[0].force.norm();
    assert!(
        pull > 10.0,
        "the tied block pulls {pull} N on the upper bone"
    );
    assert!(
        (through_tie.force.norm() - pull).abs() < 0.01 * pull,
        "tie carries {} N of a pull of {pull} N",
        through_tie.force.norm()
    );
    assert!(
        through_tie.largest_separation < 0.05 * SPACING,
        "tied surfaces separated by {} m",
        through_tie.largest_separation
    );
    // The first block, almost relaxed, could not turn the hinge like this alone.
    assert!(load.joint_forces[0] > 0.5 * pull * axis_line(0.1).1);
    let (force, moment) = resultant(&skeleton, &tissue, &pose(0.1), &load)?;
    assert!(
        force.norm() < 2e-4 * pull && moment.norm() < 2e-4 * pull,
        "net force {force:?} N, net moment {moment:?} N·m"
    );
    println!(
        "tied block pulls {pull:.2} N; the tie carries {:.2} N with at most {:.4} mm of \
         separation; joint force {:.4} N·m",
        through_tie.force.norm(),
        1e3 * through_tie.largest_separation,
        load.joint_forces[0]
    );
    Ok(())
}

#[test]
fn a_large_turn_is_carried_in_halves() -> TestResult {
    // Turning the hinge by 0.3 rad in one go moves the block's lower end by
    // more than two bricks, which turns the bricks beside it inside out; the
    // bound nodes are then carried in halves until each part can be solved.
    // The search ends in balance. It need not end in the same balance as a
    // gradual turn: this soft tissue has neighbouring equilibria that
    // differ by a few per cent in joint force, and a violent change can
    // land in another one. Simulations therefore change pose and
    // activation a little at a time; the halving is what keeps a solve
    // from failing outright.
    let skeleton = hinge(0.0)?;
    let activations = [vec![0.5]];
    let mut at_once = scene(false)?;
    approach(&mut at_once, &skeleton, (0.0, RESTING), (0.0, 0.5), 3, 0.02)?;
    let mut gradually = scene(false)?;
    approach(
        &mut gradually,
        &skeleton,
        (0.0, RESTING),
        (0.0, 0.5),
        3,
        0.02,
    )?;
    let load = at_once.hold(&skeleton, &pose(0.3), &activations)?;
    assert!(load.bodies[0].halvings > 0);
    assert!(load.bodies[0].solve.converged);
    approach(&mut gradually, &skeleton, (0.0, 0.5), (0.3, 0.5), 6, 0.02)?;
    let last = gradually.hold(&skeleton, &pose(0.3), &activations)?;
    assert_eq!(last.bodies[0].halvings, 0);
    let difference = (load.joint_forces[0] / last.joint_forces[0] - 1.0).abs();
    assert!(
        difference < 0.05,
        "{} against {}",
        load.joint_forces[0],
        last.joint_forces[0]
    );
    println!(
        "0.3 rad at once: {} halvings, joint force {:.4} N·m; in six steps: {:.4} N·m",
        load.bodies[0].halvings, load.joint_forces[0], last.joint_forces[0]
    );
    Ok(())
}

#[test]
fn unusable_requests_are_typed_errors() -> TestResult {
    let skeleton = hinge(0.0)?;
    let mut body = block(FORWARD, 0.0)?;
    let first = body.attachments[0];
    body.attachments.push(first);
    assert_eq!(
        CoupledTissue::new(vec![body], Vec::new(), &[], &[], settings()).err(),
        Some(CoupledError::DuplicateAttachment {
            body: 0,
            node: first.node
        })
    );
    assert_eq!(
        CoupledTissue::new(
            vec![block(FORWARD, 0.0)?],
            Vec::new(),
            &[(0, 1)],
            &[],
            settings()
        )
        .err(),
        Some(CoupledError::UnknownBody { body: 1, count: 1 })
    );
    let mut bare = block(FORWARD, 0.0)?;
    bare.touch = None;
    assert_eq!(
        CoupledTissue::new(
            vec![bare, block(FORWARD, 0.02)?],
            Vec::new(),
            &[(0, 1)],
            &[],
            settings()
        )
        .err(),
        Some(CoupledError::NoContactSurface { body: 0 })
    );
    let mut tissue = scene(false)?;
    assert_eq!(
        tissue.hold(&skeleton, &pose(0.0), &[]).err(),
        Some(CoupledError::WrongBodyCount {
            expected: 1,
            found: 0
        })
    );
    assert_eq!(
        tissue.step(&skeleton, &pose(0.0), &[vec![0.0]], 0.0).err(),
        Some(CoupledError::InvalidTimeStep)
    );
    assert_eq!(
        tissue.settle(&skeleton, &pose(0.0), &[vec![0.0]], 0).err(),
        Some(CoupledError::NoStages)
    );
    // Settings without contact are refused where there is something to
    // keep out, and accepted where there is not.
    let bare = CouplingSettings::without_contact(settings().newton, 4);
    assert_eq!(
        CoupledTissue::new(vec![block(FORWARD, 0.0)?], vec![ball()?], &[], &[], bare).err(),
        Some(CoupledError::NoStiffness {
            what: "obstacles",
            stiffness: 0.0
        })
    );
    assert!(CoupledTissue::new(vec![block(FORWARD, 0.0)?], Vec::new(), &[], &[], bare).is_ok());
    Ok(())
}

#[test]
fn holding_and_returning_leaves_the_tissue_as_it_was() -> TestResult {
    // The block held at a new angle and activation: `hold_and_return` gives
    // the load `hold` gives, and the tissue keeps the shape it had.
    let skeleton = hinge(0.0)?;
    let mut tissue = scene(false)?;
    tissue.hold(&skeleton, &pose(0.0), &[vec![0.2]])?;
    let before = tissue.shape();
    let returned = tissue.hold_and_return(&skeleton, &pose(0.1), &[vec![0.5]])?;
    assert_eq!(tissue.shape(), before);
    let kept = tissue.hold(&skeleton, &pose(0.1), &[vec![0.5]])?;
    assert_eq!(returned.joint_forces, kept.joint_forces);
    assert_ne!(tissue.shape(), before);
    Ok(())
}

// ------------------------------------------------- skeleton and tissue ----

/// Mechanical energy of the hinge's forearm.
fn skeleton_energy(
    skeleton: &Multibody,
    q: &DVector<f64>,
    qd: &DVector<f64>,
) -> Result<f64, Box<dyn Error>> {
    Ok(skeleton.kinetic_energy(q, qd)? + skeleton.potential_energy(q)?)
}

/// What a run of [`swing`] did.
struct Swing {
    /// Largest and last distance from the starting angle, in radians.
    largest: f64,
    last: f64,
    /// Energy unaccounted for at the end, as a fraction of the largest
    /// amount of work exchanged.
    unaccounted: f64,
    /// Mean number of Newton iterations per step.
    iterations: f64,
}

/// Steps the forearm, loaded by gravity and held up by the block at
/// activation `activation`, for `duration` seconds from rest at `angle`, in
/// steps of `time_step`.
fn swing(
    activation: f64,
    angle: f64,
    time_step: f64,
    duration: f64,
) -> Result<Swing, Box<dyn Error>> {
    let skeleton = hinge(9.80665)?;
    let mut tissue = scene(false)?;
    let damping = DVector::zeros(1);
    let drive = Drive {
        skeleton: &skeleton,
        damping: &damping,
        relieved: None,
    };
    let activations = [vec![activation]];
    // Reach the starting state gradually, then let the fibres come to rest.
    approach(
        &mut tissue,
        &skeleton,
        (0.0, RESTING),
        (angle, activation),
        8,
        0.02,
    )?;
    let mut motion = drive.begin(&mut tissue, pose(angle), DVector::zeros(1), &activations)?;
    let start = skeleton_energy(&skeleton, &motion.q, &motion.qd)?;
    let (mut work, mut largest, mut exchanged) = (0.0, 0.0_f64, 0.0_f64);
    let steps = (duration / time_step).round() as usize;
    let mut iterations = 0;
    let mut taken = 0;
    for _ in 0..steps {
        work += drive
            .step(&mut tissue, &mut motion, &activations, time_step)?
            .tissue;
        iterations += motion.load.bodies[0].solve.iterations;
        taken += 1;
        largest = largest.max((motion.q[0] - angle).abs());
        exchanged = exchanged.max(work.abs());
        if !motion.q[0].is_finite() || largest > 1.0 {
            break;
        }
    }
    let gained = skeleton_energy(&skeleton, &motion.q, &motion.qd)? - start;
    Ok(Swing {
        largest,
        last: (motion.q[0] - angle).abs(),
        unaccounted: (gained - work).abs() / exchanged.max(1e-12),
        iterations: iterations as f64 / f64::from(taken.max(1)),
    })
}

#[test]
fn skeleton_and_tissue_stepped_together_settle_and_the_work_is_accounted_for() -> TestResult {
    // The forearm (1.5 kg, 0.15 m from the hinge) starts at rest at 0.5 rad
    // with the block at activation 0.5, which is more than is needed to
    // hold it there: it swings up, the fibres shorten and weaken, and it
    // comes to rest where their moment equals the weight's. With steps of
    // 4 ms the forearm's gain in mechanical energy equals the work of the
    // tissue's joint force to within a hundredth of the work exchanged,
    // and halving the step moves the end point by less than one part in a
    // hundred.
    let coarse = swing(0.5, 0.5, 0.004, 0.4)?;
    assert!(
        coarse.largest > 0.05 && coarse.largest < 1.0,
        "swung {} rad",
        coarse.largest
    );
    assert!(
        coarse.unaccounted < 1e-2,
        "unaccounted share of the work {}",
        coarse.unaccounted
    );
    let fine = swing(0.5, 0.5, 0.002, 0.4)?;
    assert!(
        (fine.last - coarse.last).abs() < 0.01 * coarse.last,
        "ended {} rad away with 4 ms steps and {} rad with 2 ms steps",
        coarse.last,
        fine.last
    );
    assert!(fine.unaccounted < coarse.unaccounted);
    println!(
        "4 ms steps: swung at most {:.4} rad, ended {:.4} rad from the start, unaccounted share \
         of the work {:.1e}, {:.1} iterations a step; 2 ms steps: ended {:.4} rad away, \
         unaccounted {:.1e}",
        coarse.largest,
        coarse.last,
        coarse.unaccounted,
        coarse.iterations,
        fine.last,
        fine.unaccounted
    );
    Ok(())
}

/// Joint damping of the block and inertia of the forearm of [`swing`] at
/// `angle` and `activation`, from the formulas of the motion module: the
/// damping `r² σ₀ A a f_act f_v'(0) / (v_max l₀)`, with `l₀` here the belly
/// length over the reference fibre length, and the forearm's moment of
/// inertia about the hinge.
fn damping_and_inertia(angle: f64, activation: f64) -> (f64, f64) {
    let (length, arm) = axis_line(angle);
    let norm_length = REFERENCE_NORM_LENGTH * (length - 2.0 * SPACING) / BELLY;
    // Force per unit of belly stretch rate, σ₀ A a f_act f_v' r / v_max, and
    // belly stretch rate per unit of joint speed, arm / belly length.
    let per_stretch_rate = PEAK_STRESS
        * SIDE
        * SIDE
        * activation
        * active_force_length(norm_length).0
        * force_velocity(0.0).1
        * REFERENCE_NORM_LENGTH
        / MAX_VELOCITY;
    let damping = per_stretch_rate * arm * arm / BELLY;
    let inertia = 0.005 + FOREARM_MASS * FOREARM_COM * FOREARM_COM;
    (damping, inertia)
}

/// Run with
/// `cargo test -p biomech --test tissue_skeleton -- --ignored --nocapture largest_stable`
/// (about two minutes).
#[test]
#[ignore = "a measurement that takes minutes"]
fn measure_the_largest_stable_step_of_skeleton_and_tissue_together() -> TestResult {
    // The forearm at 0.5 rad with the block fully active, far more than
    // holds it: it is thrown upwards and then held by the weakening fibres.
    // Steps from 2 ms to 128 ms. A stable step leaves it at the same place
    // as the finest step; an unstable one throws it out or fails.
    let (damping, inertia) = damping_and_inertia(0.5, 1.0);
    println!(
        "joint damping of the block {damping:.4} N·m·s/rad, inertia {inertia:.4} kg·m²: \
         damping limit 2 I / c = {:.1} ms",
        2e3 * inertia / damping
    );
    let mut time_step = 0.002;
    while time_step < 0.2 {
        match swing(1.0, 0.5, time_step, 1.024) {
            Ok(found) => println!(
                "step {:6.1} ms: swung at most {:.4} rad, ended {:.4} rad away, unaccounted \
                 work {:.1e}, {:.1} iterations a step",
                1e3 * time_step,
                found.largest,
                found.last,
                found.unaccounted,
                found.iterations
            ),
            Err(error) => println!("step {:6.1} ms: failed ({error})", 1e3 * time_step),
        }
        time_step *= 2.0;
    }
    Ok(())
}
