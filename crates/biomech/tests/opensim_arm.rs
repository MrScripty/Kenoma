//! The complete muscle-driven arm compared with OpenSim on a wrap-free
//! variant of the Arm26 model (`reference/opensim/arm26-nowrap/`): two
//! coordinates, six De Groote–Fregly muscles on straight-line paths.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::collections::HashMap;
use std::error::Error;

use biomech::integrate::{dopri5, Tolerance};
use biomech::model::{Model, ModelError, Tendon};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use common::{facts, model, muscles, number, rows, skeleton, TestResult};
use nalgebra::{DVector, Matrix3, Vector3};

const MODEL: &str = "arm26-nowrap";

fn shoulder_locked() -> HashMap<String, f64> {
    HashMap::from([("r_shoulder_elev".to_string(), 0.0)])
}

#[test]
fn muscle_lengths_and_moment_arms_equal_opensim_over_the_whole_range() -> TestResult {
    let (arm, built) = model(MODEL, &HashMap::new(), Tendon::Rigid)?;
    assert_eq!(built.coordinates, ["r_shoulder_elev", "r_elbow_flex"]);
    let index: HashMap<&str, usize> = arm
        .muscles()
        .iter()
        .enumerate()
        .map(|(i, m)| (m.name.as_str(), i))
        .collect();
    let (mut checked, mut worst_length, mut worst_arm): (usize, f64, f64) = (0, 0.0, 0.0);
    for file in [
        "a_geometry_elbow_sweep.csv",
        "a_geometry_shoulder_sweep.csv",
    ] {
        for row in rows(MODEL, file)? {
            let q = DVector::from_vec(vec![
                number(&row, "r_shoulder_elev_deg")?.to_radians(),
                number(&row, "r_elbow_flex_deg")?.to_radians(),
            ]);
            let muscle = &arm.muscles()[index[row["muscle"].as_str()]];
            let state = muscle.path.state(arm.skeleton(), &q)?;
            worst_length =
                worst_length.max((state.length - number(&row, "musculotendon_length_m")?).abs());
            worst_arm = worst_arm
                .max((state.moment_arms[0] - number(&row, "moment_arm_r_shoulder_elev_m")?).abs())
                .max((state.moment_arms[1] - number(&row, "moment_arm_r_elbow_flex_m")?).abs());
            checked += 1;
        }
    }
    assert!(checked > 500, "only {checked} poses were compared");
    assert!(
        worst_length < 1e-12,
        "largest length difference {worst_length} m"
    );
    assert!(
        worst_arm < 1e-10,
        "largest moment-arm difference {worst_arm} m"
    );
    Ok(())
}

/// Largest differences from an OpenSim forward-dynamics table.
struct Differences {
    angle: f64,
    speed: f64,
    activation: f64,
    tendon_force: f64,
    samples: usize,
}

