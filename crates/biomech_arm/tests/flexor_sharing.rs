//! Lane LS1: how the line model's controller shares a held elbow load among
//! the elbow flexors, compared like for like with the two studies R35a found
//! (`docs/plans/accurate-arm-baseline/reports/r35a-flexor-sharing.md`
//! sections 1 and 3.2; this lane's report `sharing-ls1.md`).
//!
//! The controller is the one every run of the arm uses: static optimisation,
//! least total squared activation (`biomech::control::share_load`), reached
//! here through `Model::track_coordinates` with the joint forces it reckons
//! from the skeleton's inverse dynamics. Each test sets the study's posture,
//! says which joints the person had to hold with their own muscles and which
//! a support held, applies the study's load, and reads the activations (or,
//! for elastography, the forces) the controller asks for.
//!
//! - `naito1998`: fine-wire EMG of the long and short heads of biceps,
//!   brachialis and brachioradialis, as % of each muscle's maximal EMG, in 9
//!   adults (6 men, 3 women, 22–34 y) holding the elbow at 90° against an
//!   extending torque of up to 7.2 N·m. The upper arm rests on a table
//!   (shoulder flexed about 90°), the load pulls at the wrist through a belt
//!   and a cord perpendicular to the forearm, and the subject holds the
//!   forearm prone or supine with nothing else holding its rotation.
//! - `grinspan2023`: shear-wave elastography (a force proxy) of biceps,
//!   brachialis and brachioradialis in 13 men on a dynamometer (shoulder and
//!   elbow at 90°, forearm supinated), on ramps from 0 to 30 % of their
//!   maximal flexion torque.
//!
//! The model's quantities: a muscle's activation stands for its EMG as a
//! fraction of maximal EMG (a judgement R35a section 3.2 records, as
//! `gastaldi2021` makes it); a muscle's tendon force stands for what its
//! shear modulus tracks (`bouillard2011`, `barron2022`). Neither is fitted.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::collections::HashMap;
use std::error::Error;

use biomech::model::Tendon;
use biomech::task::{Command, Target, Tracking};
use biomech_arm::strength::{strength, Protocol};
use biomech_arm::tissue_elbow::ElbowSettings;
use biomech_arm::Arm;
use common::{measurements, number, pose, scaled_atlas, TestResult};
use nalgebra::{DMatrix, DVector, Vector3};

/// The four elbow flexors the studies recorded, in the order of their tables.
const FLEXORS: [&str; 4] = [
    "biceps_long",
    "biceps_short",
    "brachialis",
    "brachioradialis",
];
const ELBOW: &str = "elbow_flexion";
const FOREARM: &str = "forearm_pronation";
const WRIST: [&str; 2] = ["wrist_flexion", "wrist_deviation"];
const NAITO: &str = "c_naito1998_fig4_fig5_elbow_flexor_emg.csv";
const GRINSPAN: &str = "c_grinspan2023_table1_elbow_flexor_shear_modulus.csv";

/// The forearm's rotation, in degrees of the model's `forearm_pronation`.
///
/// `naito1998` gives no angle for "supine" and "prone", only that the
/// subject turned the forearm there and held it (Fig. 1). **(judgement)**
/// Supine is the atlas's own supinated forearm, the coordinate's reference
/// (−78.2°, 7° short of the model's range end, −85°); prone is +70°, 7°
/// short of its other end (+76.9°). The survey prints the shares 15° either
/// side.
const SUPINE: f64 = -78.2;
const PRONE: f64 = 70.0;

/// The controller's settings: the curl's (`ElbowSettings::default`), whose
/// activation floor is 0.01.
fn tracking() -> Tracking {
    ElbowSettings::default().tracking
}

/// The committed arm, the default man (1.72 m, 65 kg), rigid tendons as the
/// curl's controller reckons them. `naito1998` gives neither stature nor
/// mass (its torques were set from each subject's forearm length, 22.5–25.0
/// cm), so the model is not scaled **(judgement)**; its forearm length is
/// printed beside the subjects'.
fn naito_arm() -> Result<Arm, Box<dyn Error>> {
    common::variant::arm(Tendon::Rigid)
}

fn index(arm: &Arm, coordinate: &str) -> Result<usize, Box<dyn Error>> {
    arm.coordinate(coordinate)
        .ok_or_else(|| format!("no coordinate {coordinate}").into())
}

fn muscle(arm: &Arm, name: &str) -> Result<usize, Box<dyn Error>> {
    arm.muscle(name)
        .ok_or_else(|| format!("no muscle {name}").into())
}

/// A static hold in pose `q`: the coordinates `tracked` are held by the
/// muscles, the others by a support. The muscles must give the elbow
/// `moment` N·m of flexion beyond what gravity and the passive elements
/// ask. The extra moment enters as the controller's own model-error
/// correction does (`LineMuscles::corrected_target`): through the wanted
/// accelerations of the tracked coordinates, `q̈ = M_TT⁻¹ e_elbow · moment`,
/// which change the wanted joint forces by `moment` at the elbow and by
/// nothing at the other tracked coordinates. Returns the controller's
/// command; its activations are those it asks for to hold still.
fn hold(
    arm: &Arm,
    q: &DVector<f64>,
    tracked: &[usize],
    moment: f64,
) -> Result<Command, Box<dyn Error>> {
    hold_with(arm, q, tracked, &[(index(arm, ELBOW)?, moment)])
}

