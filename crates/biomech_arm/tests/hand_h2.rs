//! Hand stage H2 (`biomech_arm::hand`; R22c section 8's validation targets,
//! reports/hand-h2-build.md): the individual fingers and thumb, assembled on
//! demand with `ArmDefinition::with_hand`, against the CT they are laid
//! from and the measurements R22c lists.
//!
//! Run with `--nocapture` to see each comparison printed.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::joint::{element_forces, SkeletonState};
use biomech::model::Tendon;
use biomech::muscle::curves::{active_force_length, passive_force_length};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::hand::{phalanx, FINGERS};
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use common::TestResult;
use nalgebra::{DMatrix, DVector, Vector3};

fn definition() -> Result<ArmDefinition, Box<dyn Error>> {
    Ok(serde_json::from_str(ATLAS_ARM_JSON)?)
}

fn hand_arm() -> Result<Arm, Box<dyn Error>> {
    Ok(Arm::assemble(definition()?.with_hand()?, Tendon::Rigid)?)
}

/// Every coordinate at its reference angle but those named (degrees).
fn posed(arm: &Arm, degrees: &[(&str, f64)]) -> Result<DVector<f64>, Box<dyn Error>> {
    let mut q = arm.reference_pose();
    for (name, value) in degrees {
        let index = arm
            .coordinate(name)
            .ok_or_else(|| format!("no coordinate {name}"))?;
        q[index] = value.to_radians();
    }
    Ok(q)
}

/// A muscle's moment arm about a coordinate (m), by the path's own
/// derivative.
fn arm_about(
    arm: &Arm,
    muscle: &str,
    coordinate: &str,
    q: &DVector<f64>,
) -> Result<f64, Box<dyn Error>> {
    common::moment_arm(arm, muscle, coordinate, q)
}

/// The same by excursion: the path's shortening per radian, by central
/// differences 0.5° apart (R22c T-M1 is "moment arms by excursion").
fn excursion(
    arm: &Arm,
    muscle: &str,
    coordinate: &str,
    q: &DVector<f64>,
) -> Result<f64, Box<dyn Error>> {
    let index = arm
        .coordinate(coordinate)
        .ok_or_else(|| format!("no coordinate {coordinate}"))?;
    let h = 0.25_f64.to_radians();
    let (mut a, mut b) = (q.clone(), q.clone());
    a[index] -= h;
    b[index] += h;
    Ok((common::path_length(arm, muscle, &a)? - common::path_length(arm, muscle, &b)?) / (2.0 * h))
}

fn table() -> Result<serde_json::Value, Box<dyn Error>> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../models/ct/andreassen2026/digit_joints_h2.json"
    ))?;
    Ok(serde_json::from_str(&text)?)
}

fn vec3(v: &[f64; 3]) -> Vector3<f64> {
    Vector3::new(v[0], v[1], v[2])
}

#[test]
fn the_digits_add_21_coordinates_and_keep_the_hand_segment() -> TestResult {
    let base = definition()?;
    let before = Arm::assemble(base.clone(), Tendon::Rigid)?;
    let with = base.clone().with_hand()?;
    let arm = Arm::assemble(with.clone(), Tendon::Rigid)?;
    assert_eq!(arm.coordinates.len(), before.coordinates.len() + 21);
    // The hand and the digits together keep the segment's mass and centre.
    let names: Vec<String> = with
        .hand
        .as_ref()
        .ok_or("no hand")?
        .bodies
        .iter()
        .map(|b| b.name.clone())
        .chain(["hand".to_string()])
        .collect();
    let parts: Vec<_> = with
        .bodies
        .iter()
        .filter(|b| names.contains(&b.name))
        .collect();
    let mass: f64 = parts.iter().map(|b| b.mass).sum();
    let centre: Vector3<f64> = parts
        .iter()
        .map(|b| vec3(&b.centre_of_mass) * b.mass)
        .sum::<Vector3<f64>>()
        / mass;
    let segment = base
        .bodies
        .iter()
        .find(|b| b.name == "hand")
        .ok_or("no hand")?;
    println!(
        "hand segment {:.4} kg; digits {:.4} kg; centre moved {:.2e} m",
        segment.mass,
        mass - with
            .bodies
            .iter()
            .find(|b| b.name == "hand")
            .ok_or("no hand")?
            .mass,
        (centre - vec3(&segment.centre_of_mass)).norm()
    );
    assert!((mass - segment.mass).abs() < 1e-9);
    assert!((centre - vec3(&segment.centre_of_mass)).norm() < 1e-9);
    // Every long tendon keeps its fibres' length in the reference pose: the
    // slips' summed peak force is the muscle's.
    for from in [
        "flexor_digitorum_superficialis",
        "flexor_digitorum_profundus",
        "extensor_digitorum",
    ] {
        let whole = base
            .muscles
            .iter()
            .find(|m| m.name == from)
            .ok_or("no muscle")?
            .peak_force;
        let slips: f64 = with
            .muscles
            .iter()
            .filter(|m| m.name.starts_with(&format!("{from}_")) && !m.name.contains("radial"))
            .map(|m| m.peak_force)
            .sum();
        assert!(
            (slips - whole).abs() < 1e-6,
            "{from}: {slips} against {whole}"
        );
    }
    Ok(())
}

