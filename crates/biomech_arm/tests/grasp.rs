//! The lumped grasp (stage H1 of R18e; `biomech_arm::grasp`) against the
//! measurements it is to reproduce: grip strength, the tenodesis of the
//! fingers, and the long finger flexors' share when the hand holds a
//! weight by friction.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::grasp::{HandleContact, GRASP};
use biomech_arm::passive_range;
use biomech_arm::strength::{Protocol, VOLUNTARY};
use biomech_arm::Arm;
use common::hand::every_10_ms;
use common::{moment_arm, pose, strength_as, TestResult};
use nalgebra::DVector;

fn definition() -> Result<ArmDefinition, Box<dyn Error>> {
    common::variant::arm_definition()
}

/// The arm with the grasp added.
fn grasping_arm() -> Result<Arm, Box<dyn Error>> {
    Ok(Arm::assemble(definition()?.with_grasp()?, Tendon::Rigid)?)
}

#[test]
fn an_object_held_in_the_handle_sits_at_the_grip_and_closes_the_fingers_on_it() -> TestResult {
    // Grasp round 2: `grasping` closes the fingers on the handle to the
    // angle at which it pushes back with the squeeze, and carries the
    // object half at each contact. Their mean is the handle's centre, the
    // `grip` landmark at which the object was welded before, to within the
    // squeeze's closing; the arm keeps its mass; and nothing but the
    // reference angle of the grasp moves: with the fingers turned back to
    // the drawn angle every muscle is as long as with the grasp alone.
    let plain = definition()?;
    let held = plain.clone().grasping(2.0)?;
    let grasp = held.grasp.as_ref().ok_or("no grasp")?;
    let object = grasp.held.ok_or("nothing held")?;
    let grip = plain
        .landmarks
        .iter()
        .find(|mark| mark.name == "grip")
        .ok_or("no grip")?;
    let mean = (grasp.palm_contact() + grasp.finger_contact()) / 2.0;
    let off = (mean - nalgebra::Vector3::from(grip.at)).norm();
    println!(
        "squeeze {:.1} N; fingers closed to {:.3}°; the contacts' mean {:.3} mm from grip",
        object.squeeze,
        grasp.joint.reference_angle.to_degrees(),
        off * 1e3
    );
    // The fingers' contact turns with them past the closure, so the mean
    // moves with the squeeze over the contact's stiffness: 0.16 mm at grasp
    // round 2's 200 N/mm and 34 N, 1.07 mm at the measured 27 N/mm and the
    // grip law's 31 N (grasp round 3), the fingers closed 2.0° past 61°.
    assert!(off < 1.2e-3, "{} mm", off * 1e3);
    let mass =
        |definition: &ArmDefinition| -> f64 { definition.bodies.iter().map(|b| b.mass).sum() };
    assert!((mass(&held) - mass(&plain) - 2.0).abs() < 1e-12);
    let (alone, closed) = (grasping_arm()?, Arm::assemble(held.clone(), Tendon::Rigid)?);
    let drawn = alone.coordinates[alone.coordinate(GRASP).ok_or("no grasp")?].reference;
    for degrees in [0.0, 15.8, 61.0, 90.0] {
        let q = |arm: &Arm| with_grasp(arm, pose(arm, &[("elbow_flexion", 90.0)])?, degrees);
        let (a, b) = (q(&alone)?, q(&closed)?);
        for muscle in alone.model.muscles() {
            let index = closed.muscle(&muscle.name).ok_or("no muscle")?;
            let (la, lb) = (
                muscle.path.state(alone.model.skeleton(), &a)?.length,
                closed.model.muscles()[index]
                    .path
                    .state(closed.model.skeleton(), &b)?
                    .length,
            );
            assert!(
                (la - lb).abs() < 1e-9,
                "{} at {degrees}°: {la} against {lb}",
                muscle.name
            );
        }
    }
    assert!(grasp.joint.reference_angle > drawn);
    Ok(())
}

/// `q` with the grasp at `degrees`.
fn with_grasp(
    arm: &Arm,
    mut q: DVector<f64>,
    degrees: f64,
) -> Result<DVector<f64>, Box<dyn Error>> {
    q[arm.coordinate(GRASP).ok_or("no grasp")?] = degrees.to_radians();
    Ok(q)
}

#[test]
fn the_grasp_at_the_drawn_angle_changes_nothing_else() -> TestResult {
    // With the fingers as the atlas draws them, every muscle that was there
    // before pulls as before: the same tendon force at the same moment arm
    // about every joint the arm had. Hand H2r: since the lumped tendons take
    // up the PIP and DIP's excursion to the closure in their slack lengths
    // (`GraspTendon::interphalangeal_excursion`), their fibres at the drawn
    // angle are that much shorter on purpose; the construction is checked
    // without it, and the slack length's change by it is checked below.
    let before = common::variant::arm(Tendon::Rigid)?;
    let mut bare = definition()?;
    let mut excursions = Vec::new();
    if let Some(grasp) = bare.grasp.as_mut() {
        for tendon in &mut grasp.tendons {
            excursions.push((tendon.muscle.clone(), tendon.interphalangeal_excursion));
            tendon.interphalangeal_excursion = 0.0;
        }
    }
    let after = Arm::assemble(bare.with_grasp()?, Tendon::Rigid)?;
    let carrying = grasping_arm()?;
    for (muscle, excursion) in &excursions {
        let slack = |arm: &Arm| -> Result<f64, Box<dyn Error>> {
            Ok(arm.model.muscles()[arm.muscle(muscle).ok_or("no muscle")?]
                .parameters
                .tendon_slack_length)
        };
        let change = slack(&carrying)? - slack(&after)?;
        assert!(
            (change - excursion).abs() < 1e-9,
            "{muscle}: slack length changed {change} m, not {excursion} m"
        );
    }
    let drawn = after.coordinates[after.coordinate(GRASP).ok_or("no grasp")?].reference;
    for (elbow, wrist, deviation) in [(90.0, 0.0, 0.0), (30.0, -45.0, 10.0), (120.0, 50.0, -15.0)] {
        let angles = [
            ("elbow_flexion", elbow),
            ("wrist_flexion", wrist),
            ("wrist_deviation", deviation),
        ];
        let q_before = pose(&before, &angles)?;
        let q_after = with_grasp(&after, pose(&after, &angles)?, drawn.to_degrees())?;
        for coordinate in ["elbow_flexion", "wrist_flexion", "wrist_deviation"] {
            for muscle in before.model.muscles() {
                let (a, b) = (
                    pull(&before, &muscle.name, coordinate, &q_before)?,
                    pull(&after, &muscle.name, coordinate, &q_after)?,
                );
                // The long extensors' last point on the hand moves 15 mm
                // back from the knuckles (the atlas puts it on the knuckles'
                // axis), which changes their leverage about the deviation
                // axis, where no retinaculum holds them: extensor
                // digitorum's pull about it differs by 5.5 per cent with the
                // wrist straight.
                let extensor = [
                    "extensor_digitorum",
                    "extensor_indicis",
                    "extensor_digiti_minimi",
                ]
                .contains(&muscle.name.as_str());
                // (Extensor indicis lies on the deviation axis: there the
                // test allows 0.05 N·m as well.)
                let allowed = if extensor {
                    0.1 * a.abs() + 0.05
                } else {
                    1e-6 * a.abs().max(1e-3)
                };
                assert!(
                    (a - b).abs() <= allowed,
                    "{} about {coordinate} at {angles:?}: {a} against {b}",
                    muscle.name
                );
            }
        }
    }
    Ok(())
}

/// A muscle's fully active moment about `coordinate` in pose `q`.
fn pull(
    arm: &Arm,
    muscle: &str,
    coordinate: &str,
    q: &DVector<f64>,
) -> Result<f64, Box<dyn Error>> {
    let index = arm.muscle(muscle).ok_or("no muscle")?;
    let unit = &arm.model.muscles()[index];
    let path = unit.path.state(arm.model.skeleton(), q)?;
    let force = unit
        .parameters
        .equilibrium(path.length, 0.0, 1.0)
        .map_err(|error| format!("{muscle}: {error}"))?
        .tendon_force;
    Ok(force * path.moment_arms[arm.coordinate(coordinate).ok_or("no coordinate")?])
}

#[test]
fn moment_arms_at_the_knuckles_are_the_measured_ones() -> TestResult {
    // lee2015-finger, Table 2 (index MCP, mean over 0 to 90 degrees): FDS
    // 12.4, FDP 11.5, extensor -7.4 mm. The tendons are held at the
    // knuckles, so they keep them over the whole range. Hand round H2s: the
    // lumped interossei take H2's measured levers (an1983 through
    // valerocuevas1998, Table 1: dorsal 2.00, palmar 4.00 mm) weighted by
    // H2's PCSAs, 2.57 mm, in place of lee2015-finger's 6.6 mm, a model value
    // fitted to what deshpande2008 and mirakhorlo2018 show is an1983's
    // lumbrical curve.
    let arm = grasping_arm()?;
    for (muscle, measured) in [
        ("flexor_digitorum_superficialis", 12.4),
        ("flexor_digitorum_profundus", 11.5),
        ("extensor_digitorum", -7.4),
        ("extensor_indicis", -7.4),
        ("extensor_digiti_minimi", -7.4),
        ("interossei", 2.57),
    ] {
        for degrees in [0.0, 30.0, 61.0, 90.0] {
            let q = with_grasp(&arm, pose(&arm, &[("elbow_flexion", 90.0)])?, degrees)?;
            let found = moment_arm(&arm, muscle, GRASP, &q)? * 1e3;
            assert!(
                (found - measured).abs() < 0.05,
                "{muscle} at {degrees}°: {found:.2} mm"
            );
        }
    }
    Ok(())
}

