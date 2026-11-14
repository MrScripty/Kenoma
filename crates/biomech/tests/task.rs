//! A task carried out by muscle excitation alone: the Arm26 forearm (wrap-free
//! variant, shoulder held) raises a 2 kg load along a smooth target motion and
//! holds it, and every joule is accounted for.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::collections::HashMap;

use biomech::integrate::{dopri5, Tolerance};
use biomech::model::{Model, ModelError, Tendon};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::task::{Target, Tracking};
use common::{facts, link_specs, muscles, skeleton, TestResult};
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
    let tracking = Tracking::critically_damped(25.0, 0.02);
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
        let holding = arm
            .track(&resting, &Target::hold(from.clone()), tracking)?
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
            let command = arm.track(&state, &target, tracking)?;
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
        assert!(
            largest_error.to_degrees() < 1.0,
            "{tendon:?}: strayed {:.2}° from the target motion",
            largest_error.to_degrees()
        );
        assert!((end[0] - to[0]).abs().to_degrees() < 0.2, "{tendon:?}");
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
            "{tendon:?}: largest tracking error {:.3}°, fibre work {work:.3} J, \
             damping loss {lost:.4} J, energy gained {gained:.3} J",
            largest_error.to_degrees()
        );
    }
    Ok(())
}
