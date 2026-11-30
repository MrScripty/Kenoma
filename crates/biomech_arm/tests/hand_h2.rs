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
use biomech_arm::definition::ArmDefinition;
use biomech_arm::hand::{phalanx, FINGERS};
use biomech_arm::Arm;
use common::TestResult;
use nalgebra::{DMatrix, DVector, Vector3};

/// The committed model, or the variant `KENOMA_VARIANT` names (hand H2g:
/// `index-intrinsics-mirakhorlo`; `common::variant`).
fn definition() -> Result<ArmDefinition, Box<dyn Error>> {
    common::variant::arm_definition()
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

/// Hand H2d: 22, the thumb's CMC having gained its axial rotation.
#[test]
fn the_digits_add_22_coordinates_and_keep_the_hand_segment() -> TestResult {
    let base = definition()?;
    let before = Arm::assemble(base.clone(), Tendon::Rigid)?;
    let with = base.clone().with_hand()?;
    let arm = Arm::assemble(with.clone(), Tendon::Rigid)?;
    assert_eq!(arm.coordinates.len(), before.coordinates.len() + 22);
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
    // The abduction is carried by the link before the axial rotation
    // (hand H2d).
    let mc = with
        .bodies
        .iter()
        .find(|b| b.name == "thumb_cmc_abducted")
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

/// A coordinate, its curve and fitted range, and Table 1 (mean, SEM).
type Curve = (&'static str, [f64; 3], [f64; 2], f64, f64);

/// FPL's curves at the thumb's MCP and IP (franko2011 Table 2) and its
/// Table 1 means (mean, SEM).
const FPL_CURVES: [Curve; 2] = [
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
        // Hand H2g: each head of the adductor and of FPB against the whole
        // muscle's (smutz1998 did not part them).
        ("adductor_pollicis_oblique", 32.0, 10.56, -18.8, 15.42),
        ("adductor_pollicis_transverse", 32.0, 10.56, -18.8, 15.42),
        ("opponens_pollicis", 12.9, 3.87, 4.8, 4.99),
        ("abductor_pollicis_brevis", 3.93, 3.10, 16.5, 6.93),
        ("flexor_pollicis_brevis_superficial", 13.5, 7.56, 10.5, 6.83),
        ("flexor_pollicis_brevis_deep", 13.5, 7.56, 10.5, 6.83),
    ] {
        // Hand H2h (the lead's decision): like for like with smutz1998, the
        // model's levers about its own crisco2015 axes projected onto
        // Smutz's orthogonal description ([`smutz_projection`]), at the
        // CMC's zero with the MCP and IP straight, where the levers are
        // laid (`tools/research/h2h/h2h_cmc_levers.py`). Before, the lever
        // about each Crisco axis was compared with Smutz's of the same name,
        // which was measured about another line.
        let projected = smutz_projection(&arm, muscle)?;
        println!(
            "{muscle} at the CMC's zero: about smutz1998's axes flexion {:.2} mm (smutz1998 {flexion} ± {flexion_sd}), abduction {:.2} mm ({abduction} ± {abduction_sd}); about the model's crisco2015 axes flexion {:+.2}, abduction {:+.2}, axial rotation {:+.2} mm",
            projected.flexion, projected.abduction, projected.crisco[0], projected.crisco[1], projected.crisco[2]
        );
        assert!((projected.flexion - flexion).abs() <= 2.0 * flexion_sd);
        assert!((projected.abduction - abduction).abs() <= 2.0 * abduction_sd);
        // Hand H2g: and with smutz1998's signs (R28a's 14 of 14 for the
        // measured lines).
        assert!(
            projected.flexion * flexion > 0.0 && projected.abduction * abduction > 0.0,
            "{muscle}'s signs"
        );
    }
    Ok(())
}

/// The thumb muscles laid on `mirakhorlo2016data`'s measured lines (hand
/// H2g): their force across the CMC is taken from their own origin on the
/// hand (`MEASURED_LINE` in `tools/research/h2h/h2h_cmc_levers.py`).
const MEASURED_LINE: [&str; 7] = [
    "flexor_pollicis_longus",
    "adductor_pollicis_oblique",
    "adductor_pollicis_transverse",
    "opponens_pollicis",
    "abductor_pollicis_brevis",
    "flexor_pollicis_brevis_superficial",
    "flexor_pollicis_brevis_deep",
];

/// A thumb muscle's CMC levers about smutz1998's description and about the
/// model's own axes ([`smutz_projection`]), mm.
struct SmutzProjection {
    flexion: f64,
    abduction: f64,
    /// About the model's CMC flexion, abduction and axial rotation.
    crisco: [f64; 3],
}

/// Hand H2h: a thumb muscle's CMC levers as smutz1998 measured them, from
/// the built model. At the CMC's zero with the MCP and IP straight, the
/// muscle's levers about the model's three CMC axes (by excursion) and the
/// line it crosses the CMC on (its path's points either side of the axial
/// rotation; for the [`MEASURED_LINE`] muscles, since hand H2j, from its
/// metacarpal point to its own origin) give its moment per newton about
/// the CMC's centre `c`, `m`:
/// each lever is `u · (m + (c − p) × F)` for an axis through `p` along `u`,
/// with `F` the line's direction towards the muscle. Smutz's levers are
/// then `m` along his flexion axis (the MCP's flexion axis made square to
/// the metacarpal's long axis; valerocuevas2003's description) and his
/// abduction axis (square to both). `c` is, since hand H2l, the midpoint of
/// the common perpendicular of the model's flexion and abduction axes: the
/// point nearest both measured axes, at the joint between the trapezium and
/// the metacarpal that crisco2015 puts them in (derived, as in
/// `tools/research/h2h/h2h_cmc_levers.py`, which laid the levers by the
/// inverse of this). Until hand H2l it was that point moved onto the
/// metacarpal's long axis (hand H2h's judgement), 9.6 mm from the flexion
/// axis once the ray sat on the trapezium (hand H2k).
fn smutz_projection(arm: &Arm, muscle: &str) -> Result<SmutzProjection, Box<dyn Error>> {
    let mut q = arm.reference_pose();
    for name in [
        "thumb_cmc_flexion",
        "thumb_cmc_abduction",
        "thumb_cmc_rotation",
        "thumb_mcp_flexion",
        "thumb_mcp_abduction",
        "thumb_ip_flexion",
    ] {
        q[arm.coordinate(name).ok_or("no coordinate")?] = 0.0;
    }
    let kinematics = arm.model.skeleton().kinematics(&q)?;
    let hand = arm.definition.hand.as_ref().ok_or("no hand")?;
    let carried = |body: &str, at: Vector3<f64>| -> Result<Vector3<f64>, Box<dyn Error>> {
        Ok(arm.carried(arm.body(body).ok_or("no body")?, &at, &kinematics)?)
    };
    // A joint's axis line, carried with the body it is fixed in (its
    // parent; each of these is its body's first joint).
    let axis =
        |child: &str, coordinate: &str| -> Result<(Vector3<f64>, Vector3<f64>), Box<dyn Error>> {
            let body = hand
                .bodies
                .iter()
                .find(|b| b.name == child)
                .ok_or("no body")?;
            let joint = body
                .joints
                .iter()
                .find(|j| j.coordinate == coordinate)
                .ok_or("no joint")?;
            let parent = body.parent.as_deref().ok_or("no parent")?;
            let centre = vec3(&body.joint_centre);
            let p = carried(parent, centre)?;
            let tip = carried(parent, centre + vec3(&joint.axis))?;
            Ok((p, (tip - p).normalize()))
        };
    let (p_fe, u_fe) = axis("thumb_cmc", "thumb_cmc_flexion")?;
    let (p_aa, u_aa) = axis("thumb_cmc_abducted", "thumb_cmc_abduction")?;
    let (p_rot, e_l) = axis("thumb_metacarpal", "thumb_cmc_rotation")?;
    let (_, u_mcp) = axis("thumb_proximal", "thumb_mcp_flexion")?;
    let mut e_f = (u_mcp - e_l * e_l.dot(&u_mcp)).normalize();
    if e_f.dot(&u_fe) < 0.0 {
        e_f = -e_f;
    }
    let mut e_a = e_l.cross(&e_f).normalize();
    if e_a.dot(&u_aa) < 0.0 {
        e_a = -e_a;
    }
    // The common perpendicular's midpoint.
    let w = p_fe - p_aa;
    let (b, d, e) = (u_fe.dot(&u_aa), u_fe.dot(&w), u_aa.dot(&w));
    let den = 1.0 - b * b;
    let (s, t) = ((b * e - d) / den, (e - b * d) / den);
    let c = ((p_fe + u_fe * s) + (p_aa + u_aa * t)) / 2.0;
    // The line across the axial rotation.
    let points = hand
        .muscles
        .iter()
        .find(|m| m.muscle.name == muscle)
        .map(|m| m.muscle.points.clone())
        .or_else(|| {
            hand.tendons
                .iter()
                .find(|t| t.name == muscle)
                .map(|t| t.points.clone())
        })
        .ok_or("no path")?;
    let k = points
        .windows(2)
        .position(|pair| {
            pair[0].body == "thumb_cmc_abducted" && pair[1].body != "thumb_cmc_abducted"
        })
        .ok_or("no line across the axial rotation")?;
    let distal = carried(&points[k + 1].body, vec3(&points[k + 1].at))?;
    // Hand H2j (the lead's decision): for the muscles laid on measured
    // lines the force runs from the metacarpal point to the muscle's own
    // origin on the hand (the path's first point), its anatomical line in
    // the model's hand, as the transform that laid the levers takes it. The
    // segment across the axial rotation starts at the donor's origin seen
    // from the donor's metacarpal, 51-79° round the long axis from that
    // origin (hand-h2i.md section 3).
    let proximal = if MEASURED_LINE.contains(&muscle) {
        let origin = points.first().ok_or("an empty path")?;
        carried(&origin.body, vec3(&origin.at))?
    } else {
        carried(&points[k].body, vec3(&points[k].at))?
    };
    let force = (proximal - distal).normalize();
    let mut crisco = [0.0; 3];
    for (lever, name) in crisco.iter_mut().zip([
        "thumb_cmc_flexion",
        "thumb_cmc_abduction",
        "thumb_cmc_rotation",
    ]) {
        *lever = excursion(arm, muscle, name, &q)?;
    }
    let axes = [(p_fe, u_fe), (p_aa, u_aa), (p_rot, e_l)];
    let rows = DMatrix::from_fn(3, 3, |i, j| axes[i].1[j]);
    let rhs = DVector::from_iterator(
        3,
        axes.iter()
            .zip(crisco)
            .map(|((p, u), r)| r - u.dot(&(c - p).cross(&force))),
    );
    let m = rows
        .lu()
        .solve(&rhs)
        .ok_or("the CMC's axes are not independent")?;
    let m = Vector3::new(m[0], m[1], m[2]);
    Ok(SmutzProjection {
        flexion: e_f.dot(&m) * 1e3,
        abduction: e_a.dot(&m) * 1e3,
        crisco: crisco.map(|r| r * 1e3),
    })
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
/// towards the middle finger (judgement on the paper's frame; the paper
/// fixes its frame to the distal phalanx, and its lateral force is the key
/// pinch's, the radial). Like for like (hand H2c): the subjects' wrists
/// were in full extension and neutral deviation (valerocuevas1998,
/// Methods), so the model's is at the end of its measured extension range
/// (`moromizato2016`, 79°) and undeviated; before, the arm's reference
/// pose (the wrist straight).
#[test]
fn the_index_fingertips_largest_forces_lie_within_the_measured_spread() -> TestResult {
    let arm = hand_arm()?;
    let wrist = arm.coordinate("wrist_flexion").ok_or("no wrist")?;
    let extended = arm.coordinates[wrist].range[0].to_degrees();
    let q = posed(
        &arm,
        &[
            ("index_mcp_flexion", 45.0),
            ("index_mcp_deviation", 0.0),
            ("index_pip_flexion", 45.0),
            ("index_dip_flexion", 10.0),
            ("wrist_flexion", extended),
            ("wrist_deviation", 0.0),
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
        .map(|m| common::lp::capacity(&arm, m, &q))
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
        let (force, pattern) = common::lp::largest(&rows, &(-goal), &upper).ok_or("no solution")?;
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

/// Hand H2d, like for like with a measured sideways strength: the index
/// finger's maximal voluntary abduction (`sars2018`, full, CC BY; 51 adults,
/// 25 women, 19-77 y, no effect of age: right hand men 43.0 (11.2) N, women
/// 32.0 (6.6) N), measured by a C-shaped wedge over the PIP joint with the
/// index straight, the thumb taped to the other fingers and the forearm
/// midway between pronation and supination. The model: the index straight
/// (MCP, PIP and DIP at 0°, the knuckle undeviated), the wrist at the
/// reference, the force square to the proximal phalanx at the PIP's centre,
/// in the sense that deviates the knuckle radially; the finger's muscles
/// balance the four finger coordinates, each at most its capacity (as
/// T-F2). Compared with the two sexes' pooled norm (equal weights: the
/// mixture's mean and SD), within 1 SD. It sets T-F2's lateral (radial)
/// force against a measured abduction strength, independently of the
/// knuckle's deviation axis and of the collateral ligaments: the lever is
/// the proximal phalanx alone. Hand H2e adds tracy2015 as a second,
/// independent test; since then the first dorsal interosseous's capacity is
/// its in vivo cross-section's (`nishikawa2024`), fitted to neither. Hand
/// H2g (the lead's like-for-like rule): the target is the pooled sample of
/// the protocols that hold the hand fixed as the model does, tracy2015 and
/// `cho2026himdna`; sars2018's unfixed hand-held transducer is printed as a
/// reference.
#[test]
fn the_index_abducts_with_its_measured_strength() -> TestResult {
    let arm = hand_arm()?;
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
    // The largest radial force at the PIP's centre, square to the proximal
    // phalanx, with the knuckle deviated `deviation` degrees radially.
    let largest = |deviation: f64| -> Result<(f64, f64, Vec<f64>), Box<dyn Error>> {
        let q = posed(
            &arm,
            &[
                ("index_mcp_flexion", 0.0),
                ("index_mcp_deviation", deviation),
                ("index_pip_flexion", 0.0),
                ("index_dip_flexion", 0.0),
            ],
        )?;
        let rows = DMatrix::from_fn(coordinates.len(), muscles.len(), |i, j| {
            arm_about(&arm, muscles[j], coordinates[i], &q).unwrap_or(f64::NAN)
        });
        if !rows.iter().all(|v| v.is_finite()) {
            return Err("a moment arm failed".into());
        }
        let upper = muscles
            .iter()
            .map(|m| common::lp::capacity(&arm, m, &q))
            .collect::<Result<Vec<_>, _>>()?;
        // The PIP's centre and the direction it moves as the knuckle
        // deviates radially, square to the proximal phalanx.
        let skeleton = arm.model.skeleton();
        let kinematics = skeleton.kinematics(&q)?;
        let middle = arm.body("index_middle").ok_or("no body")?;
        let proximal = arm.body("index_proximal").ok_or("no body")?;
        let pip = *kinematics.origin(middle.link)?;
        let mcp = *kinematics.origin(proximal.link)?;
        let along = (pip - mcp).normalize();
        let index = arm
            .coordinate("index_mcp_deviation")
            .ok_or("no deviation")?;
        let mut moved = q.clone();
        moved[index] += 1e-6;
        let moved_pip = *skeleton.kinematics(&moved)?.origin(middle.link)?;
        let radial = {
            let v = moved_pip - pip;
            (v - along * along.dot(&v)).normalize()
        };
        // Radial is away from the middle finger's knuckle.
        let middle_mcp = *kinematics.origin(arm.body("middle_proximal").ok_or("no body")?.link)?;
        if radial.dot(&(mcp - middle_mcp)) <= 0.0 {
            return Err("the knuckle's positive deviation is not radial".into());
        }
        // The finger pushes the wedge radially; the wedge pushes back.
        let external = generalised(&arm, "index_proximal", &pip, &(-radial), &q)?;
        let goal = DVector::from_iterator(
            coordinates.len(),
            coordinates
                .iter()
                .map(|c| external[arm.coordinate(c).unwrap_or(0)]),
        );
        let (force, pattern) = common::lp::largest(&rows, &(-goal), &upper).ok_or("no solution")?;
        Ok((force, (pip - mcp).norm(), pattern))
    };
    let pattern_of = |pattern: &[f64]| {
        muscles
            .iter()
            .zip(pattern)
            .filter(|(_, f)| **f > 0.5)
            .map(|(m, f)| format!("{m} {f:.0} N"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    // Hand H2g (the lead's like-for-like rule; hand-h2g.md section 5): the
    // model holds the hand fixed and balances only the index's own muscles,
    // the force square to the finger at the PIP. Two protocols match that:
    // - tracy2015 (Study 1: 27 young adults, 12 M and 15 F, 22.7 y; the
    //   non-dominant index strapped to an orthosis and load cell at 5° of
    //   abduction, fingers 3-5 immobilised, the thumb behind a rigid stop,
    //   the force perpendicular to the index in line with the PIP): 41.0
    //   (12.7) N;
    // - cho2026himdna (48 adults, 20-39 y; the palm on a plate, the dorsum
    //   strapped to it, the PIP between two plates on a uniaxial load cell;
    //   start angle not stated, taken straight): men (21) 23.4 (6.4), women
    //   (27) 15.3 (3.8) N.
    // They are pooled into one target (subject-weighted mean, the pooled
    // sample's SD), and the model's value is weighted the same way over
    // the two postures. sars2018 (51 adults, 19-77 y; no fixation, the
    // subject holding the hand-held transducer, the thumb taped to fingers
    // 3-5, the elbow at about 135°: right men 43.0 (11.2), women 32.0 (6.6)
    // N) is kept as a printed reference: its hand is not held, so the
    // reaction runs through the subject's own grip.
    let pooled = pooled_groups(&[(27.0, 41.0, 12.7), (21.0, 23.4, 6.4), (27.0, 15.3, 3.8)]);
    let (straight, lever, pattern) = largest(0.0)?;
    let (abducted, _, abducted_pattern) = largest(5.0)?;
    let model = (27.0 * abducted + 48.0 * straight) / 75.0;
    let (mean, sd) = pooled;
    let sars = pooled_groups(&[(26.0, 43.0, 11.2), (25.0, 32.0, 6.6)]);
    println!(
        "index abduction at the PIP: straight {straight:.1} N, 5° abducted {abducted:.1} N; weighted as the protocols' subjects {model:.1} N ({:+.2} SD of the pooled tracy2015 and cho2026himdna, {mean:.1} ({sd:.1}) N, n 75); {:.3} N·m about the knuckle over its {:.1} mm proximal phalanx when straight; reference only: sars2018 {:.1} ({:.1}) N, n 51 ({:+.2} SD); straight: {}; abducted: {}",
        (model - mean) / sd,
        straight * lever,
        lever * 1e3,
        sars.0,
        sars.1,
        (straight - sars.0) / sars.1,
        pattern_of(&pattern),
        pattern_of(&abducted_pattern)
    );
    assert!(
        (model - mean).abs() <= sd,
        "index abduction: {model:.1} N against the pooled {mean:.1} ({sd:.1}) N"
    );
    Ok(())
}

/// The pooled sample of groups `(n, mean, SD)`: the subject-weighted mean
/// and the SD of all subjects together (within and between groups).
fn pooled_groups(groups: &[(f64, f64, f64)]) -> (f64, f64) {
    let n: f64 = groups.iter().map(|g| g.0).sum();
    let mean = groups.iter().map(|g| g.0 * g.1).sum::<f64>() / n;
    let squares: f64 = groups
        .iter()
        .map(|(k, m, s)| (k - 1.0) * s * s + k * (m - mean).powi(2))
        .sum();
    (mean, (squares / (n - 1.0)).sqrt())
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
            let passive = p
                .passive_force_length
                .value(fibre / p.optimal_fiber_length)
                .0
                * p.max_isometric_force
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

/// Hand H2b, step 4: sheath friction at the finger pulleys in the
/// dynamics. The hand's held pulleys carry R18g's coefficients (synovial
/// sheath or pulley 0.03, `moriya2010`, `amadio2013`; paratenon 0.1), which
/// the model's evaluation in motion uses when tendon friction is on
/// (`TendonFriction::in_motion`, `Model::with_sheath_friction`). In a full
/// fist (MCP 85°, PIP 95°, DIP 80°), FDP's moment arm at the DIP shortening
/// is the frictionless one times `exp(−μ θ)` and lengthening times
/// `exp(+μ θ)`, θ the turn of its path from the forearm to the distal
/// phalanx, so their ratio is `exp(2 μ θ)`; R22c section 3.2 computed 15 per
/// cent over the finger's own 270° at μ 0.03 (`exp(μ θ) − 1`). Printed:
/// the wrist's and the finger's shares of the turn.
#[test]
fn sheath_friction_at_the_finger_pulleys_follows_the_capstan() -> TestResult {
    use biomech_arm::tendon_friction::TendonFriction;
    let arm = hand_arm()?;
    let q = posed(
        &arm,
        &[
            ("index_mcp_flexion", 85.0),
            ("index_mcp_deviation", 0.0),
            ("index_pip_flexion", 95.0),
            ("index_dip_flexion", 80.0),
        ],
    )?;
    let muscle = "flexor_digitorum_profundus_index";
    let dip = arm.coordinate("index_dip_flexion").ok_or("no DIP")?;
    let plain = arm_about(&arm, muscle, "index_dip_flexion", &q)?;
    let friction = TendonFriction::on();
    let shortening = friction.moment_arms(&arm, muscle, &q, 1.0)?[dip];
    let lengthening = friction.moment_arms(&arm, muscle, &q, -1.0)?[dip];
    let coefficients = friction.coefficients(&arm, muscle)?;
    println!(
        "FDP at the DIP in a fist: frictionless {:.2} mm, shortening {:.2} mm ({:+.1} per cent), lengthening {:.2} mm ({:+.1} per cent); Σ μ θ {:.3} over its surfaces' coefficients {:?} (R22c: 15 per cent over the finger's own 270° at 0.03)",
        plain * 1e3,
        shortening * 1e3,
        100.0 * (shortening / plain - 1.0),
        lengthening * 1e3,
        100.0 * (lengthening / plain - 1.0),
        (lengthening / shortening).ln() / 2.0,
        coefficients
    );
    assert!(shortening < plain && plain < lengthening);
    // The capstan: the two directions multiply the frictionless arm by
    // inverse factors.
    assert!(((shortening / plain) * (lengthening / plain) - 1.0).abs() < 1e-9);
    Ok(())
}

/// Hand H2e, the thumb CMC's senses checked against crisco2015 (full, 44
/// adults in vivo, CT): its helical axes are elevated from the trapezial
/// articular plane, the FE axis 21 (13)° proximally and the AA axis 25 (14)°
/// distally, so that the metacarpal turns internally (pronates) with flexion
/// and with abduction, about 16° over 45° of FE and 18° over 42° of AA
/// (sin 21° = 0.358, sin 25° = 0.423 per unit). With the axes laid in the
/// trapezial frame the right way round (halilaj2013's and the ISB's:
/// flexion about the axis along the trapezium's ridge), the model's FE and
/// AA carry that rotation themselves at the CMC's zero, each within the
/// rotation its axis's elevation gives one SD either side.
#[test]
fn the_thumb_cmc_turns_internally_with_flexion_and_abduction_as_measured() -> TestResult {
    let arm = hand_arm()?;
    let zero = posed(
        &arm,
        &[
            ("thumb_cmc_flexion", 0.0),
            ("thumb_cmc_abduction", 0.0),
            ("thumb_cmc_rotation", 0.0),
        ],
    )?;
    let skeleton = arm.model.skeleton();
    let metacarpal = arm.body("thumb_metacarpal").ok_or("no metacarpal")?.link;
    let at_zero = skeleton.kinematics(&zero)?;
    // The axial rotation's axis, internal rotation positive.
    let internal = skeleton
        .joint_axis(&at_zero, metacarpal)?
        .ok_or("the metacarpal has no joint")?;
    let mut misses = Vec::new();
    for (coordinate, elevation, sd) in [
        ("thumb_cmc_flexion", 21.0_f64, 13.0_f64),
        ("thumb_cmc_abduction", 25.0, 14.0),
    ] {
        let c = arm.coordinate(coordinate).ok_or("no coordinate")?;
        let h = 1e-4;
        let mut moved = zero.clone();
        moved[c] += h;
        let turned = skeleton.kinematics(&moved)?.rotation(metacarpal)?
            * at_zero.rotation(metacarpal)?.transpose();
        let turn = nalgebra::Rotation3::from_matrix_unchecked(turned).scaled_axis() / h;
        let per_unit = turn.dot(&internal);
        let (low, high) = (
            (elevation - sd).to_radians().sin(),
            (elevation + sd).to_radians().sin(),
        );
        println!(
            "{coordinate}: {per_unit:.3} of internal rotation per unit at the CMC's zero (crisco2015: sin {elevation}° = {:.3}; {low:.3}-{high:.3} for the elevation's SD)",
            elevation.to_radians().sin()
        );
        if !(low..=high).contains(&per_unit) {
            misses.push(format!("{coordinate} carries {per_unit:.3}"));
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("; "));
    Ok(())
}

/// Hand H2g (R28a section 1.2; the lead's decision): every thenar head and
/// FPL turns the first metacarpal internally (pronates it) about its long
/// axis, with the lever its measured line gives. `mirakhorlo2016data` (one
/// fresh-frozen right arm, F 87 y, Optotrak; derived, n 1): the line from
/// the centroid of the printed origins to that of the printed insertions
/// (FPL: its two via points either side of the CMC), about the first
/// metacarpal's base-to-head axis, internal rotation positive. The model
/// lays the same line across its axial rotation at the CMC's zero
/// (`MeasuredLineSpec` in the builder), on bones of its own length. Each
/// lever lies within the spread over the donor's printed origin–insertion
/// pairs (R28a), and at least within 1 mm (judgement: one donor, attachment
/// footprints several millimetres across, `havelkova2020data`) of the
/// centroid line's value.
#[test]
fn the_thenar_muscles_and_fpl_pronate_the_first_metacarpal_as_measured() -> TestResult {
    let arm = hand_arm()?;
    let zero = posed(
        &arm,
        &[
            ("thumb_cmc_flexion", 0.0),
            ("thumb_cmc_abduction", 0.0),
            ("thumb_cmc_rotation", 0.0),
        ],
    )?;
    let atlas_posture = arm.reference_pose();
    let mut misses = Vec::new();
    // (muscle, the centroid line's lever, the pairs' spread), mm.
    for (muscle, measured, low, high) in [
        ("opponens_pollicis", 5.58, 4.2_f64, 6.5_f64),
        ("abductor_pollicis_brevis", 6.59, 4.7, 8.6),
        ("flexor_pollicis_brevis_superficial", 11.10, 11.10, 11.10),
        ("flexor_pollicis_brevis_deep", 7.98, 7.98, 7.98),
        ("adductor_pollicis_oblique", 3.41, 2.7, 4.1),
        ("adductor_pollicis_transverse", 5.52, 4.1, 6.8),
        ("flexor_pollicis_longus", 3.01, 3.01, 3.01),
    ] {
        let model = excursion(&arm, muscle, "thumb_cmc_rotation", &zero)? * 1e3;
        let atlas = excursion(&arm, muscle, "thumb_cmc_rotation", &atlas_posture)? * 1e3;
        let (low, high) = (low.min(measured - 1.0), high.max(measured + 1.0));
        println!(
            "{muscle}: axial lever {model:+.2} mm at the CMC's zero, {atlas:+.2} mm in the atlas posture (mirakhorlo2016data {measured:+.2}; tested {low:+.2} to {high:+.2})"
        );
        if !(low..=high).contains(&model) {
            misses.push(format!("{muscle} {model:+.2} mm"));
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("; "));
    Ok(())
}
