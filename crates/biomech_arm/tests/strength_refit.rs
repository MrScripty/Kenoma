//! Every strength comparison of the line model at once (muscle refit
//! round): each study's measured moments against the model's, under the
//! activation rule matched to that study (`biomech_arm::strength`), and the
//! one specific tension that fits them all.
//!
//! `ARM_JSON=<path>` evaluates another arm definition (an earlier build);
//! `STRENGTH_RULE=full` evaluates the rule before this round (every agonist
//! fully active, every antagonist at rest). The test prints each
//! comparison's z-score (model less measured, over the measured SD).

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::grasp::GRASP;
use biomech_arm::strength::{fitted_factor, relaxed_moment, Protocol, SeoGrip};
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::{measurements, number, pose, row, strength_as, TestResult};

/// One comparison: the study's registry id, what was compared, the model's
/// moment (N·m; N for grip), the measured mean and SD, and whether it
/// enters the fit.
#[derive(Clone, Debug)]
struct Point {
    study: String,
    what: String,
    model: f64,
    mean: f64,
    sd: f64,
    fitted: bool,
}

impl Point {
    fn z(&self) -> f64 {
        (self.model - self.mean) / self.sd
    }
}

/// The definition to evaluate: `ARM_JSON`'s file, or the committed one.
fn definition() -> Result<ArmDefinition, Box<dyn Error>> {
    Ok(match std::env::var("ARM_JSON") {
        Ok(path) => serde_json::from_str(&std::fs::read_to_string(path)?)?,
        Err(_) => serde_json::from_str(ATLAS_ARM_JSON)?,
    })
}

/// The rule for a study: its own, or the rule before this round.
fn rule(protocol: Protocol) -> Protocol {
    match std::env::var("STRENGTH_RULE").as_deref() {
        Ok("full") => Protocol::Full,
        _ => protocol,
    }
}

fn assemble(definition: ArmDefinition) -> Result<Arm, Box<dyn Error>> {
    Ok(Arm::assemble(definition, Tendon::Rigid)?)
}

/// The SD of a list.
fn spread(values: &[f64]) -> f64 {
    let mean = values.iter().sum::<f64>() / values.len() as f64;
    (values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (values.len() - 1) as f64).sqrt()
}

