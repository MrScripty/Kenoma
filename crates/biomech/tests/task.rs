//! A task carried out by muscle excitation alone: the Arm26 forearm (wrap-free
//! variant, shoulder held) raises a 2 kg load along a smooth target motion and
//! holds it, and every joule is accounted for.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::collections::HashMap;

use biomech::integrate::{dopri5, Tolerance};
use biomech::model::{Model, ModelError, PathMemo, Tendon};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::task::{Target, Tracking};
use common::{facts, link_specs, model, muscles, skeleton, TestResult};
use nalgebra::{DVector, Matrix3, Vector3};

const MODEL: &str = "arm26-nowrap";
const LOAD: f64 = 2.0;
/// Distance of the load from the elbow along the forearm, in metres.
const REACH: f64 = 0.35;

/// The arm with a point mass welded to the forearm, and light joint damping.
fn loaded_arm(tendon: Tendon) -> Result<Model, Box<dyn std::error::Error>> {
    let locked = HashMap::from([("r_shoulder_elev".to_string(), 0.0)]);
    let description = facts(MODEL)?;
    let built = skeleton(&description, &locked)?;
    let forearm = *built
        .link_of_body
        .get("r_ulna_radius_hand")
        .ok_or("no forearm link")?;
    let (mut specs, _, _) = link_specs(&description, &locked)?;
    specs.push(LinkSpec {
        name: "load".into(),
        parent: Some(forearm),
        joint: Joint::Fixed,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::new(0.0, -REACH, 0.0),
        mass: LOAD,
        com: Vector3::zeros(),
        inertia_about_com: Matrix3::zeros(),
    });
    let loaded = Multibody::new(&specs, *built.multibody.gravity())?;
    Ok(Model::new(loaded, muscles(&description, &built)?, tendon)
        .with_damping(DVector::from_element(1, 0.2))?)
}

