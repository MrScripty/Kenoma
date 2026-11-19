//! The arm's own muscle dynamics and specific tension, against the
//! measurements they were derived from: the force–velocity curvature
//! (jones2006), the relaxation of an evoked twitch of the elbow flexors
//! (arney2025, zoughaib2026) and the strength of Holzbaur et al. 2007's men
//! (saul2015's method).

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech::muscle::activation::activation_rate;
use biomech::muscle::curves::{force_velocity, ForceVelocity};
use biomech::muscle::derived::hill_force_velocity;
use biomech::muscle::unit::MuscleParameters;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::{measurements, number, pose, scaled_atlas, strength, TestResult};

/// Hill's a/F₀ that the arm's force–velocity curve is fitted to
/// (`models/arm/spec.toml`, `[fibre_dynamics]`; jones2006).
const HILL_CURVATURE: f64 = 0.22;

#[test]
fn the_arm_force_velocity_curve_follows_the_measured_hill_curvature() -> TestResult {
    let arm = Arm::atlas(Tendon::Rigid)?;
    let curve = ForceVelocity {
        constants: arm.definition.fibres.force_velocity,
    };
    // Every muscle of the arm carries it.
    for muscle in arm.model.muscles() {
        assert_eq!(muscle.parameters.force_velocity, curve, "{}", muscle.name);
    }
    println!("v: arm curve | Hill a/F0 = {HILL_CURVATURE} | published curve");
    for step in 0..=10 {
        let v = -f64::from(step) / 10.0;
        let (found, hill, published) = (
            curve.value(v).0,
            hill_force_velocity(v, HILL_CURVATURE),
            force_velocity(v).0,
        );
        println!("{v:.1}: {found:.3} | {hill:.3} | {published:.3}");
        assert!(
            (found - hill).abs() < 0.03,
            "at {v}: {found} against {hill}"
        );
    }
    // At 0.3 of the maximum shortening velocity the published curve gives
    // 0.41 of the isometric force, Hill's with the measured curvature 0.30.
    assert!((curve.value(-0.3).0 - 0.30).abs() < 0.01);
    assert!((force_velocity(-0.3).0 - 0.41).abs() < 0.01);
    // The lengthening side keeps the published curve's value at v = +1.
    assert!((curve.value(1.0).0 - force_velocity(1.0).0).abs() < 1e-6);
    // The published curve, which the OpenSim comparisons use, is not the arm's.
    assert_ne!(ForceVelocity::DE_GROOTE_2016, curve);
    Ok(())
}

/// One elbow flexor held at a fixed length during a twitch.
struct Held {
    parameters: MuscleParameters,
    length: f64,
    moment_arm: f64,
    stimulated: bool,
}

/// What a simulated twitch gives: peak torque above rest (N·m), the time
/// from the peak until the torque above rest has fallen to half (s), and
/// the elbow flexors' maximal isometric torque in the same pose (N·m).
struct Twitch {
    peak: f64,
    half_relaxation: f64,
    maximum: f64,
}

/// Resting activation of the muscles not stimulated and before the pulse
/// (as in `common::strength`).
const REST: f64 = 0.01;
/// Integration step, s.
const STEP: f64 = 1e-4;
/// Length of a simulated twitch, s.
const DURATION: f64 = 0.4;

/// The elbow flexors of the atlas arm with the elbow at 90°, the forearm
/// supinated and the arm at the side, as arney2025 measured: each with its
/// path length and its moment arm about elbow flexion. The two heads of
/// biceps are stimulated (arney2025 stimulated biceps directly).
fn elbow_flexors(arm: &Arm) -> Result<Vec<Held>, Box<dyn Error>> {
    let q = pose(
        arm,
        &[("elbow_flexion", 90.0), ("forearm_pronation", -75.0)],
    )?;
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow")?;
    let kinematics = arm.model.skeleton().kinematics(&q)?;
    let mut held = Vec::new();
    for muscle in arm.model.muscles() {
        let path = muscle
            .path
            .state_in(arm.model.skeleton(), &q, &kinematics)?;
        // Muscles with leverage of a millimetre or more; the forearm's
        // muscles that do not cross the elbow have rounding-level arms.
        if path.moment_arms[elbow] > 1e-3 {
            held.push(Held {
                parameters: muscle.parameters,
                length: path.length,
                moment_arm: path.moment_arms[elbow],
                stimulated: muscle.name.starts_with("biceps"),
            });
        }
    }
    Ok(held)
}

