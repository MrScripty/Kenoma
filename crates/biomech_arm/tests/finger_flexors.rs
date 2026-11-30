//! Hand round H2r (R45a section 5): the long finger flexors' operating
//! lengths and wrist levers, in the lumped grasp (H1, the default) and in the
//! hand with its digits (H2, staged), against what was measured.
//!
//! - **Levers.** `rolecki1978` (4 unembalmed hands, 3 F and 1 M; 1 kp on
//!   each tendon, the fingers splinted) read each tendon's excursion from the
//!   wrist at 0 to 40° of flexion and fitted x = r θ; r is the mean moment
//!   arm over that range. The model's is the path's shortening over the same
//!   range over 40° in radians.
//! - **Operating length.** `hauraix2018` (11 men, ultrasound of the index
//!   FDS) puts FDS at its optimal length at maximal effort with the wrist and
//!   the knuckle at 0, the fingers straight and the elbow at 60° (R45a
//!   section 1.2, derived).
//!
//! Run with `--nocapture` to see the numbers.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::grasp::GRASP;
use biomech_arm::hand::grip_pose;
use biomech_arm::strength::VOLUNTARY;
use biomech_arm::Arm;
use common::{path_length, pose, TestResult};
use nalgebra::DVector;

/// The long finger flexors of the default arm.
const FLEXORS: [&str; 4] = [
    "flexor_digitorum_superficialis",
    "flexor_digitorum_superficialis_radial",
    "flexor_digitorum_profundus",
    "flexor_pollicis_longus",
];

/// The long finger extensors H1 carries over the knuckles.
const EXTENSORS: [&str; 3] = [
    "extensor_digitorum",
    "extensor_indicis",
    "extensor_digiti_minimi",
];

fn definition() -> Result<ArmDefinition, Box<dyn Error>> {
    common::variant::arm_definition()
}

fn grasp_arm() -> Result<Arm, Box<dyn Error>> {
    Ok(Arm::assemble(definition()?.with_grasp()?, Tendon::Rigid)?)
}

fn hand_arm() -> Result<Arm, Box<dyn Error>> {
    Ok(Arm::assemble(definition()?.with_hand()?, Tendon::Rigid)?)
}

/// H2's tendons split from `muscle`, with their shares of its force.
fn slips(arm: &Arm, muscle: &str) -> Result<Vec<(String, f64)>, Box<dyn Error>> {
    let hand = arm.definition.hand.as_ref().ok_or("no hand")?;
    Ok(hand
        .tendons
        .iter()
        .filter(|tendon| tendon.from == muscle)
        .map(|tendon| (tendon.name.clone(), tendon.share))
        .collect())
}

/// A muscle's fibre length over its optimal length in pose `q`: with the
/// tendon at slack length (`None`) or in balance at `activation`.
fn fibre(
    arm: &Arm,
    muscle: &str,
    q: &DVector<f64>,
    activation: Option<f64>,
) -> Result<f64, Box<dyn Error>> {
    let index = arm.muscle(muscle).ok_or("no muscle")?;
    let unit = &arm.model.muscles()[index];
    let length = unit.path.state(arm.model.skeleton(), q)?.length;
    let state = match activation {
        None => unit.parameters.rigid_tendon(length, 0.0, 0.0)?,
        Some(a) => unit.parameters.equilibrium(length, 0.0, a)?,
    };
    Ok(state.norm_fiber_length)
}

/// In H2: the share-weighted mean over a muscle's slips, and their least and
/// greatest, of `value`.
fn over_slips(
    arm: &Arm,
    muscle: &str,
    value: impl Fn(&str) -> Result<f64, Box<dyn Error>>,
) -> Result<(f64, f64, f64), Box<dyn Error>> {
    let (mut mean, mut least, mut most) = (0.0, f64::INFINITY, f64::NEG_INFINITY);
    for (name, share) in slips(arm, muscle)? {
        let v = value(&name)?;
        mean += share * v;
        least = least.min(v);
        most = most.max(v);
    }
    Ok((mean, least, most))
}

/// `hauraix2018`'s posture: elbow 60° (120° with 180° straight), forearm at
/// its zero (rotation not stated; judged), wrist 0, every digit straight.
fn hauraix_pose(arm: &Arm) -> Result<DVector<f64>, Box<dyn Error>> {
    let mut q = pose(
        arm,
        &[
            ("elbow_flexion", 60.0),
            ("forearm_pronation", 0.0),
            ("wrist_flexion", 0.0),
        ],
    )?;
    if let Some(index) = arm.coordinate(GRASP) {
        q[index] = 0.0;
    }
    Ok(q)
}

