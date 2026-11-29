//! The skeleton labs: each reproduces its chapter's worked example through its
//! readouts, and each agrees with a result obtained another way (a closed
//! form, a conservation law or the published table).

#![allow(clippy::indexing_slicing)] // see the biomech crate root

use std::collections::HashMap;
use std::error::Error;
use std::f64::consts::PI;

use biomech::anthropometry::DE_LEVA_1996_MALE;
use biomech_labs::view::{Frame, Item};
use biomech_labs::{create, Lab};
use nalgebra::{Rotation3, Unit, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

const G: f64 = 9.81;

fn readout(frame: &Frame, label: &str) -> Result<f64, String> {
    frame
        .readouts
        .iter()
        .find(|r| r.label == label)
        .map(|r| r.value)
        .ok_or_else(|| format!("no readout named {label}"))
}

fn close(found: f64, expected: f64, tolerance: f64) -> Result<(), String> {
    if (found - expected).abs() <= tolerance {
        Ok(())
    } else {
        Err(format!("found {found}, expected {expected} ± {tolerance}"))
    }
}

/// Advances in display-sized steps until the lab posts a notice or `seconds` pass.
fn run(lab: &mut dyn Lab, seconds: f64) -> Result<Frame, Box<dyn Error>> {
    let steps = (seconds * 60.0).round() as usize;
    for _ in 0..steps {
        lab.advance(1.0 / 60.0)?;
        if !lab.frame().notice.is_empty() {
            break;
        }
    }
    Ok(lab.frame())
}

/// The book's reference person, from the published proportions: lengths (m),
/// masses (kg), centres of mass (m from the upper joint) and inertias about
/// the bending axis through each centre of mass (kg·m²), written out by hand.
struct Reference {
    upper_length: f64,
    upper_mass: f64,
    upper_com: f64,
    upper_inertia: f64,
    /// Forearm and hand together.
    limb_mass: f64,
    limb_com: f64,
    limb_inertia_about_elbow: f64,
    elbow_to_palm: f64,
}

fn reference() -> Reference {
    let (stature, body_mass): (f64, f64) = (1.75, 70.0);
    let group_stature = 1.741;
    // de Leva (1996), table 4, males.
    let upper_length = stature * 0.2817 / group_stature;
    let forearm_length = stature * 0.2689 / group_stature;
    let hand_length = stature * 0.0862 / group_stature;
    let (upper_mass, forearm_mass, hand_mass) =
        (0.0271 * body_mass, 0.0162 * body_mass, 0.0061 * body_mass);
    let forearm_com = 0.4574 * forearm_length;
    let elbow_to_palm = forearm_length + 0.79 * hand_length;
    let forearm_inertia = forearm_mass * (0.265 * forearm_length).powi(2);
    let hand_inertia = hand_mass * (0.513 * hand_length).powi(2);
    let limb_mass = forearm_mass + hand_mass;
    Reference {
        upper_length,
        upper_mass,
        upper_com: 0.5772 * upper_length,
        upper_inertia: upper_mass * (0.269 * upper_length).powi(2),
        limb_mass,
        limb_com: (forearm_mass * forearm_com + hand_mass * elbow_to_palm) / limb_mass,
        limb_inertia_about_elbow: forearm_inertia
            + forearm_mass * forearm_com.powi(2)
            + hand_inertia
            + hand_mass * elbow_to_palm.powi(2),
        elbow_to_palm,
    }
}

// ------------------------------------------------------------ inertia-axes

#[test]
fn inertia_lab_reproduces_the_cylinder_worked_example() -> TestResult {
    // 1.2 kg, 0.25 m long, 0.04 m radius, 0.1 N·m.
    let mut lab = create("inertia-axes")?;
    // Across the length, through one end: 0.00673 + 1.2 × 0.125² = 0.02548 kg·m².
    let frame = lab.frame();
    close(readout(&frame, "Inertia about the axis")?, 25.48, 1e-9)?;
    close(
        readout(&frame, "Angular acceleration")?,
        0.1 / 0.02548,
        1e-9,
    )?;
    // Across the length, through the centre of mass: 1.2 × (3 × 0.04² + 0.25²)/12.
    lab.set("pivot", 0.0)?;
    close(readout(&lab.frame(), "Inertia about the axis")?, 6.73, 1e-9)?;
    // Along the length: ½ × 1.2 × 0.04².
    lab.set("tilt", 0.0)?;
    let frame = lab.frame();
    close(readout(&frame, "Inertia about the axis")?, 0.96, 1e-9)?;
    close(
        readout(&frame, "Angular acceleration")?,
        0.1 / 0.00096,
        1e-6,
    )?;
    Ok(())
}

#[test]
fn inertia_lab_turns_as_constant_acceleration_predicts_and_conserves_energy() -> TestResult {
    for (pivot, tilt) in [(1.0, 90.0), (0.0, 90.0), (0.0, 0.0), (1.0, 45.0)] {
        let mut lab = create("inertia-axes")?;
        lab.set("pivot", pivot)?;
        lab.set("tilt", tilt)?;
        let inertia = readout(&lab.frame(), "Inertia about the axis")? / 1000.0;
        let frame = run(lab.as_mut(), 1.0)?;
        let t = frame.time;
        // θ = ½ (τ/I) t², ω = (τ/I) t.
        let expected = 0.5 * 0.1 / inertia * t * t;
        close(
            readout(&frame, "Angle turned")?.to_radians(),
            expected,
            1e-9 * expected.max(1.0),
        )?;
        close(
            readout(&frame, "Angular velocity")?,
            0.1 / inertia * t,
            1e-9 * (1.0 + 0.1 / inertia),
        )?;
        // Work–energy: everything the torque puts in is kinetic energy.
        let work = readout(&frame, "Work done by the torque")?;
        close(
            readout(&frame, "Kinetic energy")?,
            work,
            1e-9 * work.max(1.0),
        )?;
    }
    // Halfway between the two principal directions the inertia is their average.
    let mut lab = create("inertia-axes")?;
    lab.set("pivot", 0.0)?;
    lab.set("tilt", 45.0)?;
    close(
        readout(&lab.frame(), "Inertia about the axis")?,
        0.5 * (0.96 + 6.73),
        1e-9,
    )?;
    Ok(())
}

// ---------------------------------------------------------- rotation-order

#[test]
fn rotation_order_lab_reproduces_the_two_quarter_turns() -> TestResult {
    let person = reference();
    let reach = person.upper_length + person.elbow_to_palm;
    let lab = create("rotation-order")?;
    let frame = lab.frame();
    // Forward then sideways leaves the arm pointing forward.
    close(
        readout(&frame, "A then B: hand forward of the shoulder")?,
        reach,
        1e-12,
    )?;
    close(
        readout(&frame, "A then B: hand above the shoulder")?,
        0.0,
        1e-12,
    )?;
    close(readout(&frame, "A then B: hand to the right")?, 0.0, 1e-12)?;
    // Sideways then forward leaves it pointing out to the side.
    close(
        readout(&frame, "B then A: hand forward of the shoulder")?,
        0.0,
        1e-12,
    )?;
    close(
        readout(&frame, "B then A: hand above the shoulder")?,
        0.0,
        1e-12,
    )?;
    close(
        readout(&frame, "B then A: hand to the right")?,
        reach,
        1e-12,
    )?;
    close(
        readout(&frame, "Distance between the two hands")?,
        reach * 2.0_f64.sqrt(),
        1e-12,
    )?;
    // Each pair of quarter turns equals a single turn of 120°.
    close(readout(&frame, "A then B equals one turn of")?, 120.0, 1e-9)?;
    close(readout(&frame, "B then A equals one turn of")?, 120.0, 1e-9)?;
    close(
        readout(&frame, "Angle between the two final poses")?,
        120.0,
        1e-9,
    )?;
    Ok(())
}

#[test]
fn rotation_order_lab_agrees_with_matrix_products() -> TestResult {
    let person = reference();
    let hanging = Vector3::new(0.0, -(person.upper_length + person.elbow_to_palm), 0.0);
    let mut lab = create("rotation-order")?;
    for (a, b) in [(35.0_f64, 70.0_f64), (-60.0, 125.0), (180.0, -45.0)] {
        lab.set("forward", a)?;
        lab.set("sideways", b)?;
        let frame = lab.frame();
        let turn_a = Rotation3::from_axis_angle(&Vector3::z_axis(), a.to_radians());
        let turn_b =
            Rotation3::from_axis_angle(&Unit::new_normalize(-Vector3::x()), b.to_radians());
        let hands = [
            ("A then B", turn_b * turn_a * hanging),
            ("B then A", turn_a * turn_b * hanging),
        ];
        for (order, hand) in hands {
            close(
                readout(&frame, &format!("{order}: hand forward of the shoulder"))?,
                hand.x,
                1e-12,
            )?;
            close(
                readout(&frame, &format!("{order}: hand above the shoulder"))?,
                hand.y,
                1e-12,
            )?;
            close(
                readout(&frame, &format!("{order}: hand to the right"))?,
                hand.z,
                1e-12,
            )?;
        }
        let between = (turn_a * turn_b * (turn_b * turn_a).inverse()).angle();
        close(
            readout(&frame, "Angle between the two final poses")?,
            between.to_degrees(),
            1e-9,
        )?;
    }
    // With only one turn there is no order to choose.
    lab.set("sideways", 0.0)?;
    close(
        readout(&lab.frame(), "Distance between the two hands")?,
        0.0,
        1e-12,
    )?;
    close(
        readout(&lab.frame(), "Angle between the two final poses")?,
        0.0,
        1e-6,
    )?;
    Ok(())
}

// ------------------------------------------------------------- gimbal-lock

#[test]
fn gimbal_lab_reproduces_the_worked_example() -> TestResult {
    let mut lab = create("gimbal-lock")?;
    // Raised sideways by 60°: axes 1 and 3 are 30° apart and span a volume of cos 60°.
    let frame = lab.frame();
    close(
        readout(&frame, "Angle between axis 1 and axis 3")?,
        30.0,
        1e-9,
    )?;
    close(
        readout(&frame, "Volume spanned by the three axes")?,
        0.5,
        1e-12,
    )?;
    close(
        readout(&frame, "Independent directions of turning")?,
        3.0,
        0.0,
    )?;
    // Raised by 90° they coincide and one direction of turning is gone.
    lab.set("second", 90.0)?;
    let frame = lab.frame();
    close(
        readout(&frame, "Angle between axis 1 and axis 3")?,
        0.0,
        1e-5,
    )?;
    close(
        readout(&frame, "Volume spanned by the three axes")?,
        0.0,
        1e-12,
    )?;
    close(
        readout(&frame, "Independent directions of turning")?,
        2.0,
        0.0,
    )?;
    close(
        readout(&frame, "Turning rate when angles 1 and 3 rise together")?,
        0.0,
        1e-9,
    )?;
    Ok(())
}

#[test]
fn gimbal_lab_pose_freezes_at_the_lock_and_moves_elsewhere() -> TestResult {
    let quaternion = |frame: &Frame| -> Result<[f64; 4], String> {
        Ok([
            readout(frame, "Quaternion w")?,
            readout(frame, "Quaternion x")?,
            readout(frame, "Quaternion y")?,
            readout(frame, "Quaternion z")?,
        ])
    };
    let change = |second: f64| -> Result<(f64, f64), Box<dyn Error>> {
        let mut lab = create("gimbal-lock")?;
        lab.set("first", 20.0)?;
        lab.set("second", second)?;
        let before = lab.frame();
        let rate = readout(&before, "Turning rate when angles 1 and 3 rise together")?;
        let after = run(lab.as_mut(), 2.0)?;
        // Both angles really have changed, by 30°/s for 2 s.
        close(
            readout(&after, "Angle 1")? - readout(&before, "Angle 1")?,
            60.0,
            1e-9,
        )?;
        close(
            readout(&after, "Angle 3")? - readout(&before, "Angle 3")?,
            60.0,
            1e-9,
        )?;
        let (a, b) = (quaternion(&before)?, quaternion(&after)?);
        let norm: f64 = b.iter().map(|v| v * v).sum::<f64>().sqrt();
        close(norm, 1.0, 1e-12)?;
        let moved = a
            .iter()
            .zip(&b)
            .map(|(x, y)| (x - y).abs())
            .fold(0.0, f64::max);
        Ok((rate, moved))
    };
    // At the lock two of the three angles change and the arm does not move.
    let (rate, moved) = change(90.0)?;
    close(rate, 0.0, 1e-9)?;
    close(moved, 0.0, 1e-9)?;
    // Elsewhere the same change turns the arm, at the rate the geometry gives:
    // two unit axes (90° − angle 2) apart, driven at +30°/s and effectively
    // −30°/s, add to 2 × 30 × sin((90° − angle 2)/2).
    for second in [0.0_f64, 40.0, 75.0] {
        let (rate, moved) = change(second)?;
        let expected = 60.0 * ((90.0 - second) / 2.0).to_radians().sin();
        close(rate, expected, 1e-9)?;
        assert!(moved > 0.05, "angle 2 = {second}°: the arm should move");
    }
    Ok(())
}

// ----------------------------------------------------------- joint-gallery

#[test]
fn joint_gallery_reproduces_the_hinge_worked_example() -> TestResult {
    let person = reference();
    let lab = create("joint-gallery")?;
    // Elbow bent 60° with the upper arm hanging: the palm is a forearm-and-hand
    // length from the elbow, 60° forward of straight down.
    let frame = lab.frame();
    let angle = 60.0_f64.to_radians();
    close(
        readout(&frame, "Degrees of freedom of this joint")?,
        1.0,
        0.0,
    )?;
    close(
        readout(&frame, "Hand forward of the shoulder")?,
        person.elbow_to_palm * angle.sin(),
        1e-12,
    )?;
    close(
        readout(&frame, "Hand above the shoulder")?,
        -person.upper_length - person.elbow_to_palm * angle.cos(),
        1e-12,
    )?;
    close(
        readout(&frame, "Hand to the right of the shoulder")?,
        0.0,
        1e-12,
    )?;
    close(
        readout(&frame, "Distance from the joint to the hand")?,
        person.elbow_to_palm,
        1e-12,
    )?;
    Ok(())
}

#[test]
fn joint_gallery_joints_keep_the_distances_a_rigid_joint_must() -> TestResult {
    let person = reference();
    let hand = |frame: &Frame| -> Result<Vector3<f64>, String> {
        Ok(Vector3::new(
            readout(frame, "Hand forward of the shoulder")?,
            readout(frame, "Hand above the shoulder")?,
            readout(frame, "Hand to the right of the shoulder")?,
        ))
    };
    // Ball and socket: three freedoms, and the hand stays on a sphere about the
    // shoulder whose radius is fixed by the bent elbow (Pythagoras).
    let mut lab = create("joint-gallery")?;
    lab.set("joint", 2.0)?;
    let radius = person.upper_length.hypot(person.elbow_to_palm);
    let mut seen = Vec::new();
    for (first, second, third) in [
        (0.0, 0.0, 0.0),
        (90.0, 0.0, 0.0),
        (40.0, 75.0, -30.0),
        (150.0, 120.0, 90.0),
    ] {
        lab.set("first", first)?;
        lab.set("second", second)?;
        lab.set("third", third)?;
        let frame = lab.frame();
        close(
            readout(&frame, "Degrees of freedom of this joint")?,
            3.0,
            0.0,
        )?;
        close(
            readout(&frame, "Distance from the joint to the hand")?,
            radius,
            1e-12,
        )?;
        close(hand(&frame)?.norm(), radius, 1e-12)?;
        seen.push(hand(&frame)?);
    }
    // Raising the arm forward by 90° swings the bent forearm up to point straight up.
    close(seen[1].x, person.upper_length, 1e-12)?;
    close(seen[1].y, person.elbow_to_palm, 1e-12)?;
    // Pivot: one freedom; the hand circles the turning axis, so its distance
    // from a point on that axis never changes although the hand moves.
    lab.set("joint", 1.0)?;
    lab.set("first", 0.0)?;
    let start = lab.frame();
    lab.set("first", 150.0)?;
    let turned = lab.frame();
    close(
        readout(&turned, "Degrees of freedom of this joint")?,
        1.0,
        0.0,
    )?;
    close(
        readout(&turned, "Distance from the joint to the hand")?,
        readout(&start, "Distance from the joint to the hand")?,
        1e-12,
    )?;
    let moved = (hand(&turned)? - hand(&start)?).norm();
    assert!(moved > 0.01 && moved < 0.08, "the palm moved {moved} m");
    Ok(())
}

// ---------------------------------------------------------------- arm-pose

#[test]
fn arm_pose_lab_reproduces_the_forward_kinematics_worked_example() -> TestResult {
    let person = reference();
    let lab = create("arm-pose")?;
    let frame = lab.frame();
    // Shoulder raised 30°, elbow bent 60°: the forearm is horizontal.
    let (sin30, cos30) = 30.0_f64.to_radians().sin_cos();
    let elbow = (person.upper_length * sin30, -person.upper_length * cos30);
    close(
        readout(&frame, "Elbow forward of the shoulder")?,
        elbow.0,
        1e-12,
    )?;
    close(readout(&frame, "Elbow above the shoulder")?, elbow.1, 1e-12)?;
    close(
        readout(&frame, "Hand forward of the shoulder")?,
        elbow.0 + person.elbow_to_palm,
        1e-12,
    )?;
    close(readout(&frame, "Hand above the shoulder")?, elbow.1, 1e-12)?;
    close(
        readout(&frame, "Hand to the right of the shoulder")?,
        0.0,
        1e-12,
    )?;
    // The numbers printed in the chapter.
    close(
        readout(&frame, "Elbow forward of the shoulder")?,
        0.1416,
        5e-5,
    )?;
    close(readout(&frame, "Elbow above the shoulder")?, -0.2452, 5e-5)?;
    close(
        readout(&frame, "Hand forward of the shoulder")?,
        0.4803,
        5e-5,
    )?;
    Ok(())
}

#[test]
fn arm_pose_lab_obeys_the_law_of_cosines_for_any_shoulder_pose() -> TestResult {
    // With the palm unturned, shoulder–elbow–palm is a triangle with two fixed
    // sides, so the reach depends on the elbow angle alone.
    let person = reference();
    let mut lab = create("arm-pose")?;
    for (forward, sideways, twist, elbow) in [
        (0.0, 0.0, 0.0, 0.0_f64),
        (120.0, 35.0, -40.0, 85.0),
        (-30.0, 110.0, 60.0, 150.0),
        (75.0, 90.0, 15.0, 20.0),
    ] {
        lab.set("forward", forward)?;
        lab.set("sideways", sideways)?;
        lab.set("twist", twist)?;
        lab.set("elbow", elbow)?;
        let (a, b) = (person.upper_length, person.elbow_to_palm);
        let reach = (a * a + b * b + 2.0 * a * b * elbow.to_radians().cos()).sqrt();
        close(
            readout(&lab.frame(), "Straight-line distance, shoulder to hand")?,
            reach,
            1e-12,
        )?;
    }
    // Raising a straight arm sideways by 90° puts the hand out to the right.
    for (name, value) in [
        ("forward", 0.0),
        ("sideways", 90.0),
        ("twist", 0.0),
        ("elbow", 0.0),
    ] {
        lab.set(name, value)?;
    }
    close(
        readout(&lab.frame(), "Hand to the right of the shoulder")?,
        person.upper_length + person.elbow_to_palm,
        1e-12,
    )?;
    Ok(())
}

// ------------------------------------------------------------ two-link-arm

/// Mass matrix and gravity torques of the planar two-link arm from the
/// textbook formulas for two rigid links.
fn two_link_closed_form(person: &Reference, q1: f64, q2: f64) -> ([f64; 3], [f64; 2]) {
    let (m1, r1, i1, l1) = (
        person.upper_mass,
        person.upper_com,
        person.upper_inertia,
        person.upper_length,
    );
    let (m2, r2) = (person.limb_mass, person.limb_com);
    let about_elbow = person.limb_inertia_about_elbow;
    let coupling = m2 * l1 * r2 * q2.cos();
    (
        [
            i1 + m1 * r1 * r1 + about_elbow + m2 * l1 * l1 + 2.0 * coupling,
            about_elbow + coupling,
            about_elbow,
        ],
        [
            (m1 * r1 + m2 * l1) * G * q1.sin() + m2 * r2 * G * (q1 + q2).sin(),
            m2 * r2 * G * (q1 + q2).sin(),
        ],
    )
}

#[test]
fn two_link_lab_reproduces_the_release_worked_example() -> TestResult {
    let person = reference();
    let lab = create("two-link-arm")?;
    let frame = lab.frame();
    let ([m11, m12, m22], [g1, g2]) = two_link_closed_form(&person, 0.0, 60.0_f64.to_radians());
    close(readout(&frame, "Mass matrix: shoulder, M11")?, m11, 1e-12)?;
    close(readout(&frame, "Mass matrix: coupling, M12")?, m12, 1e-12)?;
    close(readout(&frame, "Mass matrix: elbow, M22")?, m22, 1e-12)?;
    // Released from rest: M q̈ = −gravity torques, solved by hand for a 2×2 system.
    let det = m11 * m22 - m12 * m12;
    let shoulder = (-g1 * m22 + g2 * m12) / det;
    let elbow = (-g2 * m11 + g1 * m12) / det;
    close(
        readout(&frame, "Shoulder angular acceleration")?,
        shoulder,
        1e-9,
    )?;
    close(readout(&frame, "Elbow angular acceleration")?, elbow, 1e-9)?;
    // The numbers printed in the chapter.
    close(m11, 0.3405, 5e-5)?;
    close(m12, 0.1133, 5e-5)?;
    close(m22, 0.0730, 5e-5)?;
    close(shoulder, 8.12, 5e-3)?;
    close(elbow, -45.77, 5e-3)?;
    Ok(())
}

#[test]
fn two_link_lab_conserves_energy_and_shows_coupling_without_gravity() -> TestResult {
    // Falling freely: kinetic plus potential energy stays at its starting value,
    // including after the pause at the straight elbow.
    let mut lab = create("two-link-arm")?;
    let paused = run(lab.as_mut(), 3.0)?;
    assert!(
        paused.notice.contains("straight"),
        "expected a pause, got: {}",
        paused.notice
    );
    assert!(readout(&paused, "Kinetic energy")? > 0.5);
    close(readout(&paused, "Energy unaccounted for")?, 0.0, 1e-8)?;
    let later = run(lab.as_mut(), 2.0)?;
    assert!(later.time > paused.time + 1.9);
    close(readout(&later, "Energy unaccounted for")?, 0.0, 1e-7)?;

    // No gravity, a torque at the shoulder only: the elbow accelerates although
    // nothing pushes on it, by −M12 τ / det(M).
    let person = reference();
    let mut lab = create("two-link-arm")?;
    lab.set("gravity", 1.0)?;
    lab.set("torque", 2.0)?;
    let frame = lab.frame();
    let ([m11, m12, m22], _) = two_link_closed_form(&person, 0.0, 60.0_f64.to_radians());
    let det = m11 * m22 - m12 * m12;
    close(
        readout(&frame, "Shoulder angular acceleration")?,
        2.0 * m22 / det,
        1e-9,
    )?;
    close(
        readout(&frame, "Elbow angular acceleration")?,
        -2.0 * m12 / det,
        1e-9,
    )?;
    close(readout(&frame, "Potential energy above hanging")?, 0.0, 0.0)?;
    // The work the torque does all becomes kinetic energy.
    let frame = run(lab.as_mut(), 0.3)?;
    let work = readout(&frame, "Work done by the shoulder torque")?;
    assert!(work > 0.1);
    close(readout(&frame, "Kinetic energy")?, work, 1e-8)?;
    Ok(())
}

// --------------------------------------------------------- segment-scaling

/// Numeric values of the anthropometry data file, keyed by `table.key`.
fn published() -> Result<HashMap<String, f64>, Box<dyn Error>> {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../models/anthropometry/segments.toml");
    let mut table = String::new();
    let mut values = HashMap::new();
    for line in std::fs::read_to_string(path)?.lines() {
        let line = line.trim();
        if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            table = name.to_string();
        } else if let Some((key, value)) = line.split_once('=') {
            if let Ok(number) = value.trim().parse::<f64>() {
                values.insert(format!("{table}.{}", key.trim()), number);
            }
        }
    }
    Ok(values)
}

