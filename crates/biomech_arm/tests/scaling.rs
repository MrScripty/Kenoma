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
fn lengths_scale_with_stature_fibres_keep_their_length_and_force_follows_body_mass() -> TestResult {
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
        // Optimal fibre length and pennation do not follow body size (Son,
        // Ward & Lieber 2024); peak force grows with muscle volume, which
        // follows body mass.
        let (own, big) = (
            &original.model.muscles()[index].parameters,
            &arm.model.muscles()[index].parameters,
        );
        assert_eq!(big.optimal_fiber_length, own.optimal_fiber_length, "{name}");
        assert_eq!(big.pennation_at_optimal, own.pennation_at_optimal, "{name}");
        assert!(
            (big.max_isometric_force - heavier * own.max_isometric_force).abs()
                < 1e-9 * own.max_isometric_force,
            "{name}: peak force"
        );
        // The tendon takes up the rest of the scaled path: where the path is
        // the stature ratio times the length at which the atlas fibres are at
        // optimal length, the scaled fibres are at optimal length too, and
        // the force there has grown with body mass alone, so the torque with
        // body mass times stature.
        let at_optimum =
            own.tendon_slack_length + own.optimal_fiber_length * own.pennation_at_optimal.cos();
        let (before, after) = (
            own.rigid_tendon(at_optimum, 0.0, 1.0)?,
            big.rigid_tendon(taller * at_optimum, 0.0, 1.0)?,
        );
        assert!((before.norm_fiber_length - 1.0).abs() < 1e-9, "{name}");
        assert!((after.norm_fiber_length - 1.0).abs() < 1e-9, "{name}");
        assert!(
            (after.tendon_force - heavier * before.tendon_force).abs() < 1e-9 * before.tendon_force,
            "{name}: force at optimal length"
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
    // A smaller person: where the tendon would be shorter than the shortest
    // the atlas arm allows, it is that length.
    let small = definition.clone().scaled(0.9 * stature, mass)?;
    for (before, after) in definition.muscles.iter().zip(&small.muscles) {
        let wanted = before.tendon_slack_length
            - 0.1
                * (before.tendon_slack_length
                    + before.optimal_fibre_length * before.pennation.cos());
        let expected = wanted.max(biomech_arm::SHORTEST_TENDON);
        assert!(
            (after.tendon_slack_length - expected).abs() < 1e-12,
            "{}",
            before.name
        );
        assert_eq!(after.optimal_fibre_length, before.optimal_fibre_length);
    }
    let tendon = |name: &str| {
        small
            .muscles
            .iter()
            .find(|muscle| muscle.name == name)
            .map(|muscle| muscle.tendon_slack_length)
    };
    // (The medial head of triceps left this list in round P17: with 85 mm
    // fibres its tendon is 25 mm, and 0.9 of the stature leaves it 14 mm.)
    for name in ["pronator_quadratus", "supinator"] {
        assert_eq!(tendon(name), Some(biomech_arm::SHORTEST_TENDON), "{name}");
    }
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
