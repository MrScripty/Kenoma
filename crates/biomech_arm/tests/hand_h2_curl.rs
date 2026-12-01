//! Hand H2d: the dynamic curl with the heaviest weight of the weight-curl
//! laboratory, 8.5 kg (the owner's ruling of 2026-11-19), held in the
//! handle by friction and squeezed as R19b's grip law plans, on the lumped
//! grasp (H1) and on the individual fingers (H2), whose phalanges' contacts
//! the law now steers ([`biomech_arm::hand::FingerGrip`]). The curl is
//! grasp round 3's (`grasp.rs`): the elbow from 20° to 110° in 1 s by
//! minimum jerk, held 0.5 s, the shoulder, the forearm's turn and the wrist
//! held; every other coordinate is free and tracked by the controller,
//! which counts the handle's push. Run with `--nocapture` for the numbers.
//!
//! The run is long (the hand adds 22 coordinates and some 40 muscles), so
//! the test is ignored by default: `cargo test --profile measure -p
//! biomech_arm --test hand_h2_curl -- --ignored --nocapture`.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::cell::{Cell, RefCell};
use std::error::Error;
use std::time::Instant;

use biomech::integrate::{tr_bdf2, Tolerance};
use biomech::joint::SkeletonState;
use biomech::model::{ModelError, PathMemo, Tendon};
use biomech::task::{minimum_jerk, Target, Tracking};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::grasp::{handle_load, handle_load_on, GripLaw, HandleContact, GRASP};
use biomech_arm::hand::held_in_hand;
use biomech_arm::{Arm, ArmError, ATLAS_ARM_JSON};
use common::hand::every_10_ms;
use common::TestResult;
use nalgebra::DVector;

const LOAD: f64 = 8.5;
const DURATION: f64 = 1.0;
const HOLD: f64 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Hand {
    Lumped,
    Fingers,
}

#[derive(Debug, Default)]
struct Run {
    strayed: f64,
    ended: f64,
    least_margin: f64,
    hold_margin: (f64, f64),
    squeeze: (f64, f64),
    wanted: (f64, f64),
    flexors: (f64, f64),
    steps: usize,
    rejected: usize,
    jacobians: usize,
    outside: usize,
    until: f64,
    seconds: f64,
}

fn span((low, high): (f64, f64), value: f64) -> (f64, f64) {
    (low.min(value), high.max(value))
}