/// T-M2 (R22c): the model's joint centres where the CT means put them,
/// after scaling: every link length within 1 mm, and the thumb CMC's axes
/// against crisco2015's measured skew.
#[test]
fn the_joint_centres_are_the_ct_hands_mean_after_scaling() -> TestResult {
    let with = definition()?.with_hand()?;
    let hand = with.hand.as_ref().ok_or("no hand")?;
    let table = table()?;
    let mean = &table["mean"];
    let centre = |name: &str| -> Result<Vector3<f64>, Box<dyn Error>> {
        Ok(vec3(
            &with
                .bodies
                .iter()
                .find(|b| b.name == name)
                .ok_or("no body")?
                .joint_centre,
        ))
    };
    let length = |v: &serde_json::Value| -> f64 {
        (0..3)
            .map(|i| v[i].as_f64().unwrap_or(0.0).powi(2))
            .sum::<f64>()
            .sqrt()
    };
    for finger in FINGERS {
        let f = &mean["fingers"][finger];
        let lengths = [
            (
                phalanx(finger, "proximal"),
                phalanx(finger, "middle"),
                length(&f["proximal"]["to_next"]),
            ),
            (
                phalanx(finger, "middle"),
                phalanx(finger, "distal"),
                length(&f["middle"]["to_next"]),
            ),
        ];
        for (from, to, ct) in lengths {
            let model = (centre(&to)? - centre(&from)?).norm() * 1e3;
            println!(
                "{finger}: {from} to {to}: model {model:.2} mm, CT {:.2} mm scaled",
                ct * hand.scale
            );
            assert!((model - ct * hand.scale).abs() < 1.0);
        }
    }
    // The thumb CMC: crisco2015's axes 124 (19)° apart (56° as lines) and
    // 9.2 (2.5) mm apart at their closest, 44 subjects.
    let cmc = with
        .bodies
        .iter()
        .find(|b| b.name == "thumb_cmc")
        .ok_or("no cmc")?;
    let mc = with
        .bodies
        .iter()
        .find(|b| b.name == "thumb_metacarpal")
        .ok_or("no mc")?;
    let (fe, aa) = (vec3(&cmc.joints[0].axis), vec3(&mc.joints[0].axis));
    let lines = fe
        .angle(&aa)
        .to_degrees()
        .min(180.0 - fe.angle(&aa).to_degrees());
    let normal = fe.cross(&aa).normalize();
    let apart = (vec3(&mc.joint_centre) - vec3(&cmc.joint_centre))
        .dot(&normal)
        .abs()
        * 1e3;
    println!("thumb CMC axes: {lines:.1}° apart as lines (crisco2015 56, SD 19), {apart:.1} mm at their closest (9.2, SD 2.5)");
    assert!((lines - 56.0).abs() < 19.0);
    assert!((apart - 9.2).abs() < 2.5);
    Ok(())
}

/// franko2011 Table 1 (mean ± SEM of 6 arms; SD = SEM √6).
/// A tendon, a joint and a value per finger.
type PerFinger<T> = (&'static str, &'static str, [T; 4]);

const FRANKO: [PerFinger<(f64, f64)>; 3] = [
    (
        "flexor_digitorum_profundus",
        "pip_flexion",
        [(10.71, 0.34), (11.81, 0.93), (9.49, 0.55), (8.61, 0.47)],
    ),
    (
        "flexor_digitorum_superficialis",
        "pip_flexion",
        [(9.07, 0.45), (8.69, 0.44), (8.48, 0.41), (6.77, 0.50)],
    ),
    (
        "flexor_digitorum_profundus",
        "dip_flexion",
        [(7.71, 0.78), (7.77, 0.62), (7.00, 0.99), (8.69, 1.05)],
    ),
];

/// franko2011 Table 2: moment arm (mm) against angle (rad), a x² + b x + c
/// over the fitted range; [small, ring, long, index] in print order turned
/// to [index, middle, ring, little]. Five printed cells lost an `x`; with it
/// restored as the linear term each cell averages to Table 1 within 1 mm
/// (checked while reading, reports/hand-h2-build.md).
const FRANKO_CURVES: [PerFinger<([f64; 3], [f64; 2])>; 3] = [
    (
        "flexor_digitorum_profundus",
        "pip_flexion",
        [
            ([15.3, -18.0, 14.5], [0.07, 1.20]),
            ([10.4, -12.9, 13.8], [0.05, 1.10]),
            ([15.7, -18.6, 14.1], [0.06, 0.96]),
            ([16.4, -21.8, 14.2], [0.05, 1.32]),
        ],
    ),
    (
        "flexor_digitorum_superficialis",
        "pip_flexion",
        [
            ([17.9, -21.6, 13.9], [0.06, 1.20]),
            ([10.3, -13.0, 11.8], [0.06, 0.98]),
            ([13.5, -16.4, 12.4], [0.06, 0.97]),
            ([15.4, -20.8, 12.1], [0.06, 1.26]),
        ],
    ),
    (
        "flexor_digitorum_profundus",
        "dip_flexion",
        [
            ([41.2, -34.2, 13.3], [0.05, 0.71]),
            ([21.0, -13.3, 8.6], [0.06, 0.62]),
            ([13.7, -11.2, 8.1], [0.06, 1.02]),
            ([15.0, -8.3, 8.7], [0.05, 0.61]),
        ],
    ),
];

