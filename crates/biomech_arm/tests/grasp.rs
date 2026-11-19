//! The lumped grasp (stage H1 of R18e; `biomech_arm::grasp`) against the
//! measurements it is to reproduce: grip strength, the tenodesis of the
//! fingers, and the long finger flexors' share when the hand holds a
//! weight by friction.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::grasp::{HandleContact, GRASP};
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::hand::{every_10_ms, Hand};
use common::{moment_arm, pose, strength, TestResult};
use nalgebra::DVector;

fn definition() -> Result<ArmDefinition, Box<dyn Error>> {
    Ok(serde_json::from_str(ATLAS_ARM_JSON)?)
}

/// The arm with the grasp added.
fn grasping_arm() -> Result<Arm, Box<dyn Error>> {
    Ok(Arm::assemble(definition()?.with_grasp()?, Tendon::Rigid)?)
}

#[test]
fn an_object_held_in_the_handle_sits_at_the_grip_and_closes_the_fingers_on_it() -> TestResult {
    // Grasp round 2: `grasping` closes the fingers on the handle to the
    // angle at which it pushes back with the squeeze, and carries the
    // object half at each contact. Their mean is the handle's centre, the
    // `grip` landmark at which the object was welded before, to within the
    // squeeze's closing; the arm keeps its mass; and nothing but the
    // reference angle of the grasp moves: with the fingers turned back to
    // the drawn angle every muscle is as long as with the grasp alone.
    let plain = definition()?;
    let held = plain.clone().grasping(2.0)?;
    let grasp = held.grasp.as_ref().ok_or("no grasp")?;
    let object = grasp.held.ok_or("nothing held")?;
    let grip = plain
        .landmarks
        .iter()
        .find(|mark| mark.name == "grip")
        .ok_or("no grip")?;
    let mean = (grasp.palm_contact() + grasp.finger_contact()) / 2.0;
    let off = (mean - nalgebra::Vector3::from(grip.at)).norm();
    println!(
        "squeeze {:.1} N; fingers closed to {:.3}°; the contacts' mean {:.3} mm from grip",
        object.squeeze,
        grasp.joint.reference_angle.to_degrees(),
        off * 1e3
    );
    assert!(off < 2e-4, "{} mm", off * 1e3);
    let mass =
        |definition: &ArmDefinition| -> f64 { definition.bodies.iter().map(|b| b.mass).sum() };
    assert!((mass(&held) - mass(&plain) - 2.0).abs() < 1e-12);
    let (alone, closed) = (grasping_arm()?, Arm::assemble(held.clone(), Tendon::Rigid)?);
    let drawn = alone.coordinates[alone.coordinate(GRASP).ok_or("no grasp")?].reference;
    for degrees in [0.0, 15.8, 61.0, 90.0] {
        let q = |arm: &Arm| with_grasp(arm, pose(arm, &[("elbow_flexion", 90.0)])?, degrees);
        let (a, b) = (q(&alone)?, q(&closed)?);
        for muscle in alone.model.muscles() {
            let index = closed.muscle(&muscle.name).ok_or("no muscle")?;
            let (la, lb) = (
                muscle.path.state(alone.model.skeleton(), &a)?.length,
                closed.model.muscles()[index]
                    .path
                    .state(closed.model.skeleton(), &b)?
                    .length,
            );
            assert!(
                (la - lb).abs() < 1e-9,
                "{} at {degrees}°: {la} against {lb}",
                muscle.name
            );
        }
    }
    assert!(grasp.joint.reference_angle > drawn);
    Ok(())
}

/// `q` with the grasp at `degrees`.
fn with_grasp(
    arm: &Arm,
    mut q: DVector<f64>,
    degrees: f64,
) -> Result<DVector<f64>, Box<dyn Error>> {
    q[arm.coordinate(GRASP).ok_or("no grasp")?] = degrees.to_radians();
    Ok(q)
}

