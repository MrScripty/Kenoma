//! The two-row wrist (carpus rounds 1 and 2): the proximal carpal row driven
//! by the hand's two angles, checked against the measured coupling and the
//! targets of report R19a, and against the rigid wrist it replaces. Since
//! carpus round 2 the hand hangs from the row (two joints in series) by
//! default, the pisiform is its own body and the hand sits where three
//! living wrists put it on the radius.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech::spatial::rotation_about;
use biomech_arm::carpus::{CarpusDefinition, PISIFORM, PROXIMAL_ROW};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::Arm;
use nalgebra::{DVector, Matrix3, Rotation3, Vector3};

use common::TestResult;

fn definition() -> Result<ArmDefinition, Box<dyn Error>> {
    common::variant::arm_definition()
}

fn carpus(definition: &ArmDefinition) -> Result<CarpusDefinition, Box<dyn Error>> {
    definition
        .carpus
        .clone()
        .ok_or_else(|| "arm.json has no carpus".into())
}

/// Poses over the wrist's range with the other joints away from zero.
fn poses(arm: &Arm) -> Result<Vec<DVector<f64>>, Box<dyn Error>> {
    let f = arm.coordinate("wrist_flexion").ok_or("no wrist_flexion")?;
    let d = arm
        .coordinate("wrist_deviation")
        .ok_or("no wrist_deviation")?;
    let e = arm.coordinate("elbow_flexion").ok_or("no elbow_flexion")?;
    let mut out = Vec::new();
    for flexion in [-70.0_f64, -40.0, 0.0, 30.0, 70.0] {
        for deviation in [-20.0_f64, 0.0, 15.0, 35.0] {
            let mut q = arm.reference_pose();
            q[f] = flexion.to_radians();
            q[d] = deviation.to_radians();
            q[e] = 1.2;
            out.push(q);
        }
    }
    Ok(out)
}

fn link(arm: &Arm, body: &str) -> Result<usize, Box<dyn Error>> {
    Ok(arm
        .body(body)
        .ok_or_else(|| format!("no body {body}"))?
        .link)
}

/// The rotation of a body against the radius since the reference pose
/// (every link is parallel to the world there).
fn against_radius(arm: &Arm, body: &str, q: &DVector<f64>) -> Result<Matrix3<f64>, Box<dyn Error>> {
    let k = arm.model.skeleton().kinematics(q)?;
    let radius = *k.rotation(link(arm, "radius")?)?;
    Ok(radius.transpose() * k.rotation(link(arm, body)?)?)
}

fn degrees(r: &Matrix3<f64>) -> f64 {
    Rotation3::from_matrix_unchecked(*r).angle().to_degrees()
}

#[test]
fn the_default_wrist_has_the_proximal_row_and_no_new_freedom() -> TestResult {
    let two_row = common::variant::arm(Tendon::Rigid)?;
    let rigid = Arm::assemble(definition()?.with_rigid_wrist(), Tendon::Rigid)?;
    assert!(two_row.body(PROXIMAL_ROW).is_some());
    assert!(rigid.body(PROXIMAL_ROW).is_none());
    assert_eq!(two_row.coordinates, rigid.coordinates);
    assert_eq!(
        two_row.model.skeleton().coordinate_count(),
        rigid.model.skeleton().coordinate_count()
    );
    // The row's three bones are drawn with the row and the pisiform with
    // its own body, not the hand.
    let row = two_row.body(PROXIMAL_ROW).ok_or("no row")?;
    let pisiform = two_row.body(PISIFORM).ok_or("no pisiform")?;
    let hand = two_row.body("hand").ok_or("no hand")?;
    assert_eq!(row.meshes, ["FJ3383", "FJ3374", "FJ3390"]);
    assert_eq!(pisiform.meshes, ["FJ3382"]);
    assert!(row.meshes.iter().all(|m| !hand.meshes.contains(m)));
    assert_eq!(
        hand.meshes.len() + row.meshes.len() + pisiform.meshes.len(),
        rigid.body("hand").ok_or("no hand")?.meshes.len()
    );
    Ok(())
}