#[test]
fn the_arm_raises_a_load_along_a_target_motion_and_the_energy_adds_up() -> TestResult {
    let from = DVector::from_element(1, 20.0_f64.to_radians());
    let to = DVector::from_element(1, 100.0_f64.to_radians());
    let (duration, hold) = (1.0, 0.5);
    // Planned for the end of the activation horizon, with each tendon
    // reckoned as stretched as it is (which changes nothing with rigid
    // tendons).
    let tracking = Tracking::critically_damped(25.0, 0.02).with_tendons_as_stretched();
    for tendon in [Tendon::Rigid, Tendon::Stretchy] {
        let arm = loaded_arm(tendon)?;
        let muscle_count = arm.muscles().len();

        // Start at rest, holding the load at the starting angle: the
        // activations the controller itself asks for there.
        let resting = arm.pack(
            &from,
            &DVector::zeros(1),
            &vec![0.02; muscle_count],
            &if tendon == Tendon::Stretchy {
                arm.tendon_equilibrium(&from, &vec![0.02; muscle_count])?
            } else {
                Vec::new()
            },
        )?;
        let still = Target::hold(from.clone());
        let holding = arm
            .track_ahead(&resting, &still, &still, tracking)?
            .wanted_activations;
        let tendon_forces = if tendon == Tendon::Stretchy {
            arm.tendon_equilibrium(&from, &holding)?
        } else {
            Vec::new()
        };
        let start = arm.pack(&from, &DVector::zeros(1), &holding, &tendon_forces)?;

        // Integrate the state together with the work of the active fibres and
        // the energy lost to joint damping.
        let n = start.len();
        let mut augmented = DVector::zeros(n + 2);
        augmented.rows_mut(0, n).copy_from(&start);
        let mut largest_shortfall: f64 = 0.0;
        let mut derivative = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
            let state = y.rows(0, n).into_owned();
            let target = Target::minimum_jerk(&from, &to, duration, t);
            let ahead = Target::minimum_jerk(&from, &to, duration, t + tracking.activation_horizon);
            let command = arm.track_ahead(&state, &target, &ahead, tracking)?;
            largest_shortfall = largest_shortfall.max(command.shortfall.amax());
            let evaluation = arm.evaluate(&state, &command.excitations)?;
            let mut dy = DVector::zeros(n + 2);
            dy.rows_mut(0, n).copy_from(&evaluation.derivative);
            dy[n] = evaluation.active_power;
            dy[n + 1] = evaluation.damping_power;
            Ok(dy)
        };
        let mut largest_error: f64 = 0.0;
        let mut observe = |t: f64, y: &DVector<f64>| {
            let target = Target::minimum_jerk(&from, &to, duration, t);
            largest_error = largest_error.max((y[0] - target.q[0]).abs());
        };
        let tolerance = Tolerance {
            absolute: 1e-10,
            relative: 1e-10,
        };
        let end = dopri5(
            &mut derivative,
            0.0,
            duration + hold,
            &augmented,
            tolerance,
            &mut observe,
        )?;

        // The motion follows the target and ends at rest at the final angle.
        // Measured: strayed 0.012° with rigid tendons and 0.040° with
        // stretching ones, and ended within 0.0001° of the target. Asked for
        // the activations wanted at the present instant, and with tendons
        // reckoned at slack length, the same runs strayed 0.101° and 0.258°,
        // and the second ended 0.168° short.
        assert!(
            largest_error.to_degrees() < 0.1,
            "{tendon:?}: strayed {:.2}° from the target motion",
            largest_error.to_degrees()
        );
        assert!((end[0] - to[0]).abs().to_degrees() < 0.01, "{tendon:?}");
        assert!(
            end[1].abs() < 0.01,
            "{tendon:?}: still moving at {} rad/s",
            end[1]
        );
        assert!(
            largest_shortfall < 1e-6,
            "{tendon:?}: the muscles fell {largest_shortfall} N·m short"
        );

        // The load was raised by the height the geometry says.
        let raised = REACH * (from[0].cos() - to[0].cos());
        let before = arm.energy(&start)?;
        let after = arm.energy(&end.rows(0, n).into_owned())?;
        assert!(
            after.gravitational - before.gravitational > LOAD * 9.80665 * raised,
            "{tendon:?}: the load and the forearm both rise"
        );

        // Energy gained = work of the active fibres − loss in joint damping.
        let (work, lost) = (end[n], end[n + 1]);
        let gained = after.total() - before.total();
        assert!(work > LOAD * 9.80665 * raised);
        assert!(
            (gained - (work - lost)).abs() < 1e-6 * work,
            "{tendon:?}: gained {gained} J, fibre work {work} J, damping loss {lost} J"
        );
        println!(
            "{tendon:?}: largest tracking error {:.3}°, ended {:.4}° from the target, \
             fibre work {work:.3} J, damping loss {lost:.4} J, energy gained {gained:.3} J",
            largest_error.to_degrees(),
            (end[0] - to[0]).to_degrees()
        );
    }
    Ok(())
}

/// What two ways of making the same call returned, as text: `Debug` prints
/// every number so that it reads back to the same bits, so equal text is
/// equal results.
fn same<T: std::fmt::Debug, E: std::fmt::Debug>(memo: &Result<T, E>, model: &Result<T, E>) -> bool {
    format!("{memo:?}") == format!("{model:?}")
}