#[test]
fn the_grasp_at_the_drawn_angle_changes_nothing_else() -> TestResult {
    // With the fingers as the atlas draws them, every muscle that was there
    // before pulls as before: the same tendon force at the same moment arm
    // about every joint the arm had.
    let before = Arm::atlas(Tendon::Rigid)?;
    let after = grasping_arm()?;
    let drawn = after.coordinates[after.coordinate(GRASP).ok_or("no grasp")?].reference;
    for (elbow, wrist, deviation) in [(90.0, 0.0, 0.0), (30.0, -45.0, 10.0), (120.0, 50.0, -15.0)] {
        let angles = [
            ("elbow_flexion", elbow),
            ("wrist_flexion", wrist),
            ("wrist_deviation", deviation),
        ];
        let q_before = pose(&before, &angles)?;
        let q_after = with_grasp(&after, pose(&after, &angles)?, drawn.to_degrees())?;
        for coordinate in ["elbow_flexion", "wrist_flexion", "wrist_deviation"] {
            for muscle in before.model.muscles() {
                let (a, b) = (
                    pull(&before, &muscle.name, coordinate, &q_before)?,
                    pull(&after, &muscle.name, coordinate, &q_after)?,
                );
                // The long extensors' last point on the hand moves 15 mm
                // back from the knuckles (the atlas puts it on the knuckles'
                // axis), which changes their leverage about the deviation
                // axis, where no retinaculum holds them: extensor
                // digitorum's pull about it differs by 5.5 per cent with the
                // wrist straight.
                let extensor = [
                    "extensor_digitorum",
                    "extensor_indicis",
                    "extensor_digiti_minimi",
                ]
                .contains(&muscle.name.as_str());
                // (Extensor indicis lies on the deviation axis: there the
                // test allows 0.05 N·m as well.)
                let allowed = if extensor {
                    0.1 * a.abs() + 0.05
                } else {
                    1e-6 * a.abs().max(1e-3)
                };
                assert!(
                    (a - b).abs() <= allowed,
                    "{} about {coordinate} at {angles:?}: {a} against {b}",
                    muscle.name
                );
            }
        }
    }
    Ok(())
}

/// A muscle's fully active moment about `coordinate` in pose `q`.
fn pull(
    arm: &Arm,
    muscle: &str,
    coordinate: &str,
    q: &DVector<f64>,
) -> Result<f64, Box<dyn Error>> {
    let index = arm.muscle(muscle).ok_or("no muscle")?;
    let unit = &arm.model.muscles()[index];
    let path = unit.path.state(arm.model.skeleton(), q)?;
    let force = unit
        .parameters
        .equilibrium(path.length, 0.0, 1.0)
        .map_err(|error| format!("{muscle}: {error}"))?
        .tendon_force;
    Ok(force * path.moment_arms[arm.coordinate(coordinate).ok_or("no coordinate")?])
}

#[test]
fn moment_arms_at_the_knuckles_are_the_measured_ones() -> TestResult {
    // lee2015-finger, Table 2 (index MCP, mean over 0 to 90 degrees): FDS
    // 12.4, FDP 11.5, extensor -7.4, dorsal interosseus 6.6 mm. The tendons
    // are held at the knuckles, so they keep them over the whole range.
    let arm = grasping_arm()?;
    for (muscle, measured) in [
        ("flexor_digitorum_superficialis", 12.4),
        ("flexor_digitorum_profundus", 11.5),
        ("extensor_digitorum", -7.4),
        ("extensor_indicis", -7.4),
        ("extensor_digiti_minimi", -7.4),
        ("interossei", 6.6),
    ] {
        for degrees in [0.0, 30.0, 61.0, 90.0] {
            let q = with_grasp(&arm, pose(&arm, &[("elbow_flexion", 90.0)])?, degrees)?;
            let found = moment_arm(&arm, muscle, GRASP, &q)? * 1e3;
            assert!(
                (found - measured).abs() < 0.05,
                "{muscle} at {degrees}°: {found:.2} mm"
            );
        }
    }
    Ok(())
}