/// With the hand turning on the radius beside the row (carpus round 1's
/// default, now `with_wrist_beside_row`), every muscle's length and moment
/// arms are the rigid wrist's, bit for bit, except flexor carpi ulnaris's,
/// which runs through the pisiform (carpus round 2), and extensor carpi
/// ulnaris's, held over the triquetrum (carpus round 3). The wraps are derived
/// for the series wrist, so in either of these forms a path may pass
/// inside its cylinder near the ends of the range: then it does in both.
#[test]
fn beside_the_row_every_tendon_path_but_fcus_and_ecus_is_the_rigid_wrists() -> TestResult {
    let two_row = Arm::assemble(definition()?.with_wrist_beside_row(), Tendon::Rigid)?;
    let rigid = Arm::assemble(definition()?.with_rigid_wrist(), Tendon::Rigid)?;
    let mut compared = 0;
    for q in poses(&rigid)? {
        let (k2, k1) = (
            two_row.model.skeleton().kinematics(&q)?,
            rigid.model.skeleton().kinematics(&q)?,
        );
        let (h2, h1) = (link(&two_row, "hand")?, link(&rigid, "hand")?);
        assert_eq!(k2.rotation(h2)?, k1.rotation(h1)?);
        assert_eq!(k2.origin(h2)?, k1.origin(h1)?);
        for (a, b) in two_row.model.muscles().iter().zip(rigid.model.muscles()) {
            // FCU runs through the pisiform; since carpus round 3 extensor
            // carpi ulnaris is held over the triquetrum, on the row.
            if a.name.starts_with("flexor_carpi_ulnaris")
                || a.name.starts_with("extensor_carpi_ulnaris")
            {
                continue;
            }
            let (s2, s1) = match (
                a.path.state(two_row.model.skeleton(), &q),
                b.path.state(rigid.model.skeleton(), &q),
            ) {
                (Ok(s2), Ok(s1)) => (s2, s1),
                (Err(_), Err(_)) => continue,
                _ => return Err(format!("{}: valid in one form only", a.name).into()),
            };
            assert_eq!(s2.length, s1.length, "{} length", a.name);
            assert_eq!(s2.moment_arms, s1.moment_arms, "{} moment arms", a.name);
            compared += 1;
        }
    }
    assert!(compared > 400, "{compared}");
    // The skeleton's mechanics too: the row is massless.
    let q = poses(&rigid)?[7].clone();
    let (m2, m1) = (
        two_row.model.skeleton().mass_matrix(&q)?,
        rigid.model.skeleton().mass_matrix(&q)?,
    );
    assert!((m2 - m1).abs().max() < 1e-15);
    Ok(())
}

/// R19a section 3.1: the row turns 0.61 of wrist flexion, extends 0.70 per
/// degree of ulnar deviation and deviates 0.32 of it, about the hand's own
/// axes through the radiocarpal centre.
#[test]
fn the_proximal_row_follows_the_measured_coupling() -> TestResult {
    let definition = definition()?;
    let carpus = carpus(&definition)?;
    let arm = common::variant::arm(Tendon::Rigid)?;
    let (af, ad) = (
        Vector3::from(carpus.flexion_axis).normalize(),
        Vector3::from(carpus.deviation_axis).normalize(),
    );
    let [rf, rd] = carpus.reference_angles;
    let f = arm.coordinate("wrist_flexion").ok_or("no wrist_flexion")?;
    let d = arm
        .coordinate("wrist_deviation")
        .ok_or("no wrist_deviation")?;
    let c = carpus.coupling;
    for q in poses(&arm)? {
        let [pf, pd] = c.row(q[f], q[d]);
        let [pf0, pd0] = c.row(rf, rd);
        let expected = rotation_about(&af, pf - pf0) * rotation_about(&ad, pd - pd0);
        let found = against_radius(&arm, PROXIMAL_ROW, &q)?;
        assert!((found - expected).abs().max() < 1e-12);
        // The row's centre of turning stays on the radius.
        let k = arm.model.skeleton().kinematics(&q)?;
        let row = link(&arm, PROXIMAL_ROW)?;
        let radius = arm.body("radius").ok_or("no radius")?;
        let centre = Vector3::from(carpus.radiocarpal_centre);
        let carried = k.point(radius.link, &(centre - radius.reference_origin))?;
        assert!((k.origin(row)? - carried).norm() < 1e-12);
    }
    // Shares of the motion (the radiocarpal joint's, then the midcarpal's).
    let share = |flexion_deg: f64, deviation_deg: f64| -> Result<(f64, f64), Box<dyn Error>> {
        let mut q = arm.reference_pose();
        q[f] = rf + flexion_deg.to_radians();
        q[d] = rd + deviation_deg.to_radians();
        let row = against_radius(&arm, PROXIMAL_ROW, &q)?;
        let hand = against_radius(&arm, "hand", &q)?;
        let total = flexion_deg.abs().max(deviation_deg.abs());
        Ok((
            degrees(&row) / total,
            degrees(&(row.transpose() * hand)) / total,
        ))
    };
    let (row_flexion, midcarpal_flexion) = share(40.0, 0.0)?;
    let (row_extension, _) = share(-40.0, 0.0)?;
    println!("row turns {row_flexion:.3} of flexion, {row_extension:.3} of extension; midcarpal {midcarpal_flexion:.3}");
    // T-W3 of R18d: row 0.46-0.70 of flexion, 0.37-0.75 of extension
    // (wolfe2000, rainbow2012, stoesser2016).
    assert!((0.46..=0.70).contains(&row_flexion));
    assert!((0.37..=0.75).contains(&row_extension));
    assert!((row_flexion - 0.61).abs() < 1e-9 && (midcarpal_flexion - 0.39).abs() < 1e-9);
    // Pure ulnar deviation: the row deviates 0.32 and extends 0.70 per
    // degree; together a turn of sqrt(0.32² + 0.70²) = 0.77 per degree.
    let (row_ulnar, _) = share(0.0, 20.0)?;
    println!(
        "row turns {row_ulnar:.3} per degree of ulnar deviation (0.32 deviation, 0.70 extension)"
    );
    assert!((row_ulnar - (0.32_f64.powi(2) + 0.70_f64.powi(2)).sqrt()).abs() < 0.01);
    // The midcarpal joint takes 60-86 % of deviation (kaufmann2005): the row
    // deviates 0.32, inside 0.14-0.40.
    assert!(
        (carpus.coupling_range.rud_per_rud[0]..=carpus.coupling_range.rud_per_rud[1])
            .contains(&c.rud_per_rud)
    );
    Ok(())
}