/// A twitch of the stimulated muscles: excitation 1 for `pulse` seconds from
/// rest, then back to rest; stretching tendons, the joint held still, the
/// activation dynamics of the arm with deactivation time `deactivation`.
fn twitch(
    held: &[Held],
    activation_time: f64,
    deactivation: f64,
    smoothing: f64,
    pulse: f64,
) -> Result<Twitch, Box<dyn Error>> {
    let maximum: f64 = held
        .iter()
        .map(|muscle| {
            muscle
                .parameters
                .equilibrium(muscle.length, 0.0, 1.0)
                .map(|state| muscle.moment_arm * state.tendon_force)
        })
        .sum::<Result<f64, _>>()?;
    // State: activation and normalised tendon force of each stimulated
    // muscle. The others stay at rest, held still at constant excitation,
    // and add nothing to the torque above rest.
    let held: Vec<&Held> = held.iter().filter(|muscle| muscle.stimulated).collect();
    let mut state: Vec<(f64, f64)> = held
        .iter()
        .map(|muscle| {
            muscle
                .parameters
                .equilibrium(muscle.length, 0.0, REST)
                .map(|found| {
                    (
                        REST,
                        found.tendon_force / muscle.parameters.max_isometric_force,
                    )
                })
        })
        .collect::<Result<_, _>>()?;
    let torque = |state: &[(f64, f64)]| -> f64 {
        held.iter()
            .zip(state)
            .map(|(muscle, (_, force))| {
                muscle.moment_arm * force * muscle.parameters.max_isometric_force
            })
            .sum()
    };
    let rate = |state: &[(f64, f64)], time: f64| -> Result<Vec<(f64, f64)>, Box<dyn Error>> {
        held.iter()
            .zip(state)
            .map(|(muscle, &(activation, force))| {
                let excitation = if time < pulse { 1.0 } else { REST };
                let activation = activation.clamp(REST, 1.0);
                let (force_rate, _) = muscle.parameters.tendon_force_rate(
                    muscle.length,
                    0.0,
                    activation,
                    force.max(0.0),
                )?;
                Ok((
                    activation_rate(
                        activation,
                        excitation,
                        activation_time,
                        deactivation,
                        smoothing,
                    ),
                    force_rate,
                ))
            })
            .collect()
    };
    let add = |state: &[(f64, f64)], slope: &[(f64, f64)], by: f64| -> Vec<(f64, f64)> {
        state
            .iter()
            .zip(slope)
            .map(|(&(a, f), &(da, df))| (a + by * da, f + by * df))
            .collect()
    };
    let rest = torque(&state);
    let mut history = vec![(0.0, 0.0)];
    let steps = (DURATION / STEP).round() as usize;
    for index in 0..steps {
        let time = index as f64 * STEP;
        let k1 = rate(&state, time)?;
        let k2 = rate(&add(&state, &k1, 0.5 * STEP), time + 0.5 * STEP)?;
        let k3 = rate(&add(&state, &k2, 0.5 * STEP), time + 0.5 * STEP)?;
        let k4 = rate(&add(&state, &k3, STEP), time + STEP)?;
        state = state
            .iter()
            .enumerate()
            .map(|(i, &(a, f))| {
                (
                    a + STEP / 6.0 * (k1[i].0 + 2.0 * k2[i].0 + 2.0 * k3[i].0 + k4[i].0),
                    f + STEP / 6.0 * (k1[i].1 + 2.0 * k2[i].1 + 2.0 * k3[i].1 + k4[i].1),
                )
            })
            .collect();
        history.push((time + STEP, torque(&state) - rest));
    }
    let (peak_index, peak) = history
        .iter()
        .enumerate()
        .map(|(index, (_, value))| (index, *value))
        .fold((0, f64::NEG_INFINITY), |best, now| {
            if now.1 > best.1 {
                now
            } else {
                best
            }
        });
    let half = 0.5 * peak;
    let after = history
        .iter()
        .skip(peak_index)
        .zip(history.iter().skip(peak_index + 1))
        .find(|(_, (_, value))| *value <= half)
        .ok_or("the twitch does not relax to half within the run")?;
    let ((t0, v0), (t1, v1)) = after;
    let at_half = t0 + (v0 - half) / (v0 - v1) * (t1 - t0);
    Ok(Twitch {
        peak,
        half_relaxation: at_half - history[peak_index].0,
        maximum,
    })
}