#[test]
fn a_path_memo_returns_what_the_model_returns_and_finds_paths_afresh_for_any_other_pose(
) -> TestResult {
    // Both coordinates free, so that the paths depend on the whole pose.
    for tendon in [Tendon::Rigid, Tendon::Stretchy] {
        let (arm, _) = model(MODEL, &HashMap::new(), tendon)?;
        let arm = arm.with_damping(DVector::from_element(2, 0.2))?;
        let count = arm.muscles().len();
        let tracking = Tracking::critically_damped(25.0, 0.02);
        let target = Target::minimum_jerk(
            &DVector::from_vec(vec![0.1, 0.3]),
            &DVector::from_vec(vec![0.4, 1.2]),
            1.0,
            0.4,
        );
        let elbow_target = Target {
            q: target.q.rows(1, 1).into_owned(),
            qd: target.qd.rows(1, 1).into_owned(),
            qdd: target.qdd.rows(1, 1).into_owned(),
        };
        let state = |q: &DVector<f64>, qd: f64, activation: f64| {
            let activations = vec![activation; count];
            let tendon_forces = if tendon == Tendon::Stretchy {
                arm.tendon_equilibrium(q, &activations)?
            } else {
                Vec::new()
            };
            arm.pack(
                q,
                &DVector::from_element(2, qd),
                &activations,
                &tendon_forces,
            )
        };
        let pose = DVector::from_vec(vec![0.2_f64, 0.8]);
        let mut last_bit = pose.clone();
        last_bit[1] = f64::next_up(last_bit[1]);
        let mut moved = pose.clone();
        moved[0] += 1e-3;
        let zero = DVector::from_vec(vec![0.0, 0.8]);
        let negative_zero = DVector::from_vec(vec![-0.0, 0.8]);
        // Each state, with the number of poses whose paths the memo has
        // found once it has been served.
        let visits = [
            (&pose, 0.0, 0.3, 1),
            (&pose, 0.7, 0.5, 1),
            (&last_bit, 0.7, 0.5, 2),
            (&moved, 0.0, 0.3, 3),
            (&pose, -0.4, 0.2, 3),
            (&zero, 0.0, 0.3, 4),
            (&negative_zero, 0.0, 0.3, 5),
            (&zero, 0.1, 0.3, 5),
        ];
        let mut memo = PathMemo::new(&arm);
        for (q, qd, activation, found) in visits {
            let state = state(q, qd, activation)?;
            let command = arm.track(&state, &target, tracking);
            assert!(same(&memo.track(&state, &target, tracking), &command));
            let excitations = command?.excitations;
            assert!(same(
                &memo.evaluate(&state, &excitations),
                &arm.evaluate(&state, &excitations)
            ));
            assert!(same(
                &memo.track_coordinates(&state, &[1], &elbow_target, tracking),
                &arm.track_coordinates(&state, &[1], &elbow_target, tracking)
            ));
            assert_eq!(
                memo.poses_found(),
                found,
                "{tendon:?} at {q} {qd} {activation}"
            );
        }
        // The pose a milliradian away has other paths, so serving the first
        // pose's paths there would have been noticed.
        let lengths = |q: &DVector<f64>| -> Result<Vec<f64>, Box<dyn std::error::Error>> {
            let state = state(q, 0.0, 0.3)?;
            Ok(arm
                .evaluate(&state, &vec![0.3; count])?
                .muscles
                .iter()
                .map(|muscle| muscle.length)
                .collect())
        };
        assert!(lengths(&pose)?
            .iter()
            .zip(lengths(&moved)?)
            .all(|(first, second)| *first != second));

        // A finite-difference Jacobian: the state, then the state shifted
        // in each of its values in turn. Only the shifts of the pose are new
        // poses; every other shift is served the first pose's paths.
        let mut memo = PathMemo::new(&arm);
        let base = state(&pose, 0.3, 0.4)?;
        for column in 0..=base.len() {
            let mut shifted = base.clone();
            if let Some(value) = column
                .checked_sub(1)
                .and_then(|index| shifted.get_mut(index))
            {
                *value += 1e-7;
            }
            let command = arm.track(&shifted, &target, tracking);
            assert!(same(&memo.track(&shifted, &target, tracking), &command));
            let excitations = command?.excitations;
            assert!(same(
                &memo.evaluate(&shifted, &excitations),
                &arm.evaluate(&shifted, &excitations)
            ));
        }
        assert_eq!(memo.poses_found(), 1 + 2);

        // What is wrong with a call is reported as the model reports it.
        let short = DVector::zeros(3);
        assert!(same(
            &memo.evaluate(&short, &vec![0.3; count]),
            &arm.evaluate(&short, &vec![0.3; count])
        ));
        assert!(same(
            &memo.track(&short, &target, tracking),
            &arm.track(&short, &target, tracking)
        ));
        assert!(memo.evaluate(&short, &[]).is_err());
        assert_eq!(memo.poses_found(), 3);
    }
    Ok(())
}