/// Simulates `arm` through the samples of a forward-dynamics table, taking the
/// initial state and the excitations from the table.
fn follow(arm: &Model, coordinates: &[String], file: &str) -> Result<Differences, Box<dyn Error>> {
    let samples = rows(MODEL, file)?;
    let first = &samples[0];
    let column = |prefix: &str, name: &str| format!("{prefix}_{name}");
    let q0: Vec<f64> = coordinates
        .iter()
        .map(|c| number(first, &format!("{c}_rad")))
        .collect::<Result<_, _>>()?;
    let qd0: Vec<f64> = coordinates
        .iter()
        .map(|c| number(first, &format!("{c}_speed_rad_per_s")))
        .collect::<Result<_, _>>()?;
    let names: Vec<&str> = arm.muscles().iter().map(|m| m.name.as_str()).collect();
    let read = |row: &HashMap<String, String>, prefix: &str| -> Result<Vec<f64>, Box<dyn Error>> {
        names
            .iter()
            .map(|name| number(row, &column(prefix, name)))
            .collect()
    };
    let activations = read(first, "activation")?;
    let tendon_forces = if arm.tendon() == Tendon::Stretchy {
        read(first, "norm_tendon_force")?
    } else {
        Vec::new()
    };
    let mut state = arm.pack(
        &DVector::from_vec(q0),
        &DVector::from_vec(qd0),
        &activations,
        &tendon_forces,
    )?;
    let n = coordinates.len();
    let m = names.len();
    let tolerance = Tolerance {
        absolute: 1e-11,
        relative: 1e-11,
    };
    let mut worst = Differences {
        angle: 0.0,
        speed: 0.0,
        activation: 0.0,
        tendon_force: 0.0,
        samples: 0,
    };
    for pair in samples.windows(2) {
        let (t0, t1) = (number(&pair[0], "time_s")?, number(&pair[1], "time_s")?);
        let excitations = read(&pair[0], "excitation")?;
        let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
            Ok(arm.evaluate(y, &excitations)?.derivative)
        };
        state = dopri5(&mut derivative, t0, t1, &state, tolerance, &mut |_, _| {})?;
        let report = arm.evaluate(&state, &excitations)?;
        for (i, c) in coordinates.iter().enumerate() {
            worst.angle = worst
                .angle
                .max((state[i] - number(&pair[1], &format!("{c}_rad"))?).abs());
            worst.speed = worst
                .speed
                .max((state[n + i] - number(&pair[1], &format!("{c}_speed_rad_per_s"))?).abs());
        }
        for (i, name) in names.iter().enumerate() {
            worst.activation = worst
                .activation
                .max((state[2 * n + i] - number(&pair[1], &column("activation", name))?).abs());
            let force = number(&pair[1], &column("tendon_force_N", name))?;
            worst.tendon_force = worst
                .tendon_force
                .max((report.muscles[i].state.tendon_force - force).abs() / force.abs().max(1.0));
        }
        debug_assert_eq!(
            state.len(),
            2 * n
                + m * if arm.tendon() == Tendon::Stretchy {
                    2
                } else {
                    1
                }
        );
        worst.samples += 1;
    }
    Ok(worst)
}

fn assert_close(found: &Differences, file: &str) {
    assert!(
        found.samples >= 150,
        "{file}: only {} samples",
        found.samples
    );
    assert!(
        found.angle < 1e-6,
        "{file}: largest angle difference {} rad",
        found.angle
    );
    assert!(
        found.speed < 1e-5,
        "{file}: largest speed difference {} rad/s",
        found.speed
    );
    assert!(
        found.activation < 1e-6,
        "{file}: largest activation difference {}",
        found.activation
    );
    assert!(
        found.tendon_force < 1e-5,
        "{file}: largest relative tendon-force difference {}",
        found.tendon_force
    );
}

#[test]
fn rigid_tendon_arm_with_constant_activation_follows_opensim() -> TestResult {
    let (arm, built) = model(MODEL, &shoulder_locked(), Tendon::Rigid)?;
    let file = "f_forward_f2_rigid_tendon_constant_activation.csv";
    assert_close(&follow(&arm, &built.coordinates, file)?, file);
    Ok(())
}

#[test]
fn rigid_tendon_arm_with_activation_dynamics_follows_opensim() -> TestResult {
    let (arm, built) = model(MODEL, &shoulder_locked(), Tendon::Rigid)?;
    let file = "f_forward_f3_rigid_tendon_activation_dynamics.csv";
    assert_close(&follow(&arm, &built.coordinates, file)?, file);
    Ok(())
}

#[test]
fn stretchy_tendon_arm_follows_opensim() -> TestResult {
    let (arm, built) = model(MODEL, &shoulder_locked(), Tendon::Stretchy)?;
    let file = "f_forward_f4_compliant_tendon.csv";
    assert_close(&follow(&arm, &built.coordinates, file)?, file);
    Ok(())
}

#[test]
fn stretchy_tendon_arm_with_a_free_shoulder_follows_opensim() -> TestResult {
    let (arm, built) = model(MODEL, &HashMap::new(), Tendon::Stretchy)?;
    let file = "f_forward_f5_compliant_tendon_two_dof.csv";
    assert_close(&follow(&arm, &built.coordinates, file)?, file);
    Ok(())
}

