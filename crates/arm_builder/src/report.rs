//! Tables for the build report.

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

use biomech_arm::Arm;
use nalgebra::DVector;

use crate::muscles::Strength;
use crate::spec::Spec;
use crate::BuildError;

/// Steps each joint's range is divided into for the tables of fibre length.
const LENGTH_STEPS: usize = 6;

/// Elbow flexion moment arm of every muscle against elbow angle, with the
/// forearm at the given rotation and every other joint at zero.
pub fn elbow_moment_arms(arm: &Arm, pronation_deg: f64) -> Result<String, BuildError> {
    let (Some(elbow), Some(forearm)) = (
        arm.coordinate("elbow_flexion"),
        arm.coordinate("forearm_pronation"),
    ) else {
        return Ok(String::new());
    };
    let angles: Vec<f64> = (0..=13).map(|step| 10.0 * f64::from(step)).collect();
    let mut text = format!(
        "\n## Elbow flexion moment arms (mm), forearm pronation {pronation_deg:.0}°\n\nOther \
         joints at zero. Positive flexes the elbow.\n\n| muscle |"
    );
    for angle in &angles {
        let _ = write!(text, " {angle:.0}° |");
    }
    text.push_str(" peak (20–120°) | at |\n|---|");
    text.push_str(&"---|".repeat(angles.len() + 2));
    text.push('\n');
    let skeleton = arm.model.skeleton();
    for muscle in arm.model.muscles() {
        let mut row = format!("| {} |", muscle.name);
        let mut peak = (0.0_f64, 0.0);
        let mut crosses = false;
        for step in 0..=130 {
            let angle = f64::from(step);
            let mut q = DVector::zeros(arm.coordinates.len());
            q[elbow] = angle.to_radians();
            q[forearm] = pronation_deg.to_radians();
            // A pose the path cannot be found in (a point inside an
            // obstacle; own-mesh stage 3's variant) is written as such
            // rather than ending the report.
            let Ok(state) = muscle.path.state(skeleton, &q) else {
                if step % 10 == 0 {
                    row.push_str(" no path |");
                }
                continue;
            };
            let arm_mm = state.moment_arms[elbow] * 1e3;
            crosses |= arm_mm.abs() > 1e-6;
            if (20..=120).contains(&step) && arm_mm.abs() > peak.0.abs() {
                peak = (arm_mm, angle);
            }
            if step % 10 == 0 {
                let _ = write!(row, " {arm_mm:.1} |");
            }
        }
        if crosses {
            let _ = writeln!(text, "{row} {:.1} | {:.0}° |", peak.0, peak.1);
        }
    }
    Ok(text)
}

/// One table of moment arms: a coordinate swept with the others held.
pub struct Sweep<'a> {
    pub title: &'a str,
    /// What a positive moment arm does, and the posture.
    pub intro: &'a str,
    /// The coordinate the moment arms are about, which is also swept.
    pub coordinate: &'a str,
    pub angles_deg: &'a [f64],
    /// Other coordinates that are not zero, in degrees.
    pub held_deg: &'a [(&'a str, f64)],
}

/// The tables of moment arms about the shoulder's, the forearm's and the
/// wrist's coordinates.
pub const SWEEPS: &[Sweep] = &[
    Sweep {
        title: "Shoulder flexion moment arms (mm)",
        intro: "Other joints at zero. Positive raises the arm forward. The shoulder blade does \
                not move in this model, so the angle is of the humerus against the trunk.",
        coordinate: "shoulder_flexion",
        angles_deg: &[-40.0, -20.0, 0.0, 20.0, 40.0, 60.0, 80.0, 100.0, 120.0],
        held_deg: &[],
    },
    Sweep {
        title: "Shoulder abduction moment arms (mm)",
        intro: "Other joints at zero. Positive raises the arm sideways.",
        coordinate: "shoulder_abduction",
        angles_deg: &[0.0, 15.0, 30.0, 45.0, 60.0, 75.0, 90.0, 105.0, 120.0],
        held_deg: &[],
    },
    Sweep {
        title: "Shoulder rotation moment arms (mm), arm at the side, elbow flexed 90°",
        intro: "Other joints at zero. Positive turns the arm inward.",
        coordinate: "shoulder_rotation",
        angles_deg: &[-80.0, -60.0, -40.0, -20.0, 0.0, 20.0, 40.0, 55.0],
        held_deg: &[("elbow_flexion", 90.0)],
    },
    Sweep {
        title: "Forearm rotation moment arms (mm), elbow flexed 90°",
        intro: "Other joints at zero. Positive pronates the forearm; zero is the thumb-up \
                position.",
        coordinate: "forearm_pronation",
        angles_deg: &[-80.0, -60.0, -40.0, -20.0, 0.0, 20.0, 40.0, 60.0, 75.0],
        held_deg: &[("elbow_flexion", 90.0)],
    },
    Sweep {
        title: "Wrist flexion moment arms (mm), elbow flexed 90°, forearm in neutral rotation",
        intro: "Other joints at zero. Positive flexes the wrist.",
        coordinate: "wrist_flexion",
        angles_deg: &[-70.0, -50.0, -30.0, -10.0, 0.0, 10.0, 30.0, 50.0, 70.0],
        held_deg: &[("elbow_flexion", 90.0)],
    },
    Sweep {
        title: "Wrist deviation moment arms (mm), elbow flexed 90°, forearm in neutral rotation",
        intro: "Other joints at zero. Positive turns the hand towards the little finger (ulnar \
                deviation).",
        coordinate: "wrist_deviation",
        angles_deg: &[-18.0, -10.0, 0.0, 10.0, 20.0, 28.0],
        held_deg: &[("elbow_flexion", 90.0)],
    },
];