/// FPL's curves at the thumb's MCP and IP (franko2011 Table 2) and its
/// Table 1 means (mean, SEM).
const FPL_CURVES: [(&str, [f64; 3], [f64; 2], f64, f64); 2] = [
    (
        "thumb_mcp_flexion",
        [83.1, -60.2, 25.2],
        [0.02, 0.59],
        16.63,
        2.05,
    ),
    (
        "thumb_ip_flexion",
        [39.4, -33.7, 17.9],
        [0.03, 0.64],
        11.74,
        0.63,
    ),
];

/// The pose franko2011 measured in: the digit's other joints straight
/// ("securing the PIP and DIP joints (IP joint for the thumb) in
/// extension"), the rest of the arm at its reference.
fn straight_digit(arm: &Arm, digit: &str) -> Result<DVector<f64>, Box<dyn Error>> {
    let names: Vec<String> = if digit == "thumb" {
        ["mcp_flexion", "mcp_abduction", "ip_flexion"]
            .iter()
            .map(|c| format!("thumb_{c}"))
            .collect()
    } else {
        ["mcp_flexion", "mcp_deviation", "pip_flexion", "dip_flexion"]
            .iter()
            .map(|c| format!("{digit}_{c}"))
            .collect()
    };
    let pairs: Vec<(&str, f64)> = names.iter().map(|n| (n.as_str(), 0.0)).collect();
    posed(arm, &pairs)
}

/// franko2011's Table 1 value for a tendon over a joint: "the first-order
/// slopes" of excursion against angle over the arc tested, here the arc of
/// its Table 2 fit; the model's the same, by least squares over 25 angles,
/// the digit's other joints straight. Also checks that the excursion is the
/// path's own moment arm at each angle.
fn first_order_slope(
    arm: &Arm,
    tendon: &str,
    coordinate: &str,
    digit: &str,
    [low, high]: [f64; 2],
) -> Result<f64, Box<dyn Error>> {
    let index = arm
        .coordinate(coordinate)
        .ok_or_else(|| format!("no coordinate {coordinate}"))?;
    let mut q = straight_digit(arm, digit)?;
    let (mut sx, mut sy, mut sxx, mut sxy, n) = (0.0, 0.0, 0.0, 0.0, 25.0);
    for step in 0..25 {
        let x = low + (high - low) * f64::from(step) / 24.0;
        q[index] = x;
        let excursion_here = excursion(arm, tendon, coordinate, &q)?;
        let path = arm_about(arm, tendon, coordinate, &q)?;
        // At the fitted range's ends the cam's slope turns (its value held
        // beyond them), which a central difference straddling it smears.
        let inside = step != 0 && step != 24;
        assert!(
            !inside || (excursion_here - path).abs() < 5e-5,
            "{tendon} at {coordinate} {:.1}°: excursion {excursion_here} against the path's {path}",
            x.to_degrees()
        );
        let y = -common::path_length(arm, tendon, &q)?;
        sx += x;
        sy += y;
        sxx += x * x;
        sxy += x * y;
    }
    Ok((n * sxy - sx * sy) / (n * sxx - sx * sx))
}