#[test]
fn stretchy_tendon_arm_lifting_a_two_kilogram_load_follows_opensim() -> TestResult {
    // The OpenSim run welds a 2 kg point mass to the forearm at (0, −0.35, 0) m.
    let description = facts(MODEL)?;
    let built = skeleton(&description, &shoulder_locked())?;
    let forearm = *built
        .link_of_body
        .get("r_ulna_radius_hand")
        .ok_or("no forearm link")?;
    // Rebuild the skeleton with the extra mass as a link welded to the forearm.
    let rebuilt = skeleton(&description, &shoulder_locked())?;
    let mut specs = link_specs(&description, &shoulder_locked())?;
    specs.push(LinkSpec {
        name: "load".into(),
        parent: Some(forearm),
        joint: Joint::Fixed,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::new(0.0, -0.35, 0.0),
        mass: 2.0,
        com: Vector3::zeros(),
        inertia_about_com: Matrix3::zeros(),
    });
    let loaded = Multibody::new(&specs, *rebuilt.multibody.gravity())?;
    let arm = Model::new(loaded, muscles(&description, &built)?, Tendon::Stretchy);
    let file = "f_forward_f6_compliant_tendon_load_2kg.csv";
    assert_close(&follow(&arm, &built.coordinates, file)?, file);
    Ok(())
}

/// The link specifications `common::skeleton` builds, so a test can add to them.
fn link_specs(
    description: &serde_json::Value,
    locked: &HashMap<String, f64>,
) -> Result<Vec<LinkSpec>, Box<dyn Error>> {
    common::link_specs(description, locked).map(|(specs, _, _)| specs)
}

#[test]
fn energy_gained_by_the_arm_equals_the_work_done_by_the_active_fibres() -> TestResult {
    // With no joint damping, everything the mechanical energy gains (motion,
    // height, stretched tendons, stretched passive fibres) must have been
    // delivered by the active fibres. Integrate the fibre power alongside the
    // state and compare. This holds for the model itself, whatever OpenSim does.
    for tendon in [Tendon::Rigid, Tendon::Stretchy] {
        let (arm, _) = model(MODEL, &HashMap::new(), tendon)?;
        let q = DVector::from_vec(vec![0.2, 0.5]);
        let activations = [0.05, 0.05, 0.05, 0.3, 0.3, 0.3];
        let excitations = [0.02, 0.02, 0.02, 0.7, 0.6, 0.5];
        let tendon_forces = if tendon == Tendon::Stretchy {
            arm.tendon_equilibrium(&q, &activations)?
        } else {
            Vec::new()
        };
        let start = arm.pack(&q, &DVector::zeros(2), &activations, &tendon_forces)?;
        let n = start.len();
        // Augment the state with the accumulated active work.
        let mut augmented = DVector::zeros(n + 1);
        augmented.rows_mut(0, n).copy_from(&start);
        let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
            let evaluation = arm.evaluate(&y.rows(0, n).into_owned(), &excitations)?;
            let mut dy = DVector::zeros(n + 1);
            dy.rows_mut(0, n).copy_from(&evaluation.derivative);
            dy[n] = evaluation.active_power;
            Ok(dy)
        };
        let tolerance = Tolerance {
            absolute: 1e-11,
            relative: 1e-11,
        };
        let end = dopri5(
            &mut derivative,
            0.0,
            0.15,
            &augmented,
            tolerance,
            &mut |_, _| {},
        )?;
        let before = arm.energy(&start)?.total();
        let after = arm.energy(&end.rows(0, n).into_owned())?.total();
        let work = end[n];
        assert!(
            work > 1.0,
            "{tendon:?}: the flexors should do appreciable work, did {work} J"
        );
        assert!(
            (after - before - work).abs() < 1e-6 * work,
            "{tendon:?}: energy gained {} J, fibre work {work} J",
            after - before
        );
    }
    Ok(())
}
