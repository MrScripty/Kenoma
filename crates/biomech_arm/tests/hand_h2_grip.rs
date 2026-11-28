//! Hand stage H2b: the handle held by the individual phalanges
//! (`biomech_arm::hand::handle`) and the grip and pinch targets of R22c
//! section 8 (T-G1 to T-G4, T-P1 and T-P2), on the arm assembled with the
//! digits (`ArmDefinition::with_hand`). Run with `--nocapture` to see each
//! comparison printed.
//!
//! The strength tests are linear programmes like T-F2's (`hand_h2.rs`): the
//! muscles of the digits, each at most its capacity in the pose (full
//! activation, rigid tendon), and the contact forces, which only push, hold
//! the digits still; the largest grip or pinch they can hold is the answer.
//! The joints' own passive moments are left out, as in T-F2 and in H1's grip
//! (`grasp.rs`).

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::joint::{element_forces, ForceElement, SkeletonState};
use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::hand::{phalanx, Handle, HandleContacts, PhalanxContact, FINGERS};
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::TestResult;
use nalgebra::{DMatrix, DVector, Vector3};

fn hand_arm() -> Result<Arm, Box<dyn Error>> {
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    Ok(Arm::assemble(definition.with_hand()?, Tendon::Rigid)?)
}

/// The coordinates of the four fingers.
fn finger_coordinates(arm: &Arm) -> Result<Vec<usize>, Box<dyn Error>> {
    let mut out = Vec::new();
    for finger in FINGERS {
        for joint in ["mcp_flexion", "mcp_deviation", "pip_flexion", "dip_flexion"] {
            out.push(
                arm.coordinate(&format!("{finger}_{joint}"))
                    .ok_or("no coordinate")?,
            );
        }
    }
    Ok(out)
}

/// The muscles that cross any of `coordinates` in pose `q`.
fn crossing(
    arm: &Arm,
    coordinates: &[usize],
    q: &DVector<f64>,
) -> Result<Vec<String>, Box<dyn Error>> {
    let mut out = Vec::new();
    for muscle in arm.model.muscles() {
        let state = muscle.path.state(arm.model.skeleton(), q)?;
        if coordinates
            .iter()
            .any(|&c| state.moment_arms[c].abs() > 1e-6)
        {
            out.push(muscle.name.clone());
        }
    }
    Ok(out)
}

/// The generalised force of `force` (world) at `point` on `body`.
fn generalised(
    arm: &Arm,
    body: &str,
    point: &Vector3<f64>,
    force: &Vector3<f64>,
    q: &DVector<f64>,
) -> Result<DVector<f64>, Box<dyn Error>> {
    let skeleton = arm.model.skeleton();
    let kinematics = skeleton.kinematics(q)?;
    let link = arm.body(body).ok_or("no body")?.link;
    let local = kinematics.rotation(link)?.transpose() * (point - kinematics.origin(link)?);
    Ok(skeleton.point_jacobian(q, link, &local)?.transpose() * force)
}

/// The handle settled into the closing fingers ([`Handle::settled`]) and
/// the wrapped grip posture, with the elbow at 90° (as H1's grip test).
fn settled(arm: &Arm) -> Result<(Handle, DVector<f64>), Box<dyn Error>> {
    let mut q = arm.reference_pose();
    for finger in FINGERS {
        for joint in ["mcp_flexion", "mcp_deviation", "pip_flexion", "dip_flexion"] {
            q[arm
                .coordinate(&format!("{finger}_{joint}"))
                .ok_or("no coordinate")?] = 0.0;
        }
    }
    q[arm.coordinate("elbow_flexion").ok_or("no elbow")?] = 90.0_f64.to_radians();
    Ok(Handle::of(arm)?.settled(arm, &q)?)
}

/// The grip posture with the wrist at `wrist` degrees of flexion.
fn grip_pose(arm: &Arm, base: &DVector<f64>, wrist: f64) -> Result<DVector<f64>, Box<dyn Error>> {
    let mut q = base.clone();
    q[arm.coordinate("wrist_flexion").ok_or("no wrist")?] = wrist.to_radians();
    Ok(q)
}