/// Every comparison, evaluated on `definition`.
fn comparisons(definition: &ArmDefinition) -> Result<Vec<Point>, Box<dyn Error>> {
    let mut points = Vec::new();
    // freylaw2012: 30 men, 1.801 m, 81.5 kg; shoulder flexed about 25°,
    // forearm supinated; five angles each way.
    let subjects = measurements("c_freylaw2012_table1_subjects.csv")?;
    let men = row(&subjects, "group", "men")?;
    let frey = assemble(definition.clone().scaled(
        number(men, "height_mean_m")?,
        number(men, "body_mass_mean_kg")?,
    )?)?;
    for found in measurements("c_freylaw2012_table4_5_elbow_torque_angle_velocity.csv")?
        .iter()
        .filter(|row| {
            row.get("contraction").map(String::as_str) == Some("isometric")
                && row.get("sex").map(String::as_str) == Some("male")
        })
    {
        let direction = found.get("direction").cloned().unwrap_or_default();
        let angle = number(found, "elbow_angle_rad")?.to_degrees();
        let q = pose(
            &frey,
            &[
                ("shoulder_flexion", 25.0),
                ("elbow_flexion", angle),
                ("forearm_pronation", -75.0),
            ],
        )?;
        // Frey-Law subtracted each angle's relaxed torque from the peaks, so
        // the model's relaxed muscles' moment is subtracted too (passive
        // round M2; `elbow_strength_compared_with_frey_law_2012`).
        let (flexion, extension) = strength_as(&frey, "elbow_flexion", &q, rule(Protocol::Elbow))?;
        let relaxed = relaxed_moment(&frey, "elbow_flexion", &q)?;
        let (flexion, extension) = (flexion - relaxed, extension + relaxed);
        points.push(Point {
            study: "freylaw2012".into(),
            what: format!("elbow {direction} at {angle:.0}°"),
            model: if direction == "flexion" {
                flexion
            } else {
                extension
            },
            mean: number(found, "peak_torque_mean_Nm")?,
            sd: number(found, "peak_torque_sd_Nm")?,
            fitted: true,
        });
    }
    // holzbaur2007mom: five men, each with his size; the SD of each action
    // is the five men's.
    let table = measurements("c_holzbaur2007mom_table1_max_isometric_moments.csv")?;
    let men: Vec<_> = table
        .iter()
        .filter(|row| {
            row.get("sex").map(String::as_str) == Some("male")
                && row.get("statistic").map(String::as_str) == Some("individual")
        })
        .collect();
    let actions = [
        "shoulder_abduction",
        "shoulder_adduction",
        "elbow_flexion",
        "elbow_extension",
        "wrist_flexion",
        "wrist_extension",
    ];
    let mut sds = Vec::new();
    for action in actions {
        let values = men
            .iter()
            .map(|man| number(man, &format!("{action}_moment_Nm")))
            .collect::<Result<Vec<_>, _>>()?;
        sds.push(spread(&values));
    }
    for man in &men {
        let arm = assemble(
            definition
                .clone()
                .scaled(number(man, "height_m")?, number(man, "body_mass_kg")?)?,
        )?;
        let shoulder = pose(&arm, &[("shoulder_abduction", 60.0)])?;
        let (abduction, adduction) = strength_as(
            &arm,
            "shoulder_abduction",
            &shoulder,
            rule(Protocol::Shoulder),
        )?;
        let elbow = pose(
            &arm,
            &[("elbow_flexion", 90.0), ("forearm_pronation", -75.0)],
        )?;
        let (flexion, extension) =
            strength_as(&arm, "elbow_flexion", &elbow, rule(Protocol::Elbow))?;
        let wrist = pose(
            &arm,
            &[("elbow_flexion", 90.0), ("forearm_pronation", 70.0)],
        )?;
        let (wrist_flexion, wrist_extension) =
            strength_as(&arm, "wrist_flexion", &wrist, rule(Protocol::HandleGripped))?;
        let subject = man.get("subject").cloned().unwrap_or_default();
        for (k, model) in [
            abduction,
            adduction,
            flexion,
            extension,
            wrist_flexion,
            wrist_extension,
        ]
        .into_iter()
        .enumerate()
        {
            points.push(Point {
                study: "holzbaur2007mom".into(),
                what: format!("{} {subject}", actions[k]),
                model,
                mean: number(man, &format!("{}_moment_Nm", actions[k]))?,
                sd: sds[k],
                fitted: true,
            });
        }
    }
    // delp1996: ten men of unrecorded size, the unscaled model; the peak
    // over the range each way.
    let atlas = assemble(definition.clone())?;
    let delp = measurements("c_delp1996_wrist_isometric_moments.csv")?;
    let peak = |group: &str| -> Result<(f64, f64), Box<dyn Error>> {
        let found = delp
            .iter()
            .find(|row| {
                row.get("quantity")
                    .is_some_and(|q| q.starts_with("peak maximum isometric moment"))
                    && row.get("muscle_group").map(String::as_str) == Some(group)
            })
            .ok_or_else(|| format!("no peak moment for {group}"))?;
        Ok((
            number(found, "moment_mean_Nm")?,
            number(found, "moment_sd_Nm")?,
        ))
    };
    for (coordinate, held, protocol, groups) in [
        (
            "wrist_flexion",
            "wrist_deviation",
            Protocol::Delp1996FlexionExtension,
            ["wrist flexors", "wrist extensors"],
        ),
        (
            "wrist_deviation",
            "wrist_flexion",
            Protocol::Delp1996Deviation,
            ["ulnar deviators", "radial deviators"],
        ),
    ] {
        let index = atlas.coordinate(coordinate).ok_or("no coordinate")?;
        let [low, high] = atlas.coordinates[index].range.map(f64::to_degrees);
        let (mut positive, mut negative) = ((0.0_f64, 0.0), (0.0_f64, 0.0));
        let mut angle = (low / 5.0).ceil() * 5.0;
        while angle <= high {
            let q = pose(
                &atlas,
                &[("elbow_flexion", 90.0), (coordinate, angle), (held, 0.0)],
            )?;
            let (p, n) = strength_as(&atlas, coordinate, &q, rule(protocol))?;
            if p > positive.0 {
                positive = (p, angle);
            }
            if n > negative.0 {
                negative = (n, angle);
            }
            angle += 5.0;
        }
        for ((model, at), group) in [positive, negative].into_iter().zip(groups) {
            let (mean, sd) = peak(group)?;
            points.push(Point {
                study: "delp1996".into(),
                what: format!("{group} peak (model at {at:.0}°)"),
                model,
                mean,
                sd,
                fitted: true,
            });
        }
    }
    // The other isometric wrist studies of men, each in its posture
    // (as `wrist_strength_compared_with_every_isometric_study_of_men`).
    let forearm = |text: &str| -> f64 {
        if text.contains("semi-prone") {
            35.0
        } else if text.contains("prona") {
            70.0
        } else if text.contains("supina") {
            -75.0
        } else {
            0.0
        }
    };
    for (file, study, protocol) in [
        (
            "c_yoshii2015_text_wrist_torque_by_forearm_rotation.csv",
            "yoshii2015",
            Protocol::HandleGripped,
        ),
        (
            "c_seo2008_wrist_strength_by_sex_and_grip.csv",
            "seo2008",
            Protocol::Seo2008(SeoGrip::Preferred),
        ),
        (
            "c_ikeda2025_text_wrist_maximum_torque.csv",
            "ikeda2025",
            Protocol::HandleGripped,
        ),
        (
            "c_napper2023_tables3_6_ladelfa_plewa_wrist_strength.csv",
            "napper2023",
            Protocol::HandleGripped,
        ),
    ] {
        for found in measurements(file)?.iter().filter(|row| {
            row.get("sex").map(String::as_str) == Some("male")
                && row.get("contraction").map(String::as_str) == Some("isometric")
        }) {
            let text = |column: &str| found.get(column).cloned().unwrap_or_default();
            let wrist = number(found, "wrist_angle_deg").unwrap_or(0.0);
            let elbow = number(found, "elbow_flexion_deg").unwrap_or(90.0);
            let direction = text("direction");
            let deviation = direction.contains("deviation");
            let (coordinate, protocol) = if deviation {
                ("wrist_deviation", Protocol::Delp1996Deviation)
            } else {
                ("wrist_flexion", protocol)
            };
            let q = pose(
                &atlas,
                &[
                    ("elbow_flexion", elbow),
                    ("forearm_pronation", forearm(&text("forearm"))),
                    (coordinate, wrist),
                ],
            )?;
            let (positive, negative) = strength_as(&atlas, coordinate, &q, rule(protocol))?;
            let name = if study == "napper2023" {
                text("study")
            } else {
                study.to_string()
            };
            let plewa = name == "plewa2016";
            points.push(Point {
                study: name,
                what: format!("{direction} ({})", text("forearm")),
                model: match direction.as_str() {
                    "flexion" | "ulnar deviation" => positive,
                    _ => negative,
                },
                mean: number(found, "moment_mean_Nm")?,
                sd: number(found, "moment_sd_Nm")?,
                // plewa2016's flexion and extension are a third to a half of
                // every other study's, for a posture not stated: shown, not
                // fitted (as in atlas_forearm.rs).
                fitted: !plewa || deviation,
            });
        }
    }
    for found in measurements("c_decostre2015_table1_wrist_torque_by_age_sex.csv")?
        .iter()
        .filter(|row| {
            row.get("age_band_yr").map(String::as_str) == Some("20-29")
                && row.get("sex").map(String::as_str) == Some("male")
                && row.get("side").map(String::as_str) == Some("right")
        })
    {
        let arm = assemble(definition.clone().scaled(
            number(found, "height_mean_m")?,
            number(found, "body_mass_mean_kg")?,
        )?)?;
        let q = pose(
            &arm,
            &[
                ("elbow_flexion", 60.0),
                ("shoulder_abduction", 30.0),
                ("shoulder_flexion", 30.0),
            ],
        )?;
        let (flexion, extension) =
            strength_as(&arm, "wrist_flexion", &q, rule(Protocol::Decostre2015))?;
        let direction = found.get("direction").cloned().unwrap_or_default();
        points.push(Point {
            study: "decostre2015".into(),
            what: format!("{direction} (men of 20-29, right)"),
            model: if direction == "flexion" {
                flexion
            } else {
                extension
            },
            mean: number(found, "wrist_torque_mean_Nm")?,
            sd: number(found, "wrist_torque_sd_Nm")?,
            fitted: true,
        });
    }
    // Grip: O'Driscoll et al. 1992 as quoted by mcfarland2023, 402.1 (SD
    // 131.4) N with the wrist where the men chose it; the model's strongest
    // over the wrist's range (as grip_strength_compared_with_measurements).
    let grasping = assemble(definition.clone().with_grasp()?)?;
    let grasp = grasping.definition.grasp.as_ref().ok_or("no grasp")?;
    let axis = nalgebra::Vector3::from(grasp.joint.axis);
    let normal = nalgebra::Vector3::from(grasp.handle.normal);
    let contact = nalgebra::Vector3::from(grasp.handle.centre) + normal * grasp.handle.radius;
    let lever = (contact - nalgebra::Vector3::from(grasp.joint_centre))
        .cross(&normal)
        .dot(&axis)
        .abs();
    let mut strongest = 0.0_f64;
    for step in -8..=6 {
        let mut q = pose(
            &grasping,
            &[
                ("elbow_flexion", 90.0),
                ("wrist_flexion", 10.0 * f64::from(step)),
            ],
        )?;
        q[grasping.coordinate(GRASP).ok_or("no grasp")?] = grasp.handle.closure;
        let (closing, _) = strength_as(&grasping, GRASP, &q, rule(Protocol::Grip))?;
        strongest = strongest.max(closing / lever);
    }
    points.push(Point {
        study: "mcfarland2023".into(),
        what: "grip force, strongest wrist angle (N)".into(),
        model: strongest,
        mean: 402.1,
        sd: 131.4,
        fitted: true,
    });
    Ok(points)
}

