//! The atlas arm raises a held weight by bending the elbow, driven only by
//! the excitations of its muscles, and the energy adds up.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use biomech::integrate::{tr_bdf2, Tolerance};
use biomech::model::{ModelError, PathMemo, Tendon};
use biomech::task::minimum_jerk;
use biomech::task::{Target, Tracking};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::hand::{every_10_ms, hand, holding_weight, reference_with, Hand, Steer};
use common::TestResult;
use nalgebra::DVector;

const LOAD: f64 = 2.0;

#[test]
fn the_atlas_arm_curls_a_two_kilogram_weight() -> TestResult {
    // With rigid tendons the reckoning of tendons as stretched changes
    // nothing.
    let tracking = Tracking::critically_damped(20.0, 0.02).with_tendons_as_stretched();
    curl(tracking, &[Tendon::Rigid, Tendon::Stretchy])
}

fn curl(tracking: Tracking, tendons: &[Tendon]) -> TestResult {
    // Every joint but the elbow is held in the atlas pose: upper arm hanging,
    // forearm supinated, as when curling a dumbbell.
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let definition = definition.holding(&[
        "shoulder_flexion",
        "shoulder_abduction",
        "shoulder_rotation",
        "forearm_pronation",
        "wrist_flexion",
        "wrist_deviation",
    ]);
    let (duration, hold) = (1.0, 0.5);
    let (first, last) = (20.0, 110.0);
    // The weight in the lumped grasp's handle, held by friction (the
    // default since grasp round 2; the grasp is then a second coordinate,
    // kept closed on the handle by the finger muscles), or welded to the
    // hand with `KENOMA_HAND=welded`.
    let elbow_at = |t: f64| first + (last - first) * minimum_jerk(t / duration).0;
    let (definition, grip) = holding_weight(
        definition,
        LOAD,
        |arm, t| reference_with(arm, &[("elbow_flexion", elbow_at(t))]),
        &every_10_ms(duration + hold),
        duration,
    )?;
    for &tendon in tendons {
        let arm = Arm::assemble(definition.clone(), tendon)?;
        let coordinates = arm.coordinates.len();
        let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow")?;
        assert_eq!(coordinates, if hand() == Hand::Grasp { 2 } else { 1 });
        let from = reference_with(&arm, &[("elbow_flexion", first)])?;
        let to = reference_with(&arm, &[("elbow_flexion", last)])?;
        // The grasp's target follows the planned squeeze (grasp round 3).
        let steer = Steer::new(&grip, &arm)?;
        let model = arm
            .model
            .with_damping(DVector::from_element(coordinates, 0.2))?;
        let count = model.muscles().len();

        // Start at rest holding the weight: the activations the controller
        // asks for there, with tendons in balance.
        let balanced = |activations: &[f64]| -> Result<Vec<f64>, ModelError> {
            if tendon == Tendon::Stretchy {
                model.tendon_equilibrium(&from, activations)
            } else {
                Ok(Vec::new())
            }
        };
        let resting = vec![0.02; count];
        let guess = model.pack(
            &from,
            &DVector::zeros(coordinates),
            &resting,
            &balanced(&resting)?,
        )?;
        let still = Target::hold(from.clone());
        let holding = model
            .track_ahead(&guess, &still, &still, tracking)?
            .wanted_activations;
        let start = model.pack(
            &from,
            &DVector::zeros(coordinates),
            &holding,
            &balanced(&holding)?,
        )?;

        let n = start.len();
        let mut augmented = DVector::zeros(n + 2);
        augmented.rows_mut(0, n).copy_from(&start);
        let mut largest_shortfall: f64 = 0.0;
        // Each pose's muscle paths are found once, for both calls and for
        // the Jacobian's columns that leave the pose unchanged.
        let mut paths = PathMemo::new(&model);
        let mut derivative = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
            let state = y.rows(0, n).into_owned();
            let target = steer.apply(Target::minimum_jerk(&from, &to, duration, t), t);
            let ahead = steer.apply(
                Target::minimum_jerk(&from, &to, duration, t + tracking.activation_horizon),
                t + tracking.activation_horizon,
            );
            let command = paths.track_ahead(&state, &target, &ahead, tracking)?;
            largest_shortfall = largest_shortfall.max(command.shortfall.amax());
            let evaluation = paths.evaluate(&state, &command.excitations)?;
            let mut dy = DVector::zeros(n + 2);
            dy.rows_mut(0, n).copy_from(&evaluation.derivative);
            dy[n] = evaluation.active_power;
            dy[n + 1] = evaluation.damping_power;
            Ok(dy)
        };
        let mut largest_error: f64 = 0.0;
        let mut observe = |t: f64, y: &DVector<f64>| {
            let target = Target::minimum_jerk(&from, &to, duration, t);
            largest_error = largest_error.max((y[elbow] - target.q[elbow]).abs());
        };
        let tolerance = Tolerance {
            absolute: 1e-8,
            relative: 1e-8,
        };
        let started = std::time::Instant::now();
        let (end, work_done) = tr_bdf2(
            &mut derivative,
            0.0,
            duration + hold,
            &augmented,
            tolerance,
            &mut observe,
        )?;

        // Measured: strayed 0.014° with rigid tendons and 0.056° with
        // stretching ones, and ended within 0.0001° of the target. Asked for
        // the activations wanted at the present instant, and with tendons
        // reckoned at slack length, the same runs strayed 0.166° and 0.253°,
        // and the second ended 0.119° short.
        //
        // Failing with stretching tendons from modelling round M-A (issue
        // I47) to tissue round 14: 0.20° (0.21° with each tendon reckoned at its
        // present rate of stretch). The error lags the target as the lift
        // starts (up to 0.20° behind at 0.1-0.2 s) and overshoots it after
        // (0.16° at 0.4 s): the tendon force lags activation, with a time
        // constant of the fibres' force-velocity damping over the tendon's
        // stiffness. The measured biceps tendon (11 per cent strain at peak
        // force, 4.9 before) and the measured force-velocity curve, twice as
        // steep at rest, both lengthen it: with each tendon reckoned as held
        // still, a strain of 4.9 per cent gave a stray of 0.067°, the
        // published curve 0.110° and a correction of 30 s⁻¹ 0.118°. The controller does not reckon with
        // that lag; planning the tendon forces is work for a controller
        // round.
        //
        // Report P21 (2026-11-18) found otherwise: 0.22° today, the arm
        // falls behind from 0.4 to 0.8 s (0.22° at 0.6 s, the fastest part
        // of the lift), where the muscles deliver up to 0.36 N·m less than
        // the controller reckoned a horizon earlier. Asking for activations
        // further ahead makes it worse, and the stray grows with the
        // horizon (0.10°, 0.22°, 0.50° at 10, 20, 40 ms), so it is not a
        // lag. The controller found each tendon's present rate of stretch
        // with the path's length in the pose predicted one horizon ahead,
        // not the present one; found in the present pose
        // (`Tracking::stretch_from_present_pose`) the curl strays 0.040°.
        // That is the default since tissue round 14, and this check passes
        // (`with_stretch_from_predicted_pose` restores the old reckoning).
        assert!(
            largest_error.to_degrees() < 0.1,
            "{tendon:?}: strayed {:.2}° from the target motion",
            largest_error.to_degrees()
        );
        assert!(
            (end[elbow] - to[elbow]).abs().to_degrees() < 0.01,
            "{tendon:?}"
        );
        assert!(
            end[coordinates + elbow].abs() < 0.02,
            "{tendon:?}: still moving at {} rad/s",
            end[coordinates + elbow]
        );
        assert!(
            largest_shortfall < 1e-6,
            "{tendon:?}: the muscles fell {largest_shortfall} N·m short"
        );
        let before = model.energy(&start)?;
        let after = model.energy(&end.rows(0, n).into_owned())?;
        let (work, lost) = (end[n], end[n + 1]);
        let gained = after.total() - before.total();
        assert!(
            after.gravitational - before.gravitational > 2.0,
            "{tendon:?}"
        );
        assert!(
            (gained - (work - lost)).abs() < 1e-4 * work,
            "{tendon:?}: gained {gained} J, fibre work {work} J, damping loss {lost} J"
        );
        println!(
            "{tendon:?}: largest tracking error {:.3}°, ended {:.4}° from the target, fibre work \
             {work:.3} J, damping loss {lost:.4} J, energy gained {gained:.3} J; {} steps in \
             {:.1} s",
            largest_error.to_degrees(),
            (end[elbow] - to[elbow]).to_degrees(),
            work_done.accepted_steps,
            started.elapsed().as_secs_f64()
        );
    }
    Ok(())
}