/// The largest grip, the fingers' push on the handle along the squeeze (what
/// a dynamometer reads), that the finger muscles can hold in pose `q`, with
/// the muscles named in `blocked` off: the grip, each contact's normal force
/// and the muscles' forces.
#[allow(clippy::type_complexity)]
fn largest_grip(
    arm: &Arm,
    handle: &Handle,
    q: &DVector<f64>,
    blocked: &[&str],
    deviation_held: bool,
) -> Result<(f64, Vec<(PhalanxContact, f64)>, Vec<(String, f64)>), Box<dyn Error>> {
    let contacts: Vec<PhalanxContact> = handle
        .contacts(arm, q)?
        .into_iter()
        .filter(|c| c.gap < 1e-3)
        .collect();
    let mut coordinates = finger_coordinates(arm)?;
    if deviation_held {
        coordinates.retain(|&c| !arm.coordinates[c].name.ends_with("mcp_deviation"));
    }
    let muscles = crossing(arm, &coordinates, q)?;
    let kinematics = arm.model.skeleton().kinematics(q)?;
    let hand = arm.body("hand").ok_or("no hand")?;
    let normal = kinematics.rotation(hand.link)? * handle.normal;
    let (m, n) = (muscles.len(), contacts.len());
    let mut rows = DMatrix::zeros(coordinates.len() + 1, m + n);
    for (j, muscle) in muscles.iter().enumerate() {
        for (i, &c) in coordinates.iter().enumerate() {
            rows[(i, j)] = common::moment_arm(arm, muscle, &arm.coordinates[c].name, q)?;
        }
    }
    for (k, contact) in contacts.iter().enumerate() {
        let push = generalised(arm, &contact.body, &contact.point, &contact.normal, q)?;
        for (i, &c) in coordinates.iter().enumerate() {
            rows[(i, m + k)] = push[c];
        }
        rows[(coordinates.len(), m + k)] = contact.normal.dot(&normal);
    }
    let mut goal = DVector::zeros(coordinates.len() + 1);
    goal[coordinates.len()] = 1.0;
    let mut upper = Vec::with_capacity(m + n);
    for muscle in &muscles {
        upper.push(if blocked.contains(&muscle.as_str()) {
            0.0
        } else {
            common::lp::capacity(arm, muscle, q)?
        });
    }
    upper.extend(std::iter::repeat_n(1e4, n));
    let (grip, x) = common::lp::largest(&rows, &goal, &upper).ok_or("no solution")?;
    let forces = contacts.into_iter().zip(x[m..].iter().copied()).collect();
    let pattern = muscles.into_iter().zip(x[..m].iter().copied()).collect();
    Ok((grip, forces, pattern))
}

/// The intrinsic muscles of the fingers.
const INTRINSICS: [&str; 13] = [
    "first_dorsal_interosseous",
    "first_palmar_interosseous",
    "second_dorsal_interosseous",
    "third_dorsal_interosseous",
    "second_palmar_interosseous",
    "fourth_dorsal_interosseous",
    "third_palmar_interosseous",
    "lumbrical_1",
    "lumbrical_2",
    "lumbrical_3",
    "lumbrical_4",
    "abductor_digiti_minimi",
    "flexor_digiti_minimi",
];