#[test]
fn scaling_lab_reproduces_the_worked_example() -> TestResult {
    // 1.75 m, 70 kg, men's proportions.
    let lab = create("segment-scaling")?;
    let frame = lab.frame();
    for (label, expected, tolerance) in [
        ("Upper arm length", 0.2832, 5e-5),
        ("Upper arm mass", 1.897, 5e-4),
        ("Upper arm: centre of mass below the shoulder", 0.1634, 5e-5),
        ("Upper arm: inertia about its centre of mass", 11.01, 5e-3),
        ("Forearm length", 0.2703, 5e-5),
        ("Forearm mass", 1.134, 5e-4),
        ("Forearm: centre of mass below the elbow", 0.1236, 5e-5),
        ("Forearm: inertia about its centre of mass", 5.82, 5e-3),
        ("Hand length, wrist to knuckle", 0.0866, 5e-5),
        ("Hand mass", 0.427, 5e-4),
        ("Hand: centre of mass below the wrist", 0.0685, 5e-5),
        ("Hand: inertia about its centre of mass", 0.844, 5e-4),
        ("Whole arm: period of small swings", 1.278, 5e-4),
    ] {
        close(readout(&frame, label)?, expected, tolerance).map_err(|e| format!("{label}: {e}"))?;
    }
    Ok(())
}