/// [`hold`], with extra joint forces `moments` (coordinate, N·m) asked of
/// the muscles at any tracked coordinates.
fn hold_with(
    arm: &Arm,
    q: &DVector<f64>,
    tracked: &[usize],
    moments: &[(usize, f64)],
) -> Result<Command, Box<dyn Error>> {
    let model = &arm.model;
    let mass = model.skeleton().mass_matrix(q)?;
    let k = tracked.len();
    let held = DMatrix::from_fn(k, k, |i, j| mass[(tracked[i], tracked[j])]);
    let mut wanted = DVector::zeros(k);
    for &(coordinate, moment) in moments {
        let row = tracked
            .iter()
            .position(|&i| i == coordinate)
            .ok_or("a moment at a coordinate that is not tracked")?;
        wanted[row] += moment;
    }
    let qdd = held.lu().solve(&wanted).ok_or("singular mass matrix")?;
    let target = Target {
        q: DVector::from_iterator(k, tracked.iter().map(|&i| q[i])),
        qd: DVector::zeros(k),
        qdd,
    };
    let tracking = tracking();
    let resting = vec![tracking.minimum_activation; model.muscles().len()];
    let state = model.pack(q, &DVector::zeros(q.len()), &resting, &[])?;
    let command = model.track_coordinates(&state, tracked, &target, tracking)?;
    if command.shortfall.amax() > 1e-6 {
        return Err(format!("the hold is beyond the muscles: {}", command.shortfall).into());
    }
    Ok(command)
}

/// `naito1998`'s posture: shoulder flexed 90°, elbow at 90°, forearm at
/// `forearm` degrees, every other coordinate at zero.
fn naito_pose(arm: &Arm, forearm: f64) -> Result<DVector<f64>, Box<dyn Error>> {
    pose(
        arm,
        &[
            ("shoulder_flexion", 90.0),
            (ELBOW, 90.0),
            (FOREARM, forearm),
        ],
    )
}

/// The joints the subject holds with muscles in `naito1998`: the elbow, the
/// forearm's rotation (nothing else holds it) and the wrist (the belt is on
/// the forearm, the hand is free). The table carries the upper arm, so the
/// shoulder is supported. With `forearm_held`, the forearm's rotation is
/// supported instead, as the curl's controller holds it (`HELD_JOINTS`).
fn naito_tracked(arm: &Arm, forearm_held: bool) -> Result<Vec<usize>, Box<dyn Error>> {
    let mut names = vec![ELBOW];
    if !forearm_held {
        names.push(FOREARM);
    }
    names.extend(WRIST);
    names.iter().map(|name| index(arm, name)).collect()
}

/// The four flexors' activations in a command.
fn flexor_activations(arm: &Arm, command: &Command) -> Result<[f64; 4], Box<dyn Error>> {
    let mut found = [0.0; 4];
    for (slot, name) in found.iter_mut().zip(FLEXORS) {
        *slot = command.wanted_activations[muscle(arm, name)?];
    }
    Ok(found)
}

/// `naito1998`'s mean and SD of %Max (Fig. 4, 90°) for each flexor, in the
/// order of [`FLEXORS`].
fn naito_bars(forearm: &str, torque: f64) -> Result<[(f64, f64); 4], Box<dyn Error>> {
    let table = measurements(NAITO)?;
    let mut found = [(0.0, 0.0); 4];
    for (slot, name) in found.iter_mut().zip(FLEXORS) {
        let row = table
            .iter()
            .find(|row| {
                row.get("quantity").map(String::as_str) == Some("mean EMG")
                    && row.get("muscle").map(String::as_str) == Some(name)
                    && row.get("forearm").map(String::as_str) == Some(forearm)
                    && row
                        .get("torque_Nm")
                        .and_then(|t| t.parse::<f64>().ok())
                        .is_some_and(|t| (t - torque).abs() < 1e-9)
            })
            .ok_or_else(|| format!("no naito1998 bar for {name}, {forearm}, {torque} N·m"))?;
        *slot = (
            number(row, "percent_max_mean")?,
            number(row, "percent_max_sd")?,
        );
    }
    Ok(found)
}

/// `naito1998`'s regression (Fig. 5) for a flexor at 90°, evaluated at
/// `torque`, in %Max.
fn naito_regression(
    table: &[HashMap<String, String>],
    name: &str,
    forearm: &str,
    torque: f64,
) -> Result<f64, Box<dyn Error>> {
    let row = table
        .iter()
        .find(|row| {
            row.get("quantity").map(String::as_str) == Some("regression of EMG on torque")
                && row.get("muscle").map(String::as_str) == Some(name)
                && row.get("forearm").map(String::as_str) == Some(forearm)
                && row.get("elbow_angle_deg").map(String::as_str) == Some("90")
        })
        .ok_or_else(|| format!("no naito1998 regression for {name}, {forearm}"))?;
    Ok(number(row, "slope_percent_per_Nm")? * torque + number(row, "intercept_percent")?)
}

/// R35a's window for the ratio of two muscles' mean %Max (section 1.2): the
/// ratio of the bar means, plus or minus that ratio times the root of the
/// sum of the squares of the two coefficients of variation (the SDs
/// propagated as if independent; per-subject ratios are not printed),
/// clipped at zero.
fn ratio_window((top, top_sd): (f64, f64), (bottom, bottom_sd): (f64, f64)) -> (f64, f64, f64) {
    let ratio = top / bottom;
    let spread = ratio * ((top_sd / top).powi(2) + (bottom_sd / bottom).powi(2)).sqrt();
    (ratio, (ratio - spread).max(0.0), ratio + spread)
}

