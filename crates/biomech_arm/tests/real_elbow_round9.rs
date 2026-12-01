//! Joint round 9 on the seated elbow: like-for-like radial-share tests
//! (`docs/plans/accurate-arm-baseline/reports/r21d-radial-share.md`) and the
//! forearm's axial load paths ([`biomech_arm::forearm_paths`]).
//!
//! - **T4k**, a copy of `kahmann2023`'s rig: both forearm bones potted
//!   together and every freedom held except the humerus's approach along
//!   its shaft; full extension, 60° pronation; 100-1,000 N. The share is read
//!   as the pressure film reads force: the sum of pressure × area over the
//!   points above the film's threshold, in each joint.
//! - **T4h**, a hand-loaded rig after `smithson2021` (100 N at the wrist,
//!   0-90°, 45° supination, neutral, 45° pronation; varus-valgus held at
//!   its unloaded rest), with T2 and T6 re-judged in it (both are
//!   `smithson2021`'s film measurements in this rig), and the alignment
//!   dependence of `markolf1998`, `shepard2001jbjs` and `markolf2000`.
//! - The membrane's gap test after `shepard2001jor`.
//!
//! The long tests are ignored; run them with
//! `cargo test --release -p biomech_arm --test real_elbow_round9 -- --ignored --nocapture`.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::joint::contact::ContactPair;
use biomech::joint::statics::StaticsError;
use biomech::joint::SkeletonState;
use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::elbow_seating::ATLAS_SEATED_ELBOW_JSON;
use biomech_arm::forearm_paths::{wrist_loads, ForearmPaths, WRIST_ULNAR_FRACTION};
use biomech_arm::real_elbow::{
    BodyForce, ElbowDefinition, ElbowError, ElbowOptions, ElbowState, Loads, OverlapCheck,
    RealElbow, RelaxedMuscles, PIVOT_BODY,
};
use biomech_arm::ATLAS_ARM_JSON;
use common::validity::validity;
use common::TestResult;
use nalgebra::{DVector, Vector3};

const HELD: [&str; 5] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "wrist_flexion",
    "wrist_deviation",
];

/// The film's threshold (joint round 7, `real_elbow_round3.rs`): 3 of 255
/// counts of Tekscan 4041's 2,000 psi, 162 kPa. `kahmann2023` used sensor
/// 5040, whose rated pressure was not found (Tekscan's page gives none), so
/// the same threshold is taken and the ends of the sensitivity adjustment
/// (1/7 and 3 times) are printed beside it.
const FILM_THRESHOLD: f64 = 3.0 / 255.0 * 2000.0 * 6894.757;

/// `kahmann2023` (full): 57.2 ± 18.2 % through the radial column at
/// 1,000 N, 8 elbows; one elbow (the atlas man) is judged against ±1 SD.
const KAHMANN_BAND: [f64; 2] = [57.2 - 18.2, 57.2 + 18.2];

/// `smithson2021` (full): 57.8 %, SE 4.6 over 8 limbs, so SD 13.0 (R21d,
/// computed there); ±1 SD for one elbow.
const SMITHSON_BAND: [f64; 2] = [57.8 - 13.0, 57.8 + 13.0];

/// The forearm's paths a test variant is built with.
#[derive(Clone, Copy)]
struct Variant {
    name: &'static str,
    paths: ForearmPaths,
    /// The prescribed wrist split for a forearm without the slide.
    wrist: Option<f64>,
}

const OFF: ForearmPaths = ForearmPaths::OFF;

fn variants() -> Vec<Variant> {
    let slide = ForearmPaths { slide: true, ..OFF };
    let both = ForearmPaths {
        membrane: true,
        ..slide
    };
    let mut all = vec![
        Variant {
            name: "rigid forearm (default to round 11)",
            paths: OFF,
            wrist: None,
        },
        Variant {
            name: "rigid + wrist split 6 %",
            paths: OFF,
            wrist: Some(WRIST_ULNAR_FRACTION),
        },
        Variant {
            name: "slide",
            paths: slide,
            wrist: None,
        },
        Variant {
            name: "slide + membrane",
            paths: both,
            wrist: None,
        },
        Variant {
            name: "measured (round 10)",
            paths: ForearmPaths::MEASURED,
            wrist: None,
        },
        Variant {
            name: "restrained, ring whole (round 11)",
            paths: ForearmPaths::RESTRAINED_JR11,
            wrist: None,
        },
        Variant {
            name: "restrained (round 12)",
            paths: ForearmPaths::RESTRAINED,
            wrist: None,
        },
        Variant {
            name: "pivoted on the distal radio-ulnar joint (round 13)",
            paths: ForearmPaths::PIVOTED,
            wrist: None,
        },
        Variant {
            name: "pivoted, the distal joint lax (round 14)",
            paths: ForearmPaths::PIVOTED_LAX,
            wrist: None,
        },
        Variant {
            name: "pivoted, lax, with the distal joint's contact (round 17, default)",
            paths: ForearmPaths::PIVOTED_CONTACT,
            wrist: None,
        },
    ];
    // `FOREARM_PATHS=…` adds the paths it names as a sixth variant.
    if let Some(asked) = common::forearm_variant::paths() {
        all.push(Variant {
            name: "FOREARM_PATHS",
            paths: asked,
            wrist: None,
        });
    }
    // `FOREARM_VARIANT=<n>` runs one of them only.
    match std::env::var("FOREARM_VARIANT")
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
    {
        Some(n) if n < all.len() => vec![all[n]],
        _ => all,
    }
}

fn seated() -> Result<ElbowDefinition, Box<dyn Error>> {
    let mut definition: ElbowDefinition = serde_json::from_str(ATLAS_SEATED_ELBOW_JSON)?;
    common::elbow_variant::apply(&mut definition);
    Ok(definition)
}

fn model(definition: ElbowDefinition, paths: ForearmPaths) -> Result<RealElbow, Box<dyn Error>> {
    let mut arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    arm.gravity = [0.0; 3];
    let options = ElbowOptions {
        forearm: Some(paths),
        // Joint round 19: the rigs' specimens were stripped of muscle, so the
        // relaxed muscles carry nothing (`RELAXED_MUSCLES` asks otherwise).
        relaxed_muscles: common::relaxed::muscles(RelaxedMuscles::Slack),
        ..ElbowOptions::default()
    };
    Ok(RealElbow::assemble(
        arm.holding(&HELD),
        definition,
        Tendon::Rigid,
        &options,
    )?)
}

fn rotation_index(elbow: &RealElbow) -> Result<usize, Box<dyn Error>> {
    Ok(elbow
        .arm
        .coordinate("forearm_pronation")
        .ok_or("no forearm_pronation")?)
}

fn pose(elbow: &RealElbow, flexion: f64, rotation: f64) -> Result<DVector<f64>, Box<dyn Error>> {
    let mut q = DVector::zeros(elbow.arm.coordinates.len());
    q[elbow.coordinates.flexion] = flexion.to_radians();
    q[rotation_index(elbow)?] = rotation.to_radians();
    Ok(q)
}

fn balance(
    elbow: &RealElbow,
    start: &DVector<f64>,
    free: &[usize],
    loads: &Loads,
) -> Result<Option<DVector<f64>>, Box<dyn Error>> {
    match elbow.settle(start, free, loads) {
        Ok(found) => Ok(Some(found.q)),
        Err(ElbowError::Statics(StaticsError::NotConverged { .. } | StaticsError::Element(_))) => {
            Ok(None)
        }
        Err(error) => Err(error.into()),
    }
}

