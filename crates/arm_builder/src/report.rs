//! Tables for the build report.

use std::fmt::Write as _;

use biomech_arm::Arm;
use nalgebra::DVector;

use crate::BuildError;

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
            let state = muscle
                .path
                .state(skeleton, &q)
                .map_err(|error| BuildError::Spec(format!("muscle `{}`: {error}", muscle.name)))?;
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