/// The ratios R35a's test T1 compares, as (name, top, bottom) in
/// [`FLEXORS`] order: BA/BL, BS/BL, BR/BL, BR/BA.
const RATIOS: [(&str, usize, usize); 4] = [
    ("BA/BL", 2, 0),
    ("BS/BL", 1, 0),
    ("BR/BL", 3, 0),
    ("BR/BA", 3, 2),
];

/// The model's forearm length (elbow centre to wrist centre) and the angle
/// of its forearm from the vertical in pose `q`, in metres and degrees.
fn forearm_line(arm: &Arm, q: &DVector<f64>) -> Result<(f64, f64), Box<dyn Error>> {
    let kinematics = arm.model.skeleton().kinematics(q)?;
    let at = |name: &str| -> Result<Vector3<f64>, Box<dyn Error>> {
        let mark = arm
            .definition
            .landmarks
            .iter()
            .find(|mark| mark.name == name)
            .ok_or_else(|| format!("no landmark {name}"))?;
        let body = arm.body(&mark.body).ok_or("landmark on an unknown body")?;
        Ok(arm.carried(body, &Vector3::from(mark.at), &kinematics)?)
    };
    let line = at("wrist_centre")? - at("elbow_centre")?;
    let gravity = Vector3::from(arm.definition.gravity);
    let up = -gravity.normalize();
    Ok((
        line.norm(),
        line.normalize()
            .dot(&up)
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees(),
    ))
}

#[test]
fn elbow_flexor_activation_ratios_in_supination_compared_with_naito_1998() -> TestResult {
    // R35a's test T1 (section 3.2), supine. `naito1998`'s posture and load
    // (see the module notes and `naito_tracked`); the model holds 4.8 and
    // 7.2 N·m beyond gravity at the elbow. Pass: each ratio of activations
    // inside R35a's window from Fig. 4's means and SDs (`ratio_window`), at
    // both torques. The windows are R35a's, unchanged.
    let arm = naito_arm()?;
    let q = naito_pose(&arm, SUPINE)?;
    let (length, from_vertical) = forearm_line(&arm, &q)?;
    println!(
        "model forearm {:.1} cm (naito1998's subjects 22.5–25.0), {from_vertical:.1}° from vertical",
        length * 100.0
    );
    let table = measurements(NAITO)?;
    let tracked = naito_tracked(&arm, false)?;
    let mut misses = Vec::new();
    for torque in [4.8, 7.2] {
        let command = hold(&arm, &q, &tracked, torque)?;
        let a = flexor_activations(&arm, &command)?;
        let bars = naito_bars("supine", torque)?;
        println!(
            "supine, {torque} N·m: model activations BL {:.3} BS {:.3} BA {:.3} BR {:.3}; \
             elbow wanted {:.2} N·m",
            a[0], a[1], a[2], a[3], command.wanted_joint_forces[0]
        );
        for (name, top, bottom) in RATIOS {
            let model = a[top] / a[bottom];
            let (mean, low, high) = ratio_window(bars[top], bars[bottom]);
            let fitted = naito_regression(&table, FLEXORS[top], "supine", torque)?
                / naito_regression(&table, FLEXORS[bottom], "supine", torque)?;
            let inside = (low..=high).contains(&model);
            println!(
                "  {name}: model {model:.2} | measured {mean:.2} ({low:.2}–{high:.2}); \
                 regressions {fitted:.2} | {}",
                if inside { "inside" } else { "OUTSIDE" }
            );
            if !inside {
                misses.push(format!(
                    "{name} at {torque} N·m: {model:.2} outside {low:.2}–{high:.2}"
                ));
            }
        }
    }
    if misses.is_empty() {
        Ok(())
    } else {
        Err(format!("supine flexor shares miss naito1998: {}", misses.join("; ")).into())
    }
}

#[test]
fn elbow_flexor_activation_ratios_in_pronation_compared_with_naito_1998() -> TestResult {
    // R35a's test T1, prone: a sign test, as R35a proposed (section 3.2).
    // In pronation `naito1998` found biceps nearly silent and brachialis and
    // brachioradialis carrying the hold: at 90° and 7.2 N·m the means are
    // BL 7.8, BS 5.1, BA 42.4, BR 22 %Max (Fig. 4, read off by LS1). Pass:
    // BA/BL > 1 and BR/BL > 1 at 4.8 and 7.2 N·m.
    let arm = naito_arm()?;
    let q = naito_pose(&arm, PRONE)?;
    let tracked = naito_tracked(&arm, false)?;
    let mut misses = Vec::new();
    for torque in [4.8, 7.2] {
        let command = hold(&arm, &q, &tracked, torque)?;
        let a = flexor_activations(&arm, &command)?;
        let bars = naito_bars("prone", torque)?;
        println!(
            "prone, {torque} N·m: model BL {:.3} BS {:.3} BA {:.3} BR {:.3}; \
             measured BL {:.1} BS {:.1} BA {:.1} BR {:.1} %Max",
            a[0], a[1], a[2], a[3], bars[0].0, bars[1].0, bars[2].0, bars[3].0
        );
        for (name, top, bottom) in [("BA/BL", 2, 0), ("BR/BL", 3, 0)] {
            let model = a[top] / a[bottom];
            let measured = bars[top].0 / bars[bottom].0;
            println!("  {name}: model {model:.2}, measured {measured:.1}; pass if above 1");
            if model <= 1.0 {
                misses.push(format!("{name} at {torque} N·m: {model:.2} not above 1"));
            }
        }
    }
    if misses.is_empty() {
        Ok(())
    } else {
        Err(format!("prone flexor shares miss naito1998: {}", misses.join("; ")).into())
    }
}