/// The unloaded rest, reached in flexion steps of at most 15°, every loose
/// coordinate (and the radius's slides) free.
fn rest(elbow: &RealElbow, flexion: f64, rotation: f64) -> Result<DVector<f64>, Box<dyn Error>> {
    let c = elbow.coordinates;
    let mut q = pose(elbow, 0.0, rotation)?;
    let steps = (flexion / 15.0).ceil().max(1.0) as usize;
    for step in 1..=steps {
        q[c.flexion] = (flexion * step as f64 / steps as f64).to_radians();
        q = balance(elbow, &q, &c.free(), &Loads::default())?.ok_or("no rest pose")?;
    }
    Ok(q)
}

/// What a pressure film with `threshold` (Pa) records on `pair`: the force
/// (N, the sum of pressure × area over the points at or above it) and the
/// area (mm²). The pressure is the pair's own, with its cartilage layers.
fn film(
    elbow: &RealElbow,
    pair: &ContactPair,
    q: &DVector<f64>,
    threshold: f64,
) -> Result<(f64, f64), Box<dyn Error>> {
    let k = elbow.arm.model.skeleton().kinematics(q)?;
    let (rotation, origin) = (k.rotation(pair.surface_link)?, k.origin(pair.surface_link)?);
    let (mut force, mut area) = (0.0, 0.0);
    for (index, point) in pair.points.iter().enumerate() {
        if point.area == 0.0 {
            continue;
        }
        let world = k.point(pair.patch_link, &point.position)?;
        let local = rotation.transpose() * (world - origin);
        let depth = -pair.surface.gap(&local).0;
        if depth <= 0.0 {
            continue;
        }
        let pressure = match &pair.layers {
            None => pair.foundation.pressure(depth).0,
            Some(layers) => {
                let thickness = layers.patch[index] + layers.surface.at(&local).0;
                pair.foundation.pressure_at(depth, thickness).0
            }
        };
        if pressure >= threshold {
            force += pressure * point.area;
            area += point.area;
        }
    }
    Ok((force, 1e6 * area))
}

/// The radial share (%) as the film reads it, with the films' areas (mm²),
/// at `threshold`.
fn film_share(
    elbow: &RealElbow,
    q: &DVector<f64>,
    threshold: f64,
) -> Result<(f64, f64, f64), Box<dyn Error>> {
    let (ulnar, ulnar_area) = film(elbow, &elbow.humeroulnar, q, threshold)?;
    let (radial, radial_area) = match &elbow.humeroradial {
        Some(pair) => film(elbow, pair, q, threshold)?,
        None => (0.0, 0.0),
    };
    let total = radial + ulnar;
    let share = if total > 0.0 {
        100.0 * radial / total
    } else {
        f64::NAN
    };
    Ok((share, radial_area, ulnar_area))
}

/// The radial share (%) of the joint forces' components along the
/// forearm's axis (T4's readout).
fn axial_share(
    elbow: &RealElbow,
    q: &DVector<f64>,
    state: &ElbowState,
) -> Result<f64, Box<dyn Error>> {
    let k = elbow.arm.model.skeleton().kinematics(q)?;
    let ulna = elbow
        .arm
        .body(&elbow.definition.ulna)
        .ok_or("no ulna")?
        .link;
    let axis = k.rotation(ulna)? * Vector3::from(elbow.definition.joints[5].axis).normalize();
    let radial = state
        .humeroradial
        .map_or(0.0, |c| c.force_on_surface.dot(&axis));
    let ulnar = state.humeroulnar.force_on_surface.dot(&axis);
    Ok(100.0 * radial / (radial + ulnar))
}

/// The membrane's and the radio-ulnar spring's force along the forearm's
/// axis from the radius to the ulna (N).
fn crossings(
    elbow: &RealElbow,
    q: &DVector<f64>,
    state: &ElbowState,
) -> Result<(f64, f64), Box<dyn Error>> {
    let k = elbow.arm.model.skeleton().kinematics(q)?;
    let ulna = elbow
        .arm
        .body(&elbow.definition.ulna)
        .ok_or("no ulna")?
        .link;
    let axis = k.rotation(ulna)? * Vector3::from(elbow.definition.joints[5].axis).normalize();
    let mut membrane = 0.0;
    for (_, rod) in &state.membrane {
        if let [radial_end, ulnar_end, ..] = rod.points.as_slice() {
            // The rod pulls the radius towards its ulnar end: towards the
            // hand when the radius has ridden up.
            let along = (ulnar_end - radial_end).normalize();
            membrane += -rod.tension * along.dot(&axis);
        }
    }
    // The spring pushes the radius away from the elbow when it has ridden up.
    let tfcc = state.axial.map_or(0.0, |a| -a.force_on_radius);
    Ok((membrane, tfcc))
}

fn mark(pass: bool) -> &'static str {
    if pass {
        "pass"
    } else {
        "FAIL"
    }
}

fn within(value: f64, band: [f64; 2]) -> bool {
    (band[0]..=band[1]).contains(&value)
}

// ---------------------------------------------------------------------------
// The paths' definitions (fast).