/// Grip force: the largest closing moment at the knuckles, with the fingers
/// on the handle, over the squeeze's lever.
fn grip(arm: &Arm, wrist: f64) -> Result<f64, Box<dyn Error>> {
    let grasp = arm.definition.grasp.as_ref().ok_or("no grasp")?;
    let q = with_grasp(
        arm,
        pose(arm, &[("elbow_flexion", 90.0), ("wrist_flexion", wrist)])?,
        grasp.handle.closure.to_degrees(),
    )?;
    let (closing, _) = strength(arm, GRASP, &q)?;
    Ok(closing / lever(arm)?)
}

/// The squeeze's moment arm about the knuckles.
fn lever(arm: &Arm) -> Result<f64, Box<dyn Error>> {
    let grasp = arm.definition.grasp.as_ref().ok_or("no grasp")?;
    let axis = nalgebra::Vector3::from(grasp.joint.axis);
    let normal = nalgebra::Vector3::from(grasp.handle.normal);
    let contact = nalgebra::Vector3::from(grasp.handle.centre) + normal * grasp.handle.radius;
    let offset = contact - nalgebra::Vector3::from(grasp.joint_centre);
    Ok(offset.cross(&normal).dot(&axis).abs())
}

#[test]
fn grip_strength_compared_with_measurements() -> TestResult {
    // Maximal grip with the wrist where the men chose it, 402.1 (SD 131.4) N
    // (O'Driscoll et al. 1992, as quoted by mcfarland2023; R18e section
    // 7.3), and about 27 per cent weaker with the wrist moved into flexion.
    let arm = grasping_arm()?;
    println!("wrist flexion: grip force N");
    let mut best = (0.0_f64, 0.0);
    for step in -8..=6 {
        let wrist = 10.0 * f64::from(step);
        let force = grip(&arm, wrist)?;
        println!("{wrist:.0}°: {force:.0}");
        if force > best.0 {
            best = (force, wrist);
        }
    }
    let (strongest, at) = best;
    let flexed = grip(&arm, 40.0)?;
    println!(
        "strongest {strongest:.0} N at {at:.0}° ({:+.2} SD of 402.1, 131.4); at 40° of flexion {flexed:.0} N, {:.0} per cent weaker",
        (strongest - 402.1) / 131.4,
        100.0 * (1.0 - flexed / strongest)
    );
    assert!(
        ((strongest - 402.1) / 131.4).abs() < 1.0,
        "{strongest:.0} N"
    );
    assert!(
        flexed < strongest,
        "grip with the wrist flexed {flexed:.0} N"
    );
    Ok(())
}

#[test]
fn the_fingers_close_as_the_wrist_extends_with_the_muscles_at_rest() -> TestResult {
    // Tenodesis (R18e section 2.3, knutson2000; mcfarland2023): with every
    // muscle at rest, extending the wrist stretches the long finger flexors
    // and closes the fingers; flexing it opens them. The passive moment at
    // the knuckles, taken at the drawn angle, turns towards closing as the
    // wrist extends, and the angle at which it vanishes grows.
    let arm = grasping_arm()?;
    let passive_moment = |wrist: f64, grasp: f64| -> Result<f64, Box<dyn Error>> {
        let q = with_grasp(
            &arm,
            pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", wrist)])?,
            grasp,
        )?;
        let index = arm.coordinate(GRASP).ok_or("no grasp")?;
        let kinematics = arm.model.skeleton().kinematics(&q)?;
        let mut total = 0.0;
        for muscle in arm.model.muscles() {
            let path = muscle
                .path
                .state_in(arm.model.skeleton(), &q, &kinematics)?;
            let force = muscle
                .parameters
                .equilibrium(path.length, 0.0, 0.0)
                .map_err(|error| format!("{}: {error}", muscle.name))?
                .tendon_force;
            total += path.moment_arms[index] * force;
        }
        Ok(total)
    };
    let rest = |wrist: f64| -> Result<f64, Box<dyn Error>> {
        // Bisection for the angle where the passive moment vanishes.
        let (mut low, mut high) = (0.0, 90.0);
        if passive_moment(wrist, low)? < 0.0 {
            return Ok(low);
        }
        if passive_moment(wrist, high)? > 0.0 {
            return Ok(high);
        }
        for _ in 0..40 {
            let middle = (low + high) / 2.0;
            if passive_moment(wrist, middle)? > 0.0 {
                low = middle;
            } else {
                high = middle;
            }
        }
        Ok((low + high) / 2.0)
    };
    println!("wrist flexion: passive closing moment at 15.8° N·m | resting grasp angle");
    let mut previous: Option<(f64, f64)> = None;
    for wrist in [60.0, 30.0, 0.0, -30.0, -60.0] {
        let moment = passive_moment(wrist, 15.8)?;
        let angle = rest(wrist)?;
        println!("{wrist:.0}°: {moment:.3} | {angle:.1}°");
        if let Some((last_moment, last_angle)) = previous {
            assert!(moment > last_moment, "at {wrist}°");
            assert!(angle >= last_angle, "at {wrist}°");
        }
        previous = Some((moment, angle));
    }
    Ok(())
}