/// Moment arm of every muscle about the swept coordinate, at each angle and
/// averaged over them.
pub fn moment_arms(arm: &Arm, sweep: &Sweep) -> Result<String, BuildError> {
    let index = |name: &str| {
        arm.coordinate(name)
            .ok_or_else(|| BuildError::Spec(format!("unknown coordinate `{name}` in a table")))
    };
    let about = index(sweep.coordinate)?;
    let mut base = DVector::zeros(arm.coordinates.len());
    for (name, degrees) in sweep.held_deg {
        base[index(name)?] = degrees.to_radians();
    }
    let mut text = format!("\n## {}\n\n{}\n\n| muscle |", sweep.title, sweep.intro);
    for angle in sweep.angles_deg {
        let _ = write!(text, " {angle:.0}° |");
    }
    text.push_str(" mean |\n|---|");
    text.push_str(&"---|".repeat(sweep.angles_deg.len() + 1));
    text.push('\n');
    for muscle in arm.model.muscles() {
        let mut row = format!("| {} |", muscle.name);
        let (mut sum, mut largest) = (0.0, 0.0_f64);
        for angle in sweep.angles_deg {
            let mut q = base.clone();
            q[about] = angle.to_radians();
            let Ok(state) = muscle.path.state(arm.model.skeleton(), &q) else {
                row.push_str(" no path |");
                largest = largest.max(1.0);
                continue;
            };
            let arm_mm = state.moment_arms[about] * 1e3;
            sum += arm_mm;
            largest = largest.max(arm_mm.abs());
            let _ = write!(row, " {arm_mm:.1} |");
        }
        if largest > 0.05 {
            let _ = writeln!(text, "{row} {:.1} |", sum / sweep.angles_deg.len() as f64);
        }
    }
    Ok(text)
}

/// Splits one line of comma-separated values, honouring double quotes.
fn fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    let mut characters = line.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '"' if quoted && characters.peek() == Some(&'"') => {
                characters.next();
                if let Some(last) = out.last_mut() {
                    last.push('"');
                }
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(String::new()),
            other => {
                if let Some(last) = out.last_mut() {
                    last.push(other);
                }
            }
        }
    }
    out
}

/// The rows of a table of published measurements, each as column → value.
pub(crate) fn table(path: &Path) -> Result<Vec<HashMap<String, String>>, BuildError> {
    let text = std::fs::read_to_string(path).map_err(|source| BuildError::Read {
        path: path.to_path_buf(),
        source,
    })?;
    let mut lines = text.lines();
    let header = fields(lines.next().unwrap_or_default());
    Ok(lines
        .filter(|line| !line.trim().is_empty())
        .map(|line| header.iter().cloned().zip(fields(line)).collect())
        .collect())
}

/// The number in `column` of the row whose `key` column equals `value`.
pub(crate) fn lookup(
    rows: &[HashMap<String, String>],
    key: &str,
    value: &str,
    column: &str,
) -> Option<f64> {
    rows.iter()
        .find(|row| row.get(key).map(String::as_str) == Some(value))
        .and_then(|row| row.get(column))
        .and_then(|text| text.trim().parse().ok())
}

