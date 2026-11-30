//! Hand round H2k: the thumb ray seated on the trapezium (reports/hand-h2k.md).
//!
//! Moving the first metacarpal and its phalanges 7.4 mm, and the surfaces of
//! the four long thumb muscles with them, moves every path that ends on the
//! thumb. Here every muscle that crosses the wrist (the lumped hand, H1) and
//! every thumb muscle of the articulated hand (H2) is stepped a quarter of a
//! degree at a time over the whole range of each joint it crosses, in a few
//! postures of the others, and its path may change at each step by no more
//! than twice its moment arm times the step: a path that winds a further
//! turn round a surface, or jumps from one side of a bone to the other,
//! breaks it (as extensor indicis's did at the knuckle before hand H2j,
//! `grasp.rs`, `the_long_finger_tendons_paths_are_continuous_over_the_grasps_range`).
//!
//! ```text
//! cargo test --profile measure -p biomech_arm --test hand_h2k -- --nocapture
//! KENOMA_VARIANT=thumb-on-capitate cargo test ...   # the thumb ray as the capitate carried it
//! ```

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::Arm;
use common::TestResult;
use nalgebra::DVector;

/// The step, degrees.
const STEP: f64 = 0.25;
/// What a step may add to twice the moment arm times the step: the paths'
/// own numerical noise (metres).
const SLACK: f64 = 1e-7;

/// Each muscle's length and moment arm about `coordinate` at `q`.
fn state(
    arm: &Arm,
    muscle: usize,
    coordinate: usize,
    q: &DVector<f64>,
) -> Result<(f64, f64), Box<dyn Error>> {
    let path = arm.model.muscles()[muscle]
        .path
        .state(arm.model.skeleton(), q)?;
    Ok((path.length, path.moment_arms[coordinate]))
}

/// Steps `coordinate` over its range from `base`; returns the largest step
/// (metres) or an error naming the first break.
fn sweep(
    arm: &Arm,
    muscle: usize,
    coordinate: usize,
    base: &DVector<f64>,
    posture: &str,
) -> Result<f64, Box<dyn Error>> {
    let [low, high] = arm.coordinates[coordinate].range;
    let step = STEP.to_radians();
    let steps = ((high - low) / step).ceil() as usize;
    let at = |k: usize| {
        let mut q = base.clone();
        q[coordinate] = (low + k as f64 * step).min(high);
        q
    };
    let (mut length, mut lever) = state(arm, muscle, coordinate, &at(0))?;
    let mut largest = 0.0_f64;
    for k in 1..=steps {
        let (next, next_lever) = state(arm, muscle, coordinate, &at(k))?;
        let change = (next - length).abs();
        largest = largest.max(change);
        let allowed = 2.0 * lever.abs().max(next_lever.abs()) * step + SLACK;
        if change > allowed {
            return Err(format!(
                "{}, {posture}: the path jumps {:.3} mm between {} {:.2}° and {:.2}° (levers {:.1} and {:.1} mm)",
                arm.definition.muscles[muscle].name,
                change * 1e3,
                arm.coordinates[coordinate].name,
                (low + (k - 1) as f64 * step).to_degrees(),
                (low + k as f64 * step).min(high).to_degrees(),
                lever * 1e3,
                next_lever * 1e3
            )
            .into());
        }
        (length, lever) = (next, next_lever);
    }
    Ok(largest)
}

fn index(arm: &Arm, coordinate: &str) -> Result<usize, Box<dyn Error>> {
    arm.coordinate(coordinate)
        .ok_or_else(|| format!("no coordinate {coordinate}").into())
}

/// The muscles with a moment arm about any of `coordinates` at `q`.
fn crossing(
    arm: &Arm,
    coordinates: &[usize],
    q: &DVector<f64>,
) -> Result<Vec<usize>, Box<dyn Error>> {
    let mut out = Vec::new();
    for muscle in 0..arm.model.muscles().len() {
        let path = arm.model.muscles()[muscle]
            .path
            .state(arm.model.skeleton(), q)?;
        if coordinates
            .iter()
            .any(|&c| path.moment_arms[c].abs() > 1e-6)
        {
            out.push(muscle);
        }
    }
    Ok(out)
}

