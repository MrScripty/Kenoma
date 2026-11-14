//! Scaling the arm to another person.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::{Arm, ArmError, ATLAS_ARM_JSON};
use common::{moment_arm, path_length, pose, TestResult};
use nalgebra::DVector;

fn scaled(stature: f64, mass: f64) -> Result<Arm, Box<dyn std::error::Error>> {
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    Ok(Arm::assemble(
        definition.scaled(stature, mass)?,
        Tendon::Rigid,
    )?)
}

#[test]
fn lengths_scale_with_stature_and_strength_with_body_mass() -> TestResult {
    let original = Arm::atlas(Tendon::Rigid)?;
    let subject = &original.definition.subject;
    let (taller, heavier) = (1.1, 1.3);
    let arm = scaled(subject.stature_m * taller, subject.body_mass_kg * heavier)?;
    let q = pose(
        &original,
        &[("elbow_flexion", 70.0), ("forearm_pronation", -30.0)],
    )?;
    let elbow = original.coordinate("elbow_flexion").ok_or("no elbow")?;
    for (index, muscle) in original.model.muscles().iter().enumerate() {
        let name = &muscle.name;
        // Path lengths and moment arms grow with stature.
        let (before, after) = (
            path_length(&original, name, &q)?,
            path_length(&arm, name, &q)?,
        );
        assert!(
            (after / before - taller).abs() < 1e-9,
            "{name}: path length"
        );
        let (before, after) = (
            moment_arm(&original, name, "elbow_flexion", &q)?,
            moment_arm(&arm, name, "elbow_flexion", &q)?,
        );
        assert!((after - taller * before).abs() < 1e-9, "{name}: moment arm");
        // The fibres sit at the same normalised length, so the muscle's
        // force is the same fraction of its peak, and its torque about the
        // elbow has grown with body mass alone.
        let state = |arm: &Arm| -> Result<_, Box<dyn std::error::Error>> {
            let muscle = &arm.model.muscles()[index];
            let path = muscle.path.state(arm.model.skeleton(), &q)?;
            let found = muscle.parameters.rigid_tendon(path.length, 0.0, 1.0)?;
            Ok((
                found.norm_fiber_length,
                path.moment_arms[elbow] * found.tendon_force,
            ))
        };
        let ((length_before, torque_before), (length_after, torque_after)) =
            (state(&original)?, state(&arm)?);
        assert!(
            (length_after - length_before).abs() < 1e-9,
            "{name}: fibre length"
        );
        assert!(
            (torque_after - heavier * torque_before).abs() < 1e-9 * torque_before.abs().max(1.0),
            "{name}: torque"
        );
    }
    // Gravity's torque about the elbow grows with mass times length.
    let skeleton = |arm: &Arm| arm.model.skeleton().clone();
    let zero = DVector::zeros(q.len());
    let hold = |arm: &Arm| skeleton(arm).inverse_dynamics(&q, &zero, &zero, &[]);
    let (before, after) = (hold(&original)?, hold(&arm)?);
    assert!((after[elbow] - heavier * taller * before[elbow]).abs() < 1e-9);
    Ok(())
}

#[test]
fn scaling_to_the_same_person_changes_nothing_and_bad_sizes_are_errors() -> TestResult {
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let (stature, mass) = (
        definition.subject.stature_m,
        definition.subject.body_mass_kg,
    );
    let same = definition.clone().scaled(stature, mass)?;
    assert_eq!(same.bodies, definition.bodies);
    assert_eq!(same.muscles, definition.muscles);
    assert!(matches!(
        definition.clone().scaled(0.0, mass),
        Err(ArmError::NotPositive { .. })
    ));
    assert!(matches!(
        definition.scaled(stature, f64::NAN),
        Err(ArmError::NotPositive { .. })
    ));
    Ok(())
}
