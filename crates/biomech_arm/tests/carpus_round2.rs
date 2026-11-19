//! Carpus round 2: the seated hand, the series wrist and the pisiform as
//! its own body, each form of the wrist measured side by side against the
//! measured moment arms of flexor carpi ulnaris (`garland2018`) and the
//! wrist's strength (`delp1996`). The forms are toggles of the definition:
//! the rigid wrist (`with_rigid_wrist`, the pisiform on the hand), the hand
//! beside the proximal row (`with_wrist_beside_row`), the pisiform riding
//! on the row (`with_pisiform_on_row`), and the committed default.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::carpus::{PISIFORM, PROXIMAL_ROW};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::Arm;
use common::{mean_moment_arm, moment_arm, pose, strength};

type TestResult = Result<(), Box<dyn Error>>;

const NEUTRAL: &[(&str, f64)] = &[("elbow_flexion", 90.0)];
/// As `atlas_forearm.rs`: the middle of the model's ranges.
const FLEXION_SWEEP: [f64; 11] = [
    -50.0, -40.0, -30.0, -20.0, -10.0, 0.0, 10.0, 20.0, 30.0, 40.0, 50.0,
];
const DEVIATION_SWEEP: [f64; 9] = [-15.0, -10.0, -5.0, 0.0, 5.0, 10.0, 15.0, 20.0, 25.0];
const FCU: [&str; 2] = ["flexor_carpi_ulnaris", "flexor_carpi_ulnaris_ulnar"];

fn definition() -> Result<ArmDefinition, Box<dyn Error>> {
    Ok(serde_json::from_str(biomech_arm::ATLAS_ARM_JSON)?)
}

/// The forms of the wrist compared, by name.
fn forms() -> Result<Vec<(&'static str, ArmDefinition)>, Box<dyn Error>> {
    let d = definition()?;
    Ok(vec![
        ("committed default", d.clone()),
        ("rigid wrist", d.clone().with_rigid_wrist()),
        ("beside the row", d.clone().with_wrist_beside_row()),
        ("pisiform on the row", d.clone().with_pisiform_on_row()),
        (
            "beside, pisiform on the row",
            d.with_wrist_beside_row().with_pisiform_on_row(),
        ),
    ])
}

/// FCU's moment arms, both heads weighted by peak force: about flexion and
/// deviation, mean over the sweep and at neutral (mm).
fn fcu_arms(arm: &Arm) -> Result<[f64; 4], Box<dyn Error>> {
    let neutral = pose(arm, NEUTRAL)?;
    let mut sums = [0.0; 4];
    let mut total = 0.0;
    for head in FCU {
        let index = arm.muscle(head).ok_or("no FCU")?;
        let force = arm.model.muscles()[index].parameters.max_isometric_force;
        total += force;
        let values = [
            mean_moment_arm(arm, head, "wrist_flexion", &FLEXION_SWEEP, NEUTRAL)?,
            moment_arm(arm, head, "wrist_flexion", &neutral)?,
            mean_moment_arm(arm, head, "wrist_deviation", &DEVIATION_SWEEP, NEUTRAL)?,
            moment_arm(arm, head, "wrist_deviation", &neutral)?,
        ];
        for (sum, value) in sums.iter_mut().zip(values) {
            *sum += force * value;
        }
    }
    Ok(sums.map(|sum| sum / total * 1e3))
}

/// The largest moment each way over the coordinate's range in 5° steps,
/// elbow at 90° (as `atlas_forearm.rs`): (positive, at, negative, at).
fn largest(arm: &Arm, coordinate: &str) -> Result<(f64, f64, f64, f64), Box<dyn Error>> {
    let index = arm.coordinate(coordinate).ok_or("no coordinate")?;
    let [low, high] = arm.coordinates[index].range.map(f64::to_degrees);
    let mut best = (0.0_f64, 0.0, 0.0_f64, 0.0);
    let mut angle = (low / 5.0).ceil() * 5.0;
    while angle <= high {
        let q = pose(arm, &[("elbow_flexion", 90.0), (coordinate, angle)])?;
        let (positive, negative) = strength(arm, coordinate, &q)?;
        if positive > best.0 {
            best = (positive, angle, best.2, best.3);
        }
        if negative > best.2 {
            best = (best.0, best.1, negative, angle);
        }
        angle += 5.0;
    }
    Ok(best)
}

