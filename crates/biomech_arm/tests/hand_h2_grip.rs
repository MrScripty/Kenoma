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
//! Since hand H2c the grip's posture is measured (`shimawaki2019`, through
//! [`grip_pose`]) and each phalanx's contact pushes within its friction cone
//! (μ 0.45, the handle's), not only along its normal.
//! The joints' own passive moments are left out, as in T-F2 and in H1's grip
//! (`grasp.rs`).

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::joint::{element_forces, ForceElement, SkeletonState};
use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::hand::{
    contact_shares, grip_pose, phalanx, FingerGrip, Handle, HandleContacts, PhalanxContact, FINGERS,
};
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
        let state = muscle
            .path
            .state(arm.model.skeleton(), q)
            .map_err(|error| format!("{}: {error}", muscle.name))?;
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

/// How near the handle a phalanx's pad must lie, in the measured posture on
/// the fitted handle, to touch it (judgement: half the pad's 6 mm of soft
/// tissue, which a grip presses together).
const REACH: f64 = 3e-3;

/// The fingers at the measured grip posture ([`grip_pose`]: `shimawaki2019`,
/// interpolated to the 48 mm handle) and the handle placed where it fits
/// their pads best ([`Handle::fitted`]), with the elbow at 90° (as H1's grip
/// test).
fn settled(arm: &Arm) -> Result<(Handle, DVector<f64>), Box<dyn Error>> {
    let mut q = arm.reference_pose();
    q[arm.coordinate("elbow_flexion").ok_or("no elbow")?] = 90.0_f64.to_radians();
    let q = grip_pose(arm, &q)?;
    let (handle, _) = Handle::of(arm)?.fitted(arm, &q)?;
    Ok((handle, q))
}