/// R19a 4.1: radiocarpal centre 2 mm, hand (capitate head) 4–5 mm distal to
/// the capitate's proximal pole; both within the measured axes' 2 mm
/// scatter. The model's two centres lie about 2.5 mm apart.
#[test]
fn the_joint_centres_lie_where_the_axes_were_measured() -> TestResult {
    let definition = definition()?;
    let carpus = carpus(&definition)?;
    let hand = definition
        .bodies
        .iter()
        .find(|b| b.name == "hand")
        .ok_or("no hand")?;
    let apart =
        (Vector3::from(carpus.radiocarpal_centre) - Vector3::from(hand.joint_centre)).norm();
    println!(
        "radiocarpal centre {:.2} mm from the hand's centre",
        apart * 1e3
    );
    assert!((0.0015..=0.0045).contains(&apart));
    assert_eq!(carpus.midcarpal_centre, hand.joint_centre);
    // The re-seated bones are rigid motions: the eight carpals at their
    // adopted poses and, with the hand seated (carpus round 2), every other
    // bone of the hand moved with the capitate, except the thumb ray (the
    // first metacarpal and its phalanges), which since hand round H2k is
    // carried by the trapezium and seated on it by the Brown carpal
    // database's relations (`carpus_seating_h2k.json`, `adopted.thumb_ray`).
    assert!(carpus.hand_seated);
    let thumb_ray = ["FJ3350", "FJ3327", "FJ3198"];
    let ray = carpus
        .seated
        .iter()
        .find(|bone| bone.mesh == thumb_ray[0])
        .ok_or("the first metacarpal is not placed")?;
    for file in thumb_ray {
        let bone = carpus
            .seated
            .iter()
            .find(|bone| bone.mesh == file)
            .ok_or_else(|| format!("{file} is not placed"))?;
        assert_eq!(bone.translation, ray.translation, "{file}");
        assert_eq!(bone.rotation, ray.rotation, "{file}");
    }
    for carpal in [
        "FJ3383", "FJ3374", "FJ3390", "FJ3382", "FJ3388", "FJ3389", "FJ3361", "FJ3367",
    ] {
        assert!(
            carpus.seated.iter().any(|bone| bone.mesh == carpal),
            "{carpal}"
        );
    }
    let capitate = carpus
        .seated
        .iter()
        .find(|bone| bone.mesh == "FJ3361")
        .ok_or("no capitate")?;
    for file in &hand.meshes {
        let bone = carpus
            .seated
            .iter()
            .find(|bone| &bone.mesh == file)
            .ok_or_else(|| format!("{file} is not placed"))?;
        if ![
            "FJ3383", "FJ3374", "FJ3390", "FJ3382", "FJ3388", "FJ3389", "FJ3367",
        ]
        .contains(&file.as_str())
            && !thumb_ray.contains(&file.as_str())
        {
            assert_eq!(bone.translation, capitate.translation, "{file}");
        }
    }
    // The thumb ray's move beyond the hand's: carpus round 7's fit, 7.44 mm
    // (tools/research/cr7/out_carpal_relations.json, thumb_ray_fit), its
    // attitude kept; with a variant whose seating file has no `thumb_ray`
    // (`thumb-on-capitate`, `pisiform-atlas-seat`, `carpus-ct-bias`) it
    // moves with the capitate.
    let beyond = (Vector3::from(ray.translation) - Vector3::from(capitate.translation)).norm();
    println!("the thumb ray moved {:.2} mm beyond the hand", beyond * 1e3);
    if common::variant::name() == "thumb-on-capitate" {
        assert!(beyond < 1e-9);
    } else if common::variant::name() == "committed" {
        assert!((beyond * 1e3 - 7.44).abs() < 0.01);
        assert!(
            (Matrix3::from_fn(|i, j| ray.rotation[i][j]) - Matrix3::identity())
                .abs()
                .max()
                < 1e-6
        );
    }
    // The hand moved 4.77 mm: carpus round 1's 5.25 mm (section 2.3), then
    // re-seated by joint round 15's weighted fit with the corrected ulna
    // (4.98 mm), then by joint round 16's re-fit with the olecranon free
    // (carpus_seating_jr15.json, hand_translation_rcs_mm).
    let moved = Vector3::from(capitate.translation).norm();
    println!("the hand moved {:.2} mm", moved * 1e3);
    assert!((moved * 1e3 - 4.77).abs() < 0.05);
    for bone in &carpus.seated {
        let r = Matrix3::from_fn(|i, j| bone.rotation[i][j]);
        assert!((r.transpose() * r - Matrix3::identity()).abs().max() < 1e-3);
        assert!((r.determinant() - 1.0).abs() < 1e-3);
    }
    Ok(())
}