/// T-M1 (R22c), like for like with franko2011 Table 1: every finger flexor's
/// first-order slope of excursion at the PIP and DIP (and FPL's at the
/// thumb's MCP and IP) within 2 SD of Table 1's mean, over the arc of the
/// Table 2 fit, the digit's other joints straight (franko2011's method; its
/// Table 1 is not the moment arm at every angle: hand H2b replaced that
/// unlike comparison); at the MCP within An's measured SD of lee2015-finger's
/// index values (2.5 mm, quoted by lee2015-finger); and the thumb's muscles at
/// the CMC against smutz1998.
#[test]
fn moment_arms_by_excursion_lie_within_the_measured_spread() -> TestResult {
    let arm = hand_arm()?;
    let sd = 6.0_f64.sqrt();
    for ((muscle, joint, values), (_, _, curves)) in FRANKO.iter().zip(FRANKO_CURVES) {
        for ((finger, (mean, sem)), (_, range)) in FINGERS.iter().zip(values).zip(curves) {
            let coordinate = format!("{finger}_{joint}");
            let tendon = format!("{muscle}_{finger}");
            let model = first_order_slope(&arm, &tendon, &coordinate, finger, range)? * 1e3;
            println!(
                "{tendon} at {coordinate}: first-order slope {model:.2} mm over {:.0}-{:.0}° (franko2011 Table 1 {mean}, SD {:.2})",
                range[0].to_degrees(),
                range[1].to_degrees(),
                sem * sd
            );
            assert!(
                (model - mean).abs() <= 2.0 * sem * sd,
                "{tendon} at {coordinate}: {model:.2} mm against {mean} (SD {:.2})",
                sem * sd
            );
        }
    }
    // The knuckle: lee2015-finger's index values, An's SD 2.5 mm.
    for (tendon, mean) in [
        ("flexor_digitorum_superficialis_index", 12.4),
        ("flexor_digitorum_profundus_index", 11.5),
        ("extensor_digitorum_index", -7.4),
    ] {
        for degrees in [0.0, 30.0, 60.0, 90.0_f64.min(85.0)] {
            let q = posed(&arm, &[("index_mcp_flexion", degrees)])?;
            let model = excursion(&arm, tendon, "index_mcp_flexion", &q)? * 1e3;
            println!(
                "{tendon} at the index MCP, {degrees}°: {model:.2} mm (lee2015-finger {mean})"
            );
            assert!((model - mean).abs() <= 2.0 * 2.5);
        }
    }
    // The thumb: FPL against franko2011 (16.63 ± 2.05, 11.74 ± 0.63 SEM),
    // and every thumb muscle's CMC flexion against smutz1998 (mean, SD).
    for (coordinate, _, range, mean, sem) in FPL_CURVES {
        let model =
            first_order_slope(&arm, "flexor_pollicis_longus", coordinate, "thumb", range)? * 1e3;
        println!(
            "FPL at {coordinate}: first-order slope {model:.2} mm (franko2011 Table 1 {mean}, SD {:.2})",
            sem * sd
        );
        assert!((model - mean).abs() <= 2.0 * sem * sd);
    }
    for (muscle, flexion, flexion_sd, abduction, abduction_sd) in [
        ("flexor_pollicis_longus", 14.3, 4.0, 0.2, 4.9),
        ("extensor_pollicis_longus", -8.07, 2.58, -9.5, 7.13),
        ("extensor_pollicis_brevis", -13.0, 2.47, 3.2, 6.69),
        ("abductor_pollicis_longus", -7.17, 3.44, 10.5, 3.26),
        ("adductor_pollicis", 32.0, 10.56, -18.8, 15.42),
        ("opponens_pollicis", 12.9, 3.87, 4.8, 4.99),
        ("abductor_pollicis_brevis", 3.93, 3.10, 16.5, 6.93),
        ("flexor_pollicis_brevis", 13.5, 7.56, 10.5, 6.83),
    ] {
        let q = arm.reference_pose();
        let fe = excursion(&arm, muscle, "thumb_cmc_flexion", &q)? * 1e3;
        let aa = excursion(&arm, muscle, "thumb_cmc_abduction", &q)? * 1e3;
        println!("{muscle} at the CMC: flexion {fe:.2} mm (smutz1998 {flexion} ± {flexion_sd}), abduction {aa:.2} mm ({abduction} ± {abduction_sd})");
        assert!((fe - flexion).abs() <= 2.0 * flexion_sd);
        assert!((aa - abduction).abs() <= 2.0 * abduction_sd);
    }
    Ok(())
}

/// T-M1 against the angle-dependent curves (franko2011 Table 2): within 2
/// SD (Table 1's) of each curve at every sampled angle of its fitted range,
/// the digit's other joints straight; the finger flexors at the PIP and DIP
/// and FPL at the thumb's MCP and IP (98 samples). The pulleys follow the
/// curves through cams (hand H2b).
#[test]
fn moment_arms_follow_frankos_curves_at_every_sampled_angle() -> TestResult {
    let arm = hand_arm()?;
    let sd = 6.0_f64.sqrt();
    let mut misses = Vec::new();
    let mut samples = 0;
    let mut check = |tendon: &str,
                     coordinate: &str,
                     digit: &str,
                     [a, b, c]: [f64; 3],
                     [low, high]: [f64; 2],
                     sem: f64|
     -> Result<(), Box<dyn Error>> {
        let index = arm.coordinate(coordinate).ok_or("no coordinate")?;
        let mut q = straight_digit(&arm, digit)?;
        for step in 0..=6 {
            let x = low + (high - low) * f64::from(step) / 6.0;
            q[index] = x;
            let model = excursion(&arm, tendon, coordinate, &q)? * 1e3;
            let measured = a * x * x + b * x + c;
            samples += 1;
            if (model - measured).abs() > 2.0 * sem * sd {
                misses.push(format!(
                    "{tendon} at {coordinate} {:.0}°: {model:.2} mm against {measured:.2} (2 SD {:.2})",
                    x.to_degrees(),
                    2.0 * sem * sd
                ));
            }
        }
        Ok(())
    };
    for ((muscle, joint, curves), (_, _, table1)) in FRANKO_CURVES.iter().zip(FRANKO) {
        for ((finger, (coefficients, range)), (_, sem)) in FINGERS.iter().zip(curves).zip(table1) {
            check(
                &format!("{muscle}_{finger}"),
                &format!("{finger}_{joint}"),
                finger,
                *coefficients,
                *range,
                sem,
            )?;
        }
    }
    for (coordinate, coefficients, range, _, sem) in FPL_CURVES {
        check(
            "flexor_pollicis_longus",
            coordinate,
            "thumb",
            coefficients,
            range,
            sem,
        )?;
    }
    for miss in &misses {
        println!("{miss}");
    }
    println!("{} of {samples} samples outside 2 SD", misses.len());
    assert!(
        misses.is_empty(),
        "{} of {samples} samples outside 2 SD",
        misses.len()
    );
    Ok(())
}