#[test]
fn the_wrist_and_thumb_muscles_paths_are_continuous_over_the_wrists_range() -> TestResult {
    println!("variant: {}", common::variant::name());
    let arm = common::variant::arm(Tendon::Rigid)?;
    let (flexion, deviation, pronation) = (
        index(&arm, "wrist_flexion")?,
        index(&arm, "wrist_deviation")?,
        index(&arm, "forearm_pronation")?,
    );
    let neutral = common::pose(&arm, &[("elbow_flexion", 90.0)])?;
    let muscles = crossing(&arm, &[flexion, deviation], &neutral)?;
    let mut sweeps: Vec<(usize, DVector<f64>, String)> = Vec::new();
    for other in [-20.0, 0.0, 30.0] {
        let q = common::pose(&arm, &[("elbow_flexion", 90.0), ("wrist_deviation", other)])?;
        sweeps.push((flexion, q, format!("deviation {other:.0}°")));
    }
    for other in [-60.0, 0.0, 60.0] {
        let q = common::pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", other)])?;
        sweeps.push((deviation, q, format!("flexion {other:.0}°")));
    }
    sweeps.push((pronation, neutral.clone(), "wrist neutral".into()));
    let mut breaks = Vec::new();
    for &muscle in &muscles {
        let mut largest = 0.0_f64;
        for (coordinate, base, posture) in &sweeps {
            match sweep(&arm, muscle, *coordinate, base, posture) {
                Ok(step) => largest = largest.max(step),
                Err(error) => breaks.push(error.to_string()),
            }
        }
        println!(
            "{:34} largest step {:.3} mm per {STEP}°",
            arm.definition.muscles[muscle].name,
            largest * 1e3
        );
    }
    println!(
        "{} muscles cross the wrist; {} sweeps each",
        muscles.len(),
        sweeps.len()
    );
    assert!(breaks.is_empty(), "{}", breaks.join("\n"));
    Ok(())
}

#[test]
fn the_thumb_muscles_paths_are_continuous_over_the_thumbs_ranges() -> TestResult {
    println!("variant: {}", common::variant::name());
    let arm = Arm::assemble(
        common::variant::arm_definition()?.with_hand()?,
        Tendon::Rigid,
    )?;
    let names = [
        "flexor_pollicis_longus",
        "extensor_pollicis_longus",
        "extensor_pollicis_brevis",
        "abductor_pollicis_longus",
        "adductor_pollicis_oblique",
        "adductor_pollicis_transverse",
        "flexor_pollicis_brevis_superficial",
        "flexor_pollicis_brevis_deep",
        "abductor_pollicis_brevis",
        "opponens_pollicis",
    ];
    let thumb = [
        "thumb_cmc_flexion",
        "thumb_cmc_abduction",
        "thumb_cmc_rotation",
        "thumb_mcp_flexion",
        "thumb_mcp_abduction",
        "thumb_ip_flexion",
    ];
    let mut reference = arm.reference_pose();
    reference[index(&arm, "elbow_flexion")?] = 90.0_f64.to_radians();
    // Each thumb joint over its range at the thumb's reference posture and
    // with the CMC flexed and abducted a third of its range either way; the
    // wrist over its range at the thumb's reference.
    let mut sweeps: Vec<(usize, DVector<f64>, String)> = Vec::new();
    for name in thumb {
        let coordinate = index(&arm, name)?;
        sweeps.push((coordinate, reference.clone(), "thumb at reference".into()));
        for (other, sign) in [("thumb_cmc_flexion", 1.0), ("thumb_cmc_abduction", -1.0)] {
            let o = index(&arm, other)?;
            if o == coordinate {
                continue;
            }
            let [low, high] = arm.coordinates[o].range;
            let mut q = reference.clone();
            q[o] = if sign > 0.0 { high } else { low } / 1.5;
            let posture = format!("{other} {:.0}°", q[o].to_degrees());
            sweeps.push((coordinate, q, posture));
        }
    }
    for name in ["wrist_flexion", "wrist_deviation"] {
        sweeps.push((
            index(&arm, name)?,
            reference.clone(),
            "thumb at reference".into(),
        ));
    }
    let mut breaks = Vec::new();
    for name in names {
        let muscle = arm
            .muscle(name)
            .ok_or_else(|| format!("no muscle {name}"))?;
        let mut largest = 0.0_f64;
        for (coordinate, base, posture) in &sweeps {
            match sweep(&arm, muscle, *coordinate, base, posture) {
                Ok(step) => largest = largest.max(step),
                Err(error) => breaks.push(error.to_string()),
            }
        }
        println!("{name:34} largest step {:.3} mm per {STEP}°", largest * 1e3);
    }
    assert!(breaks.is_empty(), "{}", breaks.join("\n"));
    Ok(())
}