/// The series wrist (the default since carpus round 2): the hand hangs from
/// the row. Its orientation is still exactly its coordinates'; its centre
/// travels with the row, up to 2.5 mm over the poses tested; and with the
/// wraps re-derived for the two joints no path passes inside a cylinder.
#[test]
fn in_series_the_hand_keeps_its_orientation_and_its_centre_travels() -> TestResult {
    let series = common::variant::arm(Tendon::Rigid)?;
    assert!(definition()?.carpus.ok_or("no carpus")?.series);
    let rigid = Arm::assemble(definition()?.with_rigid_wrist(), Tendon::Rigid)?;
    let mut travel = 0.0_f64;
    let mut inside = Vec::new();
    for q in poses(&rigid)? {
        let (k2, k1) = (
            series.model.skeleton().kinematics(&q)?,
            rigid.model.skeleton().kinematics(&q)?,
        );
        let (h2, h1) = (link(&series, "hand")?, link(&rigid, "hand")?);
        assert!((k2.rotation(h2)? - k1.rotation(h1)?).abs().max() < 1e-12);
        travel = travel.max((k2.origin(h2)? - k1.origin(h1)?).norm());
        for muscle in series.model.muscles() {
            if muscle.path.state(series.model.skeleton(), &q).is_err()
                && !inside.contains(&muscle.name)
            {
                inside.push(muscle.name.clone());
            }
        }
    }
    println!(
        "in series the hand's centre travels up to {:.2} mm; paths that fail: {inside:?}",
        travel * 1e3
    );
    // At most 2·|c_mc − c_rc|·sin(row angle / 2): 2.9 mm at 70 degrees.
    assert!(travel > 1e-4 && travel < 0.003);
    // Carpus round 1 found FCU and both parts of FDS inside their
    // cylinders with radii derived for one joint. Re-derived for the two
    // joints (the builder clears every pose of both), and FCU running
    // through the pisiform with no cylinder, none is.
    assert!(inside.is_empty(), "{inside:?}");
    Ok(())
}