/// Doublet peak torque over maximal voluntary torque of arney2025's men:
/// 15.1 N·m (young men, SD 4.0) over 66.1 N·m (all men, SD 17.0).
fn doublet_share() -> Result<f64, Box<dyn Error>> {
    let table = measurements("e_multi_muscle_dynamics_human_round3.csv")?;
    let value = |quantity: &str, group: &str| -> Result<f64, Box<dyn Error>> {
        let found = table
            .iter()
            .find(|row| {
                row.get("source_id").map(String::as_str) == Some("arney2025")
                    && row.get("quantity").map(String::as_str) == Some(quantity)
                    && row.get("group").map(String::as_str) == Some(group)
            })
            .ok_or_else(|| format!("no {quantity} of {group}"))?;
        number(found, "value")
    };
    let doublet = value("potentiated doublet peak torque", "young men")?;
    // The table gives the men's mean voluntary torque in the row's notes;
    // the row's own value is that of all young adults.
    let men = 66.1;
    Ok(doublet / men)
}

/// The pulse that makes the twitch's peak `share` of the maximal torque,
/// with deactivation time `deactivation`, by bisection.
fn twitch_of_share(
    held: &[Held],
    arm: &Arm,
    deactivation: f64,
    share: f64,
) -> Result<(f64, Twitch), Box<dyn Error>> {
    let activation = &arm.definition.activation;
    let run = |pulse: f64| {
        twitch(
            held,
            activation.activation_time_s,
            deactivation,
            activation.smoothing,
            pulse,
        )
    };
    let (mut low, mut high) = (1e-4, 0.05);
    for _ in 0..18 {
        let middle = 0.5 * (low + high);
        let found = run(middle)?;
        if found.peak / found.maximum < share {
            low = middle;
        } else {
            high = middle;
        }
    }
    let pulse = 0.5 * (low + high);
    Ok((pulse, run(pulse)?))
}

/// The pooled half-relaxation time of the young adults' evoked twitches:
/// arney2025's young men 66.1 ms (n 14) and young women 105.5 ms (n 14),
/// zoughaib2026's 63 ms (n 18), weighted by number: 76.9 ms.
const POOLED_HALF_RELAXATION: f64 = (0.0661 * 14.0 + 0.1055 * 14.0 + 0.063 * 18.0) / 46.0;

#[test]
fn an_evoked_twitch_of_the_elbow_flexors_relaxes_as_measured() -> TestResult {
    // The deactivation time of the arm is fitted (see the ignored test
    // below) so that a twitch of biceps whose peak is the share of maximal
    // torque that arney2025's doublets reached relaxes to half in the
    // pooled time of the young adults measured.
    let arm = Arm::atlas(Tendon::Rigid)?;
    let held = elbow_flexors(&arm)?;
    let share = doublet_share()?;
    let deactivation = arm.definition.activation.deactivation_time_s;
    let (pulse, found) = twitch_of_share(&held, &arm, deactivation, share)?;
    println!(
        "deactivation {:.3} s: pulse {:.1} ms gives a peak of {:.2} N·m, {:.3} of the maximal \
         {:.1} N·m (arney2025: {share:.3}); half-relaxation {:.1} ms against {:.1} ms pooled",
        deactivation,
        pulse * 1e3,
        found.peak,
        found.peak / found.maximum,
        found.maximum,
        found.half_relaxation * 1e3,
        POOLED_HALF_RELAXATION * 1e3
    );
    // FAILING since tissue round 14, a measured disagreement until its
    // cause is settled: with the elbow muscles at their measured shares
    // (holzbaur2007vol) biceps holds less of the flexors' maximal moment,
    // and a twitch of biceps alone reaches 0.176 of it with the longest
    // pulse searched (50 ms; 0.228 needs 149 ms, no longer a twitch, and
    // then relaxes to half in 67.9 ms). Whether arney2025's stimulation
    // reached brachialis too is not recorded in the registry.
    assert!((found.peak / found.maximum - share).abs() < 0.005);
    assert!(
        (found.half_relaxation - POOLED_HALF_RELAXATION).abs() < 0.002,
        "half-relaxation {:.1} ms",
        found.half_relaxation * 1e3
    );
    // With the muscle model's published 60 ms the same twitch relaxes faster.
    let (_, published) = twitch_of_share(&held, &arm, 0.060, share)?;
    println!(
        "deactivation 0.060 s: half-relaxation {:.1} ms",
        published.half_relaxation * 1e3
    );
    assert!(published.half_relaxation < POOLED_HALF_RELAXATION - 0.005);
    Ok(())
}