/// The grip tests' posture (elbow 90°, forearm 0) with the wrist at `wrist`
/// degrees of flexion: H1 closed on its handle, H2's fingers at the measured
/// grip posture (`shimawaki2019` on the 48 mm handle).
fn grip_at(arm: &Arm, wrist: f64) -> Result<DVector<f64>, Box<dyn Error>> {
    let q = pose(arm, &[("elbow_flexion", 90.0), ("wrist_flexion", wrist)])?;
    match arm.coordinate(GRASP) {
        Some(index) => {
            let mut q = q;
            let grasp = arm.definition.grasp.as_ref().ok_or("no grasp")?;
            q[index] = grasp.handle.closure;
            Ok(q)
        }
        None => Ok(grip_pose(arm, &q)?),
    }
}

/// The mean wrist flexion lever from `from` to `to` degrees, by excursion
/// (mm), as `rolecki1978` fitted it: the path's shortening over the turn.
fn wrist_lever(
    arm: &Arm,
    muscle: &str,
    q: &DVector<f64>,
    from: f64,
    to: f64,
) -> Result<f64, Box<dyn Error>> {
    let wrist = arm.coordinate("wrist_flexion").ok_or("no wrist")?;
    let (mut a, mut b) = (q.clone(), q.clone());
    a[wrist] = from.to_radians();
    b[wrist] = to.to_radians();
    Ok(
        (path_length(arm, muscle, &a)? - path_length(arm, muscle, &b)?).abs()
            / (to - from).abs().to_radians()
            * 1e3,
    )
}