/// The fitted factor on the present specific tension and its standard
/// error: least squares on the z-scores, each study's points weighted so
/// that every study counts once (`by_study`), or every point once.
fn fit(points: &[Point], by_study: bool) -> (f64, f64) {
    let fitted: Vec<&Point> = points.iter().filter(|p| p.fitted).collect();
    let count = |study: &str| fitted.iter().filter(|p| p.study == study).count() as f64;
    let weight = |p: &Point| {
        let share = if by_study { 1.0 / count(&p.study) } else { 1.0 };
        share / (p.sd * p.sd)
    };
    let weighted: Vec<(f64, f64, f64)> = fitted
        .iter()
        .map(|p| (p.model, p.mean, weight(p)))
        .collect();
    // The least-squares factor (proved: `Kenoma.Strength.fitted_factor_is_least_squares`).
    let factor = fitted_factor(&weighted).unwrap_or(f64::NAN);
    let square: f64 = weighted.iter().map(|(m, _, w)| w * m * m).sum();
    let residual: f64 = fitted
        .iter()
        .map(|p| weight(p) * (factor * p.model - p.mean).powi(2))
        .sum();
    // Degrees of freedom: the studies (by study) or the points, less one.
    let mut studies: Vec<&str> = fitted.iter().map(|p| p.study.as_str()).collect();
    studies.sort_unstable();
    studies.dedup();
    let freedom = if by_study {
        studies.len()
    } else {
        fitted.len()
    } as f64
        - 1.0;
    (factor, (residual / freedom / square).sqrt())
}