#[test]
fn with_every_path_off_the_elbow_is_unchanged_and_each_path_adds_its_part() -> TestResult {
    let off = model(seated()?, OFF)?;
    let plain = RealElbow::assemble(
        {
            let mut arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
            arm.gravity = [0.0; 3];
            arm.holding(&HELD)
        },
        seated()?,
        Tendon::Rigid,
        &ElbowOptions::cadaver(),
    )?;
    // Joint round 12: the seated elbow's default is the restrained forearm,
    // with its axial slide, the band's two rods, three restraints and the
    // annular capture, and the ring net of them. Joint round 13: its play
    // pivots on the distal radio-ulnar joint, two tilts in place of the two
    // slides (the same count of coordinates).
    // Joint round 14: the pivot is lax, two slides more on the ulna. Joint
    // round 17: with the distal radio-ulnar joint's contact (no coordinate).
    assert_eq!(plain.forearm, ForearmPaths::PIVOTED_CONTACT);
    assert_eq!(off.arm.coordinates.len() + 3, plain.arm.coordinates.len());
    assert!(plain.arm.body(PIVOT_BODY).is_some() && off.arm.body(PIVOT_BODY).is_none());
    let tilts = plain.coordinates.radius_slides.ok_or("no play")?;
    let length = plain.coordinates.pivot_length.ok_or("no pivot")?;
    assert!(tilts.iter().all(|i| !plain.coordinates.is_slide(*i)));
    // The pivot lies at the ulnar head, about the radius's length from its head.
    assert!((0.20..0.25).contains(&length), "pivot to head {length} m");
    assert_eq!((plain.membrane.len(), plain.restraints.len()), (2, 4));
    assert!(plain
        .annular
        .as_ref()
        .is_some_and(|ring| ring.signed.is_some()));
    assert!(off
        .annular
        .as_ref()
        .is_some_and(|ring| ring.signed.is_none()));
    assert!(off.axial.is_none() && off.membrane.is_empty());
    assert!(off.coordinates.radius_axial.is_none());
    let slide = model(seated()?, ForearmPaths { slide: true, ..OFF })?;
    assert_eq!(slide.arm.coordinates.len(), off.arm.coordinates.len() + 1);
    let index = slide.coordinates.radius_axial.ok_or("no axial slide")?;
    assert!(slide.coordinates.free().contains(&index));
    assert!(slide.coordinates.is_slide(index));
    let both = model(
        seated()?,
        ForearmPaths {
            slide: true,
            membrane: true,
            ..OFF
        },
    )?;
    assert_eq!(both.membrane.len(), 2);
    // In neutral rotation with the radius at its seat the rods are just
    // slack-to-taut; riding 2 mm up stretches them.
    let mut q = pose(&both, 0.0, 0.0)?;
    let state = both.state(&q)?;
    for (_, rod) in &state.membrane {
        assert!(rod.tension.abs() < 1e-9);
    }
    q[index] = 2e-3;
    let state = both.state(&q)?;
    for (_, rod) in &state.membrane {
        assert!(rod.tension > 5.0, "{}", rod.tension);
    }
    let axial = state.axial.ok_or("no spring")?;
    assert!((axial.force_on_radius + 23.5).abs() < 0.5);
    // Joint round 10's seat follows pronation: the rest rises by the slope
    // times the angle, and the spring's moment about the rotation is minus
    // its energy's derivative (checked by central differences).
    let measured = model(seated()?, ForearmPaths::MEASURED)?;
    let index = measured.coordinates.radius_axial.ok_or("no axial slide")?;
    let turn = rotation_index(&measured)?;
    let mut q = pose(&measured, 0.0, 30.0)?;
    q[index] = 1e-3;
    let at = |q: &DVector<f64>| -> Result<_, Box<dyn Error>> {
        measured.state(q)?.axial.ok_or_else(|| "no spring".into())
    };
    let here = at(&q)?;
    let rise = biomech_arm::forearm_paths::SEAT_PRONATION_SLOPE * 30f64.to_radians();
    assert!(
        (here.rest - rise).abs() < 1e-12,
        "{} against {rise}",
        here.rest
    );
    let h = 1e-5;
    let (mut ahead, mut behind) = (q.clone(), q.clone());
    ahead[turn] += h;
    behind[turn] -= h;
    let slope = (at(&ahead)?.energy - at(&behind)?.energy) / (2.0 * h);
    assert!(
        (here.moment_on_radius + slope).abs() < 1e-6 * (1.0 + slope.abs()),
        "{} against {}",
        here.moment_on_radius,
        -slope
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// T4k: Kahmann's rig.

/// The definition with the elbow's three slides turned so that the first
/// runs along the humerus's shaft (from the trochlea's axis point towards
/// the shoulder's centre): the same freedoms, so that the approach along the
/// shaft can be freed alone.
fn along_shaft(mut definition: ElbowDefinition, shoulder: Vector3<f64>) -> ElbowDefinition {
    let shaft = (shoulder - Vector3::from(definition.humeroulnar.axis_point)).normalize();
    let old = Vector3::from(definition.joints[1].axis);
    let second = (old - shaft * old.dot(&shaft)).normalize();
    let third = shaft.cross(&second);
    let axes = [shaft, second, third];
    for (joint, axis) in definition.joints.iter_mut().take(3).zip(axes) {
        joint.axis = [axis.x, axis.y, axis.z];
    }
    definition
}

fn shoulder_centre() -> Result<Vector3<f64>, Box<dyn Error>> {
    let arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let humerus = arm
        .bodies
        .iter()
        .find(|b| b.name == "humerus")
        .ok_or("no humerus")?;
    Ok(Vector3::from(humerus.joint_centre))
}

struct KahmannReading {
    film: f64,
    axial: f64,
    radial_area: f64,
    ulnar_area: f64,
    approach_mm: f64,
    /// Where the unloaded radius rests on its axial slide (mm), if it has one.
    seat_mm: Option<f64>,
    /// T1's bearing: degrees from the dish's middle (rim at its half-angle).
    bearing_deg: f64,
    /// Peak pressure (MPa) and deepest overlap (share of the combined
    /// thickness at that point; joint round J23, J22 divided by the pair's
    /// mean) radiocapitellar and ulnotrochlear (joint round J22: where each
    /// contact works on its pressure law).
    peaks: [(f64, f64); 2],
    /// Every contact's overlap against its law's bound (joint round J23).
    checks: Vec<OverlapCheck>,
    /// The balanced pose.
    q: DVector<f64>,
}

/// T1's bearing (as `real_elbow_round3.rs`): the angle at the dish's sphere
/// centre between the dish's axis and the overlap-weighted centre of the
/// points in contact (or the point of least gap), in degrees.
fn bearing(elbow: &RealElbow, q: &DVector<f64>) -> Result<f64, Box<dyn Error>> {
    use biomech::joint::contact::ArticularSurface;
    let pair = elbow.humeroradial.as_ref().ok_or("no radial head")?;
    let dish = elbow
        .definition
        .humeroradial
        .dish
        .as_ref()
        .ok_or("the seated elbow has a dish")?;
    let ArticularSurface::Sphere { centre, radius } = &pair.surface else {
        return Err("the capitellum is a ball".into());
    };
    let k = elbow.arm.model.skeleton().kinematics(q)?;
    let ball = k.point(pair.surface_link, centre)?;
    let body = elbow
        .arm
        .body(&elbow.definition.radius)
        .ok_or("no radius")?;
    let dish_centre = k.point(
        pair.patch_link,
        &(Vector3::from(dish.centre) - body.reference_origin),
    )?;
    let dish_axis = k.rotation(pair.patch_link)? * Vector3::from(dish.axis).normalize();
    let (mut weighted, mut weight) = (Vector3::zeros(), 0.0);
    let (mut least, mut nearest) = (f64::INFINITY, Vector3::zeros());
    for point in &pair.points {
        let world = k.point(pair.patch_link, &point.position)?;
        let gap = (world - ball).norm() - radius;
        if gap < least {
            least = gap;
            nearest = world;
        }
        if gap < 0.0 {
            weighted += world * (-gap * point.area);
            weight += -gap * point.area;
        }
    }
    let at = if weight > 0.0 {
        weighted / weight
    } else {
        nearest
    };
    Ok((at - dish_centre).angle(&dish_axis).to_degrees())
}

/// Each load (N) and its reading, `None` where no balance was found.
type Readings = Vec<(f64, Option<KahmannReading>)>;

/// Kahmann's rig at `rotation` (degrees of pronation), full extension:
/// loads from 100 to 1,000 N in 100 N steps; the reading at each.
fn kahmann(variant: &Variant, rotation: f64) -> Result<Readings, Box<dyn Error>> {
    Ok(kahmann_rig(variant, rotation)?.1)
}

/// [`kahmann`], with the rig's elbow.
fn kahmann_rig(variant: &Variant, rotation: f64) -> Result<(RealElbow, Readings), Box<dyn Error>> {
    let elbow = model(along_shaft(seated()?, shoulder_centre()?), variant.paths)?;
    let at_rest = rest(&elbow, 0.0, rotation)?;
    let c = elbow.coordinates;
    let shaft = Vector3::from(elbow.definition.joints[0].axis);
    let mut q = at_rest.clone();
    let mut out = Vec::new();
    for step in 1..=10 {
        let force = 100.0 * step as f64;
        // The humerus pushed onto the potted forearm: the ulna pushed
        // along the shaft towards the shoulder, the only freedom left.
        let loads = Loads {
            body_forces: vec![BodyForce {
                body: elbow.definition.ulna.clone(),
                at: Vector3::from(elbow.definition.humeroulnar.axis_point),
                force: shaft * force,
                follows: false,
            }],
            ..Loads::default()
        };
        match balance(&elbow, &q, &[c.slides[0]], &loads)? {
            Some(found) => {
                q = found;
                let state = elbow.state(&q)?;
                let (film, radial_area, ulnar_area) = film_share(&elbow, &q, FILM_THRESHOLD)?;
                out.push((
                    force,
                    Some(KahmannReading {
                        film,
                        axial: axial_share(&elbow, &q, &state)?,
                        radial_area,
                        ulnar_area,
                        approach_mm: 1e3 * (q[c.slides[0]] - at_rest[c.slides[0]]),
                        seat_mm: c.radius_axial.map(|i| 1e3 * at_rest[i]),
                        bearing_deg: bearing(&elbow, &q)?,
                        peaks: [
                            state.humeroradial.map_or((0.0, 0.0), |contact| {
                                (1e-6 * contact.peak_pressure, contact.peak_overlap_share)
                            }),
                            (
                                1e-6 * state.humeroulnar.peak_pressure,
                                state.humeroulnar.peak_overlap_share,
                            ),
                        ],
                        checks: elbow.overlap_checks(&state),
                        q: q.clone(),
                    }),
                ));
            }
            None => out.push((force, None)),
        }
    }
    Ok((elbow, out))
}

/// The elbow's radial-share acceptance test (joint round 10): T4k, a copy
/// of the one rig the model can reproduce like for like (R21d). Not ignored:
/// the whole test takes about a second in an optimised build.
#[test]
fn t4k_radial_share_in_kahmanns_potted_rig() -> TestResult {
    // kahmann2023 (full): radius and ulna cut 7 cm distal and potted
    // together, fixed in all six freedoms; the humerus pushed along its
    // shaft at 0.6 mm/min, 10 -> 1,000 N in 100 N steps; full extension, 60°
    // pronation; Tekscan film in both joints. 57.2 ± 18.2 % via the radial
    // column at 1,000 N (FE 51.7 ± 15.7 %); contact area 395.4 mm² at
    // 1,000 N; contact incomplete below about 400 N. Judged: the film share
    // at 1,000 N in 60° pronation, against ±1 SD (39.0-75.4 %), for the
    // model's default. Printed: neutral rotation, the axial readout, the
    // other variants. Joint round J23: the judged share counts only if every
    // contact stays within its pressure law's validity bound at every step
    // of the judged rotation (a share read past the bound is a fault pass).
    let mut passed = true;
    for variant in variants() {
        for rotation in [60.0, 0.0] {
            let mut valid_so_far = true;
            for (force, reading) in kahmann(&variant, rotation)? {
                match reading {
                    Some(r) => {
                        let judged = force == 1000.0 && rotation == 60.0;
                        // Joint round J23: the share counts only if every
                        // contact stayed within its law's bound at every
                        // step of the judged rotation up to this load.
                        let (valid, past) = validity(&r.checks);
                        if rotation == 60.0 {
                            valid_so_far &= valid;
                        }
                        let ok = within(r.film, KAHMANN_BAND) && valid_so_far;
                        let verdict = if judged {
                            format!(" {}", mark(ok))
                        } else {
                            String::new()
                        };
                        println!(
                            "T4k {} pron {rotation:+3.0}° {force:5.0} N: radial share by film {:.1} % ({:.1}-{:.1}){verdict}, by axial component {:.1} %; film areas radiocapitellar {:.0} + ulnotrochlear {:.0} = {:.0} mm² (395 at 1,000 N); approach {:.3} mm; radius rests {} on its slide; T1 bearing {:.1}° (≤ 20) {}; peak pressure radiocapitellar {:.2} MPa at {:.1} % overlap, ulnotrochlear {:.2} MPa at {:.1} %; {past}",
                            variant.name,
                            r.film,
                            KAHMANN_BAND[0],
                            KAHMANN_BAND[1],
                            r.axial,
                            r.radial_area,
                            r.ulnar_area,
                            r.radial_area + r.ulnar_area,
                            r.approach_mm,
                            r.seat_mm.map_or("-".into(), |s| format!("{s:+.3} mm")),
                            r.bearing_deg,
                            mark(r.bearing_deg <= 20.0),
                            r.peaks[0].0,
                            100.0 * r.peaks[0].1,
                            r.peaks[1].0,
                            100.0 * r.peaks[1].1
                        );
                        // Judged: the model's default (joint round 13, the
                        // pivoted forearm), joint round 12's restrained one,
                        // the rigid forearm before it and joint round 10's
                        // measured paths.
                        let judged_variant = (variant.paths == OFF
                            || variant.paths == ForearmPaths::MEASURED
                            || variant.paths == ForearmPaths::RESTRAINED
                            || variant.paths == ForearmPaths::PIVOTED
                            || variant.paths == ForearmPaths::PIVOTED_LAX
                            || variant.paths == ForearmPaths::PIVOTED_CONTACT)
                            && variant.wrist.is_none();
                        if judged && judged_variant {
                            passed &= ok;
                        }
                    }
                    None => {
                        println!(
                            "T4k {} pron {rotation:+3.0}° {force:5.0} N: no balance FAIL",
                            variant.name
                        );
                        passed = false;
                    }
                }
            }
        }
    }
    assert!(passed);
    Ok(())
}

/// The radiocapitellar contact ring by ring over the dish (joint round
/// J23): for each ring of the dish's patch (its polar angle about the dish's
/// sphere centre), the points in contact, their area (mm²), the deepest
/// overlap share `d/h`, the largest pressure (MPa) and the least gap (mm);
/// then the deepest point's ring, its offset from the dish's middle (mm,
/// anterior and lateral in the seated frame) and its two layers.
fn radiocapitellar_map(elbow: &RealElbow, q: &DVector<f64>) -> Result<String, Box<dyn Error>> {
    let pair = elbow.humeroradial.as_ref().ok_or("no radial head")?;
    let definition = &elbow.definition.humeroradial;
    let [rings, per_ring] = definition.dish_grid;
    let k = elbow.arm.model.skeleton().kinematics(q)?;
    let (rotation, origin) = (k.rotation(pair.surface_link)?, k.origin(pair.surface_link)?);
    let middle = {
        let dish = definition
            .dish
            .as_ref()
            .ok_or("the seated elbow has a dish")?;
        let body = elbow
            .arm
            .body(&elbow.definition.radius)
            .ok_or("no radius")?;
        let axis = Vector3::from(dish.axis).normalize();
        k.point(
            pair.patch_link,
            &(Vector3::from(dish.centre) + axis * dish.radius - body.reference_origin),
        )?
    };
    let mut text = String::new();
    let mut deepest = (0.0, 0, Vector3::zeros(), 0.0, 0.0);
    for ring in 0..rings {
        let polar = (ring as f64 + 0.5) / rings as f64 * definition.dish_half_angle.to_degrees();
        let (mut n, mut area, mut share, mut peak) = (0, 0.0, 0.0_f64, 0.0_f64);
        let mut least = f64::INFINITY;
        for index in ring * per_ring..(ring + 1) * per_ring {
            let point = &pair.points[index];
            let world = k.point(pair.patch_link, &point.position)?;
            let local = rotation.transpose() * (world - origin);
            let depth = -pair.surface.gap(&local).0;
            least = least.min(-depth);
            if depth <= 0.0 {
                continue;
            }
            let (dish_layer, ball_layer) = match &pair.layers {
                Some(layers) => (layers.patch[index], layers.surface.at(&local).0),
                None => (
                    0.5 * pair.foundation.thickness,
                    0.5 * pair.foundation.thickness,
                ),
            };
            let thickness = dish_layer + ball_layer;
            let pressure = pair.foundation.pressure_at(depth, thickness).0;
            n += 1;
            area += point.area;
            share = share.max(depth / thickness);
            peak = peak.max(pressure);
            if depth / thickness > deepest.0 {
                deepest = (
                    depth / thickness,
                    ring,
                    world - middle,
                    dish_layer,
                    ball_layer,
                );
            }
        }
        text += &format!(
            "\n    ring {ring} at {polar:4.1}°: {n:2} of {per_ring} in contact, {:5.1} mm², deepest {:5.1} %, peak {:5.2} MPa, least gap {:+.3} mm",
            1e6 * area,
            100.0 * share,
            1e-6 * peak,
            1e3 * least
        );
    }
    text += &format!(
        "\n    deepest {:.1} % in ring {} (rim at {:.1}°), {:+.2} mm anterior, {:+.2} mm lateral of the dish's middle; dish layer {:.2} mm, capitellum layer {:.2} mm",
        100.0 * deepest.0,
        deepest.1,
        definition.dish_half_angle.to_degrees(),
        1e3 * deepest.2.x,
        1e3 * deepest.2.z,
        1e3 * deepest.3,
        1e3 * deepest.4
    );
    Ok(text)
}

#[test]
#[ignore = "diagnostic: run with --ignored --nocapture; logged in reports/joints-j23.md"]
fn radiocapitellar_contact_map_in_kahmanns_rig() -> TestResult {
    // Joint round J23: where on the dish the radial head bears in T4k, ring
    // by ring, at rest and at 100, 400 and 1,000 N, for the model's default
    // forearm at 60° pronation (judged) and neutral rotation. Printed only.
    // `MAP_ROTATIONS=a,b,…` (degrees of pronation) asks for other rotations.
    let variant = Variant {
        name: "default",
        paths: ForearmPaths::PIVOTED_CONTACT,
        wrist: None,
    };
    let rotations: Vec<f64> = std::env::var("MAP_ROTATIONS")
        .unwrap_or_else(|_| "60,0".into())
        .split(',')
        .filter_map(|r| r.trim().parse().ok())
        .collect();
    for rotation in rotations {
        let (elbow, readings) = kahmann_rig(&variant, rotation)?;
        let at_rest = rest(&elbow, 0.0, rotation)?;
        println!(
            "map pron {rotation:+3.0}° at rest:{}",
            radiocapitellar_map(&elbow, &at_rest)?
        );
        for (force, reading) in readings {
            if let (true, Some(r)) = ([100.0, 400.0, 1000.0].contains(&force), reading) {
                println!(
                    "map pron {rotation:+3.0}° {force:5.0} N (film share {:.1} %, film area radiocapitellar {:.0} mm²):{}",
                    r.film,
                    r.radial_area,
                    radiocapitellar_map(&elbow, &r.q)?
                );
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round9.md"]
fn t4k_seat_height_sensitivity_and_t1_bearing() -> TestResult {
    // Printed only: how the radial head's seat height (the radius's rest
    // along the axis, with the slide on and then held, as the pots hold
    // it) moves T4k at 1,000 N in 60° pronation; and T1's bearing (≤ 20° from
    // the dish's middle) in Kahmann's rig, the one T1 condition that rig
    // shares (full extension; T1's 90° has no potted-rig counterpart).
    for seat in [-0.5e-3, -0.25e-3, 0.0, 0.25e-3, 0.5e-3] {
        let variant = Variant {
            name: "slide + membrane, seat",
            paths: ForearmPaths {
                slide: true,
                membrane: true,
                seat_height: seat,
                ..OFF
            },
            wrist: None,
        };
        let readings = kahmann(&variant, 60.0)?;
        if let Some((_, Some(r))) = readings.last() {
            println!(
                "T4k seat {:+.2} mm: 1,000 N film share {:.1} % ({:.1}-{:.1}) {}; axial {:.1} %; areas {:.0} / {:.0} mm²",
                1e3 * seat,
                r.film,
                KAHMANN_BAND[0],
                KAHMANN_BAND[1],
                mark(within(r.film, KAHMANN_BAND)),
                r.axial,
                r.radial_area,
                r.ulnar_area
            );
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// T4h: the hand-loaded rig.

/// The radiocapitellar gap at the dish's nearest point (m).
fn radial_gap(elbow: &RealElbow, q: &DVector<f64>) -> Result<f64, Box<dyn Error>> {
    let pair = elbow.humeroradial.as_ref().ok_or("no radial head")?;
    let skeleton = elbow.arm.model.skeleton();
    let kinematics = skeleton.kinematics(q)?;
    let state = SkeletonState {
        skeleton,
        q,
        kinematics: &kinematics,
        motion: None,
    };
    Ok(pair.state(&state)?.smallest_gap)
}

/// The varus turn (radians, negative) from `q` that opens the
/// radiocapitellar gap to `gap` with everything else as in `q`.
fn varus_for_gap(elbow: &RealElbow, q: &DVector<f64>, gap: f64) -> Result<f64, Box<dyn Error>> {
    let v = elbow.coordinates.valgus;
    let at = |turn: f64| -> Result<f64, Box<dyn Error>> {
        let mut p = q.clone();
        p[v] = q[v] + turn;
        radial_gap(elbow, &p)
    };
    let (mut lo, mut hi) = (-0.35, 0.0);
    if at(lo)? < gap {
        return Err("no varus within 20° opens the gap".into());
    }
    for _ in 0..50 {
        let mid = 0.5 * (lo + hi);
        if at(mid)? > gap {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(0.5 * (lo + hi))
}

struct HandReading {
    film: f64,
    axial: f64,
    radial_area: f64,
    ulnar_area: f64,
    membrane: f64,
    tfcc: f64,
    valgus_deg: f64,
    /// Every contact's overlap against its law's bound (joint round J23).
    checks: Vec<OverlapCheck>,
    /// The radiocapitellar and ulnotrochlear contact forces (N), and the
    /// radiocapitellar force's angle to the forearm's axis (degrees; joint
    /// round J26's trace).
    forces: [f64; 3],
}

/// Alignment of the hand-loaded rig.
#[derive(Clone, Copy, PartialEq)]
enum Alignment {
    /// Varus-valgus held at its unloaded rest.
    Held,
    /// Free: the forearm turns until the collateral ligaments hold it.
    Free,
    /// Set in varus so that the radiocapitellar gap is 2 mm, and held.
    Varus,
}

fn hand_loaded(
    elbow: &RealElbow,
    variant: &Variant,
    flexion: f64,
    rotation: f64,
    alignment: Alignment,
    force: f64,
) -> Result<Option<HandReading>, Box<dyn Error>> {
    let loads = wrist_loads(elbow, force, variant.wrist)?;
    hand_loaded_by(elbow, variant, flexion, rotation, alignment, force, &loads)
}

/// [`hand_loaded`] with the loads given (joint round J26's load-line trace).
fn hand_loaded_by(
    elbow: &RealElbow,
    variant: &Variant,
    flexion: f64,
    rotation: f64,
    alignment: Alignment,
    force: f64,
    loads: &Loads,
) -> Result<Option<HandReading>, Box<dyn Error>> {
    let c = elbow.coordinates;
    let mut start = rest(elbow, flexion, rotation)?;
    let valgus_rest = start[c.valgus];
    let mut free = c.slides.to_vec();
    if let Some(slides) = c.radius_slides {
        free.extend(slides);
    }
    // Joint round 14: the lax distal radio-ulnar joint's slides.
    free.extend(c.druj_slides.into_iter().flatten());
    free.extend(c.radius_axial);
    match alignment {
        Alignment::Held => {}
        Alignment::Free => free.push(c.valgus),
        Alignment::Varus => start[c.valgus] += varus_for_gap(elbow, &start, 2e-3)?,
    }
    let Some(q) = balance(elbow, &start, &free, loads)? else {
        return Ok(None);
    };
    let state = elbow.state(&q)?;
    let (film, radial_area, ulnar_area) = film_share(elbow, &q, FILM_THRESHOLD)?;
    let (membrane, tfcc) = crossings(elbow, &q, &state)?;
    Ok(Some(HandReading {
        film,
        axial: axial_share(elbow, &q, &state)?,
        radial_area,
        ulnar_area,
        membrane: 100.0 * membrane / force,
        tfcc: 100.0 * (tfcc / force + variant.wrist.unwrap_or(0.0)),
        valgus_deg: (q[c.valgus] - valgus_rest).to_degrees(),
        checks: elbow.overlap_checks(&state),
        forces: contact_forces(elbow, &q, &state)?,
    }))
}

/// The radiocapitellar and ulnotrochlear contact forces (N) and the
/// radiocapitellar force's angle to the forearm's axis (degrees).
fn contact_forces(
    elbow: &RealElbow,
    q: &DVector<f64>,
    state: &ElbowState,
) -> Result<[f64; 3], Box<dyn Error>> {
    let k = elbow.arm.model.skeleton().kinematics(q)?;
    let ulna = elbow
        .arm
        .body(&elbow.definition.ulna)
        .ok_or("no ulna")?
        .link;
    let axis = k.rotation(ulna)? * Vector3::from(elbow.definition.joints[5].axis).normalize();
    let radial = state
        .humeroradial
        .map_or_else(Vector3::zeros, |c| c.force_on_surface);
    let tilt = if radial.norm() > 0.0 {
        let angle = radial.angle(&axis).to_degrees();
        angle.min(180.0 - angle)
    } else {
        f64::NAN
    };
    Ok([radial.norm(), state.humeroulnar.force_on_surface.norm(), tilt])
}

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round9.md"]
fn t4h_hand_loaded_share_with_t2_and_t6_rejudged() -> TestResult {
    // smithson2021 (full): 100 N to the hand, 0/30/60/90°, 45° supination,
    // neutral and 45° pronation; Tekscan 4041 in both joints. Radial share
    // 57.8 % (SE 4.6, SD 13.0) with no significant effect of flexion or
    // rotation: the mean of the 12 conditions is judged against ±1 SD
    // (44.8-70.8 %). T2 (radiocapitellar film area larger in pronation,
    // 81.6 against 67.5 mm²) and T6 (ulnotrochlear film area 77 ± 33 mm²,
    // band 44-110) are smithson2021's own film readings and are judged here.
    // The rig's varus-valgus restraint is not stated: it is held at the
    // unloaded rest (the alignments are in the next test). Printed beside:
    // the membrane's transfer (pfaeffle2005, abstract: 94 - 75 = 19 % of the
    // load at neutral alignment) and the wrist's ulnar share (palmer1984 as
    // quoted, 18 %; pfaeffle2005, 100 - 94 = 6 %). Judged for every variant;
    // the test fails if the model's default fails.
    let mut default_passed = true;
    for variant in variants() {
        let elbow = model(seated()?, variant.paths)?;
        let mut shares = Vec::new();
        let mut t6 = 0;
        let mut t2 = true;
        let mut cases = 0;
        for flexion in [0.0, 30.0, 60.0, 90.0] {
            let mut areas = Vec::new();
            for rotation in [-45.0, 0.0, 45.0] {
                cases += 1;
                match hand_loaded(&elbow, &variant, flexion, rotation, Alignment::Held, 100.0)? {
                    Some(r) => {
                        let ok6 = within(r.ulnar_area, [44.0, 110.0]);
                        t6 += usize::from(ok6);
                        // Joint round J23: printed, not asserted.
                        let (_, past) = validity(&r.checks);
                        println!(
                            "T4h {} {flexion:3.0}° rot {rotation:+4.0}°: radial share by film {:.1} %, axial {:.1} %; film areas radiocapitellar {:.1} mm², ulnotrochlear {:.1} mm² (T6 44-110) {}; membrane {:.1} % of the load (19), TFCC {:.1} % (6-18); {past}",
                            variant.name,
                            r.film,
                            r.axial,
                            r.radial_area,
                            r.ulnar_area,
                            mark(ok6),
                            r.membrane,
                            r.tfcc
                        );
                        shares.push(r.film);
                        areas.push((rotation, r.radial_area));
                    }
                    None => println!(
                        "T4h {} {flexion:3.0}° rot {rotation:+4.0}°: no balance FAIL",
                        variant.name
                    ),
                }
            }
            let area = |r: f64| areas.iter().find(|(x, _)| *x == r).map(|(_, a)| *a);
            if let (Some(p), Some(s)) = (area(45.0), area(-45.0)) {
                println!(
                    "T2h {} {flexion:3.0}°: radiocapitellar film area pronated {p:.0} against supinated {s:.0} mm² (larger in pronation) {}",
                    variant.name,
                    mark(p > s)
                );
                t2 &= p > s;
            } else {
                t2 = false;
            }
        }
        let mean = shares.iter().sum::<f64>() / shares.len().max(1) as f64;
        let ok = shares.len() == cases && within(mean, SMITHSON_BAND);
        println!(
            "T4h {}: mean radial share by film {mean:.1} % ({:.1}-{:.1}) {}; T6h {t6} of {cases}; T2h {}",
            variant.name,
            SMITHSON_BAND[0],
            SMITHSON_BAND[1],
            mark(ok),
            mark(t2)
        );
        // Joint round 14: the model's default is the pivoted forearm, its
        // distal joint lax; joint round 17: with its contact.
        if variant.paths == ForearmPaths::PIVOTED_CONTACT && variant.wrist.is_none() {
            default_passed &= ok && t2 && t6 == cases;
        }
    }
    assert!(default_passed);
    Ok(())
}

/// Where a load line (through `at`, along `along`, both in world axes) passes
/// the capitellum's centre and the trochlear groove's middle, in mm: each
/// point's offset from the line, along the flexion axis made square to the
/// line (+ lateral) and along the line crossed with that.
fn load_line_offsets(
    elbow: &RealElbow,
    q: &DVector<f64>,
    at: &Vector3<f64>,
    along: &Vector3<f64>,
) -> Result<[f64; 4], Box<dyn Error>> {
    let k = elbow.arm.model.skeleton().kinematics(q)?;
    let humerus = elbow
        .arm
        .body(&elbow.definition.humerus)
        .ok_or("no humerus")?;
    let d = &elbow.definition;
    let centre = elbow
        .arm
        .carried(humerus, &Vector3::from(d.humeroradial.centre), &k)?;
    let axis_point = Vector3::from(d.humeroulnar.axis_point);
    let axis_direction = Vector3::from(d.humeroulnar.axis).normalize();
    let groove = elbow.arm.carried(
        humerus,
        &(axis_point + axis_direction * d.humeroulnar.profile_centre),
        &k,
    )?;
    let flexion = k.rotation(humerus.link)? * axis_direction;
    let line = along.normalize();
    let lateral = (flexion - line * flexion.dot(&line)).normalize();
    let front = line.cross(&lateral);
    let off = |p: &Vector3<f64>| {
        let v = p - at;
        let v = v - line * v.dot(&line);
        [1e3 * v.dot(&lateral), 1e3 * v.dot(&front)]
    };
    let [a, b] = off(&centre);
    let [c, e] = off(&groove);
    Ok([a, b, c, e])
}

#[test]
#[ignore = "diagnostic: run with --ignored --nocapture; logged in reports/joints-j26.md"]
fn t4h_load_line_traced_j26() -> TestResult {
    // Joint round J26: why J25's re-seat raised the hand-loaded radial share
    // (T4h, 64.1 -> 78.8 %). The rig pushes 100 N at the wrist centre along
    // the forearm's rotation axis (`wrist_loads`); smithson2021 (full)
    // loaded the hand with the wrist extended 90° and does not say along
    // which line. Printed for the default forearm: where the rig's load
    // line passes the capitellum's centre and the trochlear groove at the
    // unloaded rest, and the shares again with the load along the forearm's
    // long axis instead (the wrist centre towards the elbow centre; a
    // sensitivity, not a measured line).
    let variant = variants()
        .into_iter()
        .find(|v| v.paths == ForearmPaths::PIVOTED_CONTACT && v.wrist.is_none())
        .ok_or("no default forearm")?;
    let elbow = model(seated()?, variant.paths)?;
    let landmark = |name: &str| -> Result<(String, Vector3<f64>), Box<dyn Error>> {
        let m = elbow
            .arm
            .definition
            .landmarks
            .iter()
            .find(|m| m.name == name)
            .ok_or("no landmark")?;
        Ok((m.body.clone(), Vector3::from(m.at)))
    };
    let (wrist_body, wrist) = landmark("wrist_centre")?;
    let (_, elbow_centre) = landmark("elbow_centre")?;
    let axis = Vector3::from(elbow.definition.joints[5].axis).normalize();
    let long = (elbow_centre - wrist).normalize();
    let long = if long.dot(&axis) < 0.0 { -long } else { long };
    println!(
        "J26 load line: the forearm's long axis lies {:.2}° from its rotation axis",
        long.angle(&axis).to_degrees()
    );
    // The rig's line moved parallel to itself along the flexion axis (made
    // square to the line, + lateral), to read the share's sensitivity to
    // where the line passes the joint.
    let flexion = Vector3::from(elbow.definition.humeroulnar.axis).normalize();
    let lateral = (flexion - axis * flexion.dot(&axis)).normalize();
    for (label, direction, shift) in [
        ("rotation axis (the rig)", axis, 0.0),
        ("long axis", long, 0.0),
        ("rotation axis, moved 4 mm medially", axis, -4.0),
        ("rotation axis, moved 2 mm medially", axis, -2.0),
        ("rotation axis, moved 2 mm laterally", axis, 2.0),
    ] {
        let at = wrist + lateral * (shift * 1e-3);
        let loads = Loads {
            body_forces: vec![BodyForce {
                body: wrist_body.clone(),
                at,
                force: direction * 100.0,
                follows: true,
            }],
            ..Loads::default()
        };
        let (mut shares, mut t6) = (Vec::new(), 0);
        for flexion in [0.0, 30.0, 60.0, 90.0] {
            for rotation in [-45.0, 0.0, 45.0] {
                let q = rest(&elbow, flexion, rotation)?;
                let k = elbow.arm.model.skeleton().kinematics(&q)?;
                let hand = elbow.arm.body(&wrist_body).ok_or("no hand")?;
                let point = elbow.arm.carried(hand, &at, &k)?;
                let along = k.rotation(hand.link)? * direction;
                let [cl, ca, gl, ga] = load_line_offsets(&elbow, &q, &point, &along)?;
                match hand_loaded_by(
                    &elbow,
                    &variant,
                    flexion,
                    rotation,
                    Alignment::Held,
                    100.0,
                    &loads,
                )? {
                    Some(r) => {
                        t6 += usize::from(within(r.ulnar_area, [44.0, 110.0]));
                        let (_, past) = validity(&r.checks);
                        println!(
                            "J26 load line, {label}, {flexion:3.0}° rot {rotation:+4.0}°: capitellum's centre {cl:+.2} mm lateral, {ca:+.2} mm across; groove {gl:+.2} / {ga:+.2} mm; radial share by film {:.1} %; areas {:.1} / {:.1} mm²; membrane {:.1} %, TFCC {:.1} %; contact forces radiocapitellar {:.1} N at {:.1}° to the forearm axis, ulnotrochlear {:.1} N; {past}",
                            r.film, r.radial_area, r.ulnar_area, r.membrane, r.tfcc, r.forces[0], r.forces[2], r.forces[1]
                        );
                        shares.push(r.film);
                    }
                    None => println!(
                        "J26 load line, {label}, {flexion:3.0}° rot {rotation:+4.0}°: no balance"
                    ),
                }
            }
        }
        println!(
            "J26 load line, {label}: mean radial share by film {:.1} % over {} conditions (44.8-70.8); T6h {t6} of 12",
            shares.iter().sum::<f64>() / shares.len().max(1) as f64,
            shares.len()
        );
    }
    Ok(())
}

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round9.md"]
fn t4h_alignment_dependence_against_markolf_and_shepard() -> TestResult {
    // markolf1998, shepard2001jbjs, markolf2000 (abstracts): wrist-loaded,
    // alignment set. Varus with a 2 mm radiocapitellar gap: 7.0 %, 20.9 %,
    // 27 % through the proximal radius; valgus: 88.2, 88.9, 93 %;
    // pfaeffle2005 (abstract) neutral alignment 75 ± 2 %. At 90° flexion
    // (shepard2001jbjs's posture), neutral rotation, 134 N. Cohort means
    // from abstracts: printed with the span of the means, not asserted.
    // Joint round J23: asserted for the model's default, every contact
    // within its pressure law's validity bound in each alignment (a share
    // read past it would be a fault pass).
    let mut default_valid = true;
    for variant in variants() {
        let elbow = model(seated()?, variant.paths)?;
        let default = variant.paths == ForearmPaths::PIVOTED_CONTACT && variant.wrist.is_none();
        for (alignment, label, span) in [
            (Alignment::Varus, "varus, 2 mm gap", [7.0, 27.0]),
            (Alignment::Held, "held at rest", [75.0 - 2.0, 75.0 + 2.0]),
            (Alignment::Free, "free (valgus)", [88.2, 93.0]),
        ] {
            match hand_loaded(&elbow, &variant, 90.0, 0.0, alignment, 134.0)? {
                Some(r) => {
                    let (valid, past) = validity(&r.checks);
                    if default {
                        default_valid &= valid;
                    }
                    println!(
                        "Markolf {} {label}: proximal-radius share by axial component {:.1} % ({:.1}-{:.1}) {}, by film {:.1} %; valgus turned {:+.2}°; membrane {:.1} %, TFCC {:.1} %; {past}",
                        variant.name,
                        r.axial,
                        span[0],
                        span[1],
                        mark(within(r.axial, span)),
                        r.film,
                        r.valgus_deg,
                        r.membrane,
                        r.tfcc
                    );
                }
                None => println!("Markolf {} {label}: no balance FAIL", variant.name),
            }
        }
    }
    assert!(
        default_valid,
        "a contact was pressed past its pressure law's validity bound in the default forearm"
    );
    Ok(())
}

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round9.md"]
fn membrane_gap_test_against_shepard() -> TestResult {
    // shepard2001jor (abstract): varus with a 2 mm radiocapitellar gap at
    // 90°, load at the wrist: the gap closes at 89 N intact, 71 N after
    // partial and 25 N after total section of the membrane. markolf2000
    // (abstract): the radius rides 1.1 mm up before the head meets the
    // capitellum, at 89 N. The ulna is held in the varus pose; the radius
    // slides; the load is raised in 1 N steps until the radial head bears
    // (contact force above 1 N). The cut case is the input of the
    // radio-ulnar spring (forearm_paths::RESIDUAL_STIFFNESS); the intact
    // case checks the membrane's law. Printed only.
    for (label, membrane, target) in [("intact", true, 89.0), ("membrane cut", false, 25.0)] {
        let elbow = model(
            seated()?,
            ForearmPaths {
                slide: true,
                membrane,
                ..OFF
            },
        )?;
        let c = elbow.coordinates;
        let axial = c.radius_axial.ok_or("no slide")?;
        let mut q = rest(&elbow, 90.0, 0.0)?;
        q[c.valgus] += varus_for_gap(&elbow, &q, 2e-3)?;
        let seat = q[axial];
        let mut free = vec![axial];
        if let Some(slides) = c.radius_slides {
            free.extend(slides);
        }
        // Joint round 14: the lax distal radio-ulnar joint's slides.
        free.extend(c.druj_slides.into_iter().flatten());
        let mut closed = None;
        for step in 1..=200 {
            let force = step as f64;
            let loads = wrist_loads(&elbow, force, None)?;
            let Some(found) = balance(&elbow, &q, &free, &loads)? else {
                println!("Shepard {label}: no balance at {force} N FAIL");
                break;
            };
            q = found;
            let state = elbow.state(&q)?;
            let contact = state
                .humeroradial
                .map_or(0.0, |s| s.force_on_surface.norm());
            if contact > 1.0 {
                closed = Some((force, 1e3 * (q[axial] - seat)));
                break;
            }
        }
        match closed {
            Some((force, travel)) => println!(
                "Shepard {label}: the gap closes at {force:.0} N ({target:.0} measured); the radius rode {travel:.2} mm (markolf2000: 1.1 mm)"
            ),
            None => println!("Shepard {label}: the gap did not close by 200 N ({target:.0} measured) FAIL"),
        }
    }
    Ok(())
}

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round9.md"]
fn membrane_length_through_rotation_against_shiode() -> TestResult {
    // shiode2024 (full): the central band's length changes 1-2 % over the
    // active arc in vivo. The rods' straight-line lengths from 60° supination
    // to 60° pronation, unloaded, the radius at its seat (printed only).
    let elbow = model(
        seated()?,
        ForearmPaths {
            slide: true,
            membrane: true,
            restraints: true,
            ..OFF
        },
    )?;
    // Joint round 11: the distal restraints beside them (shiode2024: the
    // proximal oblique cord 3 %, the distal oblique bundle 4-5 %).
    for rotation in [-60.0, -30.0, 0.0, 30.0, 60.0] {
        let q = pose(&elbow, 90.0, rotation)?;
        let state = elbow.state(&q)?;
        let lengths: Vec<String> = state
            .membrane
            .iter()
            .chain(&state.restraints)
            .map(|(name, rod)| {
                format!(
                    "{name} {:.1} mm ({:+.1} %, {:.1} N)",
                    1e3 * rod.length,
                    100.0 * rod.strain,
                    rod.tension
                )
            })
            .collect();
        println!("Shiode rot {rotation:+3.0}°: {}", lengths.join("; "));
    }
    Ok(())
}

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joints-j27.md"]
fn membrane_transfer_against_pfaeffle_traced_j27() -> TestResult {
    // Joint round J27, a diagnostic (printed only). pfaeffle2005 (abstract):
    // 12 cadaver forearms, the central third dissected to bone, membrane and
    // bone; 136 N to the hand, "neutral forearm rotation and neutral elbow
    // varus-valgus", elbow flexion not given; the distal radius carried
    // 94 ± 3 % and the proximal radius 75 ± 2 %, so the membrane passed
    // 94 - 75 = 19 % (derived). markolf2000 (abstract): shares "unaffected by
    // elbow flexion angle". The model's default forearm in that rig at each
    // flexion, varus-valgus held at the unloaded rest (Pfaeffle's neutral)
    // and, beside it, free (the head pressed into valgus, markolf1998's and
    // shepard2001's "valgus": membrane 4.0-4.4 %): the membrane's and the
    // wrist's shares, the elbow's radial share by axial component (Pfaeffle's
    // proximal radius stands for it), the radius's ride along the axis, each
    // band rod's stretch and tension, and the radiocapitellar gap at rest.
    let variant = Variant {
        name: "default",
        paths: ForearmPaths::PIVOTED_CONTACT,
        wrist: None,
    };
    let elbow = model(seated()?, variant.paths)?;
    let c = elbow.coordinates;
    let axial = c.radius_axial.ok_or("no slide")?;
    let radial = elbow.humeroradial.as_ref().ok_or("no radial pair")?;
    for flexion in [0.0, 30.0, 60.0, 90.0] {
        let at_rest = rest(&elbow, flexion, 0.0)?;
        let gap = least_gap(&elbow, radial, &at_rest)?;
        let ulnar_gap = least_gap(&elbow, &elbow.humeroulnar, &at_rest)?;
        let slides: Vec<String> = c
            .slides
            .iter()
            .map(|&i| format!("{:+.3}", 1e3 * at_rest[i]))
            .collect();
        let radius_slides: Vec<String> = c
            .radius_slides
            .into_iter()
            .flatten()
            .map(|i| format!("{:+.3}", 1e3 * at_rest[i]))
            .collect();
        println!(
            "Pfaeffle J27 {flexion:3.0}° rest: valgus {:+.3}°, humeroulnar slides [{}] mm, radius slides [{}] mm, axial ride {:+.3} mm; least gaps radiocapitellar {:+.3}, ulnotrochlear {:+.3} mm",
            at_rest[c.valgus].to_degrees(),
            slides.join(", "),
            radius_slides.join(", "),
            1e3 * at_rest[axial],
            1e3 * gap,
            1e3 * ulnar_gap
        );
        for (alignment, label) in [(Alignment::Held, "held"), (Alignment::Free, "free")] {
            let loads = wrist_loads(&elbow, 136.0, variant.wrist)?;
            let mut start = at_rest.clone();
            let mut free = c.slides.to_vec();
            if let Some(slides) = c.radius_slides {
                free.extend(slides);
            }
            free.extend(c.druj_slides.into_iter().flatten());
            free.push(axial);
            if alignment == Alignment::Free {
                free.push(c.valgus);
            }
            let Some(q) = balance(&elbow, &start, &free, &loads)? else {
                println!("Pfaeffle J27 {flexion:3.0}° {label}: no balance");
                continue;
            };
            start = q;
            let state = elbow.state(&start)?;
            let (membrane, tfcc) = crossings(&elbow, &start, &state)?;
            let share = axial_share(&elbow, &start, &state)?;
            let rods: Vec<String> = state
                .membrane
                .iter()
                .map(|(name, rod)| {
                    format!(
                        "{name} {:+.2} mm, {:.1} N",
                        1e3 * rod.strain * rod.length / (1.0 + rod.strain),
                        rod.tension
                    )
                })
                .collect();
            println!(
                "Pfaeffle J27 {flexion:3.0}° {label}: membrane {:.1} % (19), wrist's ulnar side {:.1} % (6), so the distal radius {:.1} % (94 ± 3) and the proximal radius {:.1} % (75 ± 2; the distal radius less the membrane); elbow's radial share by axial component {share:.1} %; radius rode {:+.3} mm (rest gap radiocapitellar {:+.3} mm); rods {}; valgus turned {:+.2}°",
                100.0 * membrane / 136.0,
                100.0 * tfcc / 136.0,
                100.0 - 100.0 * tfcc / 136.0,
                100.0 - 100.0 * (tfcc + membrane) / 136.0,
                1e3 * (start[axial] - at_rest[axial]),
                1e3 * gap,
                rods.join("; "),
                (start[c.valgus] - at_rest[c.valgus]).to_degrees()
            );
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Joint round 10: the radial head's seat at rest.

/// The least gap of `pair` at `q` (m; negative where it overlaps).
fn least_gap(
    elbow: &RealElbow,
    pair: &ContactPair,
    q: &DVector<f64>,
) -> Result<f64, Box<dyn Error>> {
    let skeleton = elbow.arm.model.skeleton();
    let kinematics = skeleton.kinematics(q)?;
    let state = SkeletonState {
        skeleton,
        q,
        kinematics: &kinematics,
        motion: None,
    };
    Ok(pair.state(&state)?.smallest_gap)
}

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round10.md"]
fn seat_at_rest_against_multis_ct() -> TestResult {
    // Printed only (joint round 10): the unloaded rest at full extension in
    // each rotation; the least gap of each joint's cartilage surfaces and
    // the bone-to-bone gap (least gap plus the pair's combined cartilage),
    // radiocapitellar minus ulnotrochlear, beside the same difference on
    // MULTIS CT (`tools/research/jr10/ct_seat.py`).
    for variant in variants() {
        let elbow = model(seated()?, variant.paths)?;
        let rc = elbow.humeroradial.as_ref().ok_or("no radial head")?;
        let t_rc = elbow.definition.humeroradial.cartilage.thickness;
        let t_ut = elbow.definition.humeroulnar.cartilage.thickness;
        for rotation in [-45.0, 0.0, 45.0, 60.0] {
            let q = rest(&elbow, 0.0, rotation)?;
            let g_rc = least_gap(&elbow, rc, &q)?;
            let g_ut = least_gap(&elbow, &elbow.humeroulnar, &q)?;
            let slide = elbow.coordinates.radius_axial.map(|i| 1e3 * q[i]);
            println!(
                "Seat {} rot {rotation:+3.0}°: least gap radiocapitellar {:+.3} mm, ulnotrochlear {:+.3} mm; bone gaps {:.2} / {:.2} mm, difference {:+.2} mm; radius on its slide {}",
                variant.name,
                1e3 * g_rc,
                1e3 * g_ut,
                1e3 * (g_rc + t_rc),
                1e3 * (g_ut + t_ut),
                1e3 * ((g_rc + t_rc) - (g_ut + t_ut)),
                slide.map_or("-".into(), |s| format!("{s:+.3} mm"))
            );
        }
    }
    Ok(())
}