fn curl(hand: Hand) -> Result<Run, Box<dyn Error>> {
    let started = Instant::now();
    let (from, to) = (20.0_f64.to_radians(), 110.0_f64.to_radians());
    let atlas: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let held = [
        "shoulder_flexion",
        "shoulder_abduction",
        "shoulder_rotation",
        "forearm_pronation",
        "wrist_flexion",
        "wrist_deviation",
    ];
    let times = every_10_ms(DURATION + HOLD);
    let law = GripLaw::default().for_movement(DURATION);
    let elbow_at = |arm: &Arm, base: &DVector<f64>, t: f64| -> Result<DVector<f64>, ArmError> {
        let mut q = base.clone();
        let elbow = arm
            .coordinate("elbow_flexion")
            .ok_or_else(|| ArmError::Grasp("no elbow".into()))?;
        q[elbow] = from + (to - from) * minimum_jerk(t / DURATION).0;
        Ok(q)
    };
    // The arm, the plan, the start's pose and how the squeeze is read.
    let (arm, plan, base, fingers, contacts, handle) = match hand {
        Hand::Lumped => {
            let definition = atlas.holding(&held);
            let (definition, plan) = definition.grasping_with(
                LOAD,
                |arm, t| elbow_at(arm, &arm.reference_pose(), t),
                &times,
                &law,
            )?;
            let arm = Arm::assemble(definition, Tendon::Rigid)?;
            let base = arm.reference_pose();
            (arm, plan, base, None, None, None)
        }
        Hand::Fingers => {
            let definition = atlas.with_hand()?.holding(&held);
            let found = held_in_hand(definition, LOAD, Tendon::Rigid)?;
            let grasp = found
                .arm
                .definition
                .grasp
                .as_ref()
                .ok_or("no grasp definition")?;
            let handle = found.handle.definition(&grasp.handle);
            let base = found.posture.clone();
            let plan = law.plan_on(
                &found.arm,
                &handle,
                LOAD,
                |t| elbow_at(&found.arm, &base, t),
                &times,
            )?;
            let base = found.grip.closed(&base, plan.planned_squeeze(0.0));
            // Hand H2e: the pads carry the handle's friction (μ 0.45), stuck
            // where they lie at the start.
            let start = elbow_at(&found.arm, &base, 0.0)?;
            let found = found.with_friction_at(&start)?;
            (
                found.arm,
                plan,
                base,
                Some(found.grip),
                Some(found.contacts),
                Some(handle),
            )
        }
    };
    let coordinates = arm.coordinates.len();
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow")?;
    let grasp = arm.coordinate(GRASP);
    let lumped = match hand {
        Hand::Lumped => Some(HandleContact::of(&arm)?),
        Hand::Fingers => None,
    };
    let steer = |mut target: Target, t: f64| -> Target {
        match (&fingers, grasp) {
            (Some(grip), _) => {
                // A failure here leaves the target as it was; the run
                // reports any slip through the margin.
                let _ = grip.steer(&plan, &mut target, t, None);
            }
            (None, Some(index)) => {
                let (q, qd, qdd) = plan.angle(t, None);
                target.q[index] = q;
                target.qd[index] = qd;
                target.qdd[index] = qdd;
            }
            (None, None) => {}
        }
        target
    };
    let model = arm
        .model
        .clone()
        .with_damping(DVector::from_element(coordinates, 0.2))?;
    let start_q = elbow_at(&arm, &base, 0.0)?;
    let end_q = elbow_at(&arm, &base, DURATION)?;
    let tracking = Tracking::critically_damped(20.0, 0.02).with_tendons_as_stretched();
    let count = model.muscles().len();
    let rest = DVector::zeros(coordinates);
    let guess = model.pack(&start_q, &rest, &vec![0.02; count], &[])?;
    let still = steer(Target::hold(start_q.clone()), 0.0);
    let command = model.track_ahead(&guess, &still, &still, tracking)?;
    // Hand H2f: which joints the muscles fall short at to hold the start
    // (the part of the joint forces asked for beyond their strength).
    let short: Vec<String> = arm
        .coordinates
        .iter()
        .zip(
            command
                .shortfall
                .iter()
                .zip(command.wanted_joint_forces.iter()),
        )
        .filter(|(_, (s, _))| s.abs() > 1e-3)
        .map(|(c, (s, w))| format!("{} {s:+.3} of {w:+.3} N m", c.name))
        .collect();
    if !short.is_empty() {
        println!(
            "{hand:?}: short of the start's joint forces at {}",
            short.join(", ")
        );
    }
    let holding = command.wanted_activations;
    println!(
        "{hand:?}: {} coordinates, {count} muscles; the start's activations {:.3}-{:.3}",
        coordinates,
        holding.iter().copied().fold(f64::INFINITY, f64::min),
        holding.iter().copied().fold(f64::NEG_INFINITY, f64::max)
    );
    let saturated: Vec<&str> = names_of(&model)
        .into_iter()
        .zip(&holding)
        .filter(|(_, a)| **a > 0.99)
        .map(|(name, _)| name)
        .collect();
    if !saturated.is_empty() {
        println!(
            "{hand:?}: at their ceiling to hold the start: {}",
            saturated.join(", ")
        );
    }
    // The controller's ceiling is 1; its rounding may pass it by 1e-7.
    let holding: Vec<f64> = holding.iter().map(|a| a.min(1.0)).collect();
    let start = model.pack(&start_q, &rest, &holding, &[])?;
    let mut paths = PathMemo::new(&model);
    // Hand round H2w: a state outside the muscles' inputs (an activation
    // past 1) is part of the integration, not its failure: the Jacobian's
    // column at full activation is taken from inside
    // (`biomech::integrate`), and a Newton stage that leaves the domain is
    // retried shorter. Such evaluations are counted, and the last is
    // printed only if the run stops.
    let outside = Cell::new(0_usize);
    let last_outside = RefCell::new(None::<String>);
    let mut derivative = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
        let target = steer(Target::minimum_jerk(&start_q, &end_q, DURATION, t), t);
        let horizon = t + tracking.activation_horizon;
        let ahead = steer(
            Target::minimum_jerk(&start_q, &end_q, DURATION, horizon),
            horizon,
        );
        let command = paths.track_ahead(y, &target, &ahead, tracking)?;
        let evaluated = paths
            .evaluate(y, &command.excitations)
            .inspect_err(|error| {
                let range = model.unpack(y).ok().map(|parts| {
                    parts
                        .activations
                        .iter()
                        .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &v| {
                            (a.min(v), b.max(v))
                        })
                });
                outside.set(outside.get() + 1);
                *last_outside.borrow_mut() =
                    Some(format!("at {t:.4} s: {error}; activations {range:?}"));
            })?;
        Ok(evaluated.derivative)
    };
    let names: Vec<String> = model.muscles().iter().map(|m| m.name.clone()).collect();
    let empty = (f64::INFINITY, f64::NEG_INFINITY);
    let mut run = Run {
        least_margin: f64::INFINITY,
        hold_margin: empty,
        squeeze: empty,
        wanted: empty,
        flexors: empty,
        ..Run::default()
    };
    let mut failure: Option<String> = None;
    let mut observe = |t: f64, y: &DVector<f64>| {
        let mut check = || -> Result<(), Box<dyn Error>> {
            let parts = model.unpack(y)?;
            let target = Target::minimum_jerk(&start_q, &end_q, DURATION, t);
            run.strayed = run
                .strayed
                .max((parts.q[elbow] - target.q[elbow]).abs().to_degrees());
            let report = model.evaluate(y, &vec![0.0; count])?;
            let flexors: f64 = names
                .iter()
                .zip(&report.muscles)
                .filter(|(name, _)| name.starts_with("flexor_digitorum"))
                .map(|(_, muscle)| muscle.state.tendon_force)
                .sum();
            run.flexors = span(run.flexors, flexors);
            let kinematics = model.skeleton().kinematics(&parts.q)?;
            let state = SkeletonState {
                skeleton: model.skeleton(),
                q: &parts.q,
                kinematics: &kinematics,
                motion: None,
            };
            let (squeeze, margin) = match (&lumped, &contacts, &handle) {
                (Some(contact), _, _) => {
                    let normal = contact.state(&state)?.normal_force;
                    let (across, along) =
                        handle_load(&arm, LOAD, |time| elbow_at(&arm, &base, time), t)?;
                    (normal, contact.contact_margin(normal, across, along))
                }
                (None, Some(contacts), Some(handle)) => {
                    let normals = contacts.normal_forces(&state)?;
                    let (across, along) =
                        handle_load_on(&arm, handle, LOAD, |time| elbow_at(&arm, &base, time), t)?;
                    (
                        normals.iter().sum(),
                        contacts.contact_margin(&normals, across, along),
                    )
                }
                _ => return Err("no handle".into()),
            };
            run.squeeze = span(run.squeeze, squeeze);
            run.wanted = span(run.wanted, plan.planned_squeeze(t));
            run.least_margin = run.least_margin.min(margin);
            if t >= DURATION {
                run.hold_margin = span(run.hold_margin, margin);
            }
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
    // Hand round H2w: `KENOMA_CURL_UNTIL` (seconds) stops the run early, for
    // a diagnosis of its cost; the test then reports where it stopped.
    let until = std::env::var("KENOMA_CURL_UNTIL")
        .ok()
        .and_then(|value| value.parse::<f64>().ok())
        .map_or(DURATION + HOLD, |value| value.clamp(0.0, DURATION + HOLD));
    let integrated = tr_bdf2(&mut derivative, 0.0, until, &start, tolerance, &mut observe);
    let (end, work) = match integrated {
        Ok(done) => done,
        Err(error) => {
            println!(
                "{hand:?}: the integration stopped ({error}); {} evaluations outside the muscles' inputs, the last {}",
                outside.get(),
                last_outside.borrow().as_deref().unwrap_or("none")
            );
            return Err(error.into());
        }
    };
    if let Some(error) = failure {
        return Err(error.into());
    }
    run.ended = (model.unpack(&end)?.q[elbow] - to).to_degrees();
    run.steps = work.accepted_steps;
    run.rejected = work.rejected_steps;
    run.jacobians = work.jacobians;
    run.outside = outside.get();
    run.until = until;
    run.seconds = started.elapsed().as_secs_f64();
    Ok(run)
}

/// The 8.5 kg curl held in the handle on both hands: the object does not
/// slip (the weaker contact's margin stays at least 1, R19b) and the elbow
/// follows the move as on the lumped grasp. Printed side by side for the
/// report (hand-h2d.md).
#[test]
#[ignore = "long: the dynamic curl on the individual fingers (see the module's notes)"]
fn the_arm_curls_eight_and_a_half_kilograms_on_either_hand() -> TestResult {
    let mut misses = Vec::new();
    for hand in [Hand::Fingers, Hand::Lumped] {
        let run = curl(hand)?;
        println!(
            "{hand:?}: to {:.3} s: elbow strayed {:.3}°, ended {:+.4}°; margin least {:.2}, in the hold {:.2}-{:.2}; squeeze held {:.1}-{:.1} N, planned {:.1}-{:.1} N; FDS + FDP {:.1}-{:.1} N; {} steps ({} rejected, {} Jacobians, {} evaluations outside the muscles' inputs), {:.0} s",
            run.until,
            run.strayed,
            run.ended,
            run.least_margin,
            run.hold_margin.0,
            run.hold_margin.1,
            run.squeeze.0,
            run.squeeze.1,
            run.wanted.0,
            run.wanted.1,
            run.flexors.0,
            run.flexors.1,
            run.steps,
            run.rejected,
            run.jacobians,
            run.outside,
            run.seconds
        );
        if run.least_margin < 1.0 {
            misses.push(format!(
                "{hand:?}: slipped (margin {:.3})",
                run.least_margin
            ));
        }
        if run.strayed > 0.1 {
            misses.push(format!("{hand:?}: strayed {:.3}°", run.strayed));
        }
        if run.until < DURATION + HOLD {
            misses.push(format!(
                "{hand:?}: stopped at {:.3} s (KENOMA_CURL_UNTIL), not a whole run",
                run.until
            ));
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("; "));
    Ok(())
}

/// The model's muscles' names, in order.
fn names_of(model: &biomech::model::Model) -> Vec<&str> {
    model.muscles().iter().map(|m| m.name.as_str()).collect()
}