#[test]
fn elbow_flexor_activations_compared_with_naito_1998() -> TestResult {
    // R35a's test T2 (section 3.2): each flexor's activation, as a
    // percentage, inside `naito1998`'s mean ± SD (Fig. 4, 90°) at 4.8 and
    // 7.2 N·m, supine and prone. This also tests the model's strength: the
    // same torque asks less activation of a stronger arm. The window is
    // R35a's (one SD); the z is printed.
    let arm = naito_arm()?;
    let mut misses = Vec::new();
    for (forearm, angle) in [("supine", SUPINE), ("prone", PRONE)] {
        let q = naito_pose(&arm, angle)?;
        let tracked = naito_tracked(&arm, false)?;
        for torque in [4.8, 7.2] {
            let a = flexor_activations(&arm, &hold(&arm, &q, &tracked, torque)?)?;
            let bars = naito_bars(forearm, torque)?;
            for ((name, activation), (mean, sd)) in FLEXORS.iter().zip(a).zip(bars) {
                let percent = 100.0 * activation;
                let z = (percent - mean) / sd;
                println!(
                    "{forearm} {torque} N·m {name}: model {percent:.1} | measured {mean:.1} ({sd:.1}) %Max | z {z:+.2}"
                );
                if z.abs() > 1.0 {
                    misses.push(format!("{forearm} {torque} N·m {name} z {z:+.2}"));
                }
            }
        }
    }
    if misses.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "flexor activations outside naito1998's mean ± SD: {}",
            misses.join("; ")
        )
        .into())
    }
}

/// `grinspan2023`'s normalised profile of one muscle at `percent` % MVC:
/// the modulus there above its value at rest over its rise to 30 % MVC,
/// mean of the two trials, with the first trial's SD over the same rise
/// (R35a section 1.3's rule).
fn grinspan_profile(
    table: &[HashMap<String, String>],
    name: &str,
    percent: f64,
) -> Result<(f64, f64), Box<dyn Error>> {
    let value = |trial: &str, at: f64| -> Result<(f64, f64), Box<dyn Error>> {
        let row = table
            .iter()
            .find(|row| {
                row.get("muscle").map(String::as_str) == Some(name)
                    && row.get("trial").map(String::as_str) == Some(trial)
                    && row
                        .get("percent_mvc")
                        .and_then(|p| p.parse::<f64>().ok())
                        .is_some_and(|p| (p - at).abs() < 1e-9)
            })
            .ok_or_else(|| format!("no grinspan2023 row {name} {trial} {at}"))?;
        Ok((
            number(row, "shear_modulus_mean_kPa")?,
            number(row, "shear_modulus_sd_kPa")?,
        ))
    };
    let mut profile = 0.0;
    let mut sd = 0.0;
    for trial in ["1", "2"] {
        let (rest, _) = value(trial, 0.0)?;
        let (top, _) = value(trial, 30.0)?;
        let (here, here_sd) = value(trial, percent)?;
        profile += 0.5 * (here - rest) / (top - rest);
        if trial == "1" {
            sd = here_sd / (top - rest);
        }
    }
    Ok((profile, sd))
}

#[test]
fn elbow_flexor_force_profiles_compared_with_grinspan_2023() -> TestResult {
    // R35a's test T3 (section 3.2). `grinspan2023`'s posture: shoulder and
    // elbow flexed 90°, forearm supinated, on a dynamometer. The model is
    // scaled to its 13 men (1.799 m, 84.7 kg). The dynamometer holds the
    // forearm and the hand (how is not stated; **judgement**: rotation held
    // by the attachment), so the muscles hold the elbow alone. The model's
    // MVC is its own maximal flexion moment there under `Protocol::Elbow`
    // (the Frey-Law and Holzbaur comparisons' rule). At x % of it, each
    // muscle's tendon force above its force at 0 %, over its rise to 30 %,
    // is compared with the modulus profile; biceps is the sum of its heads.
    // Pass: within the profile ± its SD at 10 and 15 % MVC for every muscle.
    let arm = scaled_atlas(1.799, 84.7)?;
    let q = naito_pose(&arm, SUPINE)?;
    let (mvc, _) = strength(&arm, ELBOW, &q, Protocol::Elbow)?;
    println!("model MVC in grinspan2023's posture: {mvc:.1} N·m");
    let tracked = vec![index(&arm, ELBOW)?];
    let forces = |percent: f64| -> Result<[f64; 3], Box<dyn Error>> {
        let command = hold(&arm, &q, &tracked, percent / 100.0 * mvc)?;
        let state = arm.model.pack(
            &q,
            &DVector::zeros(q.len()),
            &command.wanted_activations,
            &[],
        )?;
        let evaluation = arm.model.evaluate(&state, &command.wanted_activations)?;
        let pull = |name: &str| -> Result<f64, Box<dyn Error>> {
            Ok(evaluation.muscles[muscle(&arm, name)?].state.tendon_force)
        };
        Ok([
            pull("biceps_long")? + pull("biceps_short")?,
            pull("brachioradialis")?,
            pull("brachialis")?,
        ])
    };
    let rest = forces(0.0)?;
    let top = forces(30.0)?;
    let table = measurements(GRINSPAN)?;
    let mut misses = Vec::new();
    for percent in [5.0, 10.0, 15.0, 20.0, 25.0] {
        let here = forces(percent)?;
        for (slot, name) in ["biceps_brachii", "brachioradialis", "brachialis"]
            .iter()
            .enumerate()
        {
            let model = (here[slot] - rest[slot]) / (top[slot] - rest[slot]);
            let (measured, sd) = grinspan_profile(&table, name, percent)?;
            let z = (model - measured) / sd;
            let tested = percent == 10.0 || percent == 15.0;
            println!(
                "{percent:>4} % MVC {name}: model {model:.2} (force {:.1} N) | measured {measured:.2} ({sd:.2}) | z {z:+.2}{}",
                here[slot],
                if tested { "" } else { " (printed)" }
            );
            if tested && z.abs() > 1.0 {
                misses.push(format!("{name} at {percent} % MVC z {z:+.2}"));
            }
        }
    }
    if misses.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "force profiles outside grinspan2023's: {}",
            misses.join("; ")
        )
        .into())
    }
}