#[test]
fn scaling_lab_returns_the_published_table_for_the_average_person() -> TestResult {
    let table = published()?;
    for (choice, group) in [(0.0, "de-leva-1996.male"), (1.0, "de-leva-1996.female")] {
        let get = |key: &str| {
            table
                .get(&format!("{group}.{key}"))
                .copied()
                .ok_or_else(|| format!("{group}.{key} is missing"))
        };
        let (stature, body_mass) = (
            get("group.mean_stature_m")?,
            get("group.mean_body_mass_kg")?,
        );
        let mut lab = create("segment-scaling")?;
        lab.set("group", choice)?;
        lab.set("stature", stature)?;
        lab.set("mass", body_mass)?;
        let frame = lab.frame();
        for (segment, length_label, mass_label, com_label, inertia_label) in [
            (
                "upper-arm",
                "Upper arm length",
                "Upper arm mass",
                "Upper arm: centre of mass below the shoulder",
                "Upper arm: inertia about its centre of mass",
            ),
            (
                "forearm",
                "Forearm length",
                "Forearm mass",
                "Forearm: centre of mass below the elbow",
                "Forearm: inertia about its centre of mass",
            ),
            (
                "hand",
                "Hand length, wrist to knuckle",
                "Hand mass",
                "Hand: centre of mass below the wrist",
                "Hand: inertia about its centre of mass",
            ),
        ] {
            let length = get(&format!("{segment}.mean_length_mm"))? / 1000.0;
            let mass = body_mass * get(&format!("{segment}.mass_percent_of_body_mass"))? / 100.0;
            let com = length
                * get(&format!(
                    "{segment}.com_from_proximal_end_percent_of_length"
                ))?
                / 100.0;
            let radius = length
                * get(&format!(
                    "{segment}.gyration_radius_transverse_percent_of_length"
                ))?
                / 100.0;
            close(readout(&frame, length_label)?, length, 1e-12)?;
            close(readout(&frame, mass_label)?, mass, 1e-12)?;
            close(readout(&frame, com_label)?, com, 1e-12)?;
            close(
                readout(&frame, inertia_label)?,
                1000.0 * mass * radius * radius,
                1e-9,
            )?;
        }
    }
    Ok(())
}