/// Each muscle's volume, cross-section and peak force, and the same summed
/// over the muscles that share a row of the published tables, beside the
/// published values.
pub fn strength(
    strengths: &[Strength],
    spec: &Spec,
    measurements: &Path,
) -> Result<String, BuildError> {
    let tension = spec.specific_tension.pa;
    let mut text = format!(
        "\n## Muscle strength\n\nPeak force is the specific tension, {} N/cm² (source `{}`), \
         times the muscle's cross-section: the volume enclosed by its atlas surface (times its \
         size factor where `spec.toml` gives one, tissue round 14) divided by its optimal fibre \
         length. {}\n\n| muscle | atlas surface | volume (cm³) | optimal fibre \
         length (cm) | cross-section (cm²) | peak force (N) |\n|---|---|---|---|---|---|\n",
        (tension * 1e-3).round() / 10.0,
        spec.specific_tension.source,
        spec.specific_tension.note
    );
    for found in strengths {
        let _ = match &found.surface {
            Some((file, volume)) => writeln!(
                text,
                "| {} | {file}{} | {:.1} | {:.1} | {:.2} | {:.1} |",
                found.name,
                if found.size_factor == 1.0 {
                    String::new()
                } else {
                    format!(" × {:.4}", found.size_factor)
                },
                volume * 1e6,
                found.optimal_fibre_length * 1e2,
                volume / found.optimal_fibre_length * 1e4,
                found.peak_force
            ),
            // No atlas surface, but a volume stated in the specification.
            None if found.stated_volume.is_some() => writeln!(
                text,
                "| {} | none | {:.1} (stated) | {:.1} | {:.2} | {:.1} |",
                found.name,
                found.stated_volume.unwrap_or_default() * 1e6,
                found.optimal_fibre_length * 1e2,
                found.stated_volume.unwrap_or_default() / found.optimal_fibre_length * 1e4,
                found.peak_force
            ),
            // No atlas surface: the peak force is the source's.
            None => writeln!(
                text,
                "| {} | none | — | {:.1} | — | {:.1} (its source's) |",
                found.name,
                found.optimal_fibre_length * 1e2,
                found.peak_force
            ),
        };
    }

    let volumes = table(&measurements.join("b_holzbaur2007vol_table2_muscle_volumes_pcsa.csv"))?;
    let forces = table(&measurements.join("b_holzbaur2005_table1_muscle_parameters.csv"))?;
    // Muscles that share a row of the volume table, in the order first met.
    let mut order: Vec<&str> = Vec::new();
    let mut groups: BTreeMap<&str, Vec<&Strength>> = BTreeMap::new();
    for found in strengths {
        if let Some(row) = found.published_volume.as_deref() {
            if !order.contains(&row) {
                order.push(row);
            }
            groups.entry(row).or_default().push(found);
        }
    }
    text.push_str(
        "\nThe same, summed over the atlas surfaces that make up one muscle of the published \
         tables. Measured volumes are the mean and standard deviation of ten young adults, five \
         of them women, from magnetic resonance images (source `holzbaur2007vol`, Table 2); the \
         published model's peak forces are those of a 50th-percentile man with a specific \
         tension of 140 N/cm² at the shoulder and elbow and 45 N/cm² in the forearm and hand \
         (source `holzbaur2005`, Table 1).\n\n| muscle | atlas surfaces | volume (cm³; the atlas's times any size factor) | \
         measured volume (cm³) | model peak force (N) | published model's peak force (N) \
         |\n|---|---|---|---|---|---|\n",
    );
    for row in order {
        let members = groups.get(row).cloned().unwrap_or_default();
        let volume: f64 = members
            .iter()
            .filter_map(|found| found.surface.as_ref())
            .map(|(_, volume)| volume)
            .sum();
        let force: f64 = members.iter().map(|found| found.peak_force).sum();
        let mut compartments: Vec<&str> = members
            .iter()
            .flat_map(|found| found.published_force.iter().map(String::as_str))
            .collect();
        compartments.sort_unstable();
        compartments.dedup();
        let published: Option<f64> = compartments
            .iter()
            .map(|name| lookup(&forces, "abbreviation", name, "peak_force_N"))
            .sum();
        let measured = lookup(&volumes, "abbreviation", row, "volume_mean_m3").zip(lookup(
            &volumes,
            "abbreviation",
            row,
            "volume_sd_m3",
        ));
        let _ = writeln!(
            text,
            "| {row} | {} | {} | {} | {:.1} | {} |",
            members
                .iter()
                .map(|found| found.name.as_str())
                .collect::<Vec<_>>()
                .join(", "),
            if volume > 0.0 {
                format!("{:.1}", volume * 1e6)
            } else {
                "—".to_string()
            },
            measured.map_or("—".to_string(), |(mean, sd)| format!(
                "{:.1} ({:.1})",
                mean * 1e6,
                sd * 1e6
            )),
            force,
            published.map_or("—".to_string(), |sum| format!(
                "{sum:.1} ({})",
                compartments.join(" + ")
            )),
        );
    }
    Ok(text)
}