#[test]
fn planning_for_the_end_of_the_activation_horizon_removes_the_controllers_lag() -> TestResult {
    // The lift above with rigid tendons, steered once by the activations
    // wanted now and once by those wanted one activation horizon on.
    let from = DVector::from_element(1, 20.0_f64.to_radians());
    let to = DVector::from_element(1, 100.0_f64.to_radians());
    let (duration, hold) = (1.0, 0.5);
    let tracking = Tracking::critically_damped(25.0, 0.02);
    let arm = loaded_arm(Tendon::Rigid)?;
    let count = arm.muscles().len();
    let resting = arm.pack(&from, &DVector::zeros(1), &vec![0.02; count], &[])?;
    let hold_still = Target::hold(from.clone());
    let holding = arm
        .track(&resting, &hold_still, tracking)?
        .wanted_activations;
    let start = arm.pack(&from, &DVector::zeros(1), &holding, &[])?;
    // At rest on a held target the state one horizon on is the state now,
    // so both ask for the same.
    assert!(same(
        &arm.track_ahead(&start, &hold_still, &hold_still, tracking),
        &arm.track(&start, &hold_still, tracking)
    ));
    let mut strayed = Vec::new();
    for ahead in [false, true] {
        let mut derivative = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
            let target = Target::minimum_jerk(&from, &to, duration, t);
            let command = if ahead {
                let later =
                    Target::minimum_jerk(&from, &to, duration, t + tracking.activation_horizon);
                arm.track_ahead(y, &target, &later, tracking)?
            } else {
                arm.track(y, &target, tracking)?
            };
            Ok(arm.evaluate(y, &command.excitations)?.derivative)
        };
        let mut largest: f64 = 0.0;
        let mut observe = |t: f64, y: &DVector<f64>| {
            let target = Target::minimum_jerk(&from, &to, duration, t);
            largest = largest.max((y[0] - target.q[0]).abs());
        };
        let tolerance = Tolerance {
            absolute: 1e-10,
            relative: 1e-10,
        };
        let end = dopri5(
            &mut derivative,
            0.0,
            duration + hold,
            &start,
            tolerance,
            &mut observe,
        )?;
        println!(
            "planned ahead {ahead}: strayed {:.4}° at most, ended {:.4}° from the target at {} rad/s",
            largest.to_degrees(),
            (end[0] - to[0]).to_degrees(),
            end[1]
        );
        assert!((end[0] - to[0]).abs().to_degrees() < 0.05, "ahead {ahead}");
        strayed.push(largest.to_degrees());
    }
    // Measured: 0.101° without planning ahead and 0.012° with it. The
    // chapter "Many muscles, one joint" quotes both, as 0.10° and 0.01°.
    assert!(strayed[1] < 0.15 * strayed[0], "{strayed:?}");
    let quoted: Vec<String> = strayed.iter().map(|value| format!("{value:.2}")).collect();
    assert_eq!(quoted, ["0.10", "0.01"]);
    Ok(())
}