#[test]
fn a_held_weight_needs_a_squeeze_the_finger_flexors_make() -> TestResult {
    // A 2 kg object held in the handle with the forearm horizontal: the
    // friction at the two contacts carries the load across the squeeze only
    // while the squeeze is at least that load over 2 μ. Statics of the
    // grasp: the flexors must hold the knuckles' moment of that squeeze.
    let arm = grasping_arm()?;
    let handle = HandleContact::of(&arm)?;
    let weight = 2.0 * 9.80665;
    let squeeze = handle.needed_squeeze(weight);
    let moment = squeeze * lever(&arm)?;
    println!("2 kg: squeeze {squeeze:.1} N (μ 0.29), knuckle moment {moment:.2} N·m");
    // Shared among the closers in proportion to their strength times their
    // leverage (least squared activation), FDS + FDP must give it.
    let q = with_grasp(
        &arm,
        pose(&arm, &[("elbow_flexion", 90.0)])?,
        arm.definition
            .grasp
            .as_ref()
            .ok_or("no grasp")?
            .handle
            .closure
            .to_degrees(),
    )?;
    let index = arm.coordinate(GRASP).ok_or("no grasp")?;
    let kinematics = arm.model.skeleton().kinematics(&q)?;
    let mut weights = Vec::new();
    for muscle in arm.model.muscles() {
        let lever = muscle
            .path
            .state_in(arm.model.skeleton(), &q, &kinematics)?
            .moment_arms[index];
        if lever > 0.0 {
            let strongest = muscle.parameters.max_isometric_force;
            weights.push((muscle.name.clone(), strongest, lever));
        }
    }
    let total: f64 = weights.iter().map(|(_, f, r)| f * f * r * r).sum();
    let mut flexors = (0.0, 0.0);
    for (name, strongest, lever) in &weights {
        // Least squared activation: a_i ∝ F_i r_i, so F_i ∝ F_i² r_i.
        let force = moment * strongest * strongest * lever / total;
        println!("{name}: {force:.1} N");
        if name.starts_with("flexor_digitorum_superficialis") {
            flexors.0 += force;
        } else if name == "flexor_digitorum_profundus" {
            flexors.1 += force;
        }
    }
    let ratio = flexors.1 / flexors.0;
    println!(
        "FDS {:.1} N, FDP {:.1} N, FDP:FDS {ratio:.2}",
        flexors.0, flexors.1
    );
    // R18e's derived band for 2 kg is 29 to 76 N of FDS + FDP (1.5 to 3.9 N
    // of tendon force per newton of load, kursa2005 at the top; section
    // 7.2). With the squeeze friction needs at μ 0.29 the model asks 83 N,
    // 4.2 N per newton: above the band by 8 per cent, held here so that a
    // change is noticed. FDP:FDS is 0.98, not the 1.6 measured in vivo
    // (kursa2005): with the joints beyond the knuckles lumped, FDP's
    // reason to work harder, the distal joint it alone flexes, is not in
    // the model (stage H2).
    let per_newton = (flexors.0 + flexors.1) / weight;
    println!("FDS + FDP per newton of load: {per_newton:.2}");
    assert!((3.9..=4.5).contains(&per_newton), "{per_newton:.2}");
    assert!((0.9..=1.1).contains(&ratio), "FDP:FDS {ratio:.2}");
    Ok(())
}