#[test]
fn scaling_lab_swing_period_depends_on_stature_and_not_on_body_mass() -> TestResult {
    // Time between upward zero crossings of the plotted swing.
    let measured = |lab: &mut dyn Lab| -> Result<f64, Box<dyn Error>> {
        let frame = run(lab, 3.5)?;
        let plot = frame
            .plots
            .iter()
            .find(|p| p.name == "swing")
            .ok_or("no swing plot")?;
        let points = &plot.series.first().ok_or("no series")?.points;
        let mut crossings = Vec::new();
        for pair in points.windows(2) {
            let ([t0, a0], [t1, a1]) = (pair[0], pair[1]);
            if a0 < 0.0 && a1 >= 0.0 {
                crossings.push(t0 + (t1 - t0) * a0 / (a0 - a1));
            }
        }
        match crossings.as_slice() {
            [first, second, ..] => Ok(second - first),
            _ => Err("the arm did not complete two swings".into()),
        }
    };
    let mut lab = create("segment-scaling")?;
    let small_swing = readout(&lab.frame(), "Whole arm: period of small swings")?;
    // A swing of half-width θ lasts longer than a small one by the factor 1 + θ²/16.
    let half_width = 10.0_f64.to_radians();
    let expected = small_swing * (1.0 + half_width * half_width / 16.0);
    close(measured(lab.as_mut())?, expected, 2e-4 * expected)?;
    // Heavier, same height: the same period. Taller: longer, as the square root of stature.
    lab.set("mass", 105.0)?;
    close(
        readout(&lab.frame(), "Whole arm: period of small swings")?,
        small_swing,
        1e-12,
    )?;
    lab.set("stature", 1.96)?;
    close(
        readout(&lab.frame(), "Whole arm: period of small swings")?,
        small_swing * (1.96_f64 / 1.75).sqrt(),
        1e-12,
    )?;
    // The scaled arm's ruler really is drawn in metres: the hand reaches the
    // scaled segment lengths below the shoulder.
    let frame = lab.frame();
    let lowest = frame
        .scene
        .iter()
        .filter_map(|item| match item {
            Item::Capsule { to, .. } => Some(to[1]),
            _ => None,
        })
        .fold(0.0, f64::min);
    let arm = DE_LEVA_1996_MALE.scaled(1.96, 105.0);
    close(
        lowest,
        -(arm.upper_arm.length + arm.forearm.length + arm.hand.length),
        1e-4,
    )?;
    Ok(())
}