#[test]
fn fibres_reckoned_at_the_target_speed_leave_their_damping_of_the_error() -> TestResult {
    // Hand round H2t: the elbow held still at 60° while it turns at
    // 0.1 rad/s into flexion. Reckoned at the joint's speed, the flexors'
    // fibres shorten and lose force (force-velocity), so the controller asks
    // them for more activation to cancel that loss; reckoned at the target's
    // speed (still) it asks for less, and leaves the fibres' own damping to
    // slow the joint. On the target the two reckonings ask for the same.
    let arm = loaded_arm(Tendon::Rigid)?;
    let count = arm.muscles().len();
    // Since tissue round 24 the default reckons the fibres at the target's
    // speed; `with_fibres_at_the_joint_speed` gives the earlier reckoning.
    let kept = Tracking::critically_damped(25.0, 0.02);
    assert!(kept.fibres_at_the_target_speed);
    let tracking = kept.with_fibres_at_the_joint_speed();
    assert_eq!(tracking.with_fibres_at_the_target_speed(), kept);
    let at = DVector::from_element(1, 60.0_f64.to_radians());
    let held = Target::hold(at.clone());
    let still = arm.pack(&at, &DVector::zeros(1), &vec![0.1; count], &[])?;
    let (on, on_kept) = (
        arm.track_ahead(&still, &held, &held, tracking)?,
        arm.track_ahead(&still, &held, &held, kept)?,
    );
    assert_eq!(on.wanted_activations, on_kept.wanted_activations);
    let turning = arm.pack(&at, &DVector::from_element(1, 0.1), &vec![0.1; count], &[])?;
    let (undone, left) = (
        arm.track_ahead(&turning, &held, &held, tracking)?,
        arm.track_ahead(&turning, &held, &held, kept)?,
    );
    assert_eq!(undone.wanted_joint_forces, left.wanted_joint_forces);
    let mut flexors = 0;
    for (index, muscle) in arm.muscles().iter().enumerate() {
        if muscle.name.starts_with("BIC") || muscle.name.starts_with("BRA") {
            let (asked, kept_asked) = (
                undone.wanted_activations[index],
                left.wanted_activations[index],
            );
            println!(
                "{}: {asked:.4} reckoned at the joint's speed, {kept_asked:.4} at the target's",
                muscle.name
            );
            assert!(kept_asked < asked, "{}", muscle.name);
            flexors += 1;
        }
    }
    assert_eq!(flexors, 3);
    Ok(())
}

#[test]
fn a_path_memo_plans_ahead_as_the_model_does() -> TestResult {
    for tendon in [Tendon::Rigid, Tendon::Stretchy] {
        let (arm, _) = model(MODEL, &HashMap::new(), tendon)?;
        let arm = arm.with_damping(DVector::from_element(2, 0.2))?;
        let count = arm.muscles().len();
        let tracking = Tracking::critically_damped(25.0, 0.02);
        let (from, to) = (
            DVector::from_vec(vec![0.1, 0.3]),
            DVector::from_vec(vec![0.4, 1.2]),
        );
        let target = Target::minimum_jerk(&from, &to, 1.0, 0.4);
        let ahead = Target::minimum_jerk(&from, &to, 1.0, 0.42);
        let q = DVector::from_vec(vec![0.2, 0.8]);
        let activations = vec![0.3; count];
        let tendon_forces = if tendon == Tendon::Stretchy {
            arm.tendon_equilibrium(&q, &activations)?
        } else {
            Vec::new()
        };
        let mut memo = PathMemo::new(&arm);
        for speed in [0.0, 0.7, 0.0] {
            let state = arm.pack(
                &q,
                &DVector::from_element(2, speed),
                &activations,
                &tendon_forces,
            )?;
            assert!(same(
                &memo.track_ahead(&state, &target, &ahead, tracking),
                &arm.track_ahead(&state, &target, &ahead, tracking)
            ));
        }
        // The pose is predicted from the target's motion alone, so the
        // three speeds share one predicted pose.
        assert_eq!(memo.poses_found(), 1);
        let short = DVector::zeros(3);
        assert!(same(
            &memo.track_ahead(&short, &target, &ahead, tracking),
            &arm.track_ahead(&short, &target, &ahead, tracking)
        ));
    }
    Ok(())
}