/// The grip posture with the wrist at `wrist` degrees of flexion.
fn at_wrist(arm: &Arm, base: &DVector<f64>, wrist: f64) -> Result<DVector<f64>, Box<dyn Error>> {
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
    friction: bool,
) -> Result<(f64, Vec<(PhalanxContact, f64)>, Vec<(String, f64)>), Box<dyn Error>> {
    let contacts: Vec<PhalanxContact> = handle
        .contacts(arm, q)?
        .into_iter()
        .filter(|c| c.gap < REACH)
        .collect();
    let mut coordinates = finger_coordinates(arm)?;
    if deviation_held {
        coordinates.retain(|&c| !arm.coordinates[c].name.ends_with("mcp_deviation"));
    }
    let muscles = crossing(arm, &coordinates, q)?;
    let kinematics = arm.model.skeleton().kinematics(q)?;
    let hand = arm.body("hand").ok_or("no hand")?;
    let normal = kinematics.rotation(hand.link)? * handle.normal;
    let axis = kinematics.rotation(hand.link)? * handle.axis;
    // Each contact pushes within its friction cone, in the plane square to
    // the handle's axis (hand H2c): along the normal, tilted by ± μ towards
    // the handle's tangent; μ = 0 leaves the normal alone.
    let mu = if friction { handle.friction } else { 0.0 };
    let edges: Vec<(usize, Vector3<f64>)> = contacts
        .iter()
        .enumerate()
        .flat_map(|(k, c)| {
            let tangent = axis.cross(&c.normal).normalize();
            [(k, c.normal + tangent * mu), (k, c.normal - tangent * mu)]
        })
        .collect();
    let (m, n) = (muscles.len(), edges.len());
    let mut rows = DMatrix::zeros(coordinates.len() + 1, m + n);
    for (j, muscle) in muscles.iter().enumerate() {
        for (i, &c) in coordinates.iter().enumerate() {
            rows[(i, j)] = common::moment_arm(arm, muscle, &arm.coordinates[c].name, q)?;
        }
    }
    for (e, (k, direction)) in edges.iter().enumerate() {
        let contact = &contacts[*k];
        let push = generalised(arm, &contact.body, &contact.point, direction, q)?;
        for (i, &c) in coordinates.iter().enumerate() {
            rows[(i, m + e)] = push[c];
        }
        rows[(coordinates.len(), m + e)] = direction.dot(&normal);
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
    // Each contact's normal force: the sum over its two edges.
    let mut normals = vec![0.0; contacts.len()];
    for (e, (k, _)) in edges.iter().enumerate() {
        normals[*k] += x[m + e];
    }
    let forces = contacts.into_iter().zip(normals).collect();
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

/// The measured grip posture (hand H2c; `shimawaki2019`, 10 men, CT,
/// interpolated to the 48 mm handle) wraps the handle: placed where it fits
/// the twelve finger pads best, every phalanx lies within the pad's reach of
/// it (R22c section 7 step 2: contacts on the phalanges). The model's
/// finger geometry and the measured posture agree to the printed gaps.
#[test]
fn the_measured_grip_posture_wraps_the_handle_with_every_phalanx() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    let original = Handle::of(&arm)?;
    println!(
        "the handle sits {:.1} mm from the grip landmark, its axis turned {:.1}° from the knuckles' line",
        (handle.centre - original.centre).norm() * 1e3,
        handle.axis.angle(&original.axis).to_degrees()
    );
    let q = at_wrist(&arm, &base, 0.0)?;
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
    for contact in &contacts {
        println!("{}: gap {:.2} mm", contact.body, contact.gap * 1e3);
    }
    let rms = (contacts.iter().map(|c| c.gap * c.gap).sum::<f64>() / contacts.len() as f64).sqrt();
    println!("root mean square gap {:.2} mm", rms * 1e3);
    for finger in FINGERS {
        for bone in ["proximal", "middle", "distal"] {
            let body = phalanx(finger, bone);
            let found = contacts
                .iter()
                .find(|c| c.body == body)
                .ok_or("no contact")?;
            assert!(
                found.gap.abs() < REACH,
                "{body} is {:.1} mm off the handle",
                found.gap * 1e3
            );
        }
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
        let q = at_wrist(&arm, &base, wrist)?;
        let (grip, _, _) = largest_grip(&arm, &handle, &q, &[], true, true)?;
        println!("{wrist:.0}°: {grip:.0}");
        if grip > best.0 {
            best = (grip, wrist);
        }
    }
    let (strongest, at) = best;
    let flexed = largest_grip(
        &arm,
        &handle,
        &at_wrist(&arm, &base, 40.0)?,
        &[],
        true,
        true,
    )?
    .0;
    println!(
        "strongest {strongest:.0} N at {at:.0}° ({:+.2} SD of 402.1, 131.4); at 40° of flexion {flexed:.0} N, {:.0} per cent weaker",
        (strongest - 402.1) / 131.4,
        100.0 * (1.0 - flexed / strongest)
    );
    let q = at_wrist(&arm, &base, at)?;
    let (_, forces, pattern) = largest_grip(&arm, &handle, &q, &[], true, true)?;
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
    let free = largest_grip(&arm, &handle, &q, &[], false, true)?.0;
    println!("with the knuckles' deviation free (balanced by the muscles alone) {free:.0} N");
    let frictionless = largest_grip(&arm, &handle, &q, &[], true, false)?.0;
    println!(
        "with the contacts pushing along their normals only (no friction) {frictionless:.0} N"
    );
    let blocked = largest_grip(&arm, &handle, &q, &INTRINSICS, true, true)?.0;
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

/// Hand H2g: a pulp as a ball of a pad's thickness about the point 0.8 of
/// the way from the last joint to the tip on the bone's line (judgement, as
/// [`pad`]'s point, which is the ball's volar pole), and the volar
/// direction. Two curved pulps pressing a pinch gauge's two flat jaws push
/// along the line through the balls' centres (the jaws' normal passes
/// through each ball's centre), wherever on the pulps they touch.
fn pulp(
    arm: &Arm,
    distal: &str,
    tip: &str,
    q: &DVector<f64>,
    thickness: f64,
) -> Result<(Vector3<f64>, Vector3<f64>), Box<dyn Error>> {
    let (at, volar) = pad(arm, distal, tip, q, thickness)?;
    Ok((at - volar * thickness, volar))
}

/// Where the thumb pulp's centre must lie to touch the index, and the
/// contact's normal out of the index towards the thumb.
type Target = (Vector3<f64>, Vector3<f64>);

/// The thumb pulp centre's miss of the target `on` gives.
#[allow(clippy::type_complexity)]
fn pad_gap(
    arm: &Arm,
    q: &DVector<f64>,
    on: &dyn Fn(&DVector<f64>) -> Result<Target, Box<dyn Error>>,
    thickness: f64,
) -> Result<Vector3<f64>, Box<dyn Error>> {
    Ok(on(q)?.0 - pulp(arm, "thumb_distal", "thumb_tip", q, thickness)?.0)
}

/// Where on the thumb's pulp the contact lies: the angle from the pulp's
/// volar pole to the contact, degrees (over 90°, the contact is on the
/// nail's side).
#[allow(clippy::type_complexity)]
fn facing_miss(
    arm: &Arm,
    q: &DVector<f64>,
    on: &dyn Fn(&DVector<f64>) -> Result<Target, Box<dyn Error>>,
    thickness: f64,
) -> Result<f64, Box<dyn Error>> {
    let normal = on(q)?.1;
    let volar = pad(arm, "thumb_distal", "thumb_tip", q, thickness)?.1;
    Ok(volar.angle(&(-normal)).to_degrees())
}

/// The tip and palmar pinches' target (hand H2g): the thumb's pulp ball
/// against the index's, the contact along the line of their centres.
fn pulp_to_pulp(arm: &Arm, q: &DVector<f64>, thickness: f64) -> Result<Target, Box<dyn Error>> {
    let index = pulp(arm, "index_distal", "index_tip", q, thickness)?.0;
    let thumb = pulp(arm, "thumb_distal", "thumb_tip", q, thickness)?.0;
    let normal = (thumb - index).normalize();
    Ok((index + normal * 2.0 * thickness, normal))
}

/// The coordinates `moving` changed from `q` (least change, damped
/// Gauss–Newton) until the thumb's pad meets the target `on` gives in the
/// changed pose (hand H2e: the target moves with the index when the index's
/// coordinates are among them; since hand H2g the pulp's centre, [`pulp`]).
#[allow(clippy::type_complexity)]
fn pads_to(
    arm: &Arm,
    q: &DVector<f64>,
    moving: &[usize],
    on: &dyn Fn(&DVector<f64>) -> Result<Target, Box<dyn Error>>,
    thickness: f64,
) -> Result<DVector<f64>, Box<dyn Error>> {
    let gap = |q: &DVector<f64>| -> Result<Vector3<f64>, Box<dyn Error>> {
        pad_gap(arm, q, on, thickness)
    };
    let mut q = q.clone();
    for _ in 0..80 {
        let miss = gap(&q)?;
        if miss.norm() < 1e-6 {
            break;
        }
        let mut jac = DMatrix::zeros(miss.len(), moving.len());
        for (k, &c) in moving.iter().enumerate() {
            let mut moved = q.clone();
            moved[c] += 1e-6;
            // The pad's approach: minus the gap's change.
            let column = (miss - gap(&moved)?) / 1e-6;
            jac.set_column(k, &column);
        }
        // Least change: J^T (J J^T + λ I)^-1 miss.
        let jjt = &jac * jac.transpose() + DMatrix::identity(miss.len(), miss.len()) * 1e-8;
        let step = jac.transpose()
            * jjt
                .lu()
                .solve(&DVector::from_column_slice(miss.as_slice()))
                .ok_or("singular")?;
        let scale = (0.1 / step.amax()).min(1.0);
        for (k, &c) in moving.iter().enumerate() {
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
    unbalanced: &[&str],
) -> Result<(f64, Vec<(String, f64)>), Box<dyn Error>> {
    let mut coordinates = Vec::new();
    for name in PINCH_COORDINATES {
        if unbalanced.contains(&name) {
            continue;
        }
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

/// Hand H2g, a diagnosis: the pattern's muscles at their ceiling (at least
/// 99 per cent of what they can exert in pose `q`), each with its force, its
/// ceiling there, its peak isometric force and its fibres' normalised
/// length; and the thumb's long flexor and extensors (FPL, EPL), whose
/// balance holds the IP, whatever they carry.
fn limits(
    arm: &Arm,
    q: &DVector<f64>,
    pattern: &[(String, f64)],
) -> Result<String, Box<dyn Error>> {
    let mut out = Vec::new();
    for (muscle, force) in pattern {
        let ceiling = common::lp::capacity(arm, muscle, q)?;
        let at_ceiling = ceiling > 0.0 && *force >= 0.99 * ceiling;
        if !(at_ceiling
            || muscle == "flexor_pollicis_longus"
            || muscle == "extensor_pollicis_longus")
        {
            continue;
        }
        let index = arm.muscle(muscle).ok_or("no muscle")?;
        let p = &arm.model.muscles()[index].parameters;
        let length = common::path_length(arm, muscle, q)?;
        let norm = (length - p.tendon_slack_length) / p.optimal_fiber_length;
        let ip = common::moment_arm(arm, muscle, "thumb_ip_flexion", q).unwrap_or(0.0);
        out.push(format!(
            "{muscle}{} {force:.0} of {ceiling:.0} N (peak {:.0} N, fibres at {norm:.2} of optimal; IP lever {:+.1} mm)",
            if at_ceiling { " at its ceiling," } else { "" },
            p.max_isometric_force,
            ip * 1e3
        ));
    }
    Ok(out.join("; "))
}

/// The conjunct internal rotation the model's CMC axes carry per unit of
/// flexion and of abduction at the CMC's zero (build report, hand H2e:
/// 0.363 and 0.425; crisco2015's elevations give 0.358 and 0.423), taken
/// out of cooney1981's pronation, which is the whole axial rotation, to
/// give the model's third coordinate.
const CONJUNCT: [f64; 2] = [0.363, 0.425];

/// The thumb and index posed for a pinch from measured postures (hand
/// H2c; hand H2e): the index at `index` (MCP, PIP, DIP degrees, no
/// deviation), the thumb's CMC at `cmc` (cooney1981's flexion, abduction
/// and pronation, the pronation less the conjunct rotation the axes carry,
/// [`CONJUNCT`]) and its MCP flexion, MCP abduction and IP at `thumb`; then
/// the thumb's six and the index's four coordinates moved by least change
/// ([`pads_to`]) until the thumb's pad meets the target `on` gives. The
/// postures come from different people and studies, so the two digits meet
/// halfway rather than the thumb alone. Returns the pose and how far each
/// moved coordinate moved from the measured posture (degrees).
#[allow(clippy::type_complexity)]
fn posed_pinch(
    arm: &Arm,
    index: [f64; 3],
    cmc: [f64; 3],
    thumb: [f64; 3],
    thickness: f64,
    on: &dyn Fn(&DVector<f64>) -> Result<Target, Box<dyn Error>>,
) -> Result<(DVector<f64>, Vec<(String, f64)>), Box<dyn Error>> {
    let rotation = cmc[2] - CONJUNCT[0] * cmc[0] - CONJUNCT[1] * cmc[1];
    let mut q = arm.reference_pose();
    for (name, degrees) in [
        ("elbow_flexion", 90.0),
        ("index_mcp_flexion", index[0]),
        ("index_mcp_deviation", 0.0),
        ("index_pip_flexion", index[1]),
        ("index_dip_flexion", index[2]),
        ("thumb_cmc_flexion", cmc[0]),
        ("thumb_cmc_abduction", cmc[1]),
        ("thumb_cmc_rotation", rotation),
        ("thumb_mcp_flexion", thumb[0]),
        ("thumb_mcp_abduction", thumb[1]),
        ("thumb_ip_flexion", thumb[2]),
    ] {
        let c = arm.coordinate(name).ok_or("no coordinate")?;
        let [low, high] = arm.coordinates[c].range;
        q[c] = f64::to_radians(degrees).clamp(low, high);
    }
    let measured = q.clone();
    let names: Vec<&str> = THUMB.iter().copied().chain(INDEX).collect();
    let moving: Vec<usize> = names
        .iter()
        .map(|n| arm.coordinate(n).ok_or("no coordinate"))
        .collect::<Result<_, _>>()?;
    let at_measured = pad_gap(arm, &measured, on, thickness)?.norm();
    println!(
        "  at the measured postures (the CMC at cooney1981's {cmc:?}°, rotation coordinate {rotation:.1}°) the pulps are {:.1} mm from touching, the contact's line {:.0}° from the thumb pulp's volar pole",
        at_measured * 1e3,
        facing_miss(arm, &measured, on, thickness)?
    );
    // From the measured posture, and from starts on a grid over the CMC's
    // ranges about it (hand H2d), so that the search does not stop at a
    // range's end; of the starts that meet the pad, the posture nearest the
    // measured one (least summed squared change), or else the nearest
    // approach.
    let cmc_index = &moving[..3];
    let mut best: Option<(bool, f64, DVector<f64>)> = None;
    for fe in (-2..=2).map(|k| f64::from(k) * 10.0) {
        for aa in (-2..=2).map(|k| f64::from(k) * 10.0) {
            for rot in (-2..=2).map(|k| f64::from(k) * 15.0) {
                let mut start = measured.clone();
                for (&c, by) in cmc_index.iter().zip([fe, aa, rot]) {
                    let [low, high] = arm.coordinates[c].range;
                    start[c] = (measured[c] + by.to_radians()).clamp(low, high);
                }
                let found = pads_to(arm, &start, &moving, on, thickness)?;
                let miss = pad_gap(arm, &found, on, thickness)?.norm();
                let change: f64 = moving
                    .iter()
                    .map(|&c| (found[c] - measured[c]).to_degrees().powi(2))
                    .sum();
                // Hand H2g: met only with the contact on the thumb pulp's
                // volar half (not its nail's side).
                let met = miss < 1e-4 && facing_miss(arm, &found, on, thickness)? <= 90.0;
                let better = match &best {
                    None => true,
                    Some((was_met, score, _)) => match (met, was_met) {
                        (true, false) => true,
                        (false, true) => false,
                        (true, true) => change < *score,
                        (false, false) => miss < *score,
                    },
                };
                if better {
                    best = Some((met, if met { change } else { miss }, found));
                }
            }
        }
    }
    let q = best.ok_or("no posture")?.2;
    let moved = names
        .iter()
        .zip(&moving)
        .map(|(n, &c)| (n.to_string(), (q[c] - measured[c]).to_degrees()))
        .collect();
    Ok((q, moved))
}

/// The coordinates a pinch's muscles balance.
const PINCH_COORDINATES: [&str; 10] = [
    "thumb_cmc_flexion",
    "thumb_cmc_abduction",
    "thumb_cmc_rotation",
    "thumb_mcp_flexion",
    "thumb_mcp_abduction",
    "thumb_ip_flexion",
    "index_mcp_flexion",
    "index_mcp_deviation",
    "index_pip_flexion",
    "index_dip_flexion",
];

/// The index's four coordinates.
const INDEX: [&str; 4] = [
    "index_mcp_flexion",
    "index_mcp_deviation",
    "index_pip_flexion",
    "index_dip_flexion",
];

/// cooney1981's measured CMC postures (19 adults, 9 M and 10 F, 22-39 y,
/// biplane radiographs; Table III, flexion, abduction, pronation, degrees):
/// tip pinch 28.0 (13), -18.2 (10), 18.7 (9); lateral (key) pinch 20.5 (10),
/// -23.2 (5), 13.6 (9). The ISB's first-CMC frame is Cooney's
/// (wu-isb-upper-limb-2005), which halilaj2013's refines from the saddle's
/// curvature; since hand H2e the model's CMC axes are laid in it, so the
/// postures are taken as the model's (Cooney reconstructed his trapezial
/// frame from the third metacarpal with cadaver offsets, and finds the axial
/// rotation the least accurate). Cooney measured no pad-to-pad pinch; the
/// palmar pinch takes the tip pinch's CMC (judgement).
const COONEY_TIP: [f64; 3] = [28.0, -18.2, 18.7];
const COONEY_LATERAL: [f64; 3] = [20.5, -23.2, 13.6];

/// The thumb's six coordinates (the CMC's axial rotation since hand H2d).
const THUMB: [&str; 6] = [
    "thumb_cmc_flexion",
    "thumb_cmc_abduction",
    "thumb_cmc_rotation",
    "thumb_mcp_flexion",
    "thumb_mcp_abduction",
    "thumb_ip_flexion",
];

/// The pooled norm of men and women, equal weights (derived: the mixture's
/// mean and SD, its spread including the sexes' difference), kg.
fn pooled(men: (f64, f64), women: (f64, f64)) -> (f64, f64) {
    let mean = (men.0 + women.0) / 2.0;
    let variance = (men.1 * men.1 + women.1 * women.1) / 2.0 + ((men.0 - women.0) / 2.0).powi(2);
    (mean, variance.sqrt())
}

/// Hand H2g, reported (R28a section 4): the thumb's strength without its
/// IP, as `li2003thumbmotor` measured it (abstract only: 8 adults, the
/// largest isometric force at the thumb's IP in 16 directions in the
/// transverse plane; flexion 104.8 (14.2) N, the largest; extension,
/// abduction and adduction 24.8, 57.2 and 46.2 per cent of it). The force
/// is applied at the IP's centre, so only the CMC's and MCP's muscles hold
/// it (the IP balanced with no load). The posture is the CMC's zero with
/// the MCP and IP straight (judgement: the abstract gives none); flexion is
/// the way the IP's centre moves as the MCP flexes, abduction the way it
/// moves as the CMC abducts. Not a test until the full text is read.
#[test]
fn the_thumbs_force_at_its_ip_compared_with_li2003() -> TestResult {
    let arm = hand_arm()?;
    let mut q = arm.reference_pose();
    for name in THUMB {
        q[arm.coordinate(name).ok_or("no coordinate")?] = 0.0;
    }
    let coordinates: Vec<usize> = THUMB
        .iter()
        .map(|n| arm.coordinate(n).ok_or("no coordinate"))
        .collect::<Result<_, _>>()?;
    let muscles = crossing(&arm, &coordinates, &q)?;
    let rows = DMatrix::from_fn(coordinates.len(), muscles.len(), |i, j| {
        common::moment_arm(&arm, &muscles[j], &arm.coordinates[coordinates[i]].name, &q)
            .unwrap_or(f64::NAN)
    });
    let upper = muscles
        .iter()
        .map(|m| common::lp::capacity(&arm, m, &q))
        .collect::<Result<Vec<_>, _>>()?;
    let skeleton = arm.model.skeleton();
    let kinematics = skeleton.kinematics(&q)?;
    let distal = arm.body("thumb_distal").ok_or("no body")?.link;
    let ip = *kinematics.origin(distal)?;
    // The IP centre's motion per radian of MCP flexion and of CMC abduction.
    let moved = |name: &str| -> Result<Vector3<f64>, Box<dyn Error>> {
        let mut turned = q.clone();
        turned[arm.coordinate(name).ok_or("no coordinate")?] += 1e-6;
        Ok((*skeleton.kinematics(&turned)?.origin(distal)? - ip) / 1e-6)
    };
    let flexion = moved("thumb_mcp_flexion")?.normalize();
    let abduction = moved("thumb_cmc_abduction")?;
    let abduction = (abduction - flexion * flexion.dot(&abduction)).normalize();
    let mut found = Vec::new();
    for (label, direction, measured) in [
        ("flexion", flexion, 104.8),
        ("extension", -flexion, 104.8 * 0.248),
        ("abduction", abduction, 104.8 * 0.572),
        ("adduction", -abduction, 104.8 * 0.462),
    ] {
        // The thumb pushes along `direction`; the load pushes it back.
        let load = generalised(&arm, "thumb_proximal", &ip, &(-direction), &q)?;
        let goal = DVector::from_iterator(coordinates.len(), coordinates.iter().map(|&c| -load[c]));
        let force = common::lp::largest(&rows, &goal, &upper)
            .map(|(f, _)| f)
            .unwrap_or(f64::NAN);
        // A diagnosis: with one coordinate held.
        let mut held = Vec::new();
        for (skip, name) in THUMB.iter().enumerate() {
            let keep: Vec<usize> = (0..coordinates.len()).filter(|&i| i != skip).collect();
            let sub_rows = DMatrix::from_fn(keep.len(), muscles.len(), |i, j| rows[(keep[i], j)]);
            let sub_goal = DVector::from_iterator(keep.len(), keep.iter().map(|&i| goal[i]));
            if let Some((f, _)) = common::lp::largest(&sub_rows, &sub_goal, &upper) {
                held.push(format!("{name} {f:.1}"));
            }
        }
        found.push(format!(
            "{label} {force:.1} N (li2003thumbmotor {measured:.1}; with one held: {})",
            held.join(", ")
        ));
    }
    println!(
        "the thumb's force at its IP, the CMC at zero (a report): {}",
        found.join(", ")
    );
    Ok(())
}

/// T-P1 and T-P2 (R22c; massywestropp2023, full, 520 adults; 18–25 y: tip
/// pinch men 6.8 (2.1), women 4.8 (1.7) kg; palmar pinch men 8.5 (2.3),
/// women 6.5 (1.8) kg; key pinch men 9.8 (2.2), women 7.1 (1.6) kg), each
/// within 1 SD of the two sexes' pooled norm (the default is the mean of the
/// measured distribution; the sexes are kept for personalisation). The
/// pinch gauge's paper gives no digit posture, so the postures are measured
/// ones from other studies (hand H2c), the thumb's CMC at cooney1981's
/// (hand H2e; [`COONEY_TIP`]), and the thumb and index meeting by least
/// change from them ([`posed_pinch`]):
/// - tip pinch: the index at chao1989's tip pinch (MCP 48°, PIP 50°, DIP
///   25°; as lee2015jung reprints it), the thumb at valerocuevas2003's
///   opposition, tip to tip (MCP 24°, MCP abduction 6°, IP 51°; 7 adults),
///   the thumb's pad on the index's;
/// - palmar (pad to pad) pinch: the index at chao1989's pulp pinch (48°,
///   50°, 0°), the thumb at nataraj2015's pad-to-pad pinch (MCP −6.3°, MCP
///   abduction −0.4°, IP −3.4°; 13 men);
/// - key pinch: the index at chao1989's key pinch (20°, 35°, 20°), the
///   thumb at valerocuevas2003's key pinch (MCP 17°, abduction 0°, IP 23°),
///   its pad on the radial side of the index's middle phalanx, 8 mm out
///   from the bone's line (judgement), as that paper defines the key pinch.
///
/// Hand H2g: the contact is like for like with a gauge's flat jaws. Each
/// pulp is a ball ([`pulp`]); the force runs along the line through the
/// balls' centres (tip and palmar) or square to the index's side (key), and
/// the posture must put the contact on the thumb pulp's volar half. Before,
/// the force ran along the index pad's normal wherever the thumb's pad
/// faced, and in the tip pinch the index then pushed on the thumb's nail
/// side: its push flexed the thumb's IP (19.1 mm per newton), so FPL
/// carried nothing.
#[test]
fn pinch_between_the_thumb_and_the_index_against_the_norms() -> TestResult {
    let arm = hand_arm()?;
    let thickness = arm.definition.hand.as_ref().ok_or("no hand")?.handle_pad;
    let kg = 9.80665;
    let report_pose = |q: &DVector<f64>, moved: &[(String, f64)]| -> String {
        moved
            .iter()
            .map(|(n, by)| {
                let c = arm.coordinate(n).unwrap_or(0);
                format!("{n} {:.1}° (moved {by:+.1}°)", q[c].to_degrees())
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let pattern_of = |pattern: &[(String, f64)]| -> String {
        pattern
            .iter()
            .filter(|(_, f)| *f > 0.5)
            .map(|(m, f)| format!("{m} {f:.0} N"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let mut misses = Vec::new();
    // Tip and palmar pinch: the thumb's pad on the index's.
    for (name, index, thumb, men, women) in [
        (
            "tip",
            [48.0, 50.0, 25.0],
            [24.0, 6.0, 51.0],
            (6.8, 2.1),
            (4.8, 1.7),
        ),
        (
            "palmar",
            [48.0, 50.0, 0.0],
            [-6.3, -0.4, -3.4],
            (8.5, 2.3),
            (6.5, 1.8),
        ),
    ] {
        println!("{name} pinch:");
        let on = |q: &DVector<f64>| -> Result<Target, Box<dyn Error>> {
            pulp_to_pulp(&arm, q, thickness)
        };
        let (q, moved) = posed_pinch(&arm, index, COONEY_TIP, thumb, thickness, &on)?;
        // Hand H2g: the contact on the line of the pulps' centres, and its
        // normal out of the index (before: the index pad's volar pole and
        // its volar normal, whatever the thumb's pad faced).
        let apart = pad_gap(&arm, &q, &on, thickness)?.norm();
        let index_centre = pulp(&arm, "index_distal", "index_tip", &q, thickness)?;
        let index_volar = on(&q)?.1;
        let index_pad = index_centre.0 + index_volar * thickness;
        let thumb_pad = index_pad;
        let (thumb_side, index_side) = (
            facing_miss(&arm, &q, &on, thickness)?,
            index_centre.1.angle(&index_volar).to_degrees(),
        );
        println!(
            "{name} pinch posture: {}; pulps {:.2} mm from touching, the contact {thumb_side:.0}° from the thumb pulp's volar pole and {index_side:.0}° from the index's",
            report_pose(&q, &moved),
            apart * 1e3
        );
        if apart > 1e-3 || thumb_side > 90.0 || index_side > 90.0 {
            misses.push(format!(
                "the {name} pinch's pulps stay {:.1} mm apart, the contact {thumb_side:.0}° and {index_side:.0}° from their volar poles",
                apart * 1e3
            ));
        }
        // Hand H2d: in the nearest posture a tendon may lie inside a pulley
        // (the posture is at the ends of the CMC's ranges); that is reported
        // as a miss, not an error.
        let (force, pattern) = match largest_pinch(
            &arm,
            &q,
            &thumb_pad,
            "index_distal",
            &index_pad,
            &(-index_volar),
            &[],
        ) {
            Ok(found) => found,
            Err(error) => {
                println!("{name} pinch: no force computed in that posture ({error})");
                misses.push(format!("the {name} pinch cannot be computed ({error})"));
                continue;
            }
        };
        // Hand H2g, a diagnosis: the muscles at their ceiling, and the
        // pinch's own moment per newton at each thumb coordinate.
        println!("{name} pinch limits: {}", limits(&arm, &q, &pattern)?);
        let on_thumb = generalised(&arm, "thumb_distal", &thumb_pad, &index_volar, &q)?;
        println!(
            "{name} pinch's moment on the thumb per newton (mm, + the coordinate's way): {}",
            THUMB
                .iter()
                .map(|n| arm
                    .coordinate(n)
                    .map(|c| format!("{n} {:+.1}", on_thumb[c] * 1e3))
                    .unwrap_or_default())
                .collect::<Vec<_>>()
                .join(", ")
        );
        // A diagnosis: the pinch with one coordinate at a time held (not
        // balanced by the muscles), to show which binds.
        let mut binding = Vec::new();
        for held_one in PINCH_COORDINATES {
            if let Ok((held, _)) = largest_pinch(
                &arm,
                &q,
                &thumb_pad,
                "index_distal",
                &index_pad,
                &(-index_volar),
                &[held_one],
            ) {
                binding.push(format!("{held_one} {held:.1}"));
            }
        }
        println!(
            "{name} pinch with one coordinate held (a diagnosis), N: {}",
            binding.join(", ")
        );
        // Hand H2f: with the CMC's axial rotation held, which binds next.
        let mut next = Vec::new();
        for held_one in PINCH_COORDINATES {
            if held_one == "thumb_cmc_rotation" {
                continue;
            }
            if let Ok((held, _)) = largest_pinch(
                &arm,
                &q,
                &thumb_pad,
                "index_distal",
                &index_pad,
                &(-index_volar),
                &["thumb_cmc_rotation", held_one],
            ) {
                next.push(format!("{held_one} {held:.1}"));
            }
        }
        println!(
            "{name} pinch with the CMC rotation and one more held (a diagnosis), N: {}",
            next.join(", ")
        );
        let (mean, sd) = pooled(men, women);
        println!(
            "{name} pinch {force:.1} N = {:.2} kg ({:+.2} SD of the pooled {mean:.2} ({sd:.2}) kg; massywestropp2023, 18-25 y: men {} ({}), women {} ({}) kg); {}",
            force / kg,
            (force / kg - mean) / sd,
            men.0,
            men.1,
            women.0,
            women.1,
            pattern_of(&pattern)
        );
        if (force / kg - mean).abs() > sd {
            misses.push(format!(
                "{name} pinch {:.2} kg against {mean:.2} ({sd:.2})",
                force / kg
            ));
        }
    }
    // Key pinch: the thumb's pad on the radial side of the index's middle
    // phalanx.
    let side_of = |q: &DVector<f64>| -> Result<(Vector3<f64>, Vector3<f64>), Box<dyn Error>> {
        let kinematics = arm.model.skeleton().kinematics(q)?;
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
        Ok(((pip + dip) / 2.0 + radial * 0.008, radial))
    };
    // Hand H2g: the thumb's pulp ball touches the index's side at the point
    // its pad met before, so its centre lies a pad's thickness further out.
    let on = |q: &DVector<f64>| -> Result<Target, Box<dyn Error>> {
        let (side, radial) = side_of(q)?;
        Ok((side + radial * 2.0 * thickness, radial))
    };
    println!("key pinch:");
    let (q, moved) = posed_pinch(
        &arm,
        [20.0, 35.0, 20.0],
        COONEY_LATERAL,
        [17.0, 0.0, 23.0],
        thickness,
        &on,
    )?;
    let (side, radial) = side_of(&q)?;
    let thumb_pad = side + radial * thickness;
    let apart = pad_gap(&arm, &q, &on, thickness)?.norm();
    let facing = facing_miss(&arm, &q, &on, thickness)?;
    println!(
        "key pinch posture: {}; the pulp {:.2} mm from touching, the contact {facing:.0}° from its volar pole",
        report_pose(&q, &moved),
        apart * 1e3
    );
    let (key, pattern) =
        match largest_pinch(&arm, &q, &thumb_pad, "index_middle", &side, &(-radial), &[]) {
            Ok(found) => found,
            Err(error) => {
                println!("key pinch: no force computed in that posture ({error})");
                misses.push(format!("the key pinch cannot be computed ({error})"));
                (f64::NAN, Vec::new())
            }
        };
    println!("key pinch limits: {}", limits(&arm, &q, &pattern)?);
    let on_thumb = generalised(&arm, "thumb_distal", &thumb_pad, &radial, &q)?;
    println!(
        "key pinch's moment on the thumb per newton (mm, + the coordinate's way): {}",
        THUMB
            .iter()
            .map(|n| arm
                .coordinate(n)
                .map(|c| format!("{n} {:+.1}", on_thumb[c] * 1e3))
                .unwrap_or_default())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let mut binding = Vec::new();
    for held_one in PINCH_COORDINATES {
        if let Ok((held, _)) = largest_pinch(
            &arm,
            &q,
            &thumb_pad,
            "index_middle",
            &side,
            &(-radial),
            &[held_one],
        ) {
            binding.push(format!("{held_one} {held:.1}"));
        }
    }
    println!(
        "key pinch with one coordinate held (a diagnosis), N: {}",
        binding.join(", ")
    );
    let mut next = Vec::new();
    for held_one in PINCH_COORDINATES {
        if held_one == "thumb_cmc_rotation" {
            continue;
        }
        if let Ok((held, _)) = largest_pinch(
            &arm,
            &q,
            &thumb_pad,
            "index_middle",
            &side,
            &(-radial),
            &["thumb_cmc_rotation", held_one],
        ) {
            next.push(format!("{held_one} {held:.1}"));
        }
    }
    println!(
        "key pinch with the CMC rotation and one more held (a diagnosis), N: {}",
        next.join(", ")
    );
    let (mean, sd) = pooled((9.8, 2.2), (7.1, 1.6));
    println!(
        "key pinch {key:.1} N = {:.2} kg ({:+.2} SD of the pooled {mean:.2} ({sd:.2}) kg; massywestropp2023, 18-25 y: men 9.8 (2.2), women 7.1 (1.6) kg); {}",
        key / kg,
        (key / kg - mean) / sd,
        pattern_of(&pattern)
    );
    if apart > 1e-3 || facing > 90.0 {
        misses.push(format!(
            "the key pinch's pulp stays {:.1} mm off, the contact {facing:.0}° from its volar pole",
            apart * 1e3
        ));
    }
    if key.is_nan() || (key / kg - mean).abs() > sd {
        misses.push(format!(
            "key pinch {:.2} kg against {mean:.2} ({sd:.2})",
            key / kg
        ));
    }
    assert!(misses.is_empty(), "{}", misses.join("; "));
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
    let q = at_wrist(&arm, &base, 0.0)?;
    let contacts = HandleContacts::new(&arm, &handle, &q, REACH)?;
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
    let (grip, _, _) = largest_grip(&arm, &handle, &q, &[], true, true)?;
    println!(
        "8.5 kg: the law asks {needed:.0} N of the fingers' contacts (margin {margin:.2}); they can hold {grip:.0} N with the wrist straight"
    );
    assert!((margin - 1.67).abs() < 1e-9);
    assert!(grip > needed, "the fingers cannot hold the curl's squeeze");
    Ok(())
}

/// Hand H2e: the contacts' friction (`HandleContacts::with_friction`). With
/// the pads stuck in a pressed pose, the friction adds nothing there; moved
/// sideways (the index's knuckle deviated 1°), the stuck pads pull the
/// finger back, and the restoring moment is at most what μ 0.45 times the
/// pads' normal forces can give on their levers.
#[test]
fn the_stuck_pads_resist_sliding_within_their_friction() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    let q = at_wrist(&arm, &base, 0.0)?;
    let plain = HandleContacts::new(&arm, &handle, &q, REACH)?;
    let mut pressed = q.clone();
    for joint in ["mcp_flexion", "pip_flexion", "dip_flexion"] {
        pressed[arm.coordinate(&format!("index_{joint}")).ok_or("no")?] += 2.0_f64.to_radians();
    }
    let stuck = plain.clone().with_friction(&arm, &pressed)?;
    assert!(stuck.has_friction() && !plain.has_friction());
    let skeleton = arm.model.skeleton();
    let deviation = arm.coordinate("index_mcp_deviation").ok_or("no")?;
    let moment = |contacts: &HandleContacts, q: &DVector<f64>| -> Result<f64, Box<dyn Error>> {
        let kinematics = skeleton.kinematics(q)?;
        let state = SkeletonState {
            skeleton,
            q,
            kinematics: &kinematics,
            motion: None,
        };
        let elements: Vec<std::sync::Arc<dyn ForceElement>> =
            vec![std::sync::Arc::new(contacts.clone())];
        let (on_links, _) = element_forces(&elements, &state)?;
        Ok(skeleton.generalized_force(q, &on_links)?[deviation])
    };
    let at_rest = (moment(&stuck, &pressed)?, moment(&plain, &pressed)?);
    let mut moved = pressed.clone();
    moved[deviation] += 1.0_f64.to_radians();
    let after = (moment(&stuck, &moved)?, moment(&plain, &moved)?);
    let kinematics = skeleton.kinematics(&moved)?;
    let state = SkeletonState {
        skeleton,
        q: &moved,
        kinematics: &kinematics,
        motion: None,
    };
    let normal: f64 = plain.normal_forces(&state)?.iter().sum();
    println!(
        "index deviation moment, stuck pads against normal only: {:.4} / {:.4} N m in the stuck pose, {:.4} / {:.4} N m deviated 1° (the index's pads press {normal:.1} N)",
        at_rest.0, at_rest.1, after.0, after.1
    );
    assert!(
        (at_rest.0 - at_rest.1).abs() < 1e-9,
        "friction in the pose the pads stuck in"
    );
    let friction_part = after.0 - after.1;
    assert!(
        friction_part < 0.0,
        "the stuck pads do not pull the finger back"
    );
    // Each pad lies within the finger's length (0.1 m) of the knuckle.
    assert!(friction_part.abs() <= 0.45 * normal * 0.1 + 1e-9);
    Ok(())
}

/// Hand H2f: the grip law's steering presses each finger with its measured
/// share of the squeeze (`kong2005grip`, 24 adults, maximal grip on 45 and
/// 50 mm cylinders, interpolated to the 48 mm handle; the lead's decision),
/// not every contact equally far: closed on the handle for the 8.5 kg
/// curl's 155 N, each finger's summed normal force is its share within half
/// a percentage point and the contacts push 155 N within 2 per cent (the
/// steering is exact at squeezes 10 N apart and interpolated between).
/// Reported: how each finger's force falls on its phalanges, against the
/// same table's phalanges pooled over the fingers (48 mm, derived: distal
/// 55, middle 25, proximal 20 per cent of the phalanges').
#[test]
fn the_steering_presses_each_finger_in_its_measured_share() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    let q = at_wrist(&arm, &base, 0.0)?;
    let contacts = HandleContacts::new(&arm, &handle, &q, REACH)?;
    let shares = contact_shares(&arm, &contacts)?;
    assert!((shares.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    let grip = FingerGrip::new(&arm, &contacts, &q)?;
    let squeeze = 155.0;
    let closed = grip.closed(&q, squeeze);
    let skeleton = arm.model.skeleton();
    let kinematics = skeleton.kinematics(&closed)?;
    let state = SkeletonState {
        skeleton,
        q: &closed,
        kinematics: &kinematics,
        motion: None,
    };
    let normals = contacts.normal_forces(&state)?;
    let total: f64 = normals.iter().sum();
    println!("closed for {squeeze:.0} N: the contacts push {total:.1} N");
    let mut misses = Vec::new();
    for finger in FINGERS {
        let (mut wanted, mut held) = (0.0, 0.0);
        let mut by_phalanx = Vec::new();
        for ((body, share), normal) in contacts.bodies().iter().zip(&shares).zip(&normals) {
            if body.starts_with(finger) {
                wanted += share;
                held += normal / total;
                by_phalanx.push(format!("{body} {normal:.1} N"));
            }
        }
        println!(
            "{finger}: {:.1} per cent of the squeeze (measured share {:.1}); {}",
            held * 100.0,
            wanted * 100.0,
            by_phalanx.join(", ")
        );
        if (held - wanted).abs() > 0.005 {
            misses.push(format!(
                "{finger} pushes {:.1} per cent against {:.1}",
                held * 100.0,
                wanted * 100.0
            ));
        }
    }
    assert!(
        (total - squeeze).abs() < 0.02 * squeeze,
        "{total:.1} N squeezed"
    );
    assert!(misses.is_empty(), "{}", misses.join("; "));
    Ok(())
}