/// The joints a muscle's path depends on: the coordinates of the bodies
/// between the most proximal and the most distal body it touches.
pub(crate) fn crossed(arm: &Arm, muscle: usize) -> Vec<usize> {
    let definition = &arm.definition.muscles[muscle];
    let rank = |body: &str| arm.definition.bodies.iter().position(|b| b.name == body);
    let ranks: Vec<usize> = definition
        .points
        .iter()
        .map(|point| point.body.as_str())
        .chain(definition.wraps.iter().map(|wrap| wrap.body.as_str()))
        .filter_map(rank)
        .collect();
    let (Some(&low), Some(&high)) = (ranks.iter().min(), ranks.iter().max()) else {
        return Vec::new();
    };
    arm.definition
        .bodies
        .iter()
        .enumerate()
        .filter(|(index, _)| *index > low && *index <= high)
        .flat_map(|(_, body)| body.joints.iter())
        .filter_map(|joint| arm.coordinate(&joint.coordinate))
        .collect()
}

/// Poses on a grid over the ranges of `coordinates`, the others at zero.
pub(crate) fn grid(arm: &Arm, coordinates: &[usize], steps: usize) -> Vec<DVector<f64>> {
    let mut poses = vec![DVector::zeros(arm.coordinates.len())];
    for &coordinate in coordinates {
        let [low, high] = arm.coordinates[coordinate].range;
        poses = poses
            .iter()
            .flat_map(|pose| {
                (0..=steps).map(move |step| {
                    let mut next = pose.clone();
                    next[coordinate] = low + (high - low) * step as f64 / steps as f64;
                    next
                })
            })
            .collect();
    }
    poses
}

/// A pose in words: the crossed coordinates and their angles.
pub(crate) fn describe(arm: &Arm, coordinates: &[usize], q: &DVector<f64>) -> String {
    coordinates
        .iter()
        .map(|&c| format!("{} {:.0}°", arm.coordinates[c].name, q[c].to_degrees()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The shortest and longest each muscle's fibres get over the ranges of the
/// joints it crosses, as fractions of optimal length, with tendons at slack
/// length.
pub fn fibre_lengths(arm: &Arm) -> Result<String, BuildError> {
    let mut text = format!(
        "\n## Fibre lengths over the ranges of motion\n\nFibre length divided by optimal fibre \
         length with the tendon at its slack length, at its least and greatest over a grid of \
         {} values of each joint the muscle crosses (other joints at zero). A length marked * \
         is outside 0.4 to 1.7.\n\n| muscle | shortest | at | longest | at \
         |\n|---|---|---|---|---|\n",
        LENGTH_STEPS + 1
    );
    for (index, muscle) in arm.model.muscles().iter().enumerate() {
        let coordinates = crossed(arm, index);
        let p = &muscle.parameters;
        let width = p.optimal_fiber_length * p.pennation_at_optimal.sin();
        let (mut shortest, mut longest) = ((f64::INFINITY, None), (f64::NEG_INFINITY, None));
        for q in grid(arm, &coordinates, LENGTH_STEPS) {
            let Ok(state) = muscle.path.state(arm.model.skeleton(), &q) else {
                continue;
            };
            let length = state.length;
            // A path shorter than the tendon leaves the fibres slack; show
            // that as a length below what pennation allows.
            let along = length - p.tendon_slack_length;
            let norm = if along > 0.0 {
                along.hypot(width) / p.optimal_fiber_length
            } else {
                along / p.optimal_fiber_length
            };
            if norm < shortest.0 {
                shortest = (norm, Some(q.clone()));
            }
            if norm > longest.0 {
                longest = (norm, Some(q));
            }
        }
        let show = |(norm, q): &(f64, Option<DVector<f64>>)| {
            format!(
                "{norm:.2}{} | {}",
                if (0.4..=1.7).contains(norm) { "" } else { "*" },
                q.as_ref()
                    .map_or(String::new(), |q| describe(arm, &coordinates, q))
            )
        };
        let _ = writeln!(
            text,
            "| {} | {} | {} |",
            muscle.name,
            show(&shortest),
            show(&longest)
        );
    }
    Ok(text)
}