/// Step 1 of R45a section 5: the diagnosis, printed. Fibre lengths over
/// optimal, rigid and at the voluntary ceiling with the tendon in balance,
/// (a) in `hauraix2018`'s posture, (b) in H2's measured grip posture at the
/// wrist's 0, 30 and 45° of flexion, (c) in H1 at closure at the same
/// angles; (d) each tendon's wrist lever from 0 to 40° of flexion and from 0
/// to 40° of extension; and H2's reference finger angles.
#[test]
#[ignore = "a printed diagnosis (hand H2r, R45a section 5 step 1)"]
fn diagnose_the_finger_flexors_lengths_and_wrist_levers() -> TestResult {
    let h1 = grasp_arm()?;
    let h2 = hand_arm()?;
    let grasp = h1.definition.grasp.as_ref().ok_or("no grasp")?;
    println!(
        "H1: knuckles drawn at {:.1}°, closed on the handle at {:.1}°",
        grasp.joint.reference_angle.to_degrees(),
        grasp.handle.closure.to_degrees()
    );
    let reference = h2.reference_pose();
    for finger in biomech_arm::hand::FINGERS {
        let angle = |joint: &str| -> Result<f64, Box<dyn Error>> {
            let index = h2
                .coordinate(&format!("{finger}_{joint}"))
                .ok_or("no coordinate")?;
            Ok(reference[index].to_degrees())
        };
        println!(
            "H2 reference (atlas) {finger}: MCP {:.1}°, PIP {:.1}°, DIP {:.1}°",
            angle("mcp_flexion")?,
            angle("pip_flexion")?,
            angle("dip_flexion")?
        );
    }
    let a = Some(VOLUNTARY);
    println!("\n(a) hauraix2018's posture (elbow 60°, forearm 0, wrist 0, digits straight): rigid / at {VOLUNTARY} in balance");
    for muscle in FLEXORS {
        let q2 = hauraix_pose(&h2)?;
        let (rigid, lo, hi) = over_slips(&h2, muscle, |m| fibre(&h2, m, &q2, None))?;
        let (active, alo, ahi) = over_slips(&h2, muscle, |m| fibre(&h2, m, &q2, a))?;
        let q1 = hauraix_pose(&h1)?;
        println!(
            "  {muscle}: H2 {rigid:.3} ({lo:.3}-{hi:.3}) / {active:.3} ({alo:.3}-{ahi:.3}); H1 at grasp 0 {:.3} / {:.3}",
            fibre(&h1, muscle, &q1, None)?,
            fibre(&h1, muscle, &q1, a)?
        );
    }
    // The anchor is set on the arm's muscle; each H2 slip keeps its fibre
    // length at the atlas posture with its own slack length, so a slip whose
    // tendon is much longer stretches more at the same force.
    let base = common::variant::arm(Tendon::Rigid)?;
    for muscle in FLEXORS {
        let slack = |arm: &Arm, name: &str| -> Result<f64, Box<dyn Error>> {
            Ok(arm.model.muscles()[arm.muscle(name).ok_or("no muscle")?]
                .parameters
                .tendon_slack_length
                * 1e3)
        };
        let (mean, low, high) = over_slips(&h2, muscle, |m| slack(&h2, m))?;
        println!(
            "  {muscle}: slack {:.1} mm in the arm, {mean:.1} ({low:.1}-{high:.1}) mm in H2's slips",
            slack(&base, muscle)?
        );
    }
    println!("\n(b, c) the grip (elbow 90°, forearm 0): H2 at the measured posture, H1 at closure; rigid / in balance");
    for wrist in [0.0, 30.0, 45.0] {
        println!("  wrist {wrist:.0}° of flexion");
        let q2 = grip_at(&h2, wrist)?;
        let q1 = grip_at(&h1, wrist)?;
        for muscle in FLEXORS {
            let (rigid, lo, hi) = over_slips(&h2, muscle, |m| fibre(&h2, m, &q2, None))?;
            let (active, _, _) = over_slips(&h2, muscle, |m| fibre(&h2, m, &q2, a))?;
            println!(
                "    {muscle}: H2 {rigid:.3} ({lo:.3}-{hi:.3}) / {active:.3}; H1 {:.3} / {:.3}",
                fibre(&h1, muscle, &q1, None)?,
                fibre(&h1, muscle, &q1, a)?
            );
        }
    }
    println!("\n(d) wrist levers by excursion, mm: flexion 0-40° / extension 0-40° (rolecki1978 flexion FDS 10.0-19.4, FDP 9.8-19.5, thumb 9.6-22.9; extension 9.5-11.0 / 8.8-9.9)");
    for muscle in FLEXORS {
        let q2 = grip_at(&h2, 0.0)?;
        let q1 = grip_at(&h1, 0.0)?;
        let (f2, _, _) = over_slips(&h2, muscle, |m| wrist_lever(&h2, m, &q2, 0.0, 40.0))?;
        let (e2, _, _) = over_slips(&h2, muscle, |m| wrist_lever(&h2, m, &q2, -40.0, 0.0))?;
        println!(
            "  {muscle}: H1 {:.1} / {:.1}; H2 {f2:.1} / {e2:.1}",
            wrist_lever(&h1, muscle, &q1, 0.0, 40.0)?,
            wrist_lever(&h1, muscle, &q1, -40.0, 0.0)?
        );
    }
    println!("\n(d') moment arms about wrist deviation (mm, ulnar positive as the model's), elbow 90°, at deviation -20 / 0 / +20° and at flexion -40 / +40°");
    for muscle in FLEXORS {
        let mut row = Vec::new();
        for (flexion, deviation) in [
            (0.0, -20.0),
            (0.0, 0.0),
            (0.0, 20.0),
            (-40.0, 0.0),
            (40.0, 0.0),
        ] {
            let q = pose(
                &h1,
                &[
                    ("elbow_flexion", 90.0),
                    ("wrist_flexion", flexion),
                    ("wrist_deviation", deviation),
                ],
            )?;
            row.push(format!(
                "{:.1}",
                common::moment_arm(&h1, muscle, "wrist_deviation", &q)? * 1e3
            ));
        }
        println!("  {muscle}: {}", row.join(" / "));
    }
    println!("\n(f) H1's braced grip by muscle (H2m section 1.1): each closing muscle's tendon force at {VOLUNTARY} in balance times its moment arm about the grasp, the opening ones at rest, over the squeeze's lever; fibres over optimal in brackets");
    let lever = {
        let axis = nalgebra::Vector3::from(grasp.joint.axis);
        let normal = nalgebra::Vector3::from(grasp.handle.normal);
        let contact = nalgebra::Vector3::from(grasp.handle.centre) + normal * grasp.handle.radius;
        (contact - nalgebra::Vector3::from(grasp.joint_centre))
            .cross(&normal)
            .dot(&axis)
            .abs()
    };
    let grasp_index = h1.coordinate(GRASP).ok_or("no grasp")?;
    let mut totals = Vec::new();
    for wrist in [-80.0, 0.0, 30.0, 40.0, 45.0] {
        let q = grip_at(&h1, wrist)?;
        let skeleton = h1.model.skeleton();
        let mut parts = Vec::new();
        let mut total = 0.0;
        for unit in h1.model.muscles() {
            let path = unit.path.state(skeleton, &q)?;
            let arm = path.moment_arms[grasp_index];
            if arm.abs() < 1e-9 {
                continue;
            }
            let activation = if arm > 0.0 { VOLUNTARY } else { 0.0 };
            let state = unit.parameters.equilibrium(path.length, 0.0, activation)?;
            let grip = state.tendon_force * arm / lever;
            total += grip;
            if grip.abs() > 0.5 {
                parts.push(format!(
                    "{} {grip:.1} N ({:.3})",
                    unit.name, state.norm_fiber_length
                ));
            }
        }
        totals.push((wrist, total));
        println!("  wrist {wrist:.0}°: {total:.1} N: {}", parts.join("; "));
    }
    let neutral = totals.iter().find(|(w, _)| *w == 0.0).map_or(0.0, |t| t.1);
    for (wrist, total) in &totals {
        println!(
            "  wrist {wrist:.0}°: {:.1} per cent of the neutral grip lost",
            100.0 * (1.0 - total / neutral)
        );
    }
    println!("\n(e) shortening from straight digits to the grip, and from the atlas posture (H1's and H2's reference) to the grip, mm (wrist 0, elbow 90°); what H1 leaves out");
    for muscle in FLEXORS.iter().chain(&EXTENSORS) {
        let straight2 = pose(&h2, &[("elbow_flexion", 90.0)])?;
        let gripped2 = grip_at(&h2, 0.0)?;
        let mut drawn2_posed = straight2.clone();
        for (i, coordinate) in h2.coordinates.iter().enumerate() {
            if coordinate.name.contains("_mcp_")
                || coordinate.name.contains("_pip_")
                || coordinate.name.contains("_dip_")
            {
                drawn2_posed[i] = coordinate.reference;
            }
        }
        let shortening = |from: &DVector<f64>| {
            over_slips(&h2, muscle, |m| {
                Ok((path_length(&h2, m, from)? - path_length(&h2, m, &gripped2)?) * 1e3)
            })
        };
        let (full, lo, hi) = shortening(&straight2)?;
        let (from_drawn, _, _) = shortening(&drawn2_posed)?;
        let grasp_index = h1.coordinate(GRASP).ok_or("no grasp")?;
        let closed1 = grip_at(&h1, 0.0)?;
        let (mut open1, mut drawn1) = (closed1.clone(), closed1.clone());
        open1[grasp_index] = 0.0;
        drawn1[grasp_index] = grasp.joint.reference_angle;
        let lumped =
            (path_length(&h1, muscle, &open1)? - path_length(&h1, muscle, &closed1)?) * 1e3;
        let lumped_drawn =
            (path_length(&h1, muscle, &drawn1)? - path_length(&h1, muscle, &closed1)?) * 1e3;
        println!(
            "  {muscle}: from straight H2 {full:.1} ({lo:.1}-{hi:.1}), H1 {lumped:.1}; from the atlas posture H2 {from_drawn:.1}, H1 {lumped_drawn:.1}; H1 leaves out {:.1}",
            from_drawn - lumped_drawn
        );
    }
    Ok(())
}