#[test]
fn planning_ahead_for_some_coordinates_removes_the_lag_and_moves_only_those() -> TestResult {
    // The lift above with rigid tendons, its one coordinate tracked as a
    // chosen coordinate, steered once by the activations wanted now and once
    // by those wanted one activation horizon on.
    let from = DVector::from_element(1, 20.0_f64.to_radians());
    let to = DVector::from_element(1, 100.0_f64.to_radians());
    let (duration, hold) = (1.0, 0.5);
    let tracking = Tracking::critically_damped(25.0, 0.02);
    let arm = loaded_arm(Tendon::Rigid)?;
    let count = arm.muscles().len();
    let resting = arm.pack(&from, &DVector::zeros(1), &vec![0.02; count], &[])?;
    let hold_still = Target::hold(from.clone());
    let holding = arm
        .track_coordinates(&resting, &[0], &hold_still, tracking)?
        .wanted_activations;
    let start = arm.pack(&from, &DVector::zeros(1), &holding, &[])?;
    // At rest on a held target both ask for the same.
    assert!(same(
        &arm.track_coordinates_ahead(&start, &[0], &hold_still, &hold_still, tracking),
        &arm.track_coordinates(&start, &[0], &hold_still, tracking)
    ));
    let mut strayed = Vec::new();
    for ahead in [false, true] {
        let mut derivative = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
            let target = Target::minimum_jerk(&from, &to, duration, t);
            let command = if ahead {
                let later =
                    Target::minimum_jerk(&from, &to, duration, t + tracking.activation_horizon);
                arm.track_coordinates_ahead(y, &[0], &target, &later, tracking)?
            } else {
                arm.track_coordinates(y, &[0], &target, tracking)?
            };
            Ok(arm.evaluate(y, &command.excitations)?.derivative)
        };
        let mut largest: f64 = 0.0;
        let mut observe = |t: f64, y: &DVector<f64>| {
            let target = Target::minimum_jerk(&from, &to, duration, t);
            largest = largest.max((y[0] - target.q[0]).abs());
        };
        let tolerance = Tolerance {
            absolute: 1e-10,
            relative: 1e-10,
        };
        let end = dopri5(
            &mut derivative,
            0.0,
            duration + hold,
            &start,
            tolerance,
            &mut observe,
        )?;
        println!(
            "planned ahead {ahead}: strayed {:.4}° at most, ended {:.4}° from the target",
            largest.to_degrees(),
            (end[0] - to[0]).to_degrees()
        );
        assert!((end[0] - to[0]).abs().to_degrees() < 0.05, "ahead {ahead}");
        strayed.push(largest.to_degrees());
    }
    assert!(strayed[1] < 0.15 * strayed[0], "{strayed:?}");

    // With both coordinates and only the elbow tracked, the activations are
    // those wanted at the end of the horizon with the elbow moved on with
    // its target, keeping its error, and the shoulder left as it is.
    let (arm, _) = model(MODEL, &HashMap::new(), Tendon::Rigid)?;
    let arm = arm.with_damping(DVector::from_element(2, 0.2))?;
    let elbow = |time: f64| {
        Target::minimum_jerk(
            &DVector::from_element(1, 0.3),
            &DVector::from_element(1, 1.2),
            1.0,
            time,
        )
    };
    let (target, later) = (elbow(0.4), elbow(0.42));
    let activations = vec![0.3; arm.muscles().len()];
    let q = DVector::from_vec(vec![0.2, 0.8]);
    let state = arm.pack(&q, &DVector::from_vec(vec![0.4, 0.7]), &activations, &[])?;
    let moved_q = DVector::from_vec(vec![0.2, 0.8 + (later.q[0] - target.q[0])]);
    let moved_qd = DVector::from_vec(vec![0.4, 0.7 + (later.qd[0] - target.qd[0])]);
    let moved = arm.pack(&moved_q, &moved_qd, &activations, &[])?;
    assert!(same(
        &arm.track_coordinates_ahead(&state, &[1], &target, &later, tracking),
        &arm.track_coordinates(&moved, &[1], &later, tracking)
    ));
    // A coordinate that is not in the model, or a target of the wrong
    // length, is reported.
    assert!(arm
        .track_coordinates_ahead(&state, &[2], &target, &later, tracking)
        .is_err());
    assert!(arm
        .track_coordinates_ahead(&state, &[0, 1], &target, &later, tracking)
        .is_err());
    Ok(())
}