/// The external force's moment on every coordinate (generalised force) when
/// `force` (world, N) acts at `point` (world) on `body`.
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
    let jacobian = skeleton.point_jacobian(q, link, &local)?;
    Ok(jacobian.transpose() * force)
}

/// A digit's contact point and frame in pose `q`: the point `share` of the
/// way from the last joint's centre to the tip, the distal phalanx's
/// direction (joint to tip) and the last joint's flexion axis.
fn tip_frame(
    arm: &Arm,
    distal: &str,
    tip: &str,
    share: f64,
    q: &DVector<f64>,
) -> Result<[Vector3<f64>; 3], Box<dyn Error>> {
    let skeleton = arm.model.skeleton();
    let kinematics = skeleton.kinematics(q)?;
    let body = arm.body(distal).ok_or("no body")?;
    let mark = arm
        .definition
        .landmarks
        .iter()
        .find(|m| m.name == tip)
        .ok_or("no tip")?;
    let tip_at = arm.carried(body, &vec3(&mark.at), &kinematics)?;
    let joint = kinematics.origin(body.link)?;
    let axis = skeleton
        .joint_axis(&kinematics, body.link)?
        .ok_or("fixed")?;
    let along = (tip_at - joint).normalize();
    Ok([joint + (tip_at - joint) * share, along, axis])
}

/// T-F1 (R22c; replaces the H1 target "FDP:FDS ≈ 1.6"): Kursa's isometric
/// index fingertip press, the tendons' forces per newton of fingertip force
/// with the finger at MCP 34°, PIP 54°, DIP 20°, the force at 61° to the
/// distal phalanx and the wrist 15° extended (kursa2005, full; 15 patients:
/// FDP 2.4 (0.7), FDS 1.5 (1.0) N per N), each within 1 SD. Like for like
/// with R22c's planar statics: only the long flexors act; DIP balance sets
/// FDP and PIP balance FDS; the contact 0.7 of the way along the distal
/// phalanx (R22c judgement). The ratio is reported, not tested.
#[test]
fn kursas_press_loads_each_flexor_within_its_measured_spread() -> TestResult {
    let arm = hand_arm()?;
    let q = posed(
        &arm,
        &[
            ("index_mcp_flexion", 34.0),
            ("index_mcp_deviation", 0.0),
            ("index_pip_flexion", 54.0),
            ("index_dip_flexion", 20.0),
            ("wrist_flexion", -15.0),
        ],
    )?;
    let [contact, along, axis] = tip_frame(&arm, "index_distal", "index_tip", 0.7, &q)?;
    let dorsal = along.cross(&axis).normalize();
    let angle = 61.0_f64.to_radians();
    let force = -along * angle.cos() + dorsal * angle.sin();
    let external = generalised(&arm, "index_distal", &contact, &force, &q)?;
    let index = |c: &str| {
        arm.coordinate(c)
            .ok_or_else(|| format!("no coordinate {c}"))
    };
    let (dip, pip) = (index("index_dip_flexion")?, index("index_pip_flexion")?);
    let r = |muscle: &str, c: &str| arm_about(&arm, muscle, c, &q);
    let fdp_name = "flexor_digitorum_profundus_index";
    // The muscles balance the external moment: r·T + τ = 0 at each joint.
    let fdp = -external[dip] / r(fdp_name, "index_dip_flexion")?;
    let fds_arm = r("flexor_digitorum_superficialis_index", "index_pip_flexion")?;
    let fds = -(external[pip] + fdp * r(fdp_name, "index_pip_flexion")?) / fds_arm;
    println!(
        "Kursa's press: FDP {fdp:.2} N per N ({:+.1} SD of 2.4 (0.7)), FDS {fds:.2} ({:+.1} SD of 1.5 (1.0)); FDP:FDS {:.2} (kursa2005's ratio of means 1.60)",
        (fdp - 2.4) / 0.7,
        (fds - 1.5) / 1.0,
        fdp / fds
    );
    assert!((fdp - 2.4).abs() <= 0.7, "FDP {fdp:.2} N per N");
    assert!((fds - 1.5).abs() <= 1.0, "FDS {fds:.2} N per N");
    Ok(())
}

