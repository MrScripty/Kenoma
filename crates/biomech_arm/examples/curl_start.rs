//! Own-mesh stage 5: what the weight-curl lab's too-fast move asks of the
//! elbow at its start, read from any arm definition (the committed one or a
//! variant's), so that the shortfall the lab prints can be split into its
//! parts.
//!
//! ```text
//! cargo run --profile measure -p biomech_arm --example curl_start -- \
//!     <arm.json> [kilograms] [seconds] [time]
//! ```
//!
//! The lab's run: the arm in its reference pose with only the elbow free,
//! the weight (default 8.5 kg) carried at the `grip` landmark, the elbow
//! moved from 20° to 110° by a minimum-jerk path in `seconds` (default
//! 0.5). Prints at `time` (default 0.02 s, where the lab stops) the
//! elbow's inertia with the weight, the minimum-jerk acceleration, the
//! moment gravity asks for, the relaxed muscles' moment and the flexors'
//! isometric strength with every flexor fully active ([`Protocol::Full`]:
//! the lab's controller stops at 0.96), all about elbow flexion. The lab's
//! controller also corrects its tracking error and its muscles shorten, so
//! its shortfall is larger than the isometric difference printed here; the
//! parts are for comparing arms, not for reproducing the lab's number.

// Every index comes from the arm's own lookups, as in the crate's tests.
#![allow(clippy::indexing_slicing)]

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::strength::{relaxed_moment, strength, Protocol};
use biomech_arm::Arm;
use nalgebra::DVector;

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let [file, rest @ ..] = arguments.as_slice() else {
        return Err("usage: curl_start <arm.json> [kilograms] [seconds] [time]".into());
    };
    let number = |index: usize, default: f64| -> Result<f64, Box<dyn Error>> {
        Ok(rest.get(index).map_or(Ok(default), |s| s.parse::<f64>())?)
    };
    let (kilograms, seconds, time) = (number(0, 8.5)?, number(1, 0.5)?, number(2, 0.02)?);
    let definition: ArmDefinition = serde_json::from_str(&std::fs::read_to_string(file)?)?;
    let bare = Arm::assemble(definition.clone(), Tendon::Rigid)?;
    let loaded = Arm::assemble(definition.carrying("grip", kilograms)?, Tendon::Rigid)?;
    let elbow = bare.coordinate("elbow_flexion").ok_or("no elbow_flexion")?;
    let (from, to) = (20.0_f64.to_radians(), 110.0_f64.to_radians());
    let tau = time / seconds;
    let angle = from + (to - from) * (10.0 * tau.powi(3) - 15.0 * tau.powi(4) + 6.0 * tau.powi(5));
    let acceleration =
        (to - from) / seconds.powi(2) * (60.0 * tau - 180.0 * tau.powi(2) + 120.0 * tau.powi(3));
    let mut q = bare.reference_pose();
    q[elbow] = angle;
    let zero = DVector::zeros(q.len());
    let skeleton = loaded.model.skeleton();
    let inertia = skeleton.mass_matrix(&q)?[(elbow, elbow)];
    let gravity = skeleton.inverse_dynamics(&q, &zero, &zero, &[])?[elbow];
    let bare_gravity = bare
        .model
        .skeleton()
        .inverse_dynamics(&q, &zero, &zero, &[])?[elbow];
    let relaxed = relaxed_moment(&bare, "elbow_flexion", &q)?;
    let (flexion, _) = strength(&bare, "elbow_flexion", &q, Protocol::Full)?;
    println!(
        "{file}: {kilograms} kg in {seconds} s, at {time} s: elbow {:.2}°",
        angle.to_degrees()
    );
    println!(
        "  inertia about the elbow {inertia:.4} kg·m² (with the weight); acceleration {acceleration:.2} rad/s²; \
         inertial moment {:.2} N·m",
        inertia * acceleration
    );
    println!(
        "  gravity's moment {gravity:.2} N·m with the weight ({bare_gravity:.2} without it); \
         relaxed muscles {relaxed:.2} N·m"
    );
    println!(
        "  asked for (inertia + gravity) {:.2} N·m; flexors' isometric strength, fully active, {flexion:.2} N·m \
         (passive included); at 0.96 of it {:.2} N·m",
        inertia * acceleration + gravity,
        0.96 * flexion
    );
    Ok(())
}