#[test]
fn a_path_memo_plans_ahead_for_some_coordinates_as_the_model_does() -> TestResult {
    for tendon in [Tendon::Rigid, Tendon::Stretchy] {
        let (arm, _) = model(MODEL, &HashMap::new(), tendon)?;
        let arm = arm.with_damping(DVector::from_element(2, 0.2))?;
        let count = arm.muscles().len();
        let tracking = Tracking::critically_damped(25.0, 0.02);
        let (from, to) = (DVector::from_element(1, 0.3), DVector::from_element(1, 1.2));
        let target = Target::minimum_jerk(&from, &to, 1.0, 0.4);
        let ahead = Target::minimum_jerk(&from, &to, 1.0, 0.42);
        let q = DVector::from_vec(vec![0.2, 0.8]);
        let activations = vec![0.3; count];
        let tendon_forces = if tendon == Tendon::Stretchy {
            arm.tendon_equilibrium(&q, &activations)?
        } else {
            Vec::new()
        };
        let mut memo = PathMemo::new(&arm);
        for speed in [0.0, 0.7, 0.0] {
            let state = arm.pack(
                &q,
                &DVector::from_element(2, speed),
                &activations,
                &tendon_forces,
            )?;
            assert!(same(
                &memo.track_coordinates_ahead(&state, &[1], &target, &ahead, tracking),
                &arm.track_coordinates_ahead(&state, &[1], &target, &ahead, tracking)
            ));
        }
        // The pose is predicted from the target's motion alone, so the
        // three speeds share one predicted pose.
        assert_eq!(memo.poses_found(), 1);
        let short = DVector::zeros(3);
        assert!(same(
            &memo.track_coordinates_ahead(&short, &[1], &target, &ahead, tracking),
            &arm.track_coordinates_ahead(&short, &[1], &target, &ahead, tracking)
        ));
    }
    Ok(())
}

/// A steady upward push on the load, counted by the controller that tracks
/// every coordinate or not.
#[derive(Debug)]
struct Push {
    counted: bool,
}

impl biomech::joint::ForceElement for Push {
    fn name(&self) -> &str {
        "push"
    }

    fn kind(&self) -> biomech::joint::ElementKind {
        biomech::joint::ElementKind::Contact
    }

    fn apply(
        &self,
        state: &biomech::joint::SkeletonState<'_>,
        forces: &mut [nalgebra::Vector6<f64>],
    ) -> Result<biomech::joint::ElementLoad, biomech::joint::ElementError> {
        let load = state.skeleton.link_count() - 1;
        let at = state.kinematics.point(load, &Vector3::zeros())?;
        forces[load] += state
            .kinematics
            .force_on_link(load, &Vector3::new(0.0, 5.0, 0.0), &at)?;
        Ok(biomech::joint::ElementLoad::default())
    }

    fn counted_by_controller(&self) -> bool {
        self.counted
    }
}

#[test]
fn the_controller_of_every_coordinate_counts_only_the_elements_that_ask() -> TestResult {
    // Grasp round 2. An element that does not ask leaves `track_ahead`
    // exactly as it was without it; one that asks is counted as
    // `track_coordinates_ahead` counts every element, and lowers the joint
    // force the muscles are asked for by the element's own.
    use std::sync::Arc;
    let from = DVector::from_element(1, 40.0_f64.to_radians());
    let tracking = Tracking::critically_damped(25.0, 0.02);
    let bare = loaded_arm(Tendon::Rigid)?;
    let count = bare.muscles().len();
    let state = bare.pack(&from, &DVector::zeros(1), &vec![0.05; count], &[])?;
    let still = Target::hold(from.clone());
    let with = |counted: bool| bare.clone().with_elements(vec![Arc::new(Push { counted })]);
    let wanted = |model: &Model| -> Result<f64, ModelError> {
        Ok(model
            .track_ahead(&state, &still, &still, tracking)?
            .wanted_joint_forces[0])
    };
    let (alone, ignored, counted) = (wanted(&bare)?, wanted(&with(false))?, wanted(&with(true))?);
    assert_eq!(alone.to_bits(), ignored.to_bits());
    let every = with(true)
        .track_coordinates_ahead(&state, &[0], &still, &still, tracking)?
        .wanted_joint_forces[0];
    assert!((counted - every).abs() < 1e-12, "{counted} against {every}");
    assert!(counted < alone - 0.1, "{counted} against {alone}");
    Ok(())
}