#[test]
#[ignore = "the fit of the deactivation time; a few minutes in a debug build"]
fn fit_the_deactivation_time_to_the_pooled_half_relaxation() -> TestResult {
    let arm = Arm::atlas(Tendon::Rigid)?;
    let held = elbow_flexors(&arm)?;
    let share = doublet_share()?;
    let (mut low, mut high) = (0.03, 0.3);
    for _ in 0..16 {
        let middle = 0.5 * (low + high);
        let (_, found) = twitch_of_share(&held, &arm, middle, share)?;
        println!(
            "deactivation {middle:.4} s: half-relaxation {:.2} ms",
            found.half_relaxation * 1e3
        );
        if found.half_relaxation < POOLED_HALF_RELAXATION {
            low = middle;
        } else {
            high = middle;
        }
    }
    println!(
        "fitted deactivation time {:.4} s for {:.1} ms",
        0.5 * (low + high),
        POOLED_HALF_RELAXATION * 1e3
    );
    Ok(())
}

/// The model's six joint moments for each of Holzbaur et al. 2007's five
/// men, scaled to each man, against his measured moments (N·m), in the
/// postures of the strength tests of `atlas_shoulder.rs`, `atlas_arm.rs`
/// and `atlas_forearm.rs`.
/// One joint action of one man: its name, the model's moment and the
/// measured moment (N·m).
type Moment = (String, f64, f64);

fn moments_of_holzbaurs_men() -> Result<Vec<Moment>, Box<dyn Error>> {
    let table = measurements("c_holzbaur2007mom_table1_max_isometric_moments.csv")?;
    let mut pairs = Vec::new();
    for man in table.iter().filter(|row| {
        row.get("sex").map(String::as_str) == Some("male")
            && row.get("statistic").map(String::as_str) == Some("individual")
    }) {
        let arm = scaled_atlas(number(man, "height_m")?, number(man, "body_mass_kg")?)?;
        let shoulder = pose(&arm, &[("shoulder_abduction", 60.0)])?;
        let (abduction, adduction) = strength(&arm, "shoulder_abduction", &shoulder)?;
        let elbow = pose(
            &arm,
            &[("elbow_flexion", 90.0), ("forearm_pronation", -75.0)],
        )?;
        let (flexion, extension) = strength(&arm, "elbow_flexion", &elbow)?;
        let wrist = pose(
            &arm,
            &[("elbow_flexion", 90.0), ("forearm_pronation", 70.0)],
        )?;
        let (wrist_flexion, wrist_extension) = strength(&arm, "wrist_flexion", &wrist)?;
        for (action, model) in [
            ("shoulder_abduction", abduction),
            ("shoulder_adduction", adduction),
            ("elbow_flexion", flexion),
            ("elbow_extension", extension),
            ("wrist_flexion", wrist_flexion),
            ("wrist_extension", wrist_extension),
        ] {
            pairs.push((
                action.to_string(),
                model,
                number(man, &format!("{action}_moment_Nm"))?,
            ));
        }
    }
    Ok(pairs)
}