/// A cost `Σ wᵢ aᵢᵖ` over the muscles, for the survey's comparison of
/// sharing rules: its name, its power `p` and how each muscle's weight is
/// found from its peak force `F0` and active force fraction `f` (active
/// force at full activation over `F0`, at the pose's length).
struct Cost {
    name: &'static str,
    power: f64,
    weight: fn(f64, f64) -> f64,
}

const COSTS: [Cost; 6] = [
    Cost {
        name: "Σa² (the controller)",
        power: 2.0,
        weight: |_, _| 1.0,
    },
    Cost {
        name: "Σa³",
        power: 3.0,
        weight: |_, _| 1.0,
    },
    Cost {
        name: "Σa⁴ (towards min/max)",
        power: 4.0,
        weight: |_, _| 1.0,
    },
    Cost {
        name: "Σ stress² (F/PCSA)",
        power: 2.0,
        weight: |_, f| f * f,
    },
    Cost {
        name: "Σ stress³ (Crowninshield & Brand 1981)",
        power: 3.0,
        weight: |_, f| f * f * f,
    },
    Cost {
        name: "Σ force²",
        power: 2.0,
        weight: |peak, f| (peak * f).powi(2),
    },
];

/// The least `Σ wᵢ aᵢᵖ` with `capacity · a = needed` and `a ≥ 0` (the upper
/// limit of 1 is not imposed; the survey prints the largest activation).
/// At the optimum `aᵢ = (max(cᵢ·λ, 0) / (p wᵢ))^(1/(p−1))` for multipliers
/// `λ`, found by Newton's method on the joint equations with a halving
/// line search. Returns `None` if it does not converge.
fn least_cost(
    capacity: &DMatrix<f64>,
    needed: &DVector<f64>,
    power: f64,
    weights: &[f64],
) -> Option<DVector<f64>> {
    let (k, m) = capacity.shape();
    let exponent = 1.0 / (power - 1.0);
    let activations = |lambda: &DVector<f64>| {
        DVector::from_iterator(
            m,
            (0..m).map(|i| {
                let u = capacity.column(i).dot(lambda).max(0.0);
                (u / (power * weights[i])).powf(exponent)
            }),
        )
    };
    // Start from the power-2 answer with the same weights, every muscle on.
    let mut start = DMatrix::zeros(k, k);
    for (column, weight) in capacity.column_iter().zip(weights) {
        start += column * column.transpose() / (2.0 * weight);
    }
    let mut lambda = start.lu().solve(needed)?;
    let residual = |lambda: &DVector<f64>| capacity * activations(lambda) - needed;
    for _ in 0..500 {
        let r = residual(&lambda);
        if r.norm() <= 1e-10 * needed.norm().max(1.0) {
            return Some(activations(&lambda));
        }
        let mut jacobian = DMatrix::<f64>::identity(k, k) * 1e-14;
        for (column, weight) in capacity.column_iter().zip(weights) {
            let u = column.dot(&lambda);
            if u > 0.0 {
                let slope =
                    exponent * (u / (power * weight)).powf(exponent - 1.0) / (power * weight);
                jacobian += column * column.transpose() * slope;
            }
        }
        let step = jacobian.lu().solve(&r)?;
        let mut length = 1.0;
        let mut improved = false;
        for _ in 0..80 {
            let trial = &lambda - &step * length;
            if residual(&trial).norm() < r.norm() {
                lambda = trial;
                improved = true;
                break;
            }
            length *= 0.5;
        }
        if !improved {
            return None;
        }
    }
    None
}

/// What the controller reckons in a hold: each tracked coordinate's
/// capacity of each muscle (moment arm times its force at full activation
/// less at the floor), the joint forces needed of the active fibres, and
/// each muscle's peak force and active force fraction.
struct Reckoning {
    capacity: DMatrix<f64>,
    needed: DVector<f64>,
    peaks: Vec<f64>,
    fractions: Vec<f64>,
    command: Command,
}