/// Grip force: the largest closing moment at the knuckles, with the fingers
/// on the handle, over the squeeze's lever.
fn grip(arm: &Arm, wrist: f64) -> Result<f64, Box<dyn Error>> {
    grip_with_the_elbow_at(arm, 90.0, wrist)
}

/// [`grip`] with the elbow at `elbow` degrees of flexion (hand round H2v).
fn grip_with_the_elbow_at(arm: &Arm, elbow: f64, wrist: f64) -> Result<f64, Box<dyn Error>> {
    let grasp = arm.definition.grasp.as_ref().ok_or("no grasp")?;
    let q = with_grasp(
        arm,
        pose(arm, &[("elbow_flexion", elbow), ("wrist_flexion", wrist)])?,
        grasp.handle.closure.to_degrees(),
    )?;
    let (closing, _) = strength_as(arm, GRASP, &q, Protocol::Grip)?;
    Ok(closing / lever(arm)?)
}

/// The squeeze's moment arm about the knuckles.
fn lever(arm: &Arm) -> Result<f64, Box<dyn Error>> {
    let grasp = arm.definition.grasp.as_ref().ok_or("no grasp")?;
    let axis = nalgebra::Vector3::from(grasp.joint.axis);
    let normal = nalgebra::Vector3::from(grasp.handle.normal);
    let contact = nalgebra::Vector3::from(grasp.handle.centre) + normal * grasp.handle.radius;
    let offset = contact - nalgebra::Vector3::from(grasp.joint_centre);
    Ok(offset.cross(&normal).dot(&axis).abs())
}

