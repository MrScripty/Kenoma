//! Skeleton dynamics compared with OpenSim's on the Arm26 bodies.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::collections::HashMap;

use biomech::integrate::{dopri5, Tolerance};
use biomech::multibody::MultibodyError;
use common::{facts, number, rows, skeleton, TestResult};
use nalgebra::DVector;

#[test]
fn forearm_swinging_under_gravity_follows_opensim() -> TestResult {
    // OpenSim run: all forces except gravity removed, shoulder locked at
    // −60°, elbow released from 20° at rest, 0.5 s, sampled every millisecond.
    let locked = HashMap::from([("r_shoulder_elev".to_string(), (-60.0_f64).to_radians())]);
    let arm = skeleton(&facts("arm26")?, &locked)?;
    assert_eq!(arm.coordinates, ["r_elbow_flex"]);
    let samples = rows("arm26", "f_forward_f0_rigid_body_pendulum.csv")?;

    let zero = DVector::zeros(1);
    let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, MultibodyError> {
        let (q, qd) = (
            DVector::from_element(1, y[0]),
            DVector::from_element(1, y[1]),
        );
        let qdd = arm.multibody.forward_dynamics(&q, &qd, &zero, &[])?;
        Ok(DVector::from_vec(vec![y[1], qdd[0]]))
    };
    let tolerance = Tolerance {
        absolute: 1e-13,
        relative: 1e-13,
    };
    let mut state = DVector::from_vec(vec![
        number(&samples[0], "r_elbow_flex_rad")?,
        number(&samples[0], "r_elbow_flex_speed_rad_per_s")?,
    ]);
    let (mut worst_angle, mut worst_speed): (f64, f64) = (0.0, 0.0);
    for pair in samples.windows(2) {
        let (t0, t1) = (number(&pair[0], "time_s")?, number(&pair[1], "time_s")?);
        state = dopri5(&mut derivative, t0, t1, &state, tolerance, &mut |_, _| {})?;
        worst_angle = worst_angle.max((state[0] - number(&pair[1], "r_elbow_flex_rad")?).abs());
        worst_speed =
            worst_speed.max((state[1] - number(&pair[1], "r_elbow_flex_speed_rad_per_s")?).abs());
    }
    assert!(samples.len() > 400);
    assert!(
        worst_angle < 1e-9,
        "largest angle difference {worst_angle} rad"
    );
    assert!(
        worst_speed < 1e-8,
        "largest speed difference {worst_speed} rad/s"
    );
    Ok(())
}