// --------------------------------------------------------------- first-arm

#[test]
fn first_arm_lab_reproduces_the_worked_example() -> TestResult {
    let person = reference();
    let weight = 2.0;
    let lever = person.limb_mass * person.limb_com + weight * person.elbow_to_palm;
    let inertia = person.limb_inertia_about_elbow + weight * person.elbow_to_palm.powi(2);
    // Holding 2 kg with the forearm horizontal.
    let mut lab = create("first-arm")?;
    let frame = lab.frame();
    close(readout(&frame, "Elbow torque applied")?, lever * G, 1e-10)?;
    close(readout(&frame, "Elbow torque applied")?, 9.44, 5e-3)?;
    close(
        readout(&frame, "Torque needed to hold this pose")?,
        lever * G,
        1e-10,
    )?;
    // Lifting at a steady 30°/s: no extra torque, and power = torque × rate.
    lab.set("mode", 1.0)?;
    lab.advance(1.0 / 600.0)?;
    let frame = lab.frame();
    close(
        readout(&frame, "Power delivered by the torque")?,
        4.94,
        1e-2,
    )?;
    close(readout(&frame, "Angular acceleration")?, 0.0, 0.0)?;
    // A constant 12 N·m: more than holding needs, so the forearm rises.
    lab.set("mode", 2.0)?;
    let frame = lab.frame();
    close(
        readout(&frame, "Angular acceleration")?,
        (12.0 - lever * G) / inertia,
        1e-9,
    )?;
    close(readout(&frame, "Angular acceleration")?, 8.46, 5e-3)?;
    // Letting go.
    lab.set("torque", 0.0)?;
    let frame = lab.frame();
    close(
        readout(&frame, "Angular acceleration")?,
        -lever * G / inertia,
        1e-9,
    )?;
    close(readout(&frame, "Angular acceleration")?, -31.21, 5e-3)?;
    Ok(())
}