/// The largest `t` with `rows · f = t · goal`, `0 ≤ f ≤ upper`: a small
/// dense simplex (big-M, Bland's rule). Returns `t` and `f`.
fn largest(rows: &DMatrix<f64>, goal: &DVector<f64>, upper: &[f64]) -> Option<(f64, Vec<f64>)> {
    let (m, n) = (rows.nrows(), rows.ncols());
    // Variables: f (n), t, slacks of f ≤ upper (n), artificials (m).
    let vars = 2 * n + 1 + m;
    let constraints = m + n;
    let mut tab = DMatrix::<f64>::zeros(constraints + 1, vars + 1);
    for i in 0..m {
        // rows f − t goal = 0, made non-negative on the right (it is 0).
        for j in 0..n {
            tab[(i, j)] = rows[(i, j)];
        }
        tab[(i, n)] = -goal[i];
        tab[(i, 2 * n + 1 + i)] = 1.0;
    }
    for j in 0..n {
        tab[(m + j, j)] = 1.0;
        tab[(m + j, n + 1 + j)] = 1.0;
        tab[(m + j, vars)] = upper[j];
    }
    let mut basis: Vec<usize> = (0..m)
        .map(|i| 2 * n + 1 + i)
        .chain((0..n).map(|j| n + 1 + j))
        .collect();
    // Objective row (maximise t − M Σ artificials), as reduced costs.
    let big = 1e6;
    let mut cost = DVector::<f64>::zeros(vars);
    cost[n] = 1.0;
    for i in 0..m {
        cost[2 * n + 1 + i] = -big;
    }
    for _ in 0..2000 {
        // Reduced costs c_j − c_B B⁻¹ A_j.
        let mut entering = None;
        for j in 0..vars {
            if basis.contains(&j) {
                continue;
            }
            let reduced = cost[j]
                - (0..constraints)
                    .map(|i| cost[basis[i]] * tab[(i, j)])
                    .sum::<f64>();
            if reduced > 1e-9 {
                entering = Some(j);
                break;
            }
        }
        let Some(j) = entering else {
            let mut f = vec![0.0; n];
            let mut t = 0.0;
            for (i, &b) in basis.iter().enumerate() {
                if b < n {
                    f[b] = tab[(i, vars)];
                } else if b == n {
                    t = tab[(i, vars)];
                }
            }
            return Some((t, f));
        };
        let mut leaving = None;
        let mut best = f64::INFINITY;
        for i in 0..constraints {
            if tab[(i, j)] > 1e-12 {
                let ratio = tab[(i, vars)] / tab[(i, j)];
                if ratio < best - 1e-12
                    || (ratio <= best + 1e-12
                        && leaving.is_some_and(|l: usize| basis[i] < basis[l]))
                {
                    best = ratio;
                    leaving = Some(i);
                }
            }
        }
        let i = leaving?;
        let pivot = tab[(i, j)];
        for c in 0..=vars {
            tab[(i, c)] /= pivot;
        }
        for r in 0..constraints {
            if r != i {
                let factor = tab[(r, j)];
                if factor != 0.0 {
                    for c in 0..=vars {
                        tab[(r, c)] -= factor * tab[(i, c)];
                    }
                }
            }
        }
        basis[i] = j;
    }
    None
}

/// The force a muscle can exert at full activation in pose `q`, with a
/// rigid tendon: its active and passive fibre force along the tendon.
fn capacity(arm: &Arm, muscle: &str, q: &DVector<f64>) -> Result<f64, Box<dyn Error>> {
    let index = arm.muscle(muscle).ok_or("no muscle")?;
    let p = &arm.model.muscles()[index].parameters;
    let length = common::path_length(arm, muscle, q)?;
    let height = p.optimal_fiber_length * p.pennation_at_optimal.sin();
    let along = (length - p.tendon_slack_length).max(1e-6);
    let fibre = (along * along + height * height).sqrt();
    let norm = fibre / p.optimal_fiber_length;
    let active = active_force_length(norm).0;
    let passive = passive_force_length(norm, p.passive_strain_at_one_norm_force).0;
    Ok(p.max_isometric_force * (active + passive) * along / fibre)
}

/// The radius of a part's held pulley over a coordinate's joint, signed as
/// the moment arm it gives (extensors negative).
fn part_pulley(arm: &Arm, muscle: &str, part: usize, wrap: usize) -> Result<f64, Box<dyn Error>> {
    let found = arm
        .definition
        .muscles
        .iter()
        .find(|m| m.name == muscle)
        .ok_or("no muscle")?;
    let surface = &found
        .parts
        .get(part)
        .ok_or("no part")?
        .wraps
        .get(wrap)
        .ok_or("no wrap")?
        .surface;
    match surface {
        biomech_arm::definition::Surface::Cylinder { radius, .. } => Ok(-radius),
        _ => Err("not a cylinder".into()),
    }
}