#[test]
fn the_specific_tension_is_the_best_fit_to_every_strength_study() -> TestResult {
    let points = comparisons(&definition()?)?;
    println!("study | comparison | model | measured mean (SD) | z");
    for p in &points {
        println!(
            "{} | {} | {:.1} | {:.1} ({:.1}) | {:+.2}{}",
            p.study,
            p.what,
            p.model,
            p.mean,
            p.sd,
            p.z(),
            if p.fitted { "" } else { " (not fitted)" }
        );
    }
    let (factor, error) = fit(&points, true);
    let (each, each_error) = fit(&points, false);
    let holzbaur: Vec<Point> = points
        .iter()
        .filter(|p| p.study == "holzbaur2007mom")
        .cloned()
        .collect();
    let (alone, alone_error) = fit(&holzbaur, false);
    println!(
        "factor on the present specific tension: every study once {factor:.4} (SE {error:.4}); \
         every point once {each:.4} (SE {each_error:.4}); holzbaur2007mom alone {alone:.4} (SE \
         {alone_error:.4})"
    );
    for (name, f) in [("present", 1.0), ("fitted", factor)] {
        let fitted: Vec<f64> = points
            .iter()
            .filter(|p| p.fitted)
            .map(|p| (f * p.model - p.mean) / p.sd)
            .collect();
        let rms = (fitted.iter().map(|z| z * z).sum::<f64>() / fitted.len() as f64).sqrt();
        println!(
            "{name}: root-mean-square z {rms:.2} over {} comparisons",
            fitted.len()
        );
    }
    // The specification's value is the fit (muscle refit round): within one
    // standard error of it.
    assert!(error > 0.005, "standard error {error}");
    assert!(
        (factor - 1.0).abs() < error,
        "factor {factor:.4}, standard error {error:.4}"
    );
    Ok(())
}