#[test]
fn first_arm_lab_accounts_for_all_the_energy() -> TestResult {
    let person = reference();
    let weight = 2.0;
    let lever = person.limb_mass * person.limb_com + weight * person.elbow_to_palm;
    let inertia = person.limb_inertia_about_elbow + weight * person.elbow_to_palm.powi(2);

    // Let go from horizontal: at the bottom all the lost height is speed,
    // ½ I ω² = (m r) g.
    let mut lab = create("first-arm")?;
    lab.set("mode", 2.0)?;
    lab.set("torque", 0.0)?;
    let bottom = run(lab.as_mut(), 2.0)?;
    assert!(
        bottom.notice.contains("straight"),
        "expected a pause, got: {}",
        bottom.notice
    );
    let speed = (2.0 * lever * G / inertia).sqrt();
    close(
        readout(&bottom, "Angular velocity")?.to_radians(),
        -speed,
        1e-3,
    )?;
    close(speed, 7.90, 5e-3)?;
    close(readout(&bottom, "Energy unaccounted for")?, 0.0, 1e-8)?;
    // It swings on as a pendulum and comes back; nothing is lost.
    let later = run(lab.as_mut(), 3.0)?;
    close(readout(&later, "Energy unaccounted for")?, 0.0, 1e-7)?;

    // Lifted steadily from 90° to 150°: the work done is the height gained.
    let mut lab = create("first-arm")?;
    lab.set("mode", 1.0)?;
    let top = run(lab.as_mut(), 5.0)?;
    close(readout(&top, "Elbow angle")?, 150.0, 1e-9)?;
    close(readout(&top, "Energy unaccounted for")?, 0.0, 1e-6)?;
    let gained = lever * G * (0.0 - 150.0_f64.to_radians().cos());
    close(readout(&top, "Work done by the torque")?, gained, 1e-6)?;
    close(
        readout(&top, "Potential energy above hanging")?,
        lever * G * (1.0 + 3.0_f64.sqrt() / 2.0),
        1e-9,
    )?;
    close(gained, 8.18, 5e-3)?;

    // A constant torque: work in = kinetic + potential gained, all the way to the stop.
    let mut lab = create("first-arm")?;
    lab.set("mode", 2.0)?;
    let end = run(lab.as_mut(), 5.0)?;
    assert!(end.notice.contains("150°"));
    close(readout(&end, "Energy unaccounted for")?, 0.0, 1e-8)?;
    close(
        readout(&end, "Work done by the torque")?,
        12.0 * (readout(&end, "Elbow angle")?.to_radians() - PI / 2.0),
        1e-9,
    )?;
    Ok(())
}

#[test]
fn first_arm_lab_holding_torque_is_weight_times_lever_arm_at_every_angle() -> TestResult {
    let person = reference();
    let mut lab = create("first-arm")?;
    for weight in [0.0, 2.0, 7.5] {
        lab.set("weight", weight)?;
        let lever = person.limb_mass * person.limb_com + weight * person.elbow_to_palm;
        for angle in [0.0_f64, 30.0, 90.0, 135.0] {
            lab.set("start", angle)?;
            close(
                readout(&lab.frame(), "Torque needed to hold this pose")?,
                lever * G * angle.to_radians().sin(),
                1e-10,
            )?;
        }
    }
    Ok(())
}