/// Hand H2b's minimal extensor network and the lumbrical's origin riding on
/// FDP, by construction: in the reference pose the index's extensor slip
/// extends the PIP by its central share of the central slip's pulley and the
/// DIP by its terminal share of the terminal tendon's (lee2008-extensor's
/// shares); the lumbrical reaches the DIP by its terminal share less FDP's
/// own moment arm there, its pull on the FDP tendon (wang2014-lumbrical).
#[test]
fn the_extensor_network_and_the_riding_lumbrical_share_out_their_tendons() -> TestResult {
    let arm = hand_arm()?;
    let q = arm.reference_pose();
    let r = |m: &str, c: &str| arm_about(&arm, m, c, &q);
    let slip = part_pulley(&arm, "extensor_digitorum_index", 0, 0)?;
    let terminal = part_pulley(&arm, "extensor_digitorum_index", 1, 0)?;
    let (central_share, terminal_share) = (0.1456, 0.2416);
    let pip = r("extensor_digitorum_index", "index_pip_flexion")?;
    let dip = r("extensor_digitorum_index", "index_dip_flexion")?;
    println!(
        "extensor_digitorum_index: PIP {:.3} mm (central {central_share} of {:.2}), DIP {:.3} mm (terminal {terminal_share} of {:.2})",
        pip * 1e3,
        slip * 1e3,
        dip * 1e3,
        terminal * 1e3
    );
    assert!((pip - central_share * slip).abs() < 2e-5);
    assert!((dip - terminal_share * terminal).abs() < 2e-5);
    let lumbrical = r("lumbrical_1", "index_dip_flexion")?;
    let fdp = r("flexor_digitorum_profundus_index", "index_dip_flexion")?;
    let band = part_pulley(&arm, "lumbrical_1", 1, 0)?;
    println!(
        "lumbrical_1 at the DIP: {:.3} mm (0.2701 of {:.2} less FDP's {:.2}); at the PIP {:.3} mm, at the MCP {:.3} mm",
        lumbrical * 1e3,
        band * 1e3,
        fdp * 1e3,
        r("lumbrical_1", "index_pip_flexion")? * 1e3,
        r("lumbrical_1", "index_mcp_flexion")? * 1e3
    );
    assert!((lumbrical - (0.2701 * band - fdp)).abs() < 2e-5);
    // The riding part adds nothing to the length in the reference pose.
    let first_dorsal = r("first_dorsal_interosseous", "index_pip_flexion")?;
    assert!(
        first_dorsal.abs() < 1e-9,
        "the first dorsal interosseous reaches the PIP"
    );
    Ok(())
}