fn reckon(
    arm: &Arm,
    q: &DVector<f64>,
    tracked: &[usize],
    moment: f64,
) -> Result<Reckoning, Box<dyn Error>> {
    let command = hold(arm, q, tracked, moment)?;
    let model = &arm.model;
    let count = model.muscles().len();
    let floor = tracking().minimum_activation;
    let evaluate = |activation: f64| -> Result<_, Box<dyn Error>> {
        let all = vec![activation; count];
        let state = model.pack(q, &DVector::zeros(q.len()), &all, &[])?;
        Ok(model.evaluate(&state, &all)?)
    };
    let (rest, full) = (evaluate(floor)?, evaluate(1.0)?);
    let k = tracked.len();
    let mut capacity = DMatrix::zeros(k, count);
    let mut passive = DVector::zeros(k);
    let mut peaks = Vec::with_capacity(count);
    let mut fractions = Vec::with_capacity(count);
    for (i, unit) in model.muscles().iter().enumerate() {
        let gain = full.muscles[i].state.tendon_force - rest.muscles[i].state.tendon_force;
        for (row, &coordinate) in tracked.iter().enumerate() {
            let lever = rest.muscles[i].moment_arms[coordinate];
            capacity[(row, i)] = lever * gain;
            passive[row] += lever * rest.muscles[i].state.tendon_force;
        }
        let peak = unit.parameters.max_isometric_force;
        peaks.push(peak);
        fractions.push((gain / ((1.0 - floor) * peak)).max(1e-9));
    }
    let needed = &command.wanted_joint_forces - passive;
    Ok(Reckoning {
        capacity,
        needed,
        peaks,
        fractions,
        command,
    })
}

/// The ratios BA/BL, BS/BL, BR/BL of four activations in [`FLEXORS`] order.
fn ratios(a: &[f64]) -> String {
    format!(
        "BA/BL {:.2} BS/BL {:.2} BR/BL {:.2}",
        a[2] / a[0],
        a[1] / a[0],
        a[3] / a[0]
    )
}