/// What one curl of `atlas_lift.rs` did (rigid tendons).
#[derive(Debug)]
struct CurlRun {
    /// Largest distance of the elbow from its target, and where it ended
    /// from its last target, in degrees.
    strayed: f64,
    ended: f64,
    /// Least squeeze over the squeeze friction needs then (1 is the edge of
    /// slipping); `None` with the weight welded to the hand.
    least_margin: Option<f64>,
    /// Least and largest tension, in newtons: FDS (both parts) and FDP
    /// together; FDS; FDP; the interossei; the long finger extensors.
    flexors: (f64, f64),
    superficialis: (f64, f64),
    profundus: (f64, f64),
    interossei: (f64, f64),
    extensors: (f64, f64),
    /// Largest sum of the tendon tensions of the muscles that cross the
    /// wrist, and of those that cross the elbow, in newtons.
    across_wrist: f64,
    across_elbow: f64,
    /// Largest elbow moment of the muscles that cross the wrist and the
    /// knuckles (FDS's humeral head among them), N·m.
    finger_muscles_at_elbow: (f64, f64),
    steps: usize,
}

/// The muscles of the arm with the grasp whose moment arm about
/// `coordinate` is not zero in the reference pose.
fn crossing(coordinate: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let arm = grasping_arm()?;
    let index = arm.coordinate(coordinate).ok_or("no coordinate")?;
    let q = arm.reference_pose();
    let kinematics = arm.model.skeleton().kinematics(&q)?;
    let mut names = Vec::new();
    for muscle in arm.model.muscles() {
        let path = muscle
            .path
            .state_in(arm.model.skeleton(), &q, &kinematics)?;
        if path.moment_arms[index].abs() > 1e-6 {
            names.push(muscle.name.clone());
        }
    }
    Ok(names)
}