/// T-F2 (R22c): the index fingertip's maximal force in five directions at
/// MCP 45°, PIP 45°, DIP 10° (valerocuevas1998, full; 8 subjects, 27 (6)
/// y): palmar 27.9 (4.1), distal 24.3 (8.3), medial 22.9 (7.8), lateral
/// 14.7 (4.8), dorsal 7.5 (1.5) N, each within 1 SD. The finger's muscles
/// balance the force at the four finger coordinates, each at most its
/// capacity in the posture (the most any pattern of them can hold, as
/// Valero-Cuevas computed). Directions in the distal phalanx's frame:
/// distal along it, palmar perpendicular in the flexion plane, medial
/// towards the middle finger (judgement on the paper's frame).
#[test]
fn the_index_fingertips_largest_forces_lie_within_the_measured_spread() -> TestResult {
    let arm = hand_arm()?;
    let q = posed(
        &arm,
        &[
            ("index_mcp_flexion", 45.0),
            ("index_mcp_deviation", 0.0),
            ("index_pip_flexion", 45.0),
            ("index_dip_flexion", 10.0),
        ],
    )?;
    let muscles = [
        "flexor_digitorum_profundus_index",
        "flexor_digitorum_superficialis_index",
        "flexor_digitorum_superficialis_radial_index",
        "extensor_digitorum_index",
        "extensor_indicis",
        "first_dorsal_interosseous",
        "first_palmar_interosseous",
        "lumbrical_1",
    ];
    let coordinates = [
        "index_mcp_flexion",
        "index_mcp_deviation",
        "index_pip_flexion",
        "index_dip_flexion",
    ];
    let rows = DMatrix::from_fn(coordinates.len(), muscles.len(), |i, j| {
        arm_about(&arm, muscles[j], coordinates[i], &q).unwrap_or(f64::NAN)
    });
    assert!(rows.iter().all(|v| v.is_finite()));
    let upper = muscles
        .iter()
        .map(|m| capacity(&arm, m, &q))
        .collect::<Result<Vec<_>, _>>()?;
    let [contact, along, axis] = tip_frame(&arm, "index_distal", "index_tip", 1.0, &q)?;
    let palmar = axis.cross(&along).normalize();
    // Towards the middle finger: the index's ulnar side.
    let radial = along.cross(&palmar).normalize();
    let directions = [
        ("palmar", palmar, 27.9, 4.1),
        ("distal", along, 24.3, 8.3),
        ("medial", -radial, 22.9, 7.8),
        ("lateral", radial, 14.7, 4.8),
        ("dorsal", -palmar, 7.5, 1.5),
    ];
    let mut misses = Vec::new();
    for (name, direction, mean, sd) in directions {
        // The fingertip pushes with `t · direction`; the object pushes back.
        let external = generalised(&arm, "index_distal", &contact, &(-direction), &q)?;
        let goal = DVector::from_iterator(
            coordinates.len(),
            coordinates
                .iter()
                .map(|c| external[arm.coordinate(c).unwrap_or(0)]),
        );
        // rows · f + t · goal = 0.
        let (force, pattern) = largest(&rows, &(-goal), &upper).ok_or("no solution")?;
        println!(
            "index fingertip {name}: {force:.1} N ({:+.1} SD of {mean} ({sd})); {}",
            (force - mean) / sd,
            muscles
                .iter()
                .zip(&pattern)
                .filter(|(_, f)| **f > 0.5)
                .map(|(m, f)| format!("{m} {f:.0} N"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        if (force - mean).abs() > sd {
            misses.push(format!("{name} {force:.1} N against {mean} ({sd})"));
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("; "));
    Ok(())
}

/// The finger's relaxed posture (every muscle off, the tendons rigid): the
/// angles at which the long tendons' passive force and the joints' own
/// moments balance, from the reference pose by damped Newton steps.
fn relaxed(arm: &Arm, finger: &str, q: &DVector<f64>) -> Result<DVector<f64>, Box<dyn Error>> {
    let coordinates: Vec<usize> = ["mcp_flexion", "mcp_deviation", "pip_flexion", "dip_flexion"]
        .iter()
        .map(|c| {
            arm.coordinate(&format!("{finger}_{c}"))
                .ok_or("no coordinate")
        })
        .collect::<Result<_, _>>()?;
    let residual = |q: &DVector<f64>| -> Result<DVector<f64>, Box<dyn Error>> {
        let mut out = DVector::zeros(coordinates.len());
        for muscle in arm.model.muscles() {
            let p = &muscle.parameters;
            let state = muscle.path.state(arm.model.skeleton(), q)?;
            let along = state.length - p.tendon_slack_length;
            if along <= 0.0 {
                continue;
            }
            let height = p.optimal_fiber_length * p.pennation_at_optimal.sin();
            let fibre = (along * along + height * height).sqrt();
            let passive = passive_force_length(
                fibre / p.optimal_fiber_length,
                p.passive_strain_at_one_norm_force,
            )
            .0 * p.max_isometric_force
                * along
                / fibre;
            for (k, &c) in coordinates.iter().enumerate() {
                out[k] += state.moment_arms[c] * passive;
            }
        }
        let skeleton = arm.model.skeleton();
        let kinematics = skeleton.kinematics(q)?;
        let state = SkeletonState {
            skeleton,
            q,
            kinematics: &kinematics,
            motion: None,
        };
        let (on_links, _) = element_forces(arm.model.elements(), &state)?;
        let forces = skeleton.generalized_force(q, &on_links)?;
        for (k, &c) in coordinates.iter().enumerate() {
            out[k] += forces[c];
        }
        Ok(out)
    };
    let mut q = q.clone();
    for _ in 0..60 {
        let r = residual(&q)?;
        if r.norm() < 1e-7 {
            break;
        }
        let h = 1e-4;
        let mut jac = DMatrix::zeros(coordinates.len(), coordinates.len());
        for (k, &c) in coordinates.iter().enumerate() {
            let mut moved = q.clone();
            moved[c] += h;
            let column = (residual(&moved)? - &r) / h;
            jac.set_column(k, &column);
        }
        let step = jac.lu().solve(&(-&r)).ok_or("singular")?;
        let scale = (0.2 / step.amax()).min(1.0);
        for (k, &c) in coordinates.iter().enumerate() {
            q[c] += step[k] * scale;
        }
    }
    Ok(q)
}

/// T-T1 (R22c), reported: the relaxed index finger's angles as the wrist
/// turns from 60° of flexion to 60° of extension, against su2005's slopes
/// (abstract only: MCP 0.30, PIP 0.42, DIP 0.16° per degree of wrist; MCP 27
/// to 63°, PIP 19 to 70°, DIP 12 to 31°). su2005 is read as an abstract, so
/// it cannot be an acceptance target (reference/sources/README.md): the
/// test checks only that the posture moves the measured way (the fingers
/// curl as the wrist extends) and prints the slopes.
#[test]
fn the_relaxed_fingers_curl_as_the_wrist_extends() -> TestResult {
    let arm = hand_arm()?;
    let mut start = arm.reference_pose();
    let mut rows = Vec::new();
    for wrist in [60.0, 30.0, 0.0, -30.0, -60.0] {
        start[arm.coordinate("wrist_flexion").ok_or("no wrist")?] = f64::to_radians(wrist);
        let q = relaxed(&arm, "index", &start)?;
        let angle = |c: &str| q[arm.coordinate(c).unwrap_or(0)].to_degrees();
        let row = (
            -wrist,
            angle("index_mcp_flexion"),
            angle("index_pip_flexion"),
            angle("index_dip_flexion"),
        );
        println!(
            "wrist {:+.0}° (extension +): MCP {:.1}°, PIP {:.1}°, DIP {:.1}°",
            row.0, row.1, row.2, row.3
        );
        rows.push(row);
        start = q;
    }
    let (first, last) = (rows[0], rows[rows.len() - 1]);
    let slope = |a: f64, b: f64| (b - a) / (last.0 - first.0);
    println!(
        "slopes per degree of wrist extension: MCP {:.2}, PIP {:.2}, DIP {:.2} (su2005, abstract: 0.30, 0.42, 0.16)",
        slope(first.1, last.1),
        slope(first.2, last.2),
        slope(first.3, last.3)
    );
    assert!(
        last.1 + last.2 + last.3 > first.1 + first.2 + first.3,
        "the fingers do not curl as the wrist extends"
    );
    Ok(())
}