#[test]
fn the_specific_tension_is_the_best_fit_to_the_strength_of_holzbaurs_men() -> TestResult {
    // saul2015's method: one specific tension for every muscle, the one that
    // brings the joint moments the model's volumes give closest, in the
    // least-squares sense in N·m, to the moments the same five men produced
    // at the shoulder, elbow and wrist (holzbaur2007mom). Every moment is
    // proportional to the specific tension (forces, passive forces included,
    // scale with peak force and the tendons' balance is in normalised
    // force), so the best factor on the present value is Σ M m / Σ M².
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let pairs = moments_of_holzbaurs_men()?;
    assert_eq!(pairs.len(), 30);
    let (cross, square) = pairs
        .iter()
        .fold((0.0, 0.0), |(c, s), (_, model, measured)| {
            (c + model * measured, s + model * model)
        });
    let factor = cross / square;
    let residual = (pairs
        .iter()
        .map(|(_, model, measured)| (factor * model - measured).powi(2))
        .sum::<f64>()
        / pairs.len() as f64)
        .sqrt();
    let mean_measured = pairs.iter().map(|(_, _, m)| m).sum::<f64>() / pairs.len() as f64;
    // For comparison: the factor that fits the ratios instead, Σ r / Σ r².
    let (sum, sum_of_squares) = pairs
        .iter()
        .fold((0.0, 0.0), |(s, q), (_, model, measured)| {
            let ratio = model / measured;
            (s + ratio, q + ratio * ratio)
        });
    println!(
        "fitted to the ratios instead: factor {:.4}",
        sum / sum_of_squares
    );
    let tension = definition
        .muscles
        .first()
        .ok_or("no muscles")?
        .provenance
        .iter()
        .find(|entry| entry.of == "peak_force")
        .map(|entry| entry.note.clone())
        .unwrap_or_default();
    println!("peak force: {tension}");
    // Standard error of the factor: the residual variance (29 degrees of
    // freedom) over Σ M².
    let standard_error = (pairs
        .iter()
        .map(|(_, model, measured)| (factor * model - measured).powi(2))
        .sum::<f64>()
        / (pairs.len() - 1) as f64
        / square)
        .sqrt();
    println!(
        "best factor on the present specific tension {factor:.4} (standard error \
         {standard_error:.4}); root-mean-square residual {residual:.1} N·m over 30 moments of \
         mean {mean_measured:.1} N·m"
    );
    println!("action: mean ratio of model to measured, at the present value and after the factor");
    for action in [
        "shoulder_abduction",
        "shoulder_adduction",
        "elbow_flexion",
        "elbow_extension",
        "wrist_flexion",
        "wrist_extension",
    ] {
        let ratios: Vec<f64> = pairs
            .iter()
            .filter(|(name, _, _)| name == action)
            .map(|(_, model, measured)| model / measured)
            .collect();
        let mean = ratios.iter().sum::<f64>() / ratios.len() as f64;
        println!("{action}: {mean:.2} | {:.2}", mean * factor);
    }
    // With fibre lengths scaled with stature (before the owner's ruling of
    // 2026-11-17) the refit was the specification's value to within half a
    // per cent. With fibre lengths left unchanged it is 0.977 of it, 49.6
    // N/cm² (SE 3.7): the specification's 50.8 is kept, inside one standard
    // error of the refit (models/arm/spec.toml, findings).
    // Shoulder round 2 freed the front of the deltoid from the humeral neck
    // (more abduction leverage high up): 0.985, 50.0 N/cm², from 0.977.
    // Tissue round 14 set the elbow muscles at their measured shares: 0.981,
    // 49.9 N/cm² (SE 3.6), still inside one standard error; not refitted.
    // Shoulder round 3 gave the shoulder's muscles their measured shares
    // (pectoralis major 0.57 times the atlas's, so adduction fell from 1.27
    // to 0.93 of the men's): 1.197, 60.8 N/cm² (SE 3.0), root-mean-square
    // residual 17.0 N·m (23.7 before). 50.8 is now 3.3 standard errors from
    // the refit, so the assertion below fails: whether to refit the specific
    // tension is the owner's decision (reports/shoulder-round3.md section 3).
    assert!((factor - 1.197).abs() < 0.005, "factor {factor}");
    assert!(
        (factor - 1.0).abs() < standard_error,
        "factor {factor}, standard error {standard_error}"
    );
    assert!(standard_error > 0.005, "standard error {standard_error}");
    Ok(())
}