#[test]
#[ignore = "a printed survey (lane LS1's diagnosis): run with --ignored --nocapture"]
fn survey_what_sets_the_elbow_flexors_shares() -> TestResult {
    let arm = naito_arm()?;
    let elbow = index(&arm, ELBOW)?;
    let forearm = index(&arm, FOREARM)?;
    let table = measurements(NAITO)?;
    let flexors: Vec<usize> = FLEXORS
        .iter()
        .map(|name| muscle(&arm, name))
        .collect::<Result<_, _>>()?;
    let count = arm.model.muscles().len();

    // 1. The inputs, and where each comes from.
    println!("== 1. Each flexor's inputs (naito1998's posture, supine, 7.2 N·m) ==");
    let q = naito_pose(&arm, SUPINE)?;
    let found = reckon(&arm, &q, &naito_tracked(&arm, false)?, 7.2)?;
    let state = arm
        .model
        .pack(&q, &DVector::zeros(q.len()), &vec![1.0; count], &[])?;
    let full = arm.model.evaluate(&state, &vec![1.0; count])?;
    let total: f64 = flexors.iter().map(|&i| found.capacity[(0, i)]).sum();
    println!(
        "muscle: F0 N | l/L0 at full activation | active fraction | lever elbow, forearm mm \
         | elbow capacity N·m (share of the four) | activation"
    );
    for (&i, name) in flexors.iter().zip(FLEXORS) {
        println!(
            "  {name}: {:.0} | {:.3} | {:.3} | {:+.1}, {:+.1} | {:.1} ({:.0} %) | {:.3}",
            found.peaks[i],
            full.muscles[i].state.norm_fiber_length,
            found.fractions[i],
            1000.0 * full.muscles[i].moment_arms[elbow],
            1000.0 * full.muscles[i].moment_arms[forearm],
            found.capacity[(0, i)],
            100.0 * found.capacity[(0, i)] / total,
            found.command.wanted_activations[i],
        );
    }
    println!("provenance of each flexor's inputs (of: kind source):");
    for name in FLEXORS {
        let definition = arm
            .definition
            .muscles
            .iter()
            .find(|m| m.name == name)
            .ok_or("no muscle")?;
        let kinds: Vec<String> = definition
            .provenance
            .iter()
            .map(|p| format!("{}: {} {}", p.of, p.kind, p.source))
            .collect();
        println!("  {name}: {}", kinds.join("; "));
    }
    println!(
        "measured peak elbow moment arms (murray2002, 10 limbs, forearm neutral): \
         BR 77 (SD 7) mm at 108°, biceps 47 (4) at 88°, brachialis 26 (3) at 88°"
    );
    for name in FLEXORS {
        let (mut peak, mut at) = (0.0_f64, 0.0);
        for angle in (20..=120).step_by(2) {
            let qa = pose(&arm, &[(ELBOW, f64::from(angle)), (FOREARM, 0.0)])?;
            let lever = common::moment_arm(&arm, name, ELBOW, &qa)?;
            if lever > peak {
                (peak, at) = (lever, f64::from(angle));
            }
        }
        println!(
            "  model {name}: peak {:.1} mm at {at}° (forearm neutral, arm hanging)",
            1000.0 * peak
        );
    }

    // 2. Which joints the muscles must hold.
    println!("\n== 2. The forearm's rotation balanced (like for like) or held (as the curl) ==");
    for (label, angle) in [("supine", SUPINE), ("prone", PRONE)] {
        let q = naito_pose(&arm, angle)?;
        for held in [false, true] {
            let tracked = naito_tracked(&arm, held)?;
            for torque in [4.8, 7.2] {
                let a = flexor_activations(&arm, &hold(&arm, &q, &tracked, torque)?)?;
                println!(
                    "  {label} {torque} N·m, forearm {}: BL {:.3} BS {:.3} BA {:.3} BR {:.3} | {}",
                    if held { "held" } else { "balanced" },
                    a[0],
                    a[1],
                    a[2],
                    a[3],
                    ratios(&a)
                );
            }
        }
    }

    // 3. Posture: the forearm's angle and the elbow's.
    println!("\n== 3. Posture: the forearm's angle, and the elbow at 30, 60, 90° (7.2 N·m) ==");
    for (label, angle) in [
        ("supine", SUPINE),
        ("supine +15", SUPINE + 15.0),
        ("neutral", 0.0),
        ("prone -15", PRONE - 15.0),
        ("prone", PRONE),
    ] {
        let q = naito_pose(&arm, angle)?;
        let a = flexor_activations(&arm, &hold(&arm, &q, &naito_tracked(&arm, false)?, 7.2)?)?;
        println!(
            "  {label} ({angle:.1}°): {} BR/BA {:.2}",
            ratios(&a),
            a[3] / a[2]
        );
    }
    for (forearm_label, angle) in [("supine", SUPINE), ("prone", PRONE)] {
        for elbow_angle in [30.0, 60.0, 90.0] {
            let q = pose(
                &arm,
                &[
                    ("shoulder_flexion", 90.0),
                    (ELBOW, elbow_angle),
                    (FOREARM, angle),
                ],
            )?;
            let a = flexor_activations(&arm, &hold(&arm, &q, &naito_tracked(&arm, false)?, 7.2)?)?;
            let mut measured = [0.0; 4];
            for (slot, name) in measured.iter_mut().zip(FLEXORS) {
                let row = table
                    .iter()
                    .find(|row| {
                        row.get("quantity").map(String::as_str)
                            == Some("regression of EMG on torque")
                            && row.get("muscle").map(String::as_str) == Some(name)
                            && row.get("forearm").map(String::as_str) == Some(forearm_label)
                            && row
                                .get("elbow_angle_deg")
                                .and_then(|t| t.parse::<f64>().ok())
                                == Some(elbow_angle)
                    })
                    .ok_or("no regression")?;
                *slot =
                    number(row, "slope_percent_per_Nm")? * 7.2 + number(row, "intercept_percent")?;
            }
            println!(
                "  {forearm_label}, elbow {elbow_angle}°: model {} | naito1998 regressions {} \
                 (BL {:.1} BS {:.1} BA {:.1} BR {:.1} %Max)",
                ratios(&a),
                ratios(&measured),
                measured[0],
                measured[1],
                measured[2],
                measured[3]
            );
        }
    }

    // 4. The sharing rule, with the same capacities.
    println!("\n== 4. Other costs on the controller's capacities (naito1998, 7.2 N·m, forearm balanced) ==");
    for (label, angle) in [("supine", SUPINE), ("prone", PRONE)] {
        let q = naito_pose(&arm, angle)?;
        let found = reckon(&arm, &q, &naito_tracked(&arm, false)?, 7.2)?;
        let floor = tracking().minimum_activation;
        for cost in &COSTS {
            let weights: Vec<f64> = found
                .peaks
                .iter()
                .zip(&found.fractions)
                .map(|(&peak, &f)| (cost.weight)(peak, f))
                .collect();
            match least_cost(&found.capacity, &found.needed, cost.power, &weights) {
                Some(share) => {
                    let a: Vec<f64> = flexors
                        .iter()
                        .map(|&i| floor + (1.0 - floor) * share[i])
                        .collect();
                    let largest = share.iter().copied().fold(0.0_f64, f64::max);
                    println!(
                        "  {label} {}: BL {:.3} BS {:.3} BA {:.3} BR {:.3} | {} | largest {largest:.2}",
                        cost.name,
                        a[0],
                        a[1],
                        a[2],
                        a[3],
                        ratios(&a)
                    );
                }
                None => println!("  {label} {}: did not converge", cost.name),
            }
        }
        let controller = flexor_activations(&arm, &found.command)?;
        println!(
            "  {label} the controller itself: BL {:.3} BS {:.3} BA {:.3} BR {:.3}",
            controller[0], controller[1], controller[2], controller[3]
        );
    }

    // 4b. What the forearm's balance asks, and the levers it works through.
    println!("\n== 4b. The forearm's balance (naito1998's posture, 7.2 N·m) ==");
    let others = [
        "pronator_teres",
        "pronator_quadratus",
        "supinator",
        "extensor_carpi_radialis_longus",
    ];
    for (label, angle) in [("supine", SUPINE), ("prone", PRONE)] {
        let q = naito_pose(&arm, angle)?;
        let tracked = naito_tracked(&arm, false)?;
        let found = reckon(&arm, &q, &tracked, 7.2)?;
        let row = tracked
            .iter()
            .position(|&i| i == forearm)
            .ok_or("no forearm row")?;
        let passive = found.command.wanted_joint_forces[row] - found.needed[row];
        let mut words = Vec::new();
        for name in others {
            words.push(format!(
                "{name} {:.3}",
                found.command.wanted_activations[muscle(&arm, name)?]
            ));
        }
        println!(
            "  {label}: forearm wanted {:+.3} N·m (pronation +), relaxed muscles give {passive:+.3}, \
             the active fibres must give {:+.3}; {}",
            found.command.wanted_joint_forces[row],
            found.needed[row],
            words.join(", ")
        );
    }
    println!(
        "  forearm levers (mm, pronation +), elbow 90°, shoulder flexed 90°; \
         ettema1998 (3 embalmed limbs, mid-range only) at 30° pronation / neutral / 30° supination: \
         BL −8.0/−9.1/−7.7, BS −9.1/−8.5/−7.1, BR −7.3/−2.2/+2.1, PT +6.9/+8.5/+8.6, PQ +7.5/+7.9/+6.5"
    );
    for name in [
        "biceps_long",
        "biceps_short",
        "brachioradialis",
        "pronator_teres",
        "pronator_quadratus",
    ] {
        let mut levers = Vec::new();
        for angle in [SUPINE, -30.0, 0.0, 30.0, PRONE] {
            let q = naito_pose(&arm, angle)?;
            levers.push(format!(
                "{angle:+.0}° {:+.1}",
                1000.0 * common::moment_arm(&arm, name, FOREARM, &q)?
            ));
        }
        println!("  model {name}: {}", levers.join(", "));
    }
    // The prone hold with the relaxed muscles' moment about the forearm
    // cancelled, as if the relaxed forearm were in balance there: how much
    // of the silence of biceps and brachioradialis that moment causes.
    for (label, angle) in [
        ("prone", PRONE),
        ("prone -15", PRONE - 15.0),
        ("supine", SUPINE),
    ] {
        let q = naito_pose(&arm, angle)?;
        let tracked = naito_tracked(&arm, false)?;
        let found = reckon(&arm, &q, &tracked, 7.2)?;
        let row = tracked
            .iter()
            .position(|&i| i == forearm)
            .ok_or("no forearm row")?;
        let relaxed = found.command.wanted_joint_forces[row] - found.needed[row];
        let resting = vec![tracking().minimum_activation; count];
        let state = arm
            .model
            .pack(&q, &DVector::zeros(q.len()), &resting, &[])?;
        let at_rest = arm.model.evaluate(&state, &resting)?;
        let mut parts: Vec<(f64, &str, f64)> = arm
            .model
            .muscles()
            .iter()
            .zip(&at_rest.muscles)
            .map(|(unit, report)| {
                (
                    report.moment_arms[forearm] * report.state.tendon_force,
                    unit.name.as_str(),
                    report.state.norm_fiber_length,
                )
            })
            .collect();
        parts.sort_by(|a, b| a.0.abs().total_cmp(&b.0.abs()).reverse());
        let words: Vec<String> = parts
            .iter()
            .take(5)
            .map(|(moment, name, length)| format!("{name} {moment:+.3} (l {length:.2})"))
            .collect();
        println!(
            "  {label}: the largest relaxed forearm moments, N·m: {}",
            words.join(", ")
        );
        let a = flexor_activations(
            &arm,
            &hold_with(&arm, &q, &tracked, &[(elbow, 7.2), (forearm, relaxed)])?,
        )?;
        println!(
            "  {label}, the relaxed forearm moment ({relaxed:+.3} N·m) cancelled: \
             BL {:.3} BS {:.3} BA {:.3} BR {:.3} | {}",
            a[0],
            a[1],
            a[2],
            a[3],
            ratios(&a)
        );
    }
    let (mvc, _) = strength(&arm, ELBOW, &naito_pose(&arm, SUPINE)?, Protocol::Elbow)?;
    println!(
        "  the unscaled model's MVC in naito1998's posture, supine: {mvc:.1} N·m; \
         7.2 N·m is {:.1} % of it",
        100.0 * 7.2 / mvc
    );

    // 5. The curl's own hold, by the same controller.
    println!("\n== 5. The curl's end posture (atlas pose, elbow 110°, 2 kg welded at the grip) ==");
    let definition = common::variant::arm_definition()?.carrying("grip", 2.0)?;
    let curl = Arm::assemble(definition, Tendon::Rigid)?;
    let mut qc = curl.reference_pose();
    qc[index(&curl, ELBOW)?] = 110_f64.to_radians();
    for held in [true, false] {
        let mut names = vec![ELBOW];
        if !held {
            names.push(FOREARM);
        }
        names.extend(WRIST);
        let tracked: Vec<usize> = names
            .iter()
            .map(|n| index(&curl, n))
            .collect::<Result<_, _>>()?;
        let command = hold(&curl, &qc, &tracked, 0.0)?;
        let a = flexor_activations(&curl, &command)?;
        println!(
            "  forearm {}: elbow wanted {:.2} N·m; BL {:.3} BS {:.3} BA {:.3} BR {:.3} | {}",
            if held {
                "held (as the curl)"
            } else {
                "balanced"
            },
            command.wanted_joint_forces[0],
            a[0],
            a[1],
            a[2],
            a[3],
            ratios(&a)
        );
    }

    // 6. The committed tissue curl's last frame.
    println!("\n== 6. The committed tissue curl recording, last frame ==");
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../models/arm/recordings/elbow-curl.kenrun");
    let recording = biomech_arm::tissue_recording::Recording::from_bytes(&std::fs::read(path)?)?;
    let last = recording.frames.last().ok_or("an empty recording")?;
    println!(
        "  t {:.2} s, q {:?}",
        last.time,
        last.q.iter().map(|v| v.to_degrees()).collect::<Vec<_>>()
    );
    let mut by_name = HashMap::new();
    for (i, body) in recording.header.bodies.iter().enumerate() {
        let activation = last.activations.get(i).copied().unwrap_or(f64::NAN);
        let pull = last.pulls.get(i).copied().unwrap_or(f64::NAN);
        println!(
            "  {}: activation {activation:.3}, pull {pull:.1} N",
            body.name
        );
        by_name.insert(body.name.clone(), (activation, pull));
    }
    if let (Some(bl), Some(ba), Some(br)) = (
        by_name.get("biceps_long"),
        by_name.get("brachialis"),
        by_name.get("brachioradialis"),
    ) {
        println!(
            "  activation BA/BL {:.2} BR/BL {:.2}; pull BA/BL {:.2} BR/BL {:.2}",
            ba.0 / bl.0,
            br.0 / bl.0,
            ba.1 / bl.1,
            br.1 / bl.1
        );
    }
    Ok(())
}