/// The wrapped posture: every finger closes onto the handle, and its
/// phalanges touch it (R22c section 7 step 2: contacts on the phalanges).
#[test]
fn the_fingers_close_onto_the_handle_with_their_phalanges() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    println!(
        "the handle settles {:.0} mm from the grip landmark towards the knuckles",
        (handle.centre - Handle::of(&arm)?.centre).norm() * 1e3
    );
    let q = grip_pose(&arm, &base, 0.0)?;
    for finger in FINGERS {
        let angle = |j: &str| -> Result<f64, Box<dyn Error>> {
            Ok(q[arm.coordinate(&format!("{finger}_{j}")).ok_or("no")?].to_degrees())
        };
        println!(
            "{finger}: MCP {:.1}°, PIP {:.1}°, DIP {:.1}° on the 48 mm handle",
            angle("mcp_flexion")?,
            angle("pip_flexion")?,
            angle("dip_flexion")?
        );
    }
    let contacts = handle.contacts(&arm, &q)?;
    let touching: Vec<&PhalanxContact> = contacts.iter().filter(|c| c.gap < 1e-3).collect();
    for contact in &contacts {
        println!("{}: gap {:.2} mm", contact.body, contact.gap * 1e3);
    }
    // No pad is pressed into the handle, and each finger's distal phalanx
    // touches it.
    assert!(contacts.iter().all(|c| c.gap > -1e-6));
    for finger in FINGERS {
        assert!(
            touching.iter().any(|c| c.body == phalanx(finger, "distal")),
            "the {finger} finger's distal phalanx does not reach the handle"
        );
    }
    Ok(())
}