/// Every form side by side: FCU's moment arms against `garland2018`
/// (flexion 11.3 (SD 2.1), deviation 11.7 (4.2) mm) and the wrist's
/// strength against `delp1996`. Reports; the checks are those of
/// `atlas_forearm.rs` on the committed default.
#[test]
fn the_forms_of_the_wrist_side_by_side() -> TestResult {
    println!(
        "form: FCU flexion mean, neutral | deviation mean, neutral (mm) || peak flexion, extension, \
         ulnar, radial (N·m at degrees)"
    );
    for (name, definition) in forms()? {
        let arm = Arm::assemble(definition, Tendon::Rigid)?;
        let [fm, fn_, dm, dn] = fcu_arms(&arm)?;
        let (flexion, at_f, extension, at_e) = largest(&arm, "wrist_flexion")?;
        let (ulnar, at_u, radial, at_r) = largest(&arm, "wrist_deviation")?;
        println!(
            "{name}: {fm:.1}, {fn_:.1} | {dm:.1}, {dn:.1} || {flexion:.1} at {at_f}, {extension:.1} at \
             {at_e}, {ulnar:.1} at {at_u}, {radial:.1} at {at_r}"
        );
        // Every form keeps FCU a flexor and an ulnar deviator.
        assert!(fm > 0.0 && dm > 0.0, "{name}");
    }
    Ok(())
}

/// The pisiform is its own body, drawn alone, carried by its own driven
/// turns; the rigid wrist puts its points back on the hand.
#[test]
fn the_pisiform_is_its_own_body() -> TestResult {
    let d = definition()?;
    let carpus = d.carpus.clone().ok_or("no carpus")?;
    let pisiform = carpus.pisiform.clone().ok_or("no pisiform body")?;
    let arm = Arm::assemble(d.clone(), Tendon::Rigid)?;
    let body = arm.body(PISIFORM).ok_or("no pisiform")?;
    assert_eq!(body.meshes, std::slice::from_ref(&pisiform.mesh));
    for other in arm.bodies.iter().filter(|b| b.name != PISIFORM) {
        assert!(!other.meshes.contains(&pisiform.mesh), "{}", other.name);
    }
    // Its link differs from the row's; no coordinate is added.
    let row = arm.body(PROXIMAL_ROW).ok_or("no row")?;
    assert_ne!(body.link, row.link);
    let rigid = Arm::assemble(d.with_rigid_wrist(), Tendon::Rigid)?;
    assert_eq!(arm.coordinates, rigid.coordinates);
    assert!(rigid.body(PISIFORM).is_none());
    for muscle in &rigid.definition.muscles {
        assert!(muscle.points.iter().all(|p| p.body != PISIFORM));
    }
    // FCU runs to the pisiform, through it and on to the hand.
    for head in FCU {
        let muscle = arm
            .definition
            .muscles
            .iter()
            .find(|m| m.name == head)
            .ok_or("no FCU")?;
        let bodies: Vec<&str> = muscle.points.iter().map(|p| p.body.as_str()).collect();
        assert_eq!(bodies[bodies.len() - 3..], [PISIFORM, PISIFORM, "hand"]);
    }
    println!(
        "pisiform: coupling {:?}, centre {:.1} mm from the radiocarpal centre, fit {:.2} mm rms, {:.2} mm greatest",
        pisiform.coupling,
        (nalgebra::Vector3::from(pisiform.centre)
            - nalgebra::Vector3::from(carpus.radiocarpal_centre))
        .norm()
            * 1e3,
        pisiform.fit_rms * 1e3,
        pisiform.fit_greatest * 1e3
    );
    Ok(())
}

/// Owner item 6 (carpus round 2): where the ulnar deviation moment of the
/// committed model comes from at its peak, muscle by muscle, as
/// `common::strength` reckons it (every muscle with an ulnar moment arm
/// fully active, the others at rest). Line-model round 2 found the finger
/// muscles' share to be the rest of the excess; R19c studies how far they
/// are active in a maximal wrist effort.
#[test]
fn where_the_ulnar_deviation_moment_comes_from() -> TestResult {
    let arm = Arm::assemble(definition()?, Tendon::Rigid)?;
    let (_, at, _, _) = largest(&arm, "wrist_deviation")?;
    let q = pose(&arm, &[("elbow_flexion", 90.0), ("wrist_deviation", at)])?;
    let index = arm.coordinate("wrist_deviation").ok_or("no deviation")?;
    let kinematics = arm.model.skeleton().kinematics(&q)?;
    let (mut wrist, mut others, mut total) = (0.0, 0.0, 0.0);
    println!("ulnar deviation at {at}°: muscle, moment arm (mm), moment (N·m)");
    for muscle in arm.model.muscles() {
        let path = muscle
            .path
            .state_in(arm.model.skeleton(), &q, &kinematics)?;
        let lever = path.moment_arms[index];
        let activation = if lever > 0.0 { 1.0 } else { 0.01 };
        let force = muscle
            .parameters
            .equilibrium(path.length, 0.0, activation)
            .map_err(|e| format!("{}: {e}", muscle.name))?
            .tendon_force;
        let moment = lever * force;
        total += moment;
        if lever > 0.0 {
            println!("{}: {:.1}, {moment:.2}", muscle.name, lever * 1e3);
            if muscle.name.contains("carpi") {
                wrist += moment;
            } else {
                others += moment;
            }
        }
    }
    println!(
        "total {total:.2} N·m; FCU and ECU {wrist:.2}; the finger, thumb and other muscles {others:.2}"
    );
    assert!(wrist > 0.0 && others > 0.0);
    Ok(())
}