/// The curl of `atlas_lift.rs` (elbow 20° to 110° in 1 s, held 0.5 s, every
/// other joint of the arm held), the weight held as `hand` says. In the
/// grasp the grasp is free: the controller that tracks every coordinate
/// (`Model::track_ahead`) keeps the fingers closed on the handle with the
/// squeeze planned for the motion's largest load, counting the handle's
/// push (`HandleContact::counted_by_controller`).
fn curl(hand: Hand) -> Result<CurlRun, Box<dyn Error>> {
    use biomech::integrate::{tr_bdf2, Tolerance};
    use biomech::joint::SkeletonState;
    use biomech::model::{ModelError, PathMemo};
    use biomech::task::{minimum_jerk, Target, Tracking};
    use biomech_arm::grasp::planned_squeeze;
    use biomech_arm::ArmError;

    const LOAD: f64 = 2.0;
    let (duration, hold) = (1.0, 0.5);
    let (from, to) = (20.0_f64.to_radians(), 110.0_f64.to_radians());
    let held = definition()?.holding(&[
        "shoulder_flexion",
        "shoulder_abduction",
        "shoulder_rotation",
        "forearm_pronation",
        "wrist_flexion",
        "wrist_deviation",
    ]);
    let motion = move |arm: &Arm, t: f64| -> Result<DVector<f64>, ArmError> {
        let mut q = arm.reference_pose();
        let elbow = arm
            .coordinate("elbow_flexion")
            .ok_or_else(|| ArmError::Grasp("no elbow".into()))?;
        q[elbow] = from + (to - from) * minimum_jerk(t / duration).0;
        Ok(q)
    };
    let definition = match hand {
        Hand::Welded => held.carrying("grip", LOAD)?,
        Hand::Grasp => held.grasping_through(LOAD, motion, &every_10_ms(duration + hold))?,
    };
    let arm = Arm::assemble(definition, Tendon::Rigid)?;
    let coordinates = arm.coordinates.len();
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow")?;
    let handle = match hand {
        Hand::Grasp => Some(HandleContact::of(&arm)?),
        Hand::Welded => None,
    };
    let model = arm
        .model
        .clone()
        .with_damping(DVector::from_element(coordinates, 0.2))?;
    let start_q = motion(&arm, 0.0)?;
    let end_q = motion(&arm, duration)?;
    let tracking = Tracking::critically_damped(20.0, 0.02).with_tendons_as_stretched();
    let count = model.muscles().len();
    let rest = DVector::zeros(coordinates);
    let guess = model.pack(&start_q, &rest, &vec![0.02; count], &[])?;
    let still = Target::hold(start_q.clone());
    let holding = model
        .track_ahead(&guess, &still, &still, tracking)?
        .wanted_activations;
    let start = model.pack(&start_q, &rest, &holding, &[])?;
    let mut paths = PathMemo::new(&model);
    let mut derivative = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
        let target = Target::minimum_jerk(&start_q, &end_q, duration, t);
        let ahead =
            Target::minimum_jerk(&start_q, &end_q, duration, t + tracking.activation_horizon);
        let command = paths.track_ahead(y, &target, &ahead, tracking)?;
        Ok(paths.evaluate(y, &command.excitations)?.derivative)
    };
    let names: Vec<String> = model.muscles().iter().map(|m| m.name.clone()).collect();
    let (wrist, elbow_crossing) = (crossing("wrist_flexion")?, crossing("elbow_flexion")?);
    let fingers = crossing(GRASP)?;
    let span = |(low, high): (f64, f64), value: f64| (low.min(value), high.max(value));
    let empty = (f64::INFINITY, f64::NEG_INFINITY);
    let mut run = CurlRun {
        strayed: 0.0,
        ended: 0.0,
        least_margin: handle.as_ref().map(|_| f64::INFINITY),
        flexors: empty,
        superficialis: empty,
        profundus: empty,
        interossei: empty,
        extensors: empty,
        across_wrist: 0.0,
        across_elbow: 0.0,
        finger_muscles_at_elbow: empty,
        steps: 0,
    };
    let mut failure: Option<String> = None;
    let mut observe = |t: f64, y: &DVector<f64>| {
        let mut check = || -> Result<(), Box<dyn Error>> {
            let parts = model.unpack(y)?;
            let target = Target::minimum_jerk(&start_q, &end_q, duration, t);
            run.strayed = run
                .strayed
                .max((parts.q[elbow] - target.q[elbow]).abs().to_degrees());
            if let (Some(handle), Some(margin)) = (&handle, run.least_margin.as_mut()) {
                let kinematics = model.skeleton().kinematics(&parts.q)?;
                let state = SkeletonState {
                    skeleton: model.skeleton(),
                    q: &parts.q,
                    kinematics: &kinematics,
                    motion: None,
                };
                let squeeze = handle.state(&state)?.normal_force;
                let needed = planned_squeeze(&arm, LOAD, |time| motion(&arm, time), &[t])?;
                *margin = margin.min(squeeze / needed);
            }
            let report = model.evaluate(y, &vec![0.0; count])?;
            let tension = |pick: &dyn Fn(&str) -> bool| -> f64 {
                names
                    .iter()
                    .zip(&report.muscles)
                    .filter(|(name, _)| pick(name))
                    .map(|(_, muscle)| muscle.state.tendon_force)
                    .sum()
            };
            let fds = tension(&|name| name.starts_with("flexor_digitorum_superficialis"));
            let fdp = tension(&|name| name == "flexor_digitorum_profundus");
            run.flexors = span(run.flexors, fds + fdp);
            run.superficialis = span(run.superficialis, fds);
            run.profundus = span(run.profundus, fdp);
            run.interossei = span(run.interossei, tension(&|name| name == "interossei"));
            run.extensors = span(
                run.extensors,
                tension(&|name| {
                    [
                        "extensor_digitorum",
                        "extensor_indicis",
                        "extensor_digiti_minimi",
                    ]
                    .contains(&name)
                }),
            );
            run.across_wrist = run
                .across_wrist
                .max(tension(&|name| wrist.iter().any(|w| w == name)));
            run.across_elbow = run
                .across_elbow
                .max(tension(&|name| elbow_crossing.iter().any(|w| w == name)));
            let path_states = model.muscles().iter().map(|muscle| {
                muscle
                    .path
                    .state(model.skeleton(), &parts.q)
                    .map(|path| path.moment_arms[elbow])
            });
            let mut at_elbow = 0.0;
            for ((name, muscle), arm_about) in names.iter().zip(&report.muscles).zip(path_states) {
                if fingers.iter().any(|f| f == name) {
                    at_elbow += muscle.state.tendon_force * arm_about?;
                }
            }
            run.finger_muscles_at_elbow = span(run.finger_muscles_at_elbow, at_elbow);
            Ok(())
        };
        if let Err(error) = check() {
            failure.get_or_insert(error.to_string());
        }
    };
    let tolerance = Tolerance {
        absolute: 1e-8,
        relative: 1e-8,
    };
    let (end, work) = tr_bdf2(
        &mut derivative,
        0.0,
        duration + hold,
        &start,
        tolerance,
        &mut observe,
    )?;
    if let Some(error) = failure {
        return Err(error.into());
    }
    run.ended = (model.unpack(&end)?.q[elbow] - to).to_degrees();
    run.steps = work.accepted_steps;
    Ok(run)
}