/// Hand round H2l: every muscle of the articulated hand (H2) over every
/// coordinate of the wrist and the digits it crosses, at the reference
/// posture and with each other coordinate of the same digit near either end
/// of its range. Before hand H2l the flexors' held pulleys broke it: their
/// points either side of a knuckle lay so close (4 mm at the thumb's MCP,
/// 6 mm past the fingers') that the joint's flexion carried one past the
/// other (flexor pollicis longus at 28°, the finger flexors and, through
/// profundus, the lumbricals at 75–84°), and where a sideways offset puts
/// them at different heights along the axis the path jumped by twice that
/// rise. The points now lie where the sheath's pulleys hold the tendons
/// (`held` in spec.toml).
#[test]
fn every_hand_path_is_continuous_over_every_joint_it_crosses() -> TestResult {
    println!("variant: {}", common::variant::name());
    let arm = Arm::assemble(
        common::variant::arm_definition()?.with_hand()?,
        Tendon::Rigid,
    )?;
    let mut reference = arm.reference_pose();
    reference[index(&arm, "elbow_flexion")?] = 90.0_f64.to_radians();
    let joints: Vec<usize> = (0..arm.coordinates.len())
        .filter(|&i| {
            let name = &arm.coordinates[i].name;
            ["thumb_", "index_", "middle_", "ring_", "little_", "wrist_"]
                .iter()
                .any(|digit| name.starts_with(digit))
        })
        .collect();
    let mut breaks = Vec::new();
    let mut sweeps = 0;
    for muscle in 0..arm.model.muscles().len() {
        for &coordinate in &joints {
            let [low, high] = arm.coordinates[coordinate].range;
            let mut crosses = false;
            for value in [low, 0.0, high] {
                let mut q = reference.clone();
                q[coordinate] = value;
                crosses |= state(&arm, muscle, coordinate, &q)?.1.abs() > 1e-6;
            }
            if !crosses {
                continue;
            }
            let name = &arm.coordinates[coordinate].name;
            let digit = name.split('_').next().unwrap_or_default();
            let mut bases = vec![(reference.clone(), "reference".to_string())];
            for &other in &joints {
                let other_name = &arm.coordinates[other].name;
                if other != coordinate && other_name.starts_with(digit) {
                    for end in arm.coordinates[other].range {
                        let mut q = reference.clone();
                        q[other] = 0.95 * end;
                        let posture = format!("{other_name} {:.0}°", q[other].to_degrees());
                        bases.push((q, posture));
                    }
                }
            }
            for (base, posture) in &bases {
                sweeps += 1;
                if let Err(error) = sweep(&arm, muscle, coordinate, base, posture) {
                    breaks.push(error.to_string());
                }
            }
        }
    }
    println!("{sweeps} sweeps, {} breaks", breaks.len());
    assert!(breaks.is_empty(), "{}", breaks.join("\n"));
    Ok(())
}