/// The knuckles' sideways deviation is held in the grip (judgement): with
/// the MCP flexed the collateral ligaments' dorsal and middle parts are taut
/// (`kataoka2011`, `minami1984`, abstracts), and H1's lumped grasp, the
/// comparison this test repeats, has no deviation; the grip with it left to
/// the muscles alone is printed.
///
/// T-G1 (R22c; odriscoll1992 via mcfarland2023): maximal grip with the wrist
/// where it is strongest, 402.1 (131.4) N, within 1 SD; weaker with the
/// wrist in 40° of flexion (H1's test, `grasp.rs`, like for like: elbow at
/// 90°, the wrist swept from 80° of extension to 60° of flexion, the
/// largest the finger muscles can hold). Reported: T-G2 the fingers' shares
/// (talsania1998, amis1987, abstracts: index, middle, ring, little 25, 35,
/// 26, 15 and 30, 30, 22, 18 per cent), T-G3 which phalanx carries most
/// (amis1987, abstract: the distal), T-G4 grip with the intrinsics blocked
/// (kozin1999, abstract: 49 per cent less with median and ulnar blocks).
#[test]
fn grip_on_the_phalanges_compared_with_measurements() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    let mut best = (0.0_f64, 0.0);
    println!("wrist flexion: grip force N");
    for step in -8..=6 {
        let wrist = 10.0 * f64::from(step);
        let q = grip_pose(&arm, &base, wrist)?;
        let (grip, _, _) = largest_grip(&arm, &handle, &q, &[], true)?;
        println!("{wrist:.0}°: {grip:.0}");
        if grip > best.0 {
            best = (grip, wrist);
        }
    }
    let (strongest, at) = best;
    let flexed = largest_grip(&arm, &handle, &grip_pose(&arm, &base, 40.0)?, &[], true)?.0;
    println!(
        "strongest {strongest:.0} N at {at:.0}° ({:+.2} SD of 402.1, 131.4); at 40° of flexion {flexed:.0} N, {:.0} per cent weaker",
        (strongest - 402.1) / 131.4,
        100.0 * (1.0 - flexed / strongest)
    );
    let q = grip_pose(&arm, &base, at)?;
    let (_, forces, pattern) = largest_grip(&arm, &handle, &q, &[], true)?;
    let normal = arm
        .model
        .skeleton()
        .kinematics(&q)?
        .rotation(arm.body("hand").ok_or("no hand")?.link)?
        * handle.normal;
    let total: f64 = forces.iter().map(|(c, f)| f * c.normal.dot(&normal)).sum();
    for finger in FINGERS {
        let share: f64 = forces
            .iter()
            .filter(|(c, _)| c.body.starts_with(finger))
            .map(|(c, f)| f * c.normal.dot(&normal))
            .sum::<f64>()
            / total;
        let phalanges: Vec<String> = forces
            .iter()
            .filter(|(c, _)| c.body.starts_with(finger))
            .map(|(c, f)| format!("{} {f:.0} N", c.body))
            .collect();
        println!(
            "{finger}: {:.0} per cent of the grip; normal forces {}",
            100.0 * share,
            phalanges.join(", ")
        );
    }
    println!(
        "muscles: {}",
        pattern
            .iter()
            .filter(|(_, f)| *f > 0.5)
            .map(|(m, f)| format!("{m} {f:.0}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let free = largest_grip(&arm, &handle, &q, &[], false)?.0;
    println!("with the knuckles' deviation free (balanced by the muscles alone) {free:.0} N");
    let blocked = largest_grip(&arm, &handle, &q, &INTRINSICS, true)?.0;
    println!(
        "with the intrinsics blocked {blocked:.0} N, {:.0} per cent less (kozin1999, abstract: 49 per cent with median and ulnar blocks, 38 with ulnar)",
        100.0 * (1.0 - blocked / strongest)
    );
    assert!(
        ((strongest - 402.1) / 131.4).abs() < 1.0,
        "{strongest:.0} N"
    );
    assert!(
        flexed < strongest,
        "grip with the wrist flexed {flexed:.0} N"
    );
    Ok(())
}

/// A digit's pad point on its distal phalanx, 0.8 of the way from the last
/// joint to the tip and a pad's thickness volar (judgement: the pulp's
/// centre), and its volar direction, in pose `q`.
fn pad(
    arm: &Arm,
    distal: &str,
    tip: &str,
    q: &DVector<f64>,
    thickness: f64,
) -> Result<(Vector3<f64>, Vector3<f64>), Box<dyn Error>> {
    let skeleton = arm.model.skeleton();
    let kinematics = skeleton.kinematics(q)?;
    let body = arm.body(distal).ok_or("no body")?;
    let mark = arm
        .definition
        .landmarks
        .iter()
        .find(|m| m.name == tip)
        .ok_or("no tip")?;
    let tip_at = arm.carried(body, &Vector3::from(mark.at), &kinematics)?;
    let joint = *kinematics.origin(body.link)?;
    let axis = skeleton
        .joint_axis(&kinematics, body.link)?
        .ok_or("fixed")?;
    let volar = axis.cross(&(tip_at - joint)).normalize();
    Ok((joint + (tip_at - joint) * 0.8 + volar * thickness, volar))
}

/// The thumb's five coordinates moved from `q` (least change, damped
/// Gauss–Newton) until its pad meets `target`.
fn thumb_to(
    arm: &Arm,
    q: &DVector<f64>,
    target: &Vector3<f64>,
    thickness: f64,
) -> Result<DVector<f64>, Box<dyn Error>> {
    let names = [
        "thumb_cmc_flexion",
        "thumb_cmc_abduction",
        "thumb_mcp_flexion",
        "thumb_mcp_abduction",
        "thumb_ip_flexion",
    ];
    let index: Vec<usize> = names
        .iter()
        .map(|n| arm.coordinate(n).ok_or("no thumb coordinate"))
        .collect::<Result<_, _>>()?;
    let mut q = q.clone();
    for _ in 0..60 {
        let at = pad(arm, "thumb_distal", "thumb_tip", &q, thickness)?.0;
        let miss = target - at;
        if miss.norm() < 1e-6 {
            break;
        }
        let mut jac = DMatrix::zeros(3, names.len());
        for (k, &c) in index.iter().enumerate() {
            let mut moved = q.clone();
            moved[c] += 1e-6;
            let column = (pad(arm, "thumb_distal", "thumb_tip", &moved, thickness)?.0 - at) / 1e-6;
            jac.set_column(k, &column);
        }
        // Least change: J^T (J J^T + λ I)^-1 miss.
        let jjt = &jac * jac.transpose() + DMatrix::identity(3, 3) * 1e-8;
        let step = jac.transpose()
            * jjt
                .lu()
                .solve(&DVector::from_column_slice(miss.as_slice()))
                .ok_or("singular")?;
        let scale = (0.1 / step.amax()).min(1.0);
        for (k, &c) in index.iter().enumerate() {
            let [low, high] = arm.coordinates[c].range;
            q[c] = (q[c] + step[k] * scale).clamp(low, high);
        }
    }
    Ok(q)
}

/// The largest pinch the thumb's and the index finger's muscles can hold
/// in pose `q`: the thumb pushing the index at `on_index` (on `index_body`)
/// along `into` (into the index), the index pushing back on the thumb's pad.
#[allow(clippy::type_complexity)]
fn largest_pinch(
    arm: &Arm,
    q: &DVector<f64>,
    thumb_point: &Vector3<f64>,
    index_body: &str,
    on_index: &Vector3<f64>,
    into: &Vector3<f64>,
) -> Result<(f64, Vec<(String, f64)>), Box<dyn Error>> {
    let mut coordinates = Vec::new();
    for name in [
        "thumb_cmc_flexion",
        "thumb_cmc_abduction",
        "thumb_mcp_flexion",
        "thumb_mcp_abduction",
        "thumb_ip_flexion",
        "index_mcp_flexion",
        "index_mcp_deviation",
        "index_pip_flexion",
        "index_dip_flexion",
    ] {
        coordinates.push(arm.coordinate(name).ok_or("no coordinate")?);
    }
    let muscles = crossing(arm, &coordinates, q)?;
    let on_thumb = generalised(arm, "thumb_distal", thumb_point, &(-into), q)?;
    let on_finger = generalised(arm, index_body, on_index, into, q)?;
    let rows = DMatrix::from_fn(coordinates.len(), muscles.len(), |i, j| {
        common::moment_arm(arm, &muscles[j], &arm.coordinates[coordinates[i]].name, q)
            .unwrap_or(f64::NAN)
    });
    if rows.iter().any(|v| !v.is_finite()) {
        return Err("a moment arm failed".into());
    }
    // rows · f + P (on_thumb + on_finger) = 0.
    let goal = DVector::from_iterator(
        coordinates.len(),
        coordinates.iter().map(|&c| -(on_thumb[c] + on_finger[c])),
    );
    let upper = muscles
        .iter()
        .map(|m| common::lp::capacity(arm, m, q))
        .collect::<Result<Vec<_>, _>>()?;
    let (pinch, f) = common::lp::largest(&rows, &goal, &upper).ok_or("no solution")?;
    Ok((pinch, muscles.into_iter().zip(f).collect()))
}

/// T-P1 and T-P2 (R22c; massywestropp2023, full, 520 adults; 18–25 y: tip
/// pinch men 6.8 (2.1), women 4.8 (1.7) kg; key pinch men 9.8 (2.2), women
/// 7.1 (1.6) kg), **reported**: the source gives no digit posture (a pinch
/// gauge held as its protocol says), so the postures are judged — tip
/// pinch at valerocuevas1998's index posture (MCP 45°, PIP 45°, DIP 10°)
/// with the thumb's pad moved onto the index's; key pinch with the index
/// curled (MCP 30°, PIP 60°, DIP 30°) and the thumb's pad on the radial side
/// of its middle phalanx, 8 mm out from the bone's line (judgement) — and
/// the comparison is not like for like. The test checks only that both
/// pinches are held.
#[test]
fn pinch_between_the_thumb_and_the_index_reported_against_the_norms() -> TestResult {
    let arm = hand_arm()?;
    let thickness = arm.definition.hand.as_ref().ok_or("no hand")?.handle_pad;
    let set = |q: &mut DVector<f64>, values: &[(&str, f64)]| -> Result<(), Box<dyn Error>> {
        for (name, degrees) in values {
            q[arm.coordinate(name).ok_or("no coordinate")?] = degrees.to_radians();
        }
        Ok(())
    };
    let kg = 9.80665;
    // Tip pinch.
    let mut q = arm.reference_pose();
    set(
        &mut q,
        &[
            ("elbow_flexion", 90.0),
            ("index_mcp_flexion", 45.0),
            ("index_mcp_deviation", 0.0),
            ("index_pip_flexion", 45.0),
            ("index_dip_flexion", 10.0),
        ],
    )?;
    let (index_pad, index_volar) = pad(&arm, "index_distal", "index_tip", &q, thickness)?;
    let q = thumb_to(&arm, &q, &index_pad, thickness)?;
    let thumb_pad = pad(&arm, "thumb_distal", "thumb_tip", &q, thickness)?.0;
    let report_pose = |q: &DVector<f64>| -> String {
        [
            "thumb_cmc_flexion",
            "thumb_cmc_abduction",
            "thumb_mcp_flexion",
            "thumb_mcp_abduction",
            "thumb_ip_flexion",
        ]
        .iter()
        .map(|n| {
            let c = arm.coordinate(n).unwrap_or(0);
            let [low, high] = arm.coordinates[c].range;
            let mark = if q[c] < low || q[c] > high {
                " (outside its range)"
            } else {
                ""
            };
            format!("{n} {:.1}°{mark}", q[c].to_degrees())
        })
        .collect::<Vec<_>>()
        .join(", ")
    };
    println!(
        "tip pinch posture: {}; pads {:.2} mm apart",
        report_pose(&q),
        (thumb_pad - index_pad).norm() * 1e3
    );
    let (tip, pattern) = largest_pinch(
        &arm,
        &q,
        &thumb_pad,
        "index_distal",
        &index_pad,
        &(-index_volar),
    )?;
    println!(
        "tip pinch {tip:.1} N = {:.2} kg (massywestropp2023, 18-25 y: men 6.8 (2.1), women 4.8 (1.7) kg); {}",
        tip / kg,
        pattern
            .iter()
            .filter(|(_, f)| *f > 0.5)
            .map(|(m, f)| format!("{m} {f:.0} N"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    // Key pinch.
    let mut q = arm.reference_pose();
    set(
        &mut q,
        &[
            ("elbow_flexion", 90.0),
            ("index_mcp_flexion", 30.0),
            ("index_mcp_deviation", 0.0),
            ("index_pip_flexion", 60.0),
            ("index_dip_flexion", 30.0),
        ],
    )?;
    let kinematics = arm.model.skeleton().kinematics(&q)?;
    let middle = arm.body("index_middle").ok_or("no body")?;
    let distal = arm.body("index_distal").ok_or("no body")?;
    let (pip, dip) = (
        *kinematics.origin(middle.link)?,
        *kinematics.origin(distal.link)?,
    );
    // Radial: from the middle finger's knuckle towards the index's.
    let towards = *kinematics.origin(arm.body("index_proximal").ok_or("no body")?.link)?
        - *kinematics.origin(arm.body("middle_proximal").ok_or("no body")?.link)?;
    let along = (dip - pip).normalize();
    let radial = (towards - along * along.dot(&towards)).normalize();
    let side = (pip + dip) / 2.0 + radial * 0.008;
    let q = thumb_to(&arm, &q, &(side + radial * thickness), thickness)?;
    let thumb_pad = pad(&arm, "thumb_distal", "thumb_tip", &q, thickness)?.0;
    println!(
        "key pinch posture: {}; pad {:.2} mm from its target",
        report_pose(&q),
        (thumb_pad - (side + radial * thickness)).norm() * 1e3
    );
    let (key, pattern) = largest_pinch(&arm, &q, &thumb_pad, "index_middle", &side, &(-radial))?;
    println!(
        "key pinch {key:.1} N = {:.2} kg (massywestropp2023, 18-25 y: men 9.8 (2.2), women 7.1 (1.6) kg); {}",
        key / kg,
        pattern
            .iter()
            .filter(|(_, f)| *f > 0.5)
            .map(|(m, f)| format!("{m} {f:.0} N"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    assert!(tip > 0.0 && key > 0.0);
    Ok(())
}

/// The grip law with the contacts on the phalanges (hand H2b): each contact
/// takes an equal share of the whole hand's measured stiffness (27 N/mm,
/// dong2013), so that together they keep it; the margin is the friction μ
/// 0.45 at every contact and the palm's reaction over the load; and the
/// contacts' pull is the derivative of their energy (a conservative
/// element). The squeeze the law asks for the curl's 8.5 kg held still in
/// its worst orientation (S 1.67) is within the grip the fingers can hold.
#[test]
fn the_grip_law_shares_its_squeeze_among_the_phalanx_contacts() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    let q = grip_pose(&arm, &base, 0.0)?;
    let contacts = HandleContacts::new(&arm, &handle, &q, 1e-3)?;
    let count = contacts.bodies().len();
    println!(
        "{count} contacts ({}), {:.2} N/mm each",
        contacts.bodies().join(", "),
        contacts.stiffness_each() * 1e-3
    );
    assert!((contacts.stiffness_each() * count as f64 - handle.stiffness).abs() < 1e-6);
    // Pressed in: every finger joint 2° further closed.
    let mut pressed = q.clone();
    for finger in FINGERS {
        for joint in ["mcp_flexion", "pip_flexion", "dip_flexion"] {
            pressed[arm.coordinate(&format!("{finger}_{joint}")).ok_or("no")?] +=
                2.0_f64.to_radians();
        }
    }
    let skeleton = arm.model.skeleton();
    let energy_at = |q: &DVector<f64>| -> Result<f64, Box<dyn Error>> {
        let kinematics = skeleton.kinematics(q)?;
        let state = SkeletonState {
            skeleton,
            q,
            kinematics: &kinematics,
            motion: None,
        };
        let mut forces = vec![nalgebra::Vector6::zeros(); skeleton.link_count()];
        Ok(contacts.apply(&state, &mut forces)?.energy)
    };
    let kinematics = skeleton.kinematics(&pressed)?;
    let state = SkeletonState {
        skeleton,
        q: &pressed,
        kinematics: &kinematics,
        motion: None,
    };
    let normals = contacts.normal_forces(&state)?;
    let elements: Vec<std::sync::Arc<dyn ForceElement>> =
        vec![std::sync::Arc::new(contacts.clone())];
    let (on_links, _) = element_forces(&elements, &state)?;
    let generalized = skeleton.generalized_force(&pressed, &on_links)?;
    let c = arm.coordinate("index_mcp_flexion").ok_or("no")?;
    let h = 1e-7;
    let (mut up, mut down) = (pressed.clone(), pressed.clone());
    up[c] += h;
    down[c] -= h;
    let slope = (energy_at(&up)? - energy_at(&down)?) / (2.0 * h);
    println!(
        "pressed 2°: normal forces {} N; at the index MCP {:.4} N m against the energy's slope {:.4}",
        normals.iter().map(|f| format!("{f:.1}")).collect::<Vec<_>>().join(", "),
        generalized[c],
        -slope
    );
    assert!(normals.iter().sum::<f64>() > 0.0);
    assert!((generalized[c] + slope).abs() < 1e-4 * slope.abs().max(1e-3));
    // The law's squeeze for 8.5 kg, still, in the worst orientation: the
    // load across the squeeze, S W / (2 μ) (the load along it needs less).
    let weight = 8.5 * 9.80665;
    let needed = 1.67 * contacts.needed_squeeze(weight, 0.0);
    let margin = contacts.contact_margin(&[needed], weight, 0.0);
    let (grip, _, _) = largest_grip(&arm, &handle, &q, &[], true)?;
    println!(
        "8.5 kg: the law asks {needed:.0} N of the fingers' contacts (margin {margin:.2}); they can hold {grip:.0} N with the wrist straight"
    );
    assert!((margin - 1.67).abs() < 1e-9);
    assert!(grip > needed, "the fingers cannot hold the curl's squeeze");
    Ok(())
}