#[test]
fn the_arm_curls_two_kilograms_held_by_friction() -> TestResult {
    // The curl of `atlas_lift.rs` with the object held in the handle, the
    // default since grasp round 2, beside the same curl with the weight
    // welded to the hand (`KENOMA_HAND=welded` elsewhere). In the grasp the
    // finger flexors are loaded, by the controller that tracks every
    // coordinate, and the object never slips.
    let grasped = curl(Hand::Grasp)?;
    let welded = curl(Hand::Welded)?;
    for (name, run) in [("grasp", &grasped), ("welded", &welded)] {
        println!(
            "{name}: elbow strayed {:.3}°, ended {:+.4}°; least friction margin {:?}; \
             FDS + FDP {:.1}-{:.1} N (FDS {:.1}-{:.1}, FDP {:.1}-{:.1}); interossei {:.1}-{:.1} N; \
             long finger extensors {:.1}-{:.1} N; tension across the wrist up to {:.1} N, \
             across the elbow up to {:.1} N; finger muscles' elbow moment {:.3} to {:.3} N·m; {} steps",
            run.strayed,
            run.ended,
            run.least_margin,
            run.flexors.0,
            run.flexors.1,
            run.superficialis.0,
            run.superficialis.1,
            run.profundus.0,
            run.profundus.1,
            run.interossei.0,
            run.interossei.1,
            run.extensors.0,
            run.extensors.1,
            run.across_wrist,
            run.across_elbow,
            run.finger_muscles_at_elbow.0,
            run.finger_muscles_at_elbow.1,
            run.steps
        );
    }
    let margin = grasped.least_margin.ok_or("no handle")?;
    assert!(margin >= 1.0, "the object slipped (margin {margin:.3})");
    assert!(grasped.strayed < 0.1, "strayed {:.3}°", grasped.strayed);
    assert!(
        grasped.flexors.0 > 20.0,
        "the finger flexors carry {:.1} N",
        grasped.flexors.0
    );
    assert!(
        grasped.flexors.0 > welded.flexors.1,
        "the welded hand loads the finger flexors as much ({:.1} N)",
        welded.flexors.1
    );
    Ok(())
}