#[test]
fn grip_strength_compared_with_measurements() -> TestResult {
    // Maximal grip with the wrist where its owner chose it (35° of
    // extension), 402.1 (SD 131.4) N, men and women together (O'Driscoll et
    // al. 1992, as quoted by mcfarland2023; R18e section 7.3). Hand H2m:
    // mcfarland2023's "about 27 per cent weaker shifted in flexion" is the
    // wrist at 15° of extension against 35°; O'Driscoll tested no flexed
    // wrist. The flexed wrist is compared like for like in
    // `grip_with_the_wrist_held_by_its_own_muscles_against_mogk2003`.
    let arm = grasping_arm()?;
    println!("wrist flexion: grip force N");
    let mut best = (0.0_f64, 0.0);
    for step in -8..=6 {
        let wrist = 10.0 * f64::from(step);
        let force = grip(&arm, wrist)?;
        println!("{wrist:.0}°: {force:.0}");
        if force > best.0 {
            best = (force, wrist);
        }
    }
    let (strongest, at) = best;
    let flexed = grip(&arm, 40.0)?;
    println!(
        "strongest {strongest:.0} N at {at:.0}° ({:+.2} SD of 402.1, 131.4); at 40° of flexion {flexed:.0} N, {:.0} per cent weaker",
        (strongest - 402.1) / 131.4,
        100.0 * (1.0 - flexed / strongest)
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

/// Hand H2m: the largest grip with nothing but the muscles holding the
/// wrist, as when a person holds a dynamometer whose squeeze is internal to
/// the hand: the closing moment at the knuckles over the squeeze's lever,
/// with the muscles' moments about wrist flexion and deviation balanced,
/// each muscle between rest (0) and its tendon force at the voluntary
/// ceiling (`VOLUNTARY`, tendon in balance, as the grasp laboratory). Returns
/// the grip and the muscles at their ceiling.
fn grip_with_the_wrist_held(arm: &Arm, wrist: f64) -> Result<(f64, Vec<String>), Box<dyn Error>> {
    grip_with_the_wrist_held_blocking(arm, wrist, &[])
}

/// [`grip_with_the_wrist_held`] with the muscles named in `blocked` off.
fn grip_with_the_wrist_held_blocking(
    arm: &Arm,
    wrist: f64,
    blocked: &[&str],
) -> Result<(f64, Vec<String>), Box<dyn Error>> {
    held_grip_with_the_elbow_at(arm, 90.0, wrist, blocked)
}

/// [`grip_with_the_wrist_held_blocking`] with the elbow at `elbow` degrees
/// of flexion (hand round H2v).
fn held_grip_with_the_elbow_at(
    arm: &Arm,
    elbow: f64,
    wrist: f64,
    blocked: &[&str],
) -> Result<(f64, Vec<String>), Box<dyn Error>> {
    let grasp = arm.definition.grasp.as_ref().ok_or("no grasp")?;
    let q = with_grasp(
        arm,
        pose(arm, &[("elbow_flexion", elbow), ("wrist_flexion", wrist)])?,
        grasp.handle.closure.to_degrees(),
    )?;
    let balanced = [
        arm.coordinate("wrist_flexion").ok_or("no wrist")?,
        arm.coordinate("wrist_deviation").ok_or("no deviation")?,
        arm.coordinate(GRASP).ok_or("no grasp")?,
    ];
    let skeleton = arm.model.skeleton();
    let kinematics = skeleton.kinematics(&q)?;
    let mut names = Vec::new();
    let mut columns = Vec::new();
    let mut upper = Vec::new();
    for muscle in arm.model.muscles() {
        let path = muscle.path.state_in(skeleton, &q, &kinematics)?;
        let arms: Vec<f64> = balanced.iter().map(|&c| path.moment_arms[c]).collect();
        if arms.iter().all(|r| r.abs() < 1e-9) {
            continue;
        }
        let ceiling = if blocked.contains(&muscle.name.as_str()) {
            0.0
        } else {
            muscle
                .parameters
                .equilibrium(path.length, 0.0, VOLUNTARY)
                .map_or(0.0, |state| state.tendon_force)
        };
        names.push(muscle.name.clone());
        columns.push(arms);
        upper.push(ceiling);
    }
    let rows = nalgebra::DMatrix::from_fn(3, columns.len(), |i, j| columns[j][i]);
    let goal = DVector::from_column_slice(&[0.0, 0.0, 1.0]);
    let (closing, forces) = common::lp::largest(&rows, &goal, &upper).ok_or("no solution")?;
    let at_ceiling = names
        .into_iter()
        .zip(forces.iter().zip(&upper))
        .filter(|(_, (f, u))| **u > 0.0 && **f >= 0.99 * **u)
        .map(|(n, _)| n)
        .collect();
    Ok((closing / lever(arm)?, at_ceiling))
}

#[test]
fn grip_with_the_wrist_held_by_its_own_muscles_against_mogk2003() -> TestResult {
    // Hand H2m. Measured (mogk2003, full; 5 M, 23.0 (1.6) y, and 5 F,
    // 25.2 (1.1) y; seated, elbow 105°, the forearm on a platform and the
    // hand and wrist unsupported, so the subject held the wrist; MIE
    // dynamometer, 5.0 cm span; Table 2, forearm neutral): men 393 (97) N
    // with the wrist neutral and 213 (69) N at 45° of flexion; women
    // 249 (30) and 146 (19) N. Derived: each sex's loss at 45°, men 45.8,
    // women 41.4 per cent; the sexes weighted equally 43.6 per cent; the
    // neutral grip's pooled norm 321 (102) N (the mixture of the sexes with
    // equal weights). Like for like, the model holds its wrist with its own
    // muscles (`grip_with_the_wrist_held`), the elbow at 90° (105° measured,
    // judged near enough for the wrist), the forearm at its zero.
    // - The neutral grip within 1 SD of the pooled norm.
    // - The loss at 45° of flexion within 10 points of 43.6 per cent
    //   (judged window: no subject-level spread of the loss is printed). The
    //   other studies agree: 46 per cent at 30° with the wrist splinted
    //   (bhardwaj2011, 100 adults, 60 M, 40 F, not split by sex), about 33
    //   per cent at 28° against the subjects' "neutral" (caumes2019).
    // - The strongest posture in extension, from 15° to 50° (judged band:
    //   the measured peaks lie at 15-35°, odriscoll1992grip's at 35°,
    //   li2002wrist's at 20°; at 45-47° grip is 0-20 per cent below them,
    //   and no study went past 50°).
    let arm = grasping_arm()?;
    let mut best = (0.0_f64, 0.0);
    println!("wrist flexion: grip with the wrist held by its muscles, N");
    for step in -16..=10 {
        let wrist = 5.0 * f64::from(step);
        let (force, _) = grip_with_the_wrist_held(&arm, wrist)?;
        println!("{wrist:.0}°: {force:.0}");
        if force > best.0 {
            best = (force, wrist);
        }
    }
    let (neutral, binding) = grip_with_the_wrist_held(&arm, 0.0)?;
    let (flexed, binding_flexed) = grip_with_the_wrist_held(&arm, 45.0)?;
    let loss = 1.0 - flexed / neutral;
    let mixture = |men: (f64, f64), women: (f64, f64)| {
        let mean = (men.0 + women.0) / 2.0;
        let variance =
            (men.1 * men.1 + women.1 * women.1) / 2.0 + ((men.0 - women.0) / 2.0).powi(2);
        (mean, variance.sqrt())
    };
    let (norm, sd) = mixture((393.0, 97.0), (249.0, 30.0));
    let measured_loss = ((1.0 - 213.0 / 393.0) + (1.0 - 146.0 / 249.0)) / 2.0;
    println!(
        "neutral {neutral:.0} N ({:+.2} SD of the pooled {norm:.0} ({sd:.0}) N), at its ceiling: {}",
        (neutral - norm) / sd,
        binding.join(", ")
    );
    println!(
        "45° of flexion {flexed:.0} N, {:.1} per cent less (mogk2003, sexes equal: {:.1}), at its ceiling: {}",
        100.0 * loss,
        100.0 * measured_loss,
        binding_flexed.join(", ")
    );
    println!("strongest {:.0} N at {:.0}°", best.0, best.1);
    let mut misses = Vec::new();
    if ((neutral - norm) / sd).abs() >= 1.0 {
        misses.push(format!("neutral grip {neutral:.0} N"));
    }
    if (loss - measured_loss).abs() > 0.10 {
        misses.push(format!(
            "the grip falls {:.1} per cent at 45° of flexion, where mogk2003's subjects lost {:.1}",
            100.0 * loss,
            100.0 * measured_loss
        ));
    }
    if !(-50.0..=-15.0).contains(&best.1) {
        misses.push(format!("strongest at {:.0}°", best.1));
    }
    assert!(misses.is_empty(), "{}", misses.join("; "));
    Ok(())
}

/// Hand round H2v: the default hand's grip with the wrist splinted at 30°
/// of flexion, like for like with `didomizio2008`
/// (`common::hand::DIDOMIZIO_SPLINTED`: 5 F, 5 M; an MIE dynamometer at
/// 50 mm; dorsal splints; `mogk2003`'s protocol, elbow 105°, forearm
/// mid-prone; trials randomised; 23.1 per cent less than splinted neutral).
/// A target of its own beside `bhardwaj2011`'s 46.3 per cent (Jamar,
/// splinted, elbow 90°; `biomech_labs`'s `arm_catchup`
/// `grip_strength_against_measurement_and_the_flexed_wrist`), which stays
/// as it is: the two disagree, and a band holding both would loosen each.
///
/// Braced: the closing moment alone ([`grip`], as the grasp laboratory's
/// curve), the elbow at 105°, the forearm at its zero. H1's lever does not
/// depend on the handle's span (hand-h2t.md section 3.2). Asserted: the
/// loss at 30° within 10 points of 23.1 per cent (`DIDOMIZIO_WINDOW`,
/// judged, the Bhardwaj test's window), decided before the run. Printed:
/// the wrist held by its own muscles beside the subjects' free 35.8 per
/// cent (not asserted here; the held target is `mogk2003`'s).
#[test]
fn the_braced_grip_at_30_degrees_of_flexion_against_didomizio2008() -> TestResult {
    use common::hand::{didomizio_loss, DIDOMIZIO_FREE, DIDOMIZIO_SPLINTED, DIDOMIZIO_WINDOW};
    let arm = grasping_arm()?;
    let measured = didomizio_loss(DIDOMIZIO_SPLINTED);
    let measured_free = didomizio_loss(DIDOMIZIO_FREE);
    let neutral = grip_with_the_elbow_at(&arm, 105.0, 0.0)?;
    let flexed = grip_with_the_elbow_at(&arm, 105.0, 30.0)?;
    let loss = 1.0 - flexed / neutral;
    let (held_neutral, _) = held_grip_with_the_elbow_at(&arm, 105.0, 0.0, &[])?;
    let (held_flexed, _) = held_grip_with_the_elbow_at(&arm, 105.0, 30.0, &[])?;
    let held_loss = 1.0 - held_flexed / held_neutral;
    println!(
        "elbow 105°: braced neutral {neutral:.0} N, 30° of flexion {flexed:.0} N, {:.1} per cent less (didomizio2008, splinted: {:.1}, 5 F, 5 M); held by the muscles {held_neutral:.0} and {held_flexed:.0} N, {:.1} per cent less (didomizio2008, free: {:.1}; printed)",
        100.0 * loss,
        100.0 * measured,
        100.0 * held_loss,
        100.0 * measured_free
    );
    println!("{}", common::lp::summary());
    assert!(
        (loss - measured).abs() <= DIDOMIZIO_WINDOW,
        "the braced grip falls {:.1} per cent at 30° of flexion, where didomizio2008's splinted subjects lost {:.1}",
        100.0 * loss,
        100.0 * measured
    );
    Ok(())
}

/// Research lane R46a: H1's held-wrist grip with and without its lumped
/// interossei (an ulnar block at the wrist, as far as H1 can pose one), at
/// the self-selected 35° of extension and at 0, 30 and 45° of flexion.
#[test]
#[ignore = "a printed diagnosis (research lane R46a)"]
fn diagnose_the_held_grip_without_the_interossei() -> TestResult {
    let arm = grasping_arm()?;
    let mut rows = Vec::new();
    for wrist in [-35.0, 0.0, 30.0, 45.0] {
        let (full, binding) = grip_with_the_wrist_held(&arm, wrist)?;
        let (blocked, binding_blocked) =
            grip_with_the_wrist_held_blocking(&arm, wrist, &["interossei"])?;
        println!(
            "wrist {wrist:.0}°: held grip {full:.1} N (at ceiling: {}); without the interossei {blocked:.1} N, {:.1} % less (at ceiling: {})",
            binding.join(", "),
            100.0 * (1.0 - blocked / full),
            binding_blocked.join(", ")
        );
        rows.push((wrist, full, blocked));
    }
    let (_, full0, blocked0) = rows.iter().copied().find(|r| r.0 == 0.0).ok_or("no 0")?;
    for (wrist, full, blocked) in rows {
        println!(
            "wrist {wrist:.0}°: loss from neutral, with the interossei {:.1} %, without {:.1} %",
            100.0 * (1.0 - full / full0),
            100.0 * (1.0 - blocked / blocked0)
        );
    }
    Ok(())
}

/// Hand round H2s (R46a section 5 item 3; the lead's decision): the grip
/// with an ulnar nerve block at the wrist, printed against the measured
/// losses, H1's side. A wrist-level ulnar block paralyses every interosseus
/// (with lumbricals 3 and 4 and the hypothenar muscles, which H1 does not
/// have) and spares FDP; in H1 it is the lumped interossei off. Measured,
/// healthy volunteers, within-subject, mepivacaine at the wrist, a
/// dynamometer in the self-selected posture: `kozin1999` −38 % (21, both
/// sexes, the split not found) and `wachter2018ulnar` −26.9 % (25, sex not
/// reported), both read as abstracts only. Both include the block's loss of
/// sensation, so they are upper bounds on the motor share; a median block
/// at the wrist, which paralyses only muscles that work little in a power
/// grip, costs −32 % and −13.4 % (`kozin1999`, `wachter2018median`), so
/// the motor share is at least about 6.0 to 13.5 points (derived, rough;
/// R46a section 1.1). The wrist is the self-selected 35° of extension
/// (`odriscoll1992grip`), held by the model's own muscles as a person
/// holds it, and braced for comparison.
///
/// It stays a print: by the registry's rule an abstract cannot be an
/// acceptance target. Once a full text is read the window becomes the
/// measured loss as the upper bound and the median-corrected floor as the
/// lower (judged; data request 1.R46a).
#[test]
fn the_grip_without_the_ulnar_intrinsics_against_the_nerve_blocks() -> TestResult {
    let arm = grasping_arm()?;
    let self_selected = -35.0;
    let (held, _) = grip_with_the_wrist_held(&arm, self_selected)?;
    let (held_blocked, _) =
        grip_with_the_wrist_held_blocking(&arm, self_selected, &["interossei"])?;
    let held_loss = 1.0 - held_blocked / held;
    let braced = grip(&arm, self_selected)?;
    let mut without = arm.definition.clone();
    for muscle in &mut without.muscles {
        if muscle.name == "interossei" {
            muscle.peak_force = 1e-9;
        }
    }
    let braced_blocked = grip(&Arm::assemble(without, Tendon::Rigid)?, self_selected)?;
    let braced_loss = 1.0 - braced_blocked / braced;
    println!(
        "H1, wrist at {self_selected:.0}°: held {held:.1} -> {held_blocked:.1} N ({:.1} % less); braced {braced:.1} -> {braced_blocked:.1} N ({:.1} % less)",
        100.0 * held_loss,
        100.0 * braced_loss
    );
    println!(
        "measured ulnar block at the wrist (abstracts): kozin1999 38 %, wachter2018ulnar 26.9 %; less the median block's 32 and 13.4 %: a motor floor of about 6.0 to 13.5 points (derived)"
    );
    assert!(held_loss >= 0.0 && braced_loss >= 0.0);
    Ok(())
}

#[test]
fn the_fingers_close_as_the_wrist_extends_with_the_muscles_at_rest() -> TestResult {
    // Tenodesis (R18e section 2.3, knutson2000; mcfarland2023): with every
    // muscle at rest, extending the wrist stretches the long finger flexors
    // and closes the fingers; flexing it opens them. The passive moment at
    // the knuckles, taken at the drawn angle, turns towards closing as the
    // wrist extends, and the angle at which it vanishes grows.
    let arm = grasping_arm()?;
    let passive_moment = |wrist: f64, grasp: f64| -> Result<f64, Box<dyn Error>> {
        let q = with_grasp(
            &arm,
            pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", wrist)])?,
            grasp,
        )?;
        let index = arm.coordinate(GRASP).ok_or("no grasp")?;
        let kinematics = arm.model.skeleton().kinematics(&q)?;
        let mut total = 0.0;
        for muscle in arm.model.muscles() {
            let path = muscle
                .path
                .state_in(arm.model.skeleton(), &q, &kinematics)?;
            let force = muscle
                .parameters
                .equilibrium(path.length, 0.0, 0.0)
                .map_err(|error| format!("{}: {error}", muscle.name))?
                .tendon_force;
            total += path.moment_arms[index] * force;
        }
        Ok(total)
    };
    let rest = |wrist: f64| -> Result<f64, Box<dyn Error>> {
        // Bisection for the angle where the passive moment vanishes.
        let (mut low, mut high) = (0.0, 90.0);
        if passive_moment(wrist, low)? < 0.0 {
            return Ok(low);
        }
        if passive_moment(wrist, high)? > 0.0 {
            return Ok(high);
        }
        for _ in 0..40 {
            let middle = (low + high) / 2.0;
            if passive_moment(wrist, middle)? > 0.0 {
                low = middle;
            } else {
                high = middle;
            }
        }
        Ok((low + high) / 2.0)
    };
    // Passive round M2 (the lead's decision after R43a): the passive curve
    // (persad2021) is measured only to a normalised fibre length of 1.344.
    // Every pose the test asks for, at the drawn grasp angle and at the
    // bisection's two bounds, is checked first, and each muscle beyond the
    // measured range is flagged (muscle, pose, l). With the wrist flexed
    // 60° and the fingers closed, extensor indicis goes past it, and its
    // stretched tendon finds no balance below the muscle model's 5 F0
    // search limit, so the test stops with that error. That is the curve's
    // extrapolation, which is flagged and not tuned: the limit is not
    // raised and the curve is not capped (R43a sections 1 and 3.4).
    let flag = |wrist: f64, grasp: f64| -> TestResult {
        let q = with_grasp(
            &arm,
            pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", wrist)])?,
            grasp,
        )?;
        let at = format!("elbow 90°, wrist flexed {wrist:.0}°, grasp {grasp:.1}°");
        for line in passive_range::flags(&arm, &q, Tendon::Stretchy, &at)? {
            println!("{line}");
        }
        Ok(())
    };
    println!("wrist flexion: passive closing moment at 15.8° N·m | resting grasp angle");
    let mut previous: Option<(f64, f64)> = None;
    for wrist in [60.0, 30.0, 0.0, -30.0, -60.0] {
        for grasp in [15.8, 0.0, 90.0] {
            flag(wrist, grasp)?;
        }
        let moment = passive_moment(wrist, 15.8)?;
        let angle = rest(wrist)?;
        println!("{wrist:.0}°: {moment:.3} | {angle:.1}°");
        if let Some((last_moment, last_angle)) = previous {
            assert!(moment > last_moment, "at {wrist}°");
            assert!(angle >= last_angle, "at {wrist}°");
        }
        previous = Some((moment, angle));
    }
    Ok(())
}

/// FDP:FDS measured in vivo (kursa2005, full: buckle transducers on the
/// index finger's tendons of 10 women and 5 men at carpal tunnel release,
/// an isometric fingertip press ramped to 15 N; tendon over tip force FDP
/// 2.4 (0.7), FDS 1.5 (1.0), so 1.6 as a ratio of means, derived; R18e
/// section 7.2): the ratio hand H2q holds the squeeze's share at, as a
/// sensitivity check. No in-vivo ratio in a power grip was found.
const MEASURED_FDP_TO_FDS: f64 = 1.6;

/// A held weight's shares: the weight (N) and each closer's force (N).
type Shares = (f64, Vec<(String, f64)>);

/// The 2 kg held weight's knuckle moment shared among the grasp's closers
/// (grasp round 3: the grip law's squeeze, S 1.67, μ 0.45, w 1.22) by least
/// squared activation, each muscle's force F_i / F0_i² ∝ its lever; with
/// `held` FDP:FDS (hand H2q) the same least squared activation with FDP's
/// force held at `held` times FDS's (a Lagrange multiplier on that
/// constraint). Returns the weight (N) and each closer's force (N).
fn held_weight_shares(arm: &Arm, held: Option<f64>) -> Result<Shares, Box<dyn Error>> {
    let handle = HandleContact::of(arm)?;
    let weight = 2.0 * 9.80665;
    let law = biomech_arm::grasp::GripLaw::default();
    let squeeze = law.safety * handle.needed_squeeze(weight);
    let moment = squeeze * lever(arm)?;
    let q = with_grasp(
        arm,
        pose(arm, &[("elbow_flexion", 90.0)])?,
        arm.definition
            .grasp
            .as_ref()
            .ok_or("no grasp")?
            .handle
            .closure
            .to_degrees(),
    )?;
    let index = arm.coordinate(GRASP).ok_or("no grasp")?;
    let kinematics = arm.model.skeleton().kinematics(&q)?;
    // Each closer: name, F0² (the inverse of its activation's weight), its
    // lever, and its place in the held ratio (+held for FDS, −1 for FDP).
    let mut closers = Vec::new();
    for muscle in arm.model.muscles() {
        let lever = muscle
            .path
            .state_in(arm.model.skeleton(), &q, &kinematics)?
            .moment_arms[index];
        if lever > 0.0 {
            let strongest = muscle.parameters.max_isometric_force;
            let ratio = match (held, muscle.name.as_str()) {
                (Some(r), name) if name.starts_with("flexor_digitorum_superficialis") => r,
                (Some(_), "flexor_digitorum_profundus") => -1.0,
                _ => 0.0,
            };
            closers.push((muscle.name.clone(), strongest * strongest, lever, ratio));
        }
    }
    // F_i = F0_i² (λ r_i + ν c_i) with Σ F_i r_i = M and Σ F_i c_i = 0
    // (c the ratio's coefficients); ν is zero without a held ratio.
    let sum = |f: &dyn Fn(f64, f64) -> f64| -> f64 {
        closers.iter().map(|(_, w, r, c)| w * f(*r, *c)).sum()
    };
    let (rr, rc, cc) = (sum(&|r, _| r * r), sum(&|r, c| r * c), sum(&|_, c| c * c));
    let (lambda, nu) = if cc > 0.0 {
        let det = rr * cc - rc * rc;
        (moment * cc / det, -moment * rc / det)
    } else {
        (moment / rr, 0.0)
    };
    Ok((
        weight,
        closers
            .into_iter()
            .map(|(name, w, r, c)| (name, w * (lambda * r + nu * c)))
            .collect(),
    ))
}

/// FDS's and FDP's summed forces in a [`held_weight_shares`] result.
fn long_flexors(shares: &[(String, f64)]) -> (f64, f64) {
    let mut flexors = (0.0, 0.0);
    for (name, force) in shares {
        if name.starts_with("flexor_digitorum_superficialis") {
            flexors.0 += force;
        } else if name == "flexor_digitorum_profundus" {
            flexors.1 += force;
        }
    }
    flexors
}

/// Hand H2q (the lead's decision 2 on H2p): the squeeze test's pass rests
/// on least squared activation in a lumped joint, which loads FDP 2.30
/// times FDS against the 1.6 measured (kursa2005). As a sensitivity check
/// that does not change that test's criterion, the same knuckle moment is
/// shared with FDP:FDS held at the measured 1.6, the rest by least squared
/// activation, against the same measured band (R18e's 1.5–3.9 N of FDS +
/// FDP per newton of load).
#[test]
fn the_squeeze_with_fdp_to_fds_held_at_the_measured_ratio() -> TestResult {
    let arm = grasping_arm()?;
    let (weight, free) = held_weight_shares(&arm, None)?;
    let (weight_held, held) = held_weight_shares(&arm, Some(MEASURED_FDP_TO_FDS))?;
    let (f, h) = (long_flexors(&free), long_flexors(&held));
    for (name, force) in &held {
        println!(
            "{name}: {force:.1} N (least squared activation alone: {:.1} N)",
            free.iter()
                .find(|(n, _)| n == name)
                .map_or(f64::NAN, |(_, v)| *v)
        );
    }
    let per_newton = (h.0 + h.1) / weight_held;
    println!(
        "FDP:FDS held at {MEASURED_FDP_TO_FDS}: FDS {:.1} N, FDP {:.1} N ({:.2}), {per_newton:.2} N per newton of load; free: FDS {:.1}, FDP {:.1} N ({:.2}), {:.2} N per newton",
        h.0,
        h.1,
        h.1 / h.0,
        f.0,
        f.1,
        f.1 / f.0,
        (f.0 + f.1) / weight
    );
    // Hand round H2t: the 1.5-3.9 band this printed against was not like
    // for like (see `a_held_weight_needs_a_squeeze_the_finger_flexors_make`);
    // the held ratio itself is kursa2005's pinch, kept as the sensitivity
    // check it was.
    assert!((h.1 / h.0 - MEASURED_FDP_TO_FDS).abs() < 1e-9);
    Ok(())
}

#[test]
fn a_held_weight_needs_a_squeeze_the_finger_flexors_make() -> TestResult {
    // A 2 kg object held in the handle with the forearm horizontal: the
    // friction at the two contacts, with the hand's wrap, carries the load
    // across the squeeze only while the squeeze is at least that load over
    // 2 w μ; the grip law holds a safety factor S above it (grasp round 3:
    // S 1.67, μ 0.45, w 1.22). Statics of the grasp: the flexors must hold
    // the knuckles' moment of that squeeze.
    let arm = grasping_arm()?;
    let handle = HandleContact::of(&arm)?;
    let weight = 2.0 * 9.80665;
    let law = biomech_arm::grasp::GripLaw::default();
    let squeeze = law.safety * handle.needed_squeeze(weight);
    let margin = handle.slip_margin(squeeze, weight);
    let moment = squeeze * lever(&arm)?;
    println!(
        "2 kg: squeeze {squeeze:.1} N (slip limit {:.1} N, margin {margin:.2}), knuckle moment {moment:.2} N·m",
        handle.needed_squeeze(weight)
    );
    assert!((margin - law.safety).abs() < 1e-12);
    // Shared among the closers in proportion to their strength times their
    // leverage (least squared activation), FDS + FDP must give it.
    let q = with_grasp(
        &arm,
        pose(&arm, &[("elbow_flexion", 90.0)])?,
        arm.definition
            .grasp
            .as_ref()
            .ok_or("no grasp")?
            .handle
            .closure
            .to_degrees(),
    )?;
    let index = arm.coordinate(GRASP).ok_or("no grasp")?;
    let kinematics = arm.model.skeleton().kinematics(&q)?;
    let mut weights = Vec::new();
    for muscle in arm.model.muscles() {
        let lever = muscle
            .path
            .state_in(arm.model.skeleton(), &q, &kinematics)?
            .moment_arms[index];
        if lever > 0.0 {
            let strongest = muscle.parameters.max_isometric_force;
            weights.push((muscle.name.clone(), strongest, lever));
        }
    }
    let total: f64 = weights.iter().map(|(_, f, r)| f * f * r * r).sum();
    let mut flexors = (0.0, 0.0);
    for (name, strongest, lever) in &weights {
        // Least squared activation: a_i ∝ F_i r_i, so F_i ∝ F_i² r_i.
        let force = moment * strongest * strongest * lever / total;
        println!("{name}: {force:.1} N");
        if name.starts_with("flexor_digitorum_superficialis") {
            flexors.0 += force;
        } else if name == "flexor_digitorum_profundus" {
            flexors.1 += force;
        }
    }
    let ratio = flexors.1 / flexors.0;
    println!(
        "FDS {:.1} N, FDP {:.1} N, FDP:FDS {ratio:.2}",
        flexors.0, flexors.1
    );
    // R18e's derived band for 2 kg is 29 to 76 N of FDS + FDP (1.5 to 3.9 N
    // of tendon force per newton of load, kursa2005 at the top; section
    // 7.2). With the squeeze friction needed at μ 0.29 and no margin (grasp
    // round 2) the model asked 83 N, 4.2 N per newton, 8 per cent above the
    // band. With the grip law's margin, the palm's friction and the wrap
    // (grasp round 3) it asks 3.7 N per newton, inside the band near its
    // top. FAILING since the line-model forearm share round: with the
    // forearm muscles at their measured shares FDP is 1.49 times its atlas
    // size and FDS 1.01, and it asks 4.00 N per newton, just above the band.
    // FDP:FDS was 0.98, not the 1.6 measured in vivo (kursa2005): with the
    // joints beyond the knuckles lumped, FDP's reason to work harder, the
    // distal joint it alone flexes, is not in the model (stage H2). Since
    // the forearm share round it is 2.12, because least squared activation
    // loads each muscle as the square of its strength and FDP is now the
    // stronger (600 against 506 N for both parts of FDS); this window pins
    // the model's own value (0.9 to 1.1 before the round). Re-pinned in
    // R26a, 2.12 to 2.30 (window 2.0-2.25 before): FDS's and FDP's fibre
    // lengths became the pooled sarcomere-normalised means (8.45 and
    // 8.44 cm), FDS losing a tenth of its strength and FDP 7 per cent; the
    // ask per newton moved 4.00 to 3.94, still above the band. Hand H2p
    // (H1's interossei on H2's rule): 3.62, inside the band. Hand H2q: with
    // FDP:FDS held at the measured 1.6
    // (`the_squeeze_with_fdp_to_fds_held_at_the_measured_ratio`) it asks
    // 3.58, so the pass does not rest on the 2.30 share.
    //
    // Hand round H2t (the lead's decision 1 on H2s): the band was not like
    // for like, and no longer tests this. Its top, 3.9, is kursa2005's index
    // fingertip press (full: an isometric pinch to 15 N, MCP 33-37°, PIP
    // 49-54°, DIP 18-24°, the wrist at 15° of extension; 10 F, 5 M), which
    // H2's T-F1 tests like for like; its bottom, 1.5, was an assumption. No
    // living hand's FDS and FDP have been measured while it holds a load in
    // a power grip, nor per newton of grip (the H2t helper's search:
    // schuind1992, dennerlein1998, kursa2006 and edsfeldt2015 tested
    // pinches, tapping or unloaded motion). The ask per newton of load is
    // the product of two parts: the squeeze per newton of load, the grip
    // law's S / (2 w μ), a model law (R19b); and the tendon force per
    // newton of squeeze, which `kaufmann2007jamar` measured on a Jamar
    // handle (`the_flexor_tendons_pulled_on_a_jamar_handle_against_kaufmann2007jamar`,
    // like for like). Printed here: 4.24 N per newton of load since H2s,
    // FDS + FDP per newton of squeeze beside the cadavers' 2.54 (derived:
    // 284 N over 11.4 kgf, without intrinsics), and FDP:FDS (a model value,
    // pinned).
    let per_newton = (flexors.0 + flexors.1) / weight;
    println!(
        "FDS + FDP per newton of load: {per_newton:.2} (no measurement like for like); per newton of squeeze {:.2} (kaufmann2007jamar's cadavers, no intrinsics: 2.54, derived); the squeeze per newton of load {:.2} (the grip law)",
        (flexors.0 + flexors.1) / squeeze,
        squeeze / weight
    );
    assert!((2.2..=2.4).contains(&ratio), "FDP:FDS {ratio:.2}");
    Ok(())
}

/// Hand round H2t (the lead's decision 1 on H2s): how much a dynamometer
/// reads per newton of the long finger flexors, like for like with
/// `kaufmann2007jamar` (full; 11 fresh-frozen arms, sex and age not
/// reported). Its cadavers' FDS tendons were gathered in one clamp and
/// their FDP tendons in another and pulled pneumatically, 142 N each, the
/// intrinsics not pulled, the wrist wired at 35° of extension and 7° of
/// ulnar deviation, on a Jamar at its second position (47.6 mm,
/// `wimer2009cyl`); the Table gives each hand's largest reading over the
/// handle's tilt: both at 142 N, 11.4 (1.2) kgf; FDP alone 5.9 (0.7); FDS
/// alone 6.7 (1.0) kgf. In H1 the same pulls close the lumped knuckle, and
/// the reading is their moment over the squeeze's lever (as the grip test
/// reads it), the interossei off; the reading does not depend on the wrist
/// (the tendons are held at the knuckle) or on the handle's span (the
/// lever is square to the squeeze).
///
/// Asserted: each reading within 1 SD of the cadavers'. It replaces the
/// squeeze test's band as the measured check of the flexors' transmission
/// to a handle.
#[test]
fn the_flexor_tendons_pulled_on_a_jamar_handle_against_kaufmann2007jamar() -> TestResult {
    let arm = grasping_arm()?;
    let grasp = arm.definition.grasp.as_ref().ok_or("no grasp")?;
    let q = with_grasp(
        &arm,
        pose(
            &arm,
            &[
                ("elbow_flexion", 90.0),
                ("wrist_flexion", -35.0),
                ("wrist_deviation", 7.0),
            ],
        )?,
        grasp.handle.closure.to_degrees(),
    )?;
    let fds = moment_arm(&arm, "flexor_digitorum_superficialis", GRASP, &q)?;
    let fds_radial = moment_arm(&arm, "flexor_digitorum_superficialis_radial", GRASP, &q)?;
    let fdp = moment_arm(&arm, "flexor_digitorum_profundus", GRASP, &q)?;
    let lever = lever(&arm)?;
    println!(
        "knuckle levers: FDS {:.2} and {:.2} mm, FDP {:.2} mm; the squeeze's lever {:.1} mm",
        fds * 1e3,
        fds_radial * 1e3,
        fdp * 1e3,
        lever * 1e3
    );
    // FDS's clamp pulls both of H1's FDS lines; their levers are equal (the
    // knuckle's pulley), so how the clamp shares it does not matter.
    let pull = 142.0;
    let fds_lever = 0.5 * (fds + fds_radial);
    let kgf = 9.80665;
    let mut misses = Vec::new();
    for (label, on_fds, on_fdp, (mean, sd)) in [
        ("FDS and FDP", pull, pull, (11.4, 1.2)),
        ("FDP alone", 0.0, pull, (5.9, 0.7)),
        ("FDS alone", pull, 0.0, (6.7, 1.0)),
    ] {
        let reading = (on_fds * fds_lever + on_fdp * fdp) / lever;
        let z = (reading / kgf - mean) / sd;
        println!(
            "{label} at {pull:.0} N: reads {reading:.1} N ({:.2} kgf; kaufmann2007jamar {mean} ({sd}) kgf, {z:+.2} SD), {:.2} N of tendon per newton read",
            reading / kgf,
            (on_fds + on_fdp) / reading
        );
        if z.abs() >= 1.0 {
            misses.push(format!("{label} {:.2} kgf ({z:+.2} SD)", reading / kgf));
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("; "));
    Ok(())
}

/// How the curl holds its weight.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Squeeze {
    /// Welded to the hand at the grip (`KENOMA_HAND=welded`).
    Welded,
    /// In the grasp at a constant squeeze, the largest friction needs
    /// through the curl with no margin (grasp round 2; `KENOMA_GRIP=constant`).
    Constant,
    /// In the grasp with the squeeze R19b's grip law plans (grasp round 3).
    Law,
    /// In the grasp with the squeeze the law plans for an object of this
    /// many kilograms, while it is twice as heavy, with the slip reflex: an
    /// object heavier than it looks (`gordon1991`'s size-weight illusion).
    Expecting(f64),
}

/// One accepted step of a curl in the grasp.
#[derive(Clone, Copy, Debug)]
struct Sample {
    time: f64,
    elbow: f64,
    /// The load across and along the squeeze (N), the squeeze the law wants
    /// then (N; the constant one for `Squeeze::Constant`), the handle's
    /// squeeze (N), the weaker contact's margin, and FDS + FDP (N).
    across: f64,
    along: f64,
    wanted: f64,
    squeeze: f64,
    margin: f64,
    flexors: f64,
}

/// What one curl of `atlas_lift.rs` did (rigid tendons).
#[derive(Debug)]
struct CurlRun {
    /// Largest distance of the elbow from its target, and where it ended
    /// from its last target, in degrees.
    strayed: f64,
    ended: f64,
    /// Least margin of the weaker contact against slipping (1 is the edge
    /// of slipping; `HandleContact::contact_margin`) over the curl, and
    /// over the hold after it; `None` with the weight welded to the hand.
    least_margin: Option<f64>,
    hold_margin: Option<(f64, f64)>,
    /// Least and largest tension, in newtons: FDS (both parts) and FDP
    /// together; FDS; FDP; the interossei; the long finger extensors.
    flexors: (f64, f64),
    superficialis: (f64, f64),
    profundus: (f64, f64),
    interossei: (f64, f64),
    extensors: (f64, f64),
    /// Largest sum of the tendon tensions of the muscles that cross the
    /// wrist, and of those that cross the elbow, in newtons.
    across_wrist: f64,
    across_elbow: f64,
    /// Largest elbow moment of the muscles that cross the wrist and the
    /// knuckles (FDS's humeral head among them), N·m.
    finger_muscles_at_elbow: (f64, f64),
    steps: usize,
    /// Every accepted step, in the grasp.
    samples: Vec<Sample>,
    /// When the slip reflex fired and by what factor.
    reflex: Option<(f64, f64)>,
}

/// The muscles of the arm with the grasp whose moment arm about
/// `coordinate` is not zero in the reference pose.
fn crossing(coordinate: &str) -> Result<Vec<String>, Box<dyn Error>> {
    let arm = grasping_arm()?;
    let index = arm.coordinate(coordinate).ok_or("no coordinate")?;
    let q = arm.reference_pose();
    let kinematics = arm.model.skeleton().kinematics(&q)?;
    let mut names = Vec::new();
    for muscle in arm.model.muscles() {
        let path = muscle
            .path
            .state_in(arm.model.skeleton(), &q, &kinematics)?;
        if path.moment_arms[index].abs() > 1e-6 {
            names.push(muscle.name.clone());
        }
    }
    Ok(names)
}

/// The curl of `atlas_lift.rs` (elbow 20° to 110° in 1 s, held 0.5 s, every
/// other joint of the arm held), 2 kg held as `squeeze` says. In the grasp
/// the grasp is free: the controller that tracks every coordinate
/// (`Model::track_ahead`) keeps the fingers closed on the handle, counting
/// the handle's push (`HandleContact::counted_by_controller`); with the
/// grip law, the grasp's target follows the planned squeeze
/// (`GripPlan::steer`).
fn curl(squeeze: Squeeze) -> Result<CurlRun, Box<dyn Error>> {
    use biomech::integrate::{tr_bdf2, Tolerance};
    use biomech::joint::SkeletonState;
    use biomech::model::{ModelError, PathMemo};
    use biomech::task::{minimum_jerk, Target, Tracking};
    use biomech_arm::grasp::{handle_load, planned_squeeze, GripLaw, GripReflex};
    use biomech_arm::ArmError;

    const LOAD: f64 = 2.0;
    let (duration, hold) = (1.0, 0.5);
    let (from, to) = (20.0_f64.to_radians(), 110.0_f64.to_radians());
    let held = definition()?.holding(&[
        "shoulder_flexion",
        "shoulder_abduction",
        "shoulder_rotation",
        "forearm_pronation",
        "wrist_flexion",
        "wrist_deviation",
    ]);
    let motion = move |arm: &Arm, t: f64| -> Result<DVector<f64>, ArmError> {
        let mut q = arm.reference_pose();
        let elbow = arm
            .coordinate("elbow_flexion")
            .ok_or_else(|| ArmError::Grasp("no elbow".into()))?;
        q[elbow] = from + (to - from) * minimum_jerk(t / duration).0;
        Ok(q)
    };
    let times = every_10_ms(duration + hold);
    let law = GripLaw::default().for_movement(duration);
    let (definition, plan) = match squeeze {
        Squeeze::Welded => (held.carrying("grip", LOAD)?, None),
        Squeeze::Constant => (held.grasping_through(LOAD, motion, &times)?, None),
        Squeeze::Law => {
            let (definition, plan) = held.grasping_with(LOAD, motion, &times, &law)?;
            (definition, Some(plan))
        }
        Squeeze::Expecting(expected) => {
            // Planned for the object as it looks; the fingers closed on the
            // squeeze that plan starts with; the object as it is.
            let planning = Arm::assemble(held.clone().with_grasp()?, Tendon::Rigid)?;
            let plan = law.plan(&planning, expected, |t| motion(&planning, t), &times)?;
            let first = plan.planned_squeeze(0.0);
            (held.grasping_squeezing(LOAD, first)?, Some(plan))
        }
    };
    let arm = Arm::assemble(definition, Tendon::Rigid)?;
    let coordinates = arm.coordinates.len();
    let elbow = arm.coordinate("elbow_flexion").ok_or("no elbow")?;
    let grasp = arm.coordinate(GRASP);
    let handle = match squeeze {
        Squeeze::Welded => None,
        _ => Some(HandleContact::of(&arm)?),
    };
    let constant = match squeeze {
        Squeeze::Constant => planned_squeeze(&arm, LOAD, |t| motion(&arm, t), &times)?,
        _ => 0.0,
    };
    let reflex = GripReflex::new(&law);
    let reflexes = matches!(squeeze, Squeeze::Expecting(_));
    let ratio = match squeeze {
        Squeeze::Expecting(expected) => LOAD / expected,
        _ => 1.0,
    };
    let steer = |mut target: Target, t: f64| -> Target {
        if let (Some(plan), Some(index)) = (&plan, grasp) {
            let (q, qd, qdd) = plan.angle(t, reflexes.then_some(&reflex));
            target.q[index] = q;
            target.qd[index] = qd;
            target.qdd[index] = qdd;
        }
        target
    };
    let model = arm
        .model
        .clone()
        .with_damping(DVector::from_element(coordinates, 0.2))?;
    let start_q = motion(&arm, 0.0)?;
    let end_q = motion(&arm, duration)?;
    let tracking = Tracking::critically_damped(20.0, 0.02).with_tendons_as_stretched();
    let count = model.muscles().len();
    let rest = DVector::zeros(coordinates);
    let guess = model.pack(&start_q, &rest, &vec![0.02; count], &[])?;
    let still = Target::hold(start_q.clone());
    let holding = model
        .track_ahead(&guess, &still, &still, tracking)?
        .wanted_activations;
    let start = model.pack(&start_q, &rest, &holding, &[])?;
    let mut paths = PathMemo::new(&model);
    let mut derivative = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
        let target = steer(Target::minimum_jerk(&start_q, &end_q, duration, t), t);
        let horizon = t + tracking.activation_horizon;
        let ahead = steer(
            Target::minimum_jerk(&start_q, &end_q, duration, horizon),
            horizon,
        );
        let command = paths.track_ahead(y, &target, &ahead, tracking)?;
        Ok(paths.evaluate(y, &command.excitations)?.derivative)
    };
    let names: Vec<String> = model.muscles().iter().map(|m| m.name.clone()).collect();
    let (wrist, elbow_crossing) = (crossing("wrist_flexion")?, crossing("elbow_flexion")?);
    let fingers = crossing(GRASP)?;
    let span = |(low, high): (f64, f64), value: f64| (low.min(value), high.max(value));
    let empty = (f64::INFINITY, f64::NEG_INFINITY);
    let mut run = CurlRun {
        strayed: 0.0,
        ended: 0.0,
        least_margin: handle.as_ref().map(|_| f64::INFINITY),
        hold_margin: handle.as_ref().map(|_| empty),
        flexors: empty,
        superficialis: empty,
        profundus: empty,
        interossei: empty,
        extensors: empty,
        across_wrist: 0.0,
        across_elbow: 0.0,
        finger_muscles_at_elbow: empty,
        steps: 0,
        samples: Vec::new(),
        reflex: None,
    };
    let mut failure: Option<String> = None;
    let mut observe = |t: f64, y: &DVector<f64>| {
        let mut check = || -> Result<(), Box<dyn Error>> {
            let parts = model.unpack(y)?;
            let target = Target::minimum_jerk(&start_q, &end_q, duration, t);
            run.strayed = run
                .strayed
                .max((parts.q[elbow] - target.q[elbow]).abs().to_degrees());
            let report = model.evaluate(y, &vec![0.0; count])?;
            let tension = |pick: &dyn Fn(&str) -> bool| -> f64 {
                names
                    .iter()
                    .zip(&report.muscles)
                    .filter(|(name, _)| pick(name))
                    .map(|(_, muscle)| muscle.state.tendon_force)
                    .sum()
            };
            let fds = tension(&|name| name.starts_with("flexor_digitorum_superficialis"));
            let fdp = tension(&|name| name == "flexor_digitorum_profundus");
            if let Some(handle) = &handle {
                let kinematics = model.skeleton().kinematics(&parts.q)?;
                let state = SkeletonState {
                    skeleton: model.skeleton(),
                    q: &parts.q,
                    kinematics: &kinematics,
                    motion: None,
                };
                let normal = handle.state(&state)?.normal_force;
                // The load the object puts on the handle, from the motion
                // the arm tracks (it strays from it by hundredths of a
                // degree).
                let (across, along) = handle_load(&arm, LOAD, |time| motion(&arm, time), t)?;
                let margin = handle.contact_margin(normal, across, along);
                if let Some(least) = run.least_margin.as_mut() {
                    *least = least.min(margin);
                }
                if t >= duration {
                    run.hold_margin = run.hold_margin.map(|range| span(range, margin));
                }
                if reflexes && reflex.observe(t, margin, ratio) {
                    run.reflex = reflex.fired();
                }
                let wanted = match &plan {
                    Some(plan) => plan.squeeze(t, reflexes.then_some(&reflex)),
                    None => constant,
                };
                run.samples.push(Sample {
                    time: t,
                    elbow: parts.q[elbow].to_degrees(),
                    across,
                    along,
                    wanted,
                    squeeze: normal,
                    margin,
                    flexors: fds + fdp,
                });
            }
            run.flexors = span(run.flexors, fds + fdp);
            run.superficialis = span(run.superficialis, fds);
            run.profundus = span(run.profundus, fdp);
            run.interossei = span(run.interossei, tension(&|name| name == "interossei"));
            run.extensors = span(
                run.extensors,
                tension(&|name| {
                    [
                        "extensor_digitorum",
                        "extensor_indicis",
                        "extensor_digiti_minimi",
                    ]
                    .contains(&name)
                }),
            );
            run.across_wrist = run
                .across_wrist
                .max(tension(&|name| wrist.iter().any(|w| w == name)));
            run.across_elbow = run
                .across_elbow
                .max(tension(&|name| elbow_crossing.iter().any(|w| w == name)));
            let path_states = model.muscles().iter().map(|muscle| {
                muscle
                    .path
                    .state(model.skeleton(), &parts.q)
                    .map(|path| path.moment_arms[elbow])
            });
            let mut at_elbow = 0.0;
            for ((name, muscle), arm_about) in names.iter().zip(&report.muscles).zip(path_states) {
                if fingers.iter().any(|f| f == name) {
                    at_elbow += muscle.state.tendon_force * arm_about?;
                }
            }
            run.finger_muscles_at_elbow = span(run.finger_muscles_at_elbow, at_elbow);
            Ok(())
        };
        if let Err(error) = check() {
            failure.get_or_insert(error.to_string());
        }
    };
    let tolerance = Tolerance {
        absolute: 1e-8,
        relative: 1e-8,
    };
    let (end, work) = tr_bdf2(
        &mut derivative,
        0.0,
        duration + hold,
        &start,
        tolerance,
        &mut observe,
    )?;
    if let Some(error) = failure {
        return Err(error.into());
    }
    run.ended = (model.unpack(&end)?.q[elbow] - to).to_degrees();
    run.steps = work.accepted_steps;
    Ok(run)
}

/// `value` of the samples at `time`, linearly between accepted steps.
fn at(samples: &[Sample], time: f64, value: impl Fn(&Sample) -> f64) -> f64 {
    let after = samples
        .partition_point(|s| s.time < time)
        .min(samples.len() - 1);
    if after == 0 {
        return value(&samples[0]);
    }
    let (a, b) = (&samples[after - 1], &samples[after]);
    let share = ((time - a.time) / (b.time - a.time)).clamp(0.0, 1.0);
    value(a) + share * (value(b) - value(a))
}

/// Pearson correlation of two equally long series.
fn correlation(x: &[f64], y: &[f64]) -> f64 {
    let n = x.len() as f64;
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for (a, b) in x.iter().zip(y) {
        sxy += (a - mx) * (b - my);
        sxx += (a - mx) * (a - mx);
        syy += (b - my) * (b - my);
    }
    sxy / (sxx * syy).sqrt()
}

/// The lag (s, positive when the squeeze leads) at which the squeeze best
/// correlates with `load` over `[from, to]`, within ±50 ms, by 1 ms, and
/// that correlation.
fn lag(samples: &[Sample], load: impl Fn(&Sample) -> f64, from: f64, to: f64) -> (f64, f64) {
    let grid: Vec<f64> = (0..)
        .map(|i| from + f64::from(i) * 1e-3)
        .take_while(|t| *t <= to)
        .collect();
    let load_at: Vec<f64> = grid.iter().map(|&t| at(samples, t, &load)).collect();
    let mut best = (0.0, f64::NEG_INFINITY);
    for shift in -50..=50 {
        let lead = f64::from(shift) * 1e-3;
        // The squeeze at t - lead against the load at t: a squeeze that
        // leads the load matches it at an earlier time.
        let squeeze: Vec<f64> = grid
            .iter()
            .map(|&t| at(samples, t - lead, |s| s.squeeze))
            .collect();
        let r = correlation(&squeeze, &load_at);
        if r > best.1 {
            best = (lead, r);
        }
    }
    best
}

fn print_curl(name: &str, run: &CurlRun) {
    println!(
        "{name}: elbow strayed {:.3}°, ended {:+.4}°; least margin {:?}, in the hold {:?}; \
         FDS + FDP {:.1}-{:.1} N (FDS {:.1}-{:.1}, FDP {:.1}-{:.1}); interossei {:.1}-{:.1} N; \
         long finger extensors {:.1}-{:.1} N; tension across the wrist up to {:.1} N, \
         across the elbow up to {:.1} N; finger muscles' elbow moment {:.3} to {:.3} N·m; {} steps",
        run.strayed,
        run.ended,
        run.least_margin,
        run.hold_margin,
        run.flexors.0,
        run.flexors.1,
        run.superficialis.0,
        run.superficialis.1,
        run.profundus.0,
        run.profundus.1,
        run.interossei.0,
        run.interossei.1,
        run.extensors.0,
        run.extensors.1,
        run.across_wrist,
        run.across_elbow,
        run.finger_muscles_at_elbow.0,
        run.finger_muscles_at_elbow.1,
        run.steps
    );
}

fn print_trace(run: &CurlRun) {
    if run.samples.is_empty() {
        return;
    }
    println!(
        "t s | elbow ° | load across, along N | squeeze wanted, held N | margin | FDS + FDP N"
    );
    for step in 0..=15 {
        let t = f64::from(step) * 0.1;
        println!(
            "{t:.1} | {:.1} | {:.1}, {:+.1} | {:.1}, {:.1} | {:.2} | {:.1}",
            at(&run.samples, t, |s| s.elbow),
            at(&run.samples, t, |s| s.across),
            at(&run.samples, t, |s| s.along),
            at(&run.samples, t, |s| s.wanted),
            at(&run.samples, t, |s| s.squeeze),
            at(&run.samples, t, |s| s.margin),
            at(&run.samples, t, |s| s.flexors),
        );
    }
}

#[test]
fn the_arm_curls_two_kilograms_held_by_friction() -> TestResult {
    // The curl of `atlas_lift.rs` with the object held in the handle, the
    // default since grasp round 2, its squeeze following the load by R19b's
    // grip law since grasp round 3, beside the same curl at grasp round 2's
    // constant squeeze and with the weight welded to the hand
    // (`KENOMA_HAND=welded` elsewhere). In the grasp the finger flexors are
    // loaded, by the controller that tracks every coordinate, and the
    // object never slips.
    let law = curl(Squeeze::Law)?;
    let constant = curl(Squeeze::Constant)?;
    let welded = curl(Squeeze::Welded)?;
    for (name, run) in [
        ("grip law", &law),
        ("constant squeeze", &constant),
        ("welded", &welded),
    ] {
        print_curl(name, run);
    }
    println!("The grip law through the curl:");
    print_trace(&law);
    let margin = law.least_margin.ok_or("no handle")?;
    assert!(margin >= 1.0, "the object slipped (margin {margin:.3})");
    let constant_margin = constant.least_margin.ok_or("no handle")?;
    assert!(constant_margin >= 0.99, "margin {constant_margin:.3}");
    assert!(law.strayed < 0.1, "strayed {:.3}°", law.strayed);
    assert!(
        law.flexors.0 > 10.0,
        "the finger flexors carry {:.1} N",
        law.flexors.0
    );
    // The squeeze follows the load: with the forearm raised the load across
    // the squeeze is about half what it is with the forearm low, and the
    // flexors carry about what the welded hand asks of them for the elbow
    // (33-38 N against 33 N); with the forearm low they carry nearly four
    // times as much. FAILING since the line-model forearm share round: the
    // welded hand's flexors carry 38.6-43.6 N (31.9-37.0 before it; FDP
    // 19.9 against 13.3 N), more than the grip law's least, 34.5 N, with
    // the forearm raised (34.5-133.8 N through the curl).
    assert!(
        law.flexors.0 > welded.flexors.0 && law.flexors.1 > 3.0 * welded.flexors.1,
        "the welded hand loads the finger flexors {:.1}-{:.1} N",
        welded.flexors.0,
        welded.flexors.1
    );
    Ok(())
}

#[test]
fn the_grip_follows_the_load_with_a_measured_margin() -> TestResult {
    // R19b's validation targets in the 2 kg curl (section 6.2).
    // V1: held still, the squeeze is S = 1.25-2.0 times the slip limit
    // (hiramatsu2015); the law asks 1.67.
    // V3: grip peaks with load: the cross-correlation lag of grip on load is
    // -12 ms going up to +17 ms going down (toma2020, 400 g, vertical
    // moves); the law plans it at 0, and what the arm does lags only by the
    // controller's tracking of the grasp.
    // Grip follows load: r > 0.9 (a chosen threshold, R19b V2).
    let run = curl(Squeeze::Law)?;
    let (low, high) = run.hold_margin.ok_or("no handle")?;
    println!("V1: margin in the hold {low:.3}-{high:.3} (measured 1.25-2.0)");
    assert!(low >= 1.25 && high <= 2.0, "{low:.3}-{high:.3}");
    let law = biomech_arm::grasp::GripLaw::default();
    let need = |s: &Sample| s.across * law.safety / (2.0 * 1.22 * 0.45) + s.along.abs() / 2.0;
    let (shift, r) = lag(&run.samples, need, 0.05, 1.45);
    let (_, r_across) = lag(&run.samples, |s| s.across, 0.05, 1.45);
    let (shift_planned, r_planned) = lag(&run.samples, |s| s.wanted, 0.05, 1.45);
    println!(
        "V3: the squeeze against the law's need leads by {:+.0} ms (r {r:.4}); against the planned squeeze by {:+.0} ms (r {r_planned:.4}); against the load across alone r {r_across:.3}",
        shift * 1e3,
        shift_planned * 1e3
    );
    assert!(r > 0.9, "r {r:.3}");
    assert!(
        (-0.015..=0.020).contains(&shift),
        "lag {:.0} ms",
        shift * 1e3
    );
    Ok(())
}

#[test]
fn an_object_heavier_than_it_looks_slips_and_the_reflex_recovers_the_grip() -> TestResult {
    // R19b V7: an unplanned load makes the grip slip; a reflex raises the
    // grip 60-80 ms later (johansson1987: 74 ± 9 ms) and the raised ratio is
    // kept. Here the grip is planned for 1 kg while 2 kg is held
    // (gordon1991: forces are first scaled to the expected weight). The
    // margin starts below 1; the reflex fires on the first accepted step,
    // raises the squeeze by the ratio of the loads after 70 ms over 150 ms
    // (grasp round 4: the middle of cole1988's 100-200 ms), and the margin
    // must be back above 1 within 70-200 ms of the slip (willemet2025: a
    // median of 192 ms to a load step).
    let run = curl(Squeeze::Expecting(1.0))?;
    print_curl("expecting 1 kg", &run);
    print_trace(&run);
    let (fired, factor) = run.reflex.ok_or("the reflex did not fire")?;
    let recovered = run
        .samples
        .iter()
        .find(|s| s.time > fired && s.margin >= 1.0)
        .map(|s| s.time - fired)
        .ok_or("the grip never recovered")?;
    let after: f64 = run
        .samples
        .iter()
        .filter(|s| s.time > fired + recovered)
        .map(|s| s.margin)
        .fold(f64::INFINITY, f64::min);
    println!(
        "V7: slipped at {fired:.3} s; the reflex raised the squeeze {factor:.2} times; margin back above 1 after {:.0} ms; least margin after {after:.3}",
        recovered * 1e3
    );
    assert!((0.070..=0.200).contains(&recovered), "{recovered:.3} s");
    assert!(after >= 1.0, "slipped again ({after:.3})");
    Ok(())
}

#[test]
fn the_long_finger_tendons_paths_are_continuous_over_the_grasps_range() -> TestResult {
    // Hand H2j (passive round M2's finding): each long finger tendon is held
    // on a pulley at the knuckles, so its path length changes with the
    // grasp by its moment arm per radian, smoothly. At grasp 0° the
    // extensors' pulleys used to wind one full turn more (extensor indicis
    // 46 mm longer than at 5°). Here every step of a quarter degree over the
    // whole range, at the tenodesis test's wrist angles, changes each path
    // by no more than twice its moment arm times the step, and the moment
    // arm stays the pulley's to 0.1 mm.
    let arm = grasping_arm()?;
    let index = arm.coordinate(GRASP).ok_or("no grasp")?;
    let names = [
        "flexor_digitorum_superficialis",
        "flexor_digitorum_superficialis_radial",
        "flexor_digitorum_profundus",
        "extensor_digitorum",
        "extensor_indicis",
        "extensor_digiti_minimi",
    ];
    let step = 0.25_f64;
    for wrist in [60.0, 30.0, 0.0, -30.0, -60.0] {
        let base = pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", wrist)])?;
        let state = |grasp: f64, name: &str| -> Result<(f64, f64), Box<dyn Error>> {
            let q = with_grasp(&arm, base.clone(), grasp)?;
            let kinematics = arm.model.skeleton().kinematics(&q)?;
            let muscle = &arm.model.muscles()[arm.muscle(name).ok_or("no muscle")?];
            let path = muscle
                .path
                .state_in(arm.model.skeleton(), &q, &kinematics)?;
            Ok((path.length, path.moment_arms[index]))
        };
        for name in names {
            let (mut length, arm_at_open) = state(0.0, name)?;
            let mut largest = 0.0_f64;
            for k in 1..=(90.0 / step) as usize {
                let (next, lever) = state(k as f64 * step, name)?;
                let change = (next - length).abs();
                largest = largest.max(change);
                assert!(
                    change <= 2.0 * lever.abs() * step.to_radians(),
                    "{name}, wrist {wrist}°: the path jumps {:.2} mm between grasp {:.2}° and {:.2}°",
                    change * 1e3,
                    (k - 1) as f64 * step,
                    k as f64 * step
                );
                assert!(
                    (lever.abs() - arm_at_open.abs()).abs() < 1e-4,
                    "{name}: its lever moves off the pulley's"
                );
                length = next;
            }
            println!(
                "{name}, wrist {wrist:.0}°: largest step {:.3} mm per {step}° (lever {:.1} mm)",
                largest * 1e3,
                arm_at_open.abs() * 1e3
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "a printed survey (passive round M2; R43a section 5 item 4)"]
fn survey_the_finger_extensors_lengths_against_wrist_and_grasp() -> TestResult {
    // The long finger extensors' fibre lengths (tendon at slack length, over
    // optimal fibre length) and their levers about the lumped grasp, at the
    // tenodesis test's wrist angles, from the fingers opened past the drawn
    // angle (0°) to closed (90°). Beside it: llewellyn2008 measured extensor
    // digitorum's sarcomeres lengthening by only 0.057 of l from fingers
    // extended to fully flexed (3 adults, in vivo).
    let arm = grasping_arm()?;
    let index = arm.coordinate(GRASP).ok_or("no grasp")?;
    let names = [
        "extensor_indicis",
        "extensor_digitorum",
        "extensor_digiti_minimi",
    ];
    println!("wrist grasp: per muscle l (rigid tendon) / lever about the grasp mm");
    for wrist in [60.0, 30.0, 0.0] {
        for grasp in [0.0, 5.0, 10.0, 15.8, 20.0, 30.0, 45.0, 60.0, 75.0, 90.0] {
            let q = with_grasp(
                &arm,
                pose(&arm, &[("elbow_flexion", 90.0), ("wrist_flexion", wrist)])?,
                grasp,
            )?;
            let kinematics = arm.model.skeleton().kinematics(&q)?;
            print!("{wrist:.0}° {grasp:.1}°:");
            for name in names {
                let muscle = &arm.model.muscles()[arm.muscle(name).ok_or("no muscle")?];
                let path = muscle
                    .path
                    .state_in(arm.model.skeleton(), &q, &kinematics)?;
                let p = &muscle.parameters;
                let along = path.length - p.tendon_slack_length;
                let width = p.optimal_fiber_length * p.pennation_at_optimal.sin();
                let l = if along > 0.0 {
                    along.hypot(width) / p.optimal_fiber_length
                } else {
                    along / p.optimal_fiber_length
                };
                print!(" {name} {l:.3} / {:+.1};", 1e3 * path.moment_arms[index]);
            }
            println!();
        }
    }
    Ok(())
}