/// The furthest the model's isometric elbow torque lies from the mean of
/// Frey-Law et al. 2012's 30 men, in their standard deviations, at the five
/// angles of flexion and of extension, scaled to the men's size; as
/// `elbow_strength_compared_with_frey_law_2012` in `atlas_arm.rs`.
fn worst_against_frey_law(definition: &ArmDefinition) -> Result<f64, Box<dyn Error>> {
    let subjects = measurements("c_freylaw2012_table1_subjects.csv")?;
    let men = common::row(&subjects, "group", "men")?;
    let arm = Arm::assemble(
        definition.clone().scaled(
            number(men, "height_mean_m")?,
            number(men, "body_mass_mean_kg")?,
        )?,
        Tendon::Rigid,
    )?;
    let table = measurements("c_freylaw2012_table4_5_elbow_torque_angle_velocity.csv")?;
    let mut worst: f64 = 0.0;
    for direction in ["flexion", "extension"] {
        for found in table.iter().filter(|row| {
            row.get("direction").map(String::as_str) == Some(direction)
                && row.get("contraction").map(String::as_str) == Some("isometric")
                && row.get("sex").map(String::as_str) == Some("male")
        }) {
            let angle = number(found, "elbow_angle_rad")?.to_degrees();
            let q = pose(
                &arm,
                &[
                    ("shoulder_flexion", 25.0),
                    ("elbow_flexion", angle),
                    ("forearm_pronation", -75.0),
                ],
            )?;
            let (flexion, extension) = strength(&arm, "elbow_flexion", &q)?;
            let model = if direction == "flexion" {
                flexion
            } else {
                extension
            };
            let deviations = (model - number(found, "peak_torque_mean_Nm")?)
                / number(found, "peak_torque_sd_Nm")?;
            worst = worst.max(deviations.abs());
        }
    }
    Ok(worst)
}

#[test]
#[ignore = "the calibration of the elbow flexors' operating length; about a minute"]
fn sweep_the_elbow_flexors_operating_length_against_frey_law_2012() -> TestResult {
    // The muscles whose tendon slack length the elbow flexors' operating
    // statement fixes (`[operating.elbow_flexors]`, at 10° of elbow
    // flexion) are given the slack length each trial ratio makes, by the
    // builder's rule: the path at 10° less the fibres along the tendon.
    // `ARM_JSON` names another definition file to sweep, such as an earlier
    // build.
    let text = match std::env::var("ARM_JSON") {
        Ok(path) => std::fs::read_to_string(path)?,
        Err(_) => ATLAS_ARM_JSON.to_string(),
    };
    let definition: ArmDefinition = serde_json::from_str(&text)?;
    let arm = Arm::assemble(definition.clone(), Tendon::Rigid)?;
    let q = pose(&arm, &[("elbow_flexion", 10.0)])?;
    let members: Vec<(usize, f64)> = definition
        .muscles
        .iter()
        .enumerate()
        .filter(|(_, muscle)| {
            muscle
                .provenance
                .iter()
                .any(|entry| entry.of == "tendon_slack_length" && entry.source == "freylaw2012")
        })
        .map(|(index, _)| {
            arm.model.muscles()[index]
                .path
                .state(arm.model.skeleton(), &q)
                .map(|state| (index, state.length))
        })
        .collect::<Result<_, _>>()?;
    println!("{} muscles", members.len());
    for step in 0..=30 {
        let ratio = 1.0 + 0.01 * f64::from(step);
        let mut trial = definition.clone();
        for &(index, length) in &members {
            let muscle = &mut trial.muscles[index];
            let fibre = ratio * muscle.optimal_fibre_length;
            let height = muscle.optimal_fibre_length * muscle.pennation.sin();
            muscle.tendon_slack_length = length - (fibre * fibre - height * height).sqrt();
        }
        let worst = worst_against_frey_law(&trial)?;
        println!(
            "{ratio:.2}: worst {worst:.2} SD{}",
            if worst < 2.0 { ", meets" } else { "" }
        );
    }
    Ok(())
}