/// R45a section 5 step 2: the finger flexors' mean wrist levers by
/// excursion, from 0 to 40° of flexion and from 0 to 40° of extension
/// (elbow 90°, the grip tests' posture), within the four hands of
/// `rolecki1978` (Table 4.5; very probably the same hands as
/// `armstrong1978`, and the two reports disagree on their sex, so no
/// sex-weighted window can be made): FDS flexion 10.0-19.4 mm, extension
/// 9.5-11.0 mm; FDP flexion 9.8-19.5 mm, extension 8.8-9.9 mm. The window is
/// the hands' range (judged: four hands give no usable SD). Since hand H2r
/// the model's levers are set from the four hands' means by a cam on the
/// held wrist cylinder, so this checks that construction against the
/// measured spread. FPL is printed only: `rolecki1978`'s thumb column (read
/// as FPL by R45a's helper) gives 9.6-22.9 mm in flexion, and no extension
/// lever has been measured (data request: `thoreson2020`).
#[test]
fn the_finger_flexors_wrist_levers_lie_within_the_four_hands() -> TestResult {
    let arm = common::variant::arm(Tendon::Rigid)?;
    let q = pose(&arm, &[("elbow_flexion", 90.0)])?;
    let mut misses = Vec::new();
    for (muscle, flexion, extension) in [
        (
            "flexor_digitorum_superficialis",
            (10.0, 19.4),
            Some((9.5, 11.0)),
        ),
        (
            "flexor_digitorum_superficialis_radial",
            (10.0, 19.4),
            Some((9.5, 11.0)),
        ),
        ("flexor_digitorum_profundus", (9.8, 19.5), Some((8.8, 9.9))),
        ("flexor_pollicis_longus", (9.6, 22.9), None),
    ] {
        let flexing = wrist_lever(&arm, muscle, &q, 0.0, 40.0)?;
        let extending = wrist_lever(&arm, muscle, &q, -40.0, 0.0)?;
        println!(
            "{muscle}: flexion {flexing:.1} mm ({:.1}-{:.1}), extension {extending:.1} mm{}",
            flexion.0,
            flexion.1,
            extension.map_or(String::from(" (not measured)"), |(low, high)| format!(
                " ({low:.1}-{high:.1})"
            ))
        );
        let Some((low, high)) = extension else {
            continue;
        };
        if !(flexion.0..=flexion.1).contains(&flexing) {
            misses.push(format!("{muscle} flexion {flexing:.1} mm"));
        }
        if !(low..=high).contains(&extending) {
            misses.push(format!("{muscle} extension {extending:.1} mm"));
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("; "));
    Ok(())
}
