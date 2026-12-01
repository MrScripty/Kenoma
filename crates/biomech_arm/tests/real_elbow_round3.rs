//! Joint round 3 on the seated elbow: R15's tests T1-T6
//! (`docs/plans/accurate-arm-baseline/reports/r15-radial-head-dish.md`
//! section 6.2), for the radial head's dish fitted in neutral rotation, the
//! notch's measured incongruity and the radial head's optional play.
//!
//! The long tests are ignored; run them with
//! `cargo test --release -p biomech_arm --test real_elbow_round3 -- --ignored --nocapture`.
//! Each prints its table, then fails if its band is missed. The radial
//! head's play ([`RadialPlay::r16`], R16's derived ring) is an option, off
//! in the model by default; T2, T4 and T5 run without and with it.
//! `RADIAL_PLAY=none` runs them without it only.
//!
//! Also here (joint round 3, R16 section 3): copies of the two cadaver rigs
//! behind the 90° valgus targets (`roth2021`, `solitro2021`), replacing the
//! posterior-bundle test (b) and C4 of `real_elbow_seating.rs`.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::joint::contact::{ArticularSurface, ContactPair};
use biomech::joint::statics::{StaticSettings, StaticsError};
use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::elbow_incongruity::NotchCell;
use biomech_arm::elbow_seating::ATLAS_SEATED_ELBOW_JSON;
use biomech_arm::radial_play::RadialPlay;
use biomech_arm::real_elbow::{
    BodyForce, ElbowDefinition, ElbowError, ElbowOptions, ElbowState, Loads, OverlapCheck,
    RealElbow, RelaxedMuscles,
};
use biomech_arm::ATLAS_ARM_JSON;
use common::validity::{keep_worst, validity};
use common::TestResult;
use nalgebra::{DVector, Vector3};

/// Every joint but the elbow and the forearm's rotation is held in the
/// atlas pose; the forearm's rotation is set by each test and not balanced.
const HELD: [&str; 5] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "wrist_flexion",
    "wrist_deviation",
];

/// The atlas's supination, the reference pose of `forearm_pronation` (degrees).
const ATLAS_ROTATION: f64 = -77.39;

#[derive(Clone, Default)]
struct Setup {
    congruent: bool,
    radial_head: bool,
    cut: Vec<&'static str>,
    groups: Vec<&'static str>,
    play: Option<RadialPlay>,
}

impl Setup {
    fn seated() -> Self {
        Self {
            radial_head: true,
            ..Self::default()
        }
    }
}

/// The seated elbow, with `ELBOW_VARIANT`'s changes (`common::elbow_variant`;
/// joint round 6 separates the tip cap and the large-strain law with it).
fn seated() -> Result<ElbowDefinition, Box<dyn Error>> {
    let mut definition: ElbowDefinition = serde_json::from_str(ATLAS_SEATED_ELBOW_JSON)?;
    common::elbow_variant::apply(&mut definition);
    Ok(definition)
}

/// The variants of the radial head's play to run: none, R16's ring, joint
/// round 4's (R17's), joint round 16's, joint round 17's, then joint round
/// J24's, the seated default (`RADIAL_PLAY=none` for none only,
/// `RADIAL_PLAY=r17` for R17's only, `RADIAL_PLAY=jr16` for joint round
/// 16's only, `RADIAL_PLAY=jr17` for joint round 17's only,
/// `RADIAL_PLAY=default` or `j24` for the default only). From J24 the seated
/// forearm axis's proximal point is placed by the default's head-centre
/// offset, so only the default's reading of the head's travel is the bone's
/// own; the older plays are sensitivities whose orbit the bone does not
/// follow.
fn plays() -> Vec<Option<RadialPlay>> {
    match std::env::var("RADIAL_PLAY").as_deref() {
        Ok("none") => vec![None],
        Ok("r17") => vec![Some(RadialPlay::r17())],
        Ok("jr16") => vec![Some(RadialPlay::jr16())],
        Ok("jr17") => vec![Some(RadialPlay::jr17())],
        Ok("default" | "j24") => vec![Some(RadialPlay::j24())],
        _ => vec![
            None,
            Some(RadialPlay::r16()),
            Some(RadialPlay::r17()),
            Some(RadialPlay::jr16()),
            Some(RadialPlay::jr17()),
            Some(RadialPlay::j24()),
        ],
    }
}

fn play_name(play: &Option<RadialPlay>) -> &'static str {
    match play {
        None => "rigid",
        Some(p) if *p == RadialPlay::r16() => "play",
        Some(p) if *p == RadialPlay::r17() => "play-r17",
        Some(p) if *p == RadialPlay::jr16() => "play-jr16",
        Some(p) if *p == RadialPlay::jr17() => "play-jr17",
        Some(_) => "play-j24",
    }
}

fn model(setup: &Setup) -> Result<RealElbow, Box<dyn Error>> {
    let mut arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    arm.gravity = [0.0; 3];
    let options = ElbowOptions {
        cut: setup.cut.iter().map(|n| n.to_string()).collect(),
        ligament_groups: setup.groups.iter().map(|g| g.to_string()).collect(),
        radial_head: setup.radial_head,
        congruent_notch: setup.congruent,
        radial_play: setup.play,
        // Without a play asked for, the radius is rigid (joint round 4 put
        // the play in the seated definition).
        rigid_radius: setup.play.is_none(),
        // Joint round 9's forearm paths, `FOREARM_PATHS` (off unset).
        forearm: common::forearm_variant::paths(),
        // Joint round 19: the rigs' specimens were stripped of muscle, so the
        // relaxed muscles carry nothing (`RELAXED_MUSCLES` asks otherwise).
        relaxed_muscles: common::relaxed::muscles(RelaxedMuscles::Slack),
        ..ElbowOptions::default()
    };
    Ok(RealElbow::assemble(
        arm.holding(&HELD),
        seated()?,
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

/// The pose with the elbow at `flexion` and the forearm at `rotation`
/// (degrees), the loose coordinates at zero.
fn pose(elbow: &RealElbow, flexion: f64, rotation: f64) -> Result<DVector<f64>, Box<dyn Error>> {
    let mut q = DVector::zeros(elbow.arm.coordinates.len());
    q[elbow.coordinates.flexion] = flexion.to_radians();
    q[rotation_index(elbow)?] = rotation.to_radians();
    Ok(q)
}

fn apart(error: &ElbowError) -> bool {
    matches!(
        error,
        ElbowError::Statics(StaticsError::NotConverged { .. } | StaticsError::Element(_))
    )
}

fn balance(
    elbow: &RealElbow,
    start: &DVector<f64>,
    free: &[usize],
    loads: &Loads,
) -> Result<Option<DVector<f64>>, Box<dyn Error>> {
    match elbow.settle(start, free, loads) {
        Ok(found) => Ok(Some(found.q)),
        Err(error) if apart(&error) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// The unloaded rest at `flexion` and `rotation`, reached in flexion steps of
/// at most 15° with the loose coordinates (and the radius's play) free.
///
/// Own-mesh stage 5: a step whose search runs out of iterations is taken
/// again in three steps of a third, down to steps of under 1°. On joint
/// round J28's turned ulna the first step, straight to 15° with the forearm
/// at +45°, ended its 400 iterations still 3.8e-9 J out of balance (the
/// tolerance is 1e-9 J), so T2 found "no rest pose"; in steps of 5° or 1°,
/// turned from neutral, or with 4,000 iterations, the same rest is found
/// (`t2_rest_pose_traced_om5`). The search's crawl, not the joint, lost
/// it. A step that settles at once is not split, so every rest the test
/// found before is the same.
fn rest(elbow: &RealElbow, flexion: f64, rotation: f64) -> Result<DVector<f64>, Box<dyn Error>> {
    let mut q = pose(elbow, 0.0, rotation)?;
    let steps = (flexion / 15.0).ceil().max(1.0) as usize;
    let mut from = 0.0;
    for step in 1..=steps {
        let to = flexion * step as f64 / steps as f64;
        q = rest_step(elbow, &q, from, to)?;
        from = to;
    }
    Ok(q)
}

/// One step of [`rest`]: from the rest `q` at `from` degrees of flexion to
/// the rest at `to`, split into thirds while its search runs out of
/// iterations and the step is 1° or more.
fn rest_step(
    elbow: &RealElbow,
    q: &DVector<f64>,
    from: f64,
    to: f64,
) -> Result<DVector<f64>, Box<dyn Error>> {
    let c = elbow.coordinates;
    let mut start = q.clone();
    start[c.flexion] = to.to_radians();
    if let Some(found) = balance(elbow, &start, &c.free(), &Loads::default())? {
        return Ok(found);
    }
    if (to - from).abs() < 1.0 {
        return Err("no rest pose".into());
    }
    let mut q = q.clone();
    for third in 1..=3 {
        let at = from + (to - from) * f64::from(third) / 3.0;
        let before = from + (to - from) * f64::from(third - 1) / 3.0;
        q = rest_step(elbow, &q, before, at)?;
    }
    Ok(q)
}

/// An axial load along the forearm towards the elbow at a point 200 mm
/// distal of the joint on the forearm's axis (as `real_elbow_seating.rs`).
fn axial_loads(elbow: &RealElbow, force: f64) -> Loads {
    let definition = &elbow.definition;
    let axis = Vector3::from(definition.joints[5].axis).normalize();
    let centre = Vector3::from(definition.humeroulnar.axis_point);
    Loads {
        body_forces: vec![BodyForce {
            body: definition.ulna.clone(),
            at: centre - axis * 0.2,
            force: axis * force,
            follows: true,
        }],
        ..Loads::default()
    }
}

/// The slides, the radius's play and, when `valgus`, the varus-valgus turn.
fn axial_free(elbow: &RealElbow, valgus: bool) -> Vec<usize> {
    let c = elbow.coordinates;
    let mut free = c.slides.to_vec();
    if valgus {
        free.push(c.valgus);
    }
    if let Some(slides) = c.radius_slides {
        free.extend(slides);
    }
    // Joint round 14: the lax distal radio-ulnar joint's slides.
    free.extend(c.druj_slides.into_iter().flatten());
    // Joint round 9's axial slide, when FOREARM_PATHS asks for it.
    free.extend(c.radius_axial);
    free
}

fn radial_share(
    elbow: &RealElbow,
    q: &DVector<f64>,
    state: &ElbowState,
) -> Result<f64, Box<dyn Error>> {
    let kinematics = elbow.arm.model.skeleton().kinematics(q)?;
    let ulna = elbow
        .arm
        .body(&elbow.definition.ulna)
        .ok_or("no ulna")?
        .link;
    let axis =
        kinematics.rotation(ulna)? * Vector3::from(elbow.definition.joints[5].axis).normalize();
    let radial = state
        .humeroradial
        .map_or(0.0, |c| c.force_on_surface.dot(&axis));
    let ulnar = state.humeroulnar.force_on_surface.dot(&axis);
    Ok(radial / (radial + ulnar))
}

/// Where the capitellum bears on the dish: the angle (degrees) at the
/// dish's sphere centre between the dish's axis and the bearing point (the
/// overlap-weighted centre of the points in contact, or the point of least
/// gap), and the least gap (mm). The rim is at the dish's half-angle.
fn bearing(elbow: &RealElbow, q: &DVector<f64>) -> Result<(f64, f64), Box<dyn Error>> {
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
    Ok((
        (at - dish_centre).angle(&dish_axis).to_degrees(),
        1e3 * least,
    ))
}

fn mark(pass: bool) -> &'static str {
    if pass {
        "pass"
    } else {
        "FAIL"
    }
}

// ---------------------------------------------------------------------------
// The definition.

#[test]
fn the_seated_notch_is_incongruent_unless_asked_and_the_play_is_off() -> TestResult {
    let definition = seated()?;
    let gap = definition
        .humeroulnar
        .incongruity
        .as_ref()
        .ok_or("the seated notch has its incongruity")?;
    let incongruent = model(&Setup::seated())?;
    let congruent = model(&Setup {
        congruent: true,
        ..Setup::seated()
    })?;
    // The congruent notch is the trochlea's mate; the incongruent one stands
    // off it by the gap at each cell, in the same order.
    let pair = &definition.humeroulnar;
    let cells = gap.cells(
        (pair.notch_along[0], pair.notch_along[1]),
        (pair.notch_angles[0], pair.notch_angles[1]),
        (pair.notch_grid[0], pair.notch_grid[1]),
    );
    assert_eq!(cells.len(), incongruent.humeroulnar.points.len());
    for ((a, b), cell) in congruent
        .humeroulnar
        .points
        .iter()
        .zip(&incongruent.humeroulnar.points)
        .zip(&cells)
    {
        assert!(((b.position - a.position).norm() - gap.gap(cell)).abs() < 1e-12);
    }
    assert!(incongruent.annular.is_none() && incongruent.coordinates.radius_slides.is_none());
    // The play adds two slides and the ring's spring.
    let with_play = model(&Setup {
        play: Some(RadialPlay::r16()),
        ..Setup::seated()
    })?;
    assert!(with_play.annular.is_some() && with_play.coordinates.radius_slides.is_some());
    // Joint round 14: with the seated default's lax distal radio-ulnar
    // joint, its two slides as well.
    let lax = with_play.coordinates.druj_slides.map_or(0, |s| s.len());
    assert_eq!(
        with_play.arm.coordinates.len(),
        incongruent.arm.coordinates.len() + 2 + lax
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// T1 and T2: the dish's bearing.

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round3-radial-head.md"]
fn t1_dish_bearing_at_the_seat() -> TestResult {
    // R15 T1: in the fitting rotation (neutral), unloaded and at 100 N axial,
    // the bearing point within 20° of the dish's middle. The dish's axis is
    // printed against the forearm's (published composite 9.8-12.2°, the
    // atlas expected above it; the neck's is in elbow-seated-report.md).
    let mut passed = true;
    for play in plays() {
        let label = play_name(&play);
        let elbow = model(&Setup {
            play,
            ..Setup::seated()
        })?;
        let definition = &elbow.definition;
        let dish = definition.humeroradial.dish.as_ref().ok_or("no dish")?;
        let forearm = Vector3::from(definition.joints[5].axis).normalize();
        println!(
        "T1 {label} dish axis to the forearm axis {:.1}° (published composite 9.8-12.2°; atlas above it); half-angle (rim) {:.1}°",
        (-Vector3::from(dish.axis)).angle(&forearm).to_degrees(),
        definition.humeroradial.dish_half_angle.to_degrees()
    );
        let reference = elbow.arm.coordinates[elbow.coordinates.flexion]
            .reference
            .to_degrees();
        for flexion in [reference, 90.0] {
            let q = rest(&elbow, flexion, 0.0)?;
            let (angle, gap) = bearing(&elbow, &q)?;
            println!("T1 {label} {flexion:5.1}° neutral, unloaded: bearing {angle:.1}° from the dish's middle (≤ 20°) {}; least gap {gap:+.3} mm", mark(angle <= 20.0));
            passed &= angle <= 20.0;
            match balance(
                &elbow,
                &q,
                &axial_free(&elbow, false),
                &axial_loads(&elbow, 100.0),
            )? {
                Some(loaded) => {
                    let (angle, gap) = bearing(&elbow, &loaded)?;
                    println!("T1 {label} {flexion:5.1}° neutral, 100 N: bearing {angle:.1}° (≤ 20°) {}; least gap {gap:+.3} mm", mark(angle <= 20.0));
                    passed &= angle <= 20.0;
                }
                None => {
                    println!("T1 {label} {flexion:5.1}° neutral, 100 N: no balance FAIL");
                    passed = false;
                }
            }
        }
    }
    assert!(passed);
    Ok(())
}

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round3-radial-head.md"]
fn t2_rotation_sweep_of_the_dish() -> TestResult {
    // R15 T2: at 30° and 90°, 100 N axial, pronation / neutral / supination:
    // bearing point, radiocapitellar area and force. Expected: area larger in
    // pronation (81.6 against 67.5 mm², smithson2021), force not
    // significantly different (hwang2018). The rigid radius is expected to
    // fail (rim loading beyond ±10°).
    let mut passed = true;
    for play in plays() {
        let elbow = model(&Setup {
            play,
            ..Setup::seated()
        })?;
        let label = play_name(&play);
        for flexion in [30.0, 90.0] {
            let mut areas = Vec::new();
            for rotation in [ATLAS_ROTATION, -45.0, 0.0, 45.0] {
                let q = rest(&elbow, flexion, rotation)?;
                let (unloaded, _) = bearing(&elbow, &q)?;
                match balance(
                    &elbow,
                    &q,
                    &axial_free(&elbow, false),
                    &axial_loads(&elbow, 100.0),
                )? {
                    Some(loaded) => {
                        let state = elbow.state(&loaded)?;
                        let (angle, gap) = bearing(&elbow, &loaded)?;
                        let radial = state.humeroradial.ok_or("no radial head")?;
                        let offset = state.annular.map_or(String::new(), |a| {
                            format!("; head displaced {:.2} mm", 1e3 * a.displacement.norm())
                        });
                        println!(
                        "T2 {label} {flexion:3.0}° rotation {rotation:+6.1}°: bearing unloaded {unloaded:.1}°, at 100 N {angle:.1}° (rim {:.1}°) {}; least gap {gap:+.2} mm; radiocapitellar area {:.0} mm², force {:.1} N, peak {:.2} MPa{offset}",
                        elbow.definition.humeroradial.dish_half_angle.to_degrees(),
                        mark(angle <= 20.0),
                        radial.area * 1e6,
                        radial.force_on_surface.norm(),
                        radial.peak_pressure * 1e-6
                    );
                        passed &= angle <= 20.0;
                        areas.push((rotation, radial.area * 1e6));
                    }
                    None => {
                        println!(
                            "T2 {label} {flexion:3.0}° rotation {rotation:+6.1}°: no balance FAIL"
                        );
                        passed = false;
                    }
                }
            }
            let area = |r: f64| areas.iter().find(|(x, _)| *x == r).map(|(_, a)| *a);
            if let (Some(pronated), Some(supinated)) = (area(45.0), area(-45.0)) {
                println!(
                "T2 {label} {flexion:3.0}°: area pronated {pronated:.0} against supinated {supinated:.0} mm² (larger in pronation) {}",
                mark(pronated > supinated)
            );
                passed &= pronated > supinated;
            }
        }
    }
    assert!(passed);
    Ok(())
}

/// The free coordinates of `q`, slides in millimetres and turns in degrees.
fn free_coordinates(elbow: &RealElbow, q: &DVector<f64>) -> String {
    let c = elbow.coordinates;
    c.free()
        .iter()
        .map(|&i| {
            if c.is_slide(i) {
                format!("{:.3}", q[i] * 1e3)
            } else {
                format!("{:.3}", q[i].to_degrees())
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Own-mesh stage 5: how [`rest`]'s path to one unloaded rest ends. The
/// flexion goes from straight to `flexion` in steps of at most
/// `flexion_step` with the forearm at `turn_from` (or at `rotation`), then
/// the forearm turns to `rotation` in steps of at most 5°.
fn reach(
    elbow: &RealElbow,
    flexion: f64,
    rotation: f64,
    flexion_step: f64,
    turn_from: Option<f64>,
    settings: StaticSettings,
) -> Result<String, Box<dyn Error>> {
    let c = elbow.coordinates;
    let turn = rotation_index(elbow)?;
    let start = turn_from.unwrap_or(rotation);
    let mut q = pose(elbow, 0.0, start)?;
    let mut path: Vec<(f64, f64)> = Vec::new();
    let steps = (flexion / flexion_step).ceil().max(1.0) as usize;
    for step in 1..=steps {
        path.push((flexion * step as f64 / steps as f64, start));
    }
    if let Some(from) = turn_from {
        let turns = ((rotation - from).abs() / 5.0).ceil().max(1.0) as usize;
        for step in 1..=turns {
            path.push((
                flexion,
                from + (rotation - from) * step as f64 / turns as f64,
            ));
        }
    }
    for (f, r) in path {
        q[c.flexion] = f.to_radians();
        q[turn] = r.to_radians();
        let mut last = f64::NAN;
        let settled =
            elbow.settle_observed(&q, &c.free(), &Loads::default(), settings, &mut |it| {
                last = it.imbalance;
            });
        match settled {
            Ok(found) => q = found.q,
            Err(error) => {
                return Ok(format!(
                    "lost at {f:.0}°, {r:+.1}° ({error}; last accepted imbalance {last:.2e} J); \
                     the last rest's free coordinates (mm or °) {}",
                    free_coordinates(elbow, &q)
                ));
            }
        }
    }
    let (_, gap) = bearing(elbow, &q)?;
    Ok(format!(
        "rest found; least radiocapitellar gap {gap:+.2} mm; free coordinates (mm or °) {}",
        free_coordinates(elbow, &q)
    ))
}

/// Own-mesh stage 5: where the unloaded rest that [`rest`] looks for is
/// lost. Joint round J28's turned ulna (variant `measured-ulna`) found no
/// rest with J24's play at 30° and +45°. For each play and each rest T2
/// asks for, this reaches the pose five ways and prints how each ends: the
/// test's flexion steps of at most 15°, steps of 5°, steps of 1°, the rest
/// in neutral turned to the rotation in steps of 5°, and the test's own path
/// with ten times the solver's iterations. A path that fails where another
/// finds a rest is the continuation's fault, not the joint's.
#[test]
#[ignore = "diagnostic: run with --ignored --nocapture (own-mesh stage 5)"]
fn t2_rest_pose_traced_om5() -> TestResult {
    let default = StaticSettings::default();
    let longer = StaticSettings {
        max_iterations: 10 * default.max_iterations,
        ..default
    };
    for play in plays() {
        let elbow = model(&Setup {
            play,
            ..Setup::seated()
        })?;
        let label = play_name(&play);
        for flexion in [30.0, 90.0] {
            for rotation in [ATLAS_ROTATION, -45.0, 0.0, 45.0] {
                for (name, step, turn_from, settings) in [
                    ("15° steps", 15.0, None, default),
                    ("5° steps", 5.0, None, default),
                    ("1° steps", 1.0, None, default),
                    ("turned from neutral", 15.0, Some(0.0), default),
                    ("15° steps, 4000 iterations", 15.0, None, longer),
                ] {
                    let outcome = reach(&elbow, flexion, rotation, step, turn_from, settings)?;
                    println!("OM5 {label} {flexion:3.0}° {rotation:+6.1}° {name}: {outcome}");
                }
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// T3: Eckstein's notch test.

/// The humero-ulnar pair restricted to the cells whose arc lies in `range`.
fn sub_pair(
    pair: &ContactPair,
    cells: &[NotchCell],
    keep: &dyn Fn(&NotchCell) -> bool,
) -> ContactPair {
    let mut sub = pair.clone();
    sub.points = pair
        .points
        .iter()
        .zip(cells)
        .filter(|(_, cell)| keep(cell))
        .map(|(point, _)| *point)
        .collect();
    sub
}

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round3-radial-head.md"]
fn t3_notch_incongruity_against_eckstein() -> TestResult {
    // R15 T3 (eckstein1993, eckstein1994, full): 90° flexion, radius
    // removed, soft tissue removed (every ligament cut), load through the
    // notch's centre along its bisector, the ulna's turns held. Bands:
    // contact 5-20 % at 10 N; bicentric at 80 N (nothing in contact between
    // 90° and 120° of the arc); merged at some load between 160 and 1280 N;
    // 55-80 % at 1280 N; centre pressure below a quarter of peak at
    // 160-640 N (merz1997, lead). The congruent notch is printed beside it.
    let mut passed = true;
    for congruent in [false, true] {
        let label = if congruent {
            "congruent "
        } else {
            "incongruent"
        };
        let elbow = model(&Setup {
            congruent,
            radial_head: false,
            cut: vec!["mcl", "lcl"],
            ..Setup::default()
        })?;
        assert!(elbow.ligaments.is_empty());
        let notch = &elbow.definition.humeroulnar;
        let gap = notch.incongruity.as_ref().ok_or("no incongruity")?;
        let cells = gap.cells(
            (notch.notch_along[0], notch.notch_along[1]),
            (notch.notch_angles[0], notch.notch_angles[1]),
            (notch.notch_grid[0], notch.notch_grid[1]),
        );
        let pair = &elbow.humeroulnar;
        let total: f64 = pair.points.iter().map(|p| p.area).sum();
        let centre = sub_pair(pair, &cells, &|c| (90.0..=120.0).contains(&c.arc));
        let middle_line = sub_pair(pair, &cells, &|c| (95.0..=115.0).contains(&c.arc));
        // The bisector: the notch's direction at the middle of its arc, and
        // the trochlea's axis point at the middle of the notch's width.
        let axis = Vector3::from(notch.axis).normalize();
        let zero = Vector3::from(notch.zero_direction).normalize();
        let side = axis.cross(&zero);
        let [first, last] = notch.notch_angles;
        let middle = 0.5 * (first + last);
        let outward = zero * middle.cos() + side * middle.sin();
        let at = Vector3::from(notch.axis_point)
            + axis * (0.5 * (notch.notch_along[0] + notch.notch_along[1]));
        let start = pose(&elbow, 90.0, ATLAS_ROTATION)?;
        let free = elbow.coordinates.slides.to_vec();
        let mut q = start.clone();
        let mut merged_at = None;
        for force in [10.0, 40.0, 80.0, 160.0, 640.0, 1280.0] {
            let loads = Loads {
                body_forces: vec![BodyForce {
                    body: elbow.definition.ulna.clone(),
                    at,
                    force: -outward * force,
                    follows: true,
                }],
                ..Loads::default()
            };
            let Some(found) = balance(&elbow, &q, &free, &loads)? else {
                println!("T3 {label} {force:5.0} N: no balance FAIL");
                passed = false;
                continue;
            };
            q = found;
            let k = elbow.arm.model.skeleton().kinematics(&q)?;
            let state = biomech::joint::SkeletonState {
                skeleton: elbow.arm.model.skeleton(),
                q: &q,
                kinematics: &k,
                motion: None,
            };
            let whole = pair.state(&state)?;
            let central = centre.state(&state)?;
            let merged = middle_line.state(&state)?.area > 0.0;
            if merged && merged_at.is_none() {
                merged_at = Some(force);
            }
            let fraction = 100.0 * whole.area / total;
            let mut verdict = String::new();
            if !congruent {
                let check = |ok: bool, what: &str, verdict: &mut String| {
                    verdict.push_str(&format!(" {what} {}", mark(ok)));
                    ok
                };
                if force == 10.0 {
                    passed &= check((5.0..=20.0).contains(&fraction), "(5-20 %)", &mut verdict);
                }
                if force == 80.0 {
                    passed &= check(
                        central.area == 0.0,
                        "(bicentric: 90-120° free)",
                        &mut verdict,
                    );
                }
                if force == 1280.0 {
                    passed &= check((55.0..=80.0).contains(&fraction), "(55-80 %)", &mut verdict);
                }
                if (160.0..=640.0).contains(&force) {
                    passed &= check(
                        central.peak_pressure < 0.25 * whole.peak_pressure,
                        "(centre < ¼ peak)",
                        &mut verdict,
                    );
                }
            }
            println!(
                "T3 {label} {force:5.0} N: contact {fraction:.1} % of {:.0} mm²; centre (90-120°) area {:.0} mm², pressure {:.2} MPa; peak {:.2} MPa{verdict}",
                total * 1e6,
                central.area * 1e6,
                central.peak_pressure * 1e-6,
                whole.peak_pressure * 1e-6
            );
        }
        if !congruent {
            let ok = merged_at.is_some_and(|f| (160.0..=1280.0).contains(&f));
            println!(
                "T3 {label}: the two contacts merge (95-115° in contact) at {} (between 160 and 1280 N) {}",
                merged_at.map_or("no load tried".into(), |f| format!("{f:.0} N")),
                mark(ok)
            );
            passed &= ok;
        }
    }
    assert!(passed);
    Ok(())
}

// ---------------------------------------------------------------------------
// T4 and T6: the radial share with varus-valgus free, and the ulnar area.

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round3-radial-head.md"]
fn t4_radial_share_with_free_alignment_and_t6_ulnar_area() -> TestResult {
    // R15 T4, re-stated as built (joint round 9, after R21d): varus-valgus
    // free, at 0/30/60/90° and three rotations, 100 N along the forearm put
    // on the ulna on a line through the trochlea's axis point (and 1000 N at
    // 0°). No cadaver rig loaded the elbow this way (R21d section 1: the
    // sources fixed the bones, kahmann2023, or loaded the hand, smithson2021,
    // asik2022, markolf1998), so no measured share applies. With the turn
    // free and the collaterals slack, statics sets the share by the lever
    // rule: the load line lies 14.9 mm medial of the capitellum's centre,
    // and with the ulnar resultant in the medial half of the notch (from its
    // middle to its medial end) the radial share is 30.5-55.6 % (R21d
    // section 2, derived; tools/research/r21/r21d_radial_share.py). The mean
    // is judged against that band. The measured bands (50-60 % in the mean,
    // 39-75 % per condition) moved to the like-for-like tests of
    // real_elbow_round9.rs (T4k, Kahmann's rig; T4h, the hand-loaded rig).
    // T4k is the elbow's radial-share acceptance test (joint round 10); this
    // one is the statics check of an ulna-loaded rig, and with the forearm's
    // axial slide on (FOREARM_PATHS) its condition no longer describes a
    // forearm: the radius rides down the ulna and unloads.
    // Per condition the share is printed against the statics cap of 55.6 %,
    // which a cell exceeds only with ligament moment (its valgus turn is
    // printed beside it). With and without the incongruity. T6: ulnotrochlear
    // area at 100 N with the incongruity, 77 ± 33 mm² (smithson2021; band
    // 44-110), counted as the film counts it: where the pressure reaches its
    // threshold (FILM_THRESHOLD, joint round 7). smithson2021 loaded the
    // hand, so T6 is also judged in that rig (real_elbow_round9.rs, T6h).
    let mut passed = true;
    for play in plays() {
        for congruent in [false, true] {
            let label = format!(
                "{} {}",
                play_name(&play),
                if congruent {
                    "congruent "
                } else {
                    "incongruent"
                }
            );
            let elbow = model(&Setup {
                congruent,
                play,
                ..Setup::seated()
            })?;
            let mut shares = Vec::new();
            for rotation in [-45.0, 0.0, 45.0] {
                for flexion in [0.0, 30.0, 60.0, 90.0] {
                    let at_rest = rest(&elbow, flexion, rotation)?;
                    let forces: &[f64] = if flexion == 0.0 {
                        &[100.0, 1000.0]
                    } else {
                        &[100.0]
                    };
                    for force in forces {
                        let loads = axial_loads(&elbow, *force);
                        match balance(&elbow, &at_rest, &axial_free(&elbow, true), &loads)? {
                            Some(q) => {
                                let state = elbow.state(&q)?;
                                let share = 100.0 * radial_share(&elbow, &q, &state)?;
                                let ulnar = state.humeroulnar.area * 1e6;
                                let outlined = outline_area(&elbow, &q)?;
                                let turned = (q[elbow.coordinates.valgus]
                                    - at_rest[elbow.coordinates.valgus])
                                    .to_degrees();
                                // T6 compares like with like (joint round 7):
                                // the area above the film's threshold.
                                let filmed = area_above(&elbow, &q, FILM_THRESHOLD)?;
                                let t6 = if *force == 100.0 && !congruent {
                                    let ok = (44.0..=110.0).contains(&filmed);
                                    passed &= ok;
                                    format!(" T6 {}", mark(ok))
                                } else {
                                    String::new()
                                };
                                println!(
                                    "T6 {label} rot {rotation:+4.0}° {flexion:3.0}° {force:5.0} N: ulnotrochlear area above the film's {:.0} kPa {filmed:.0} mm² (77 ± 33){t6}; above {:.0} / {:.0} kPa {:.0} / {:.0} mm²; whole contact {ulnar:.0} mm²",
                                    FILM_THRESHOLD * 1e-3,
                                    FILM_THRESHOLD_RANGE[0] * 1e-3,
                                    FILM_THRESHOLD_RANGE[1] * 1e-3,
                                    area_above(&elbow, &q, FILM_THRESHOLD_RANGE[0])?,
                                    area_above(&elbow, &q, FILM_THRESHOLD_RANGE[1])?,
                                );
                                // Printed only (see above): the statics cap.
                                let capped = share <= STATICS_BAND[1];
                                println!(
                                "T4 {label} rot {rotation:+4.0}° {flexion:3.0}° {force:5.0} N: radial share {share:.1} % ({}); valgus turned {turned:+.2}°; area radiocapitellar {:.0} mm², ulnotrochlear {ulnar:.0} mm² (whole contact; T6 above), on the articular outline {}; peak {:.2} / {:.2} MPa",
                                if capped {
                                    "within the statics cap of 55.6"
                                } else {
                                    "above the statics cap of 55.6: ligament moment"
                                },
                                state.humeroradial.map_or(0.0, |c| c.area * 1e6),
                                outlined.map_or("-".into(), |a| format!("{a:.0} mm²")),
                                state.humeroradial.map_or(0.0, |c| c.peak_pressure * 1e-6),
                                state.humeroulnar.peak_pressure * 1e-6
                            );
                                shares.push(share);
                            }
                            None => {
                                println!("T4 {label} rot {rotation:+4.0}° {flexion:3.0}° {force:5.0} N: no balance FAIL");
                                if !congruent {
                                    passed = false;
                                }
                            }
                        }
                    }
                }
            }
            let mean = shares.iter().sum::<f64>() / shares.len().max(1) as f64;
            let ok = (STATICS_BAND[0]..=STATICS_BAND[1]).contains(&mean);
            println!(
                "T4 {label}: mean radial share {mean:.1} % ({:.1}-{:.1}, statics, derived) {}",
                STATICS_BAND[0],
                STATICS_BAND[1],
                mark(ok)
            );
            if !congruent {
                passed &= ok;
            }
        }
    }
    assert!(passed);
    Ok(())
}

/// T4's derived band (R21d section 2, `tools/research/r21/r21d_radial_share.py`):
/// the lever rule's radial share with T4's load line 14.9 mm medial of the
/// capitellum's centre and the ulnar resultant on the trochlear axis from
/// the notch's middle (−6.5 mm from the line: 30.5 %) to its medial end
/// (−18.7 mm: 55.6 %, the most a moment-free forearm allows).
const STATICS_BAND: [f64; 2] = [30.5, 55.6];

/// The pressure below which `smithson2021`'s film does not register
/// (joint round 7; the owner's approval of 2026-11-19 to compare like with
/// like). Tekscan 4041: listed maximum pressure 2,000 psi, 13.79 MPa
/// (Tekscan's specification page for sensor 4041); output 0–255 counts, the
/// software's default noise threshold 3 counts (Tekscan, I-Scan start-up
/// guide). 3 / 255 of 13.79 MPa is 162 kPa. Smithson's methods state only
/// that the sensor was "calibrated and preconditioned per manufacturer
/// recommendations" (read in full), so the default threshold is taken.
const FILM_THRESHOLD: f64 = 3.0 / 255.0 * 2000.0 * 6894.757;

/// The same threshold at the ends of the sensitivity adjustment, 1/7 and 3
/// times the listed pressure (Tekscan): 23 and 487 kPa (printed only).
const FILM_THRESHOLD_RANGE: [f64; 2] = [FILM_THRESHOLD / 7.0, FILM_THRESHOLD * 3.0];

/// The ulnotrochlear contact area (mm²) where the cartilage's pressure is at
/// least `threshold` (Pa): what a pressure film with that threshold records
/// (joint round 7, T6).
fn area_above(elbow: &RealElbow, q: &DVector<f64>, threshold: f64) -> Result<f64, Box<dyn Error>> {
    let pair: &ContactPair = &elbow.humeroulnar;
    let k = elbow.arm.model.skeleton().kinematics(q)?;
    let (rotation, origin) = (k.rotation(pair.surface_link)?, k.origin(pair.surface_link)?);
    let mut area = 0.0;
    for (index, point) in pair.points.iter().enumerate() {
        let world = k.point(pair.patch_link, &point.position)?;
        let local = rotation.transpose() * (world - origin);
        let (gap, _) = pair.surface.gap(&local);
        // The pair's own pressure: with joint round 8's cartilage map, at
        // the point's combined thickness (joint round 9; before, the
        // foundation's one thickness was used here though the pair bears
        // with the map).
        let pressure = match &pair.layers {
            None => pair.foundation.pressure(-gap).0,
            Some(layers) if -gap > 0.0 => {
                let thickness = layers.patch[index] + layers.surface.at(&local).0;
                pair.foundation.pressure_at(-gap, thickness).0
            }
            Some(_) => 0.0,
        };
        if pressure >= threshold {
            area += point.area;
        }
    }
    Ok(1e6 * area)
}

/// The ulnotrochlear contact area (mm²) over the notch's articular outline
/// only (the definition's `articular_cells`, joint round 4), or `None`
/// without an outline (joint round 6: the patch's corners off the real
/// notch are left out).
fn outline_area(elbow: &RealElbow, q: &DVector<f64>) -> Result<Option<f64>, Box<dyn Error>> {
    let Some(outline) = &elbow.definition.humeroulnar.articular_cells else {
        return Ok(None);
    };
    let pair: &ContactPair = &elbow.humeroulnar;
    let mut sub = pair.clone();
    sub.points = outline
        .iter()
        .filter_map(|&i| pair.points.get(i).copied())
        .collect();
    let k = elbow.arm.model.skeleton().kinematics(q)?;
    let state = biomech::joint::SkeletonState {
        skeleton: elbow.arm.model.skeleton(),
        q,
        kinematics: &k,
        motion: None,
    };
    Ok(Some(1e6 * sub.state(&state)?.area))
}

// ---------------------------------------------------------------------------
// T5: the radial head's sagittal offset (needs the play).

/// Geyer's measure: the distance of the capitellum's centre from the
/// proximal radius's axis in the sagittal plane, positive when the radius
/// lies dorsal (posterior) of the centre (mm): for the radial neck's own
/// axis (which turns with the radius) and for the forearm's rotation axis.
fn sagittal_offset(elbow: &RealElbow, q: &DVector<f64>) -> Result<(f64, f64), Box<dyn Error>> {
    let pair = elbow.humeroradial.as_ref().ok_or("no radial head")?;
    let ArticularSurface::Sphere { centre, .. } = &pair.surface else {
        return Err("the capitellum is a ball".into());
    };
    let k = elbow.arm.model.skeleton().kinematics(q)?;
    let ball = k.point(pair.surface_link, centre)?;
    let body = elbow
        .arm
        .body(&elbow.definition.radius)
        .ok_or("no radius")?;
    let seating = elbow.definition.seating.as_ref().ok_or("seated")?;
    let humerus = k.rotation(pair.surface_link)?;
    let posterior = -(humerus * Vector3::from(elbow.definition.joints[0].axis).normalize());
    let offset_of = |point: [f64; 3], axis: [f64; 3]| -> Result<f64, Box<dyn Error>> {
        let at = k.point(body.link, &(Vector3::from(point) - body.reference_origin))?;
        let along = k.rotation(body.link)? * Vector3::from(axis).normalize();
        let offset = at - ball;
        let across = offset - along * offset.dot(&along);
        Ok(1e3 * across.dot(&posterior))
    };
    let [neck_point, neck_axis] = seating
        .radial_neck
        .ok_or("the seated radius has no neck axis")?;
    Ok((
        offset_of(neck_point, neck_axis)?,
        offset_of(seating.forearm_point, seating.forearm_axis)?,
    ))
}

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round3-radial-head.md"]
fn t5_sagittal_radiocapitellar_offset_against_geyer() -> TestResult {
    // R15 T5 (geyer2025, full, 40 elbows, unloaded MRI): in extension, 2.4
    // mm (IQR 1.5-3.2) in supination and 0.7 mm (0.3-1.4) in pronation; the
    // change, about 1.7 mm, is the test. Without play the radius turns about
    // a fixed axis and the offset cannot change. RADIAL_PLAY gives a
    // sensitivity (R16 has not given the ring's stiffness).
    let mut passed = true;
    for play in plays() {
        let elbow = model(&Setup {
            play,
            ..Setup::seated()
        })?;
        let mut offsets = Vec::new();
        let mut heads = Vec::new();
        {
            // The seated pose itself, unbalanced (the atlas's supination).
            let mut q = pose(&elbow, 0.0, ATLAS_ROTATION)?;
            q[elbow.coordinates.flexion] =
                elbow.arm.coordinates[elbow.coordinates.flexion].reference;
            let (offset, of_axis) = sagittal_offset(&elbow, &q)?;
            println!("T5 {} the seated pose itself: offset of the neck's axis {offset:+.2} mm (rotation axis {of_axis:+.2} mm)", play_name(&play));
        }
        for (name, rotation) in [
            ("supination", ATLAS_ROTATION),
            ("neutral", 0.0),
            ("pronation", 76.0),
        ] {
            let q = rest(&elbow, 0.0, rotation)?;
            let (offset, of_axis) = sagittal_offset(&elbow, &q)?;
            let (angle, gap) = bearing(&elbow, &q)?;
            println!(
            "T5 {} extension, {name} ({rotation:+.0}°): sagittal offset of the neck's axis {offset:+.2} mm (of the rotation axis {of_axis:+.2} mm); bearing {angle:.1}°, least gap {gap:+.2} mm",
            play_name(&play),
        );
            offsets.push(offset);
            if let Some(ring) = elbow.state(&q)?.annular {
                heads.push(ring.head_centre);
            }
        }
        if let [first, .., last] = heads.as_slice() {
            // baeyens2006 (abstract): 1.96 ± 0.24 mm from supination to
            // pronation; galik2007 2.1 mm AP (abstract); band 1.5-2.5 (R16).
            let travel = 1e3 * (last - first).norm();
            let ok = (1.5..=2.5).contains(&travel);
            println!("T5 {} head travel on the ulna supination to pronation {travel:.2} mm (1.5-2.5; baeyens2006 1.96) {}", play_name(&play), mark(ok));
            passed &= ok;
        }
        let change = offsets[0] - offsets[2];
        let ok = (0.8..=2.6).contains(&change)
            && (1.5..=3.2).contains(&offsets[0])
            && (0.3..=1.4).contains(&offsets[2]);
        println!(
        "T5 {} supination - pronation {change:+.2} mm (about 1.7; geyer2025 medians 2.4 and 0.7, IQRs 1.5-3.2 and 0.3-1.4) {}",
        play_name(&play),
        mark(ok)
    );
        passed &= ok;
    }
    assert!(passed);
    Ok(())
}

// ---------------------------------------------------------------------------
// The radial head's play: R16's acceptance (ii).

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round3-radial-head.md"]
fn radial_head_under_40_n_against_biewener() -> TestResult {
    // R16 section 2.3 (ii), biewener2019 (full): the joint stripped to the
    // proximal radio-ulnar joint, the distal ulna clamped, 40 N on the
    // proximal radius moves the intact head 1.5 ± 1.08 mm anteriorly, 0.7 ±
    // 1.28 laterally and 1.6 ± 1.57 posteriorly. Here: the radial head off
    // the capitellum, every ligament cut, the ulna held, the radius free in
    // its play only. Band: each mean ± 0.15 mm (R16's derived spring is
    // these secants, so this checks the build, not the data).
    let elbow = model(&Setup {
        radial_head: false,
        cut: vec!["mcl", "lcl"],
        play: Some(RadialPlay::r16()),
        ..Setup::default()
    })?;
    let mut free = elbow.coordinates.radius_slides.ok_or("no play")?.to_vec();
    // Joint round 14: Biewener kept the distal radio-ulnar joint; when it is
    // lax its slides are free too.
    free.extend(elbow.coordinates.druj_slides.into_iter().flatten());
    let start = pose(&elbow, 90.0, 0.0)?;
    let seating = elbow.definition.seating.as_ref().ok_or("seated")?;
    // The directions of the reference pose turned with the ulna (at 90° the
    // forearm points forward).
    let ulna = elbow
        .arm
        .body(&elbow.definition.ulna)
        .ok_or("no ulna")?
        .link;
    let kinematics = elbow.arm.model.skeleton().kinematics(&start)?;
    let turned = kinematics.rotation(ulna)?;
    let anterior = turned * Vector3::from(elbow.definition.joints[0].axis).normalize();
    let lateral = turned * Vector3::from(elbow.definition.joints[2].axis).normalize();
    let mut passed = true;
    for (name, direction, measured) in [
        ("anterior", anterior, 1.5),
        ("lateral", lateral, 0.7),
        ("posterior", -anterior, 1.6),
    ] {
        let loads = Loads {
            body_forces: vec![BodyForce {
                body: elbow.definition.radius.clone(),
                at: Vector3::from(seating.forearm_point),
                force: direction * 40.0,
                follows: false,
            }],
            ..Loads::default()
        };
        let q = balance(&elbow, &start, &free, &loads)?.ok_or("no balance")?;
        let found = elbow.state(&q)?;
        let ring = found.annular.ok_or("no ring")?;
        let moved = 1e3 * (ring.displacement - ring.rest).dot(&direction);
        let ok = (moved - measured).abs() <= 0.15;
        println!(
            "radial head, 40 N {name}: moves {moved:.2} mm (biewener2019 {measured:.1}) {}",
            mark(ok)
        );
        // Joint round 12: what else holds the head (the forearm's fibres,
        // when built), so that each restraint is seen counted once.
        let ring_share = -ring.force_on_radius.dot(&direction);
        let fibres: Vec<String> = found
            .membrane
            .iter()
            .chain(&found.restraints)
            .filter(|(_, rod)| rod.tension > 1e-3)
            .map(|(rod, bundle)| format!("{rod} {:.1} N", bundle.tension))
            .collect();
        println!(
            "    ring {ring_share:.1} N of 40; fibres in tension: {}",
            if fibres.is_empty() {
                "none".to_string()
            } else {
                fibres.join(", ")
            }
        );
        passed &= ok;
    }
    assert!(passed);
    Ok(())
}

// ---------------------------------------------------------------------------
// The 90° valgus rigs (R16 section 3), replacing (b) and C4.

/// The generalized force the elements put on coordinate `index` in pose `q`.
fn element_force(elbow: &RealElbow, q: &DVector<f64>, index: usize) -> Result<f64, Box<dyn Error>> {
    let skeleton = elbow.arm.model.skeleton();
    let kinematics = skeleton.kinematics(q)?;
    let state = biomech::joint::SkeletonState {
        skeleton,
        q,
        kinematics: &kinematics,
        motion: None,
    };
    let (forces, _) = biomech::joint::element_forces(elbow.arm.model.elements(), &state)?;
    Ok(skeleton.generalized_force(q, &forces)?[index])
}

/// Least-squares slope of `y` against `x`.
fn slope(points: &[(f64, f64)]) -> f64 {
    let n = points.len() as f64;
    let (mx, my) = (
        points.iter().map(|p| p.0).sum::<f64>() / n,
        points.iter().map(|p| p.1).sum::<f64>() / n,
    );
    let top: f64 = points.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
    let bottom: f64 = points.iter().map(|p| (p.0 - mx).powi(2)).sum();
    top / bottom
}

fn in_band(value: Option<f64>, low: f64, high: f64) -> bool {
    value.is_some_and(|v| (low..=high).contains(&v))
}

fn shown(value: Option<f64>) -> String {
    value.map_or_else(|| "-".into(), |v| format!("{v:.2}"))
}

/// What the Roth-type rig reads: the torque at 5° (N·m), the secant and the
/// slope (N·m/°), and each contact's deepest overlap against its law's
/// bound over the curve (joint round J23).
type RothReading = (f64, f64, f64, Vec<OverlapCheck>);

/// Roth-type rig (roth2021, full; R16 section 3): forearm fully supinated
/// and fixed, valgus imposed 0-5° from the rest at 90°, every other freedom
/// held. Returns the torque at 5° (N·m), the secant torque(5°)/5° and the
/// slope of the linear region (fitted over 2.5-5°, chosen), N·m/°.
/// With `translations_free` the elbow's slides and axial turn are balanced
/// at each imposed angle instead (the other reading of the rig). Also
/// returns each contact's deepest overlap over the curve against its law's
/// bound (joint round J23).
fn roth(elbow: &RealElbow, translations_free: bool) -> Result<RothReading, Box<dyn Error>> {
    let c = elbow.coordinates;
    let rest = rest(elbow, 90.0, -85.0)?;
    let base = element_force(elbow, &rest, c.valgus)?;
    let mut free: Vec<usize> = c.slides.to_vec();
    free.push(c.axial);
    let mut curve = Vec::new();
    let mut worst = Vec::new();
    let mut last = rest.clone();
    for step in 0..=10 {
        let angle = 0.5 * f64::from(step);
        let mut q = if translations_free {
            last.clone()
        } else {
            rest.clone()
        };
        q[c.valgus] = rest[c.valgus] + angle.to_radians();
        if translations_free {
            q = balance(elbow, &q, &free, &Loads::default())?.ok_or("no balance in the rig")?;
            last = q.clone();
        }
        // The rig's torque balances the elements' generalized force.
        curve.push((angle, -(element_force(elbow, &q, c.valgus)? - base)));
        keep_worst(&mut worst, &elbow.overlap_checks(&elbow.state(&q)?));
    }
    let at_five = curve.last().map_or(f64::NAN, |p| p.1);
    let linear: Vec<(f64, f64)> = curve.iter().copied().filter(|p| p.0 >= 2.5).collect();
    Ok((at_five, at_five / 5.0, slope(&linear), worst))
}

/// What the Solitro-type rig reads: the angle at 0.5 N·m from rest (°),
/// the slope of moment against angle over 0.5-5 N·m and the secant at 2
/// N·m (N·m/°), and whether flexion was free; and (joint round J23) whether
/// every contact stayed within its law's bound over the curve, with the
/// text naming any past it.
type SolitroReading = (f64, f64, f64, bool, bool);

/// Solitro-type rig (solitro2021, full; R16 section 3): valgus moment 0.5
/// to 5 N·m at 90°, the forearm at neutral rotation, the elbow's slides
/// and axial turn free; flexion held (the rig left it free).
fn solitro(elbow: &RealElbow) -> Result<Option<SolitroReading>, Box<dyn Error>> {
    let c = elbow.coordinates;
    // Flexion is held: without muscles or gravity nothing restrains it,
    // and freed it runs 45-95° away under the cut states' load.
    for flexion_free in [false] {
        let mut free = c.free();
        // Radius and ulna potted as one unit (joint round 11).
        common::forearm_variant::potted(&mut free, c.radius_axial);
        if flexion_free {
            free.push(c.flexion);
        }
        let start = rest(elbow, 90.0, 0.0)?;
        let Some(at_rest) = balance(elbow, &start, &free, &Loads::default())? else {
            continue;
        };
        let mut q = at_rest.clone();
        let mut curve = Vec::new();
        let mut worst = Vec::new();
        let mut failed = false;
        for step in 1..=10 {
            let moment = 0.5 * f64::from(step);
            let loads = Loads {
                coordinate_forces: vec![(c.valgus, moment)],
                ..Loads::default()
            };
            match balance(elbow, &q, &free, &loads)? {
                Some(found) => q = found,
                None => {
                    failed = true;
                    break;
                }
            }
            curve.push(((q[c.valgus] - at_rest[c.valgus]).to_degrees(), moment));
            keep_worst(&mut worst, &elbow.overlap_checks(&elbow.state(&q)?));
        }
        if failed {
            continue;
        }
        let at = |m: f64| curve.iter().find(|p| p.1 == m).map_or(f64::NAN, |p| p.0);
        let (valid, past) = validity(&worst);
        println!(
            "  Solitro curve ({}): valgus {:.2}° at 0.5, {:.2}° at 2, {:.2}° at 5 N·m; flexion moved {:+.1}°; {past}",
            if flexion_free { "flexion free" } else { "flexion held" },
            at(0.5),
            at(2.0),
            at(5.0),
            (q[c.flexion] - at_rest[c.flexion]).to_degrees()
        );
        return Ok(Some((
            at(0.5),
            slope(&curve),
            2.0 / at(2.0),
            flexion_free,
            valid,
        )));
    }
    Ok(None)
}

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round3-radial-head.md"]
fn valgus_rigs_at_90_against_roth_and_solitro() -> TestResult {
    // R16 section 3. Targets, each for its own reading:
    // Roth (displacement 0-5°, supinated, LCL and capsule kept, flexors
    // lifted off the anterior band): intact torque at 5° 6.2-7.1 N·m, secant
    // 1.25-1.42, slope 2.16-2.29 (band with SD 1.28-3.17); AB released
    // secant 0.38-0.66, slope 0.91 ± 0.34 and 1.24 ± 0.65 (band 0.57-1.89).
    // Solitro (load 0.5-5 N·m, flexor-pronator detached, transverse
    // ligament cut, which the model lacks; capsule and lateral complex
    // ambiguous, so run on and off): intact slope 1.52 ± 0.51; AOL cut
    // slope 1.26 ± 0.32 (0.94-1.58), neutral zone at 0.5 N·m +3.69 ± 1.65°
    // over intact (2.04-5.34), secant at 2 N·m ≤ 0.41 (derived).
    // RIG_PB picks the posterior-bundle variants ('+'-separated groups,
    // `none` for the single bundle; default none+pb_wrap).
    let variants: Vec<String> = std::env::var("RIG_PB")
        .unwrap_or_else(|_| "none+pb_wrap".into())
        .split('+')
        .map(String::from)
        .collect();
    let mut passed = true;
    for variant in &variants {
        let pb: Vec<&'static str> = variant
            .split(',')
            .filter(|g| !g.is_empty() && *g != "none")
            .map(|g| &*Box::leak(g.to_string().into_boxed_str()))
            .collect();
        // Roth: capsule, lateral complex and the extensor origin kept.
        let mut groups = pb.clone();
        groups.extend(["capsule", "extensor"]);
        for (state, cut) in [
            ("intact", vec![]),
            ("AB released", vec!["mcl_anterior_bundle"]),
        ] {
            let elbow = model(&Setup {
                groups: groups.clone(),
                cut: cut.clone(),
                ..Setup::seated()
            })?;
            for translations_free in [false, true] {
                let (torque, secant, tangent, worst) = roth(&elbow, translations_free)?;
                // Joint round J23: a reading counts only with every contact
                // within its law's validity bound over the whole curve.
                let (valid, past) = validity(&worst);
                let reading = if translations_free {
                    "slides free"
                } else {
                    "all held"
                };
                let intact = cut.is_empty();
                let (secant_ok, slope_ok) = if intact {
                    (
                        (1.25..=1.42).contains(&secant),
                        (1.28..=3.17).contains(&tangent),
                    )
                } else {
                    (
                        (0.38..=0.66).contains(&secant),
                        (0.57..=1.89).contains(&tangent),
                    )
                };
                println!(
                "Roth [{variant}] {state}, {reading}: torque at 5° {torque:.2} N·m ({}); secant {secant:.2} N·m/° ({}) {}; slope 2.5-5° {tangent:.2} N·m/° ({}) {}; {past}",
                if intact { "6.2-7.1" } else { "1.9-3.3" },
                if intact { "1.25-1.42" } else { "0.38-0.66" },
                mark(secant_ok),
                if intact { "1.28-3.17" } else { "0.57-1.89" },
                mark(slope_ok)
            );
                passed &= secant_ok && slope_ok && valid;
            }
        }
        // Solitro: capsule and lateral complex on, and off.
        for (side, extra, lateral_cut) in [
            ("capsule + LCL on", vec!["capsule"], vec![]),
            ("capsule + LCL off", vec![], vec!["lcl"]),
        ] {
            let mut groups = pb.clone();
            groups.extend(extra.iter().copied());
            let run = |cut: &[&'static str]| -> Result<Option<SolitroReading>, Box<dyn Error>> {
                let mut all: Vec<&'static str> = lateral_cut.clone();
                all.extend(cut.iter().copied());
                solitro(&model(&Setup {
                    groups: groups.clone(),
                    cut: all,
                    ..Setup::seated()
                })?)
            };
            let intact = run(&[])?;
            let released = run(&["mcl_anterior_bundle"])?;
            let flex = |r: &Option<SolitroReading>| match r {
                Some((_, _, _, true, _)) => "flexion free",
                Some((_, _, _, false, _)) => "flexion held",
                None => "no balance",
            };
            let intact_slope = intact.map(|r| r.1);
            let neutral_zone = intact.zip(released).map(|(i, r)| r.0 - i.0);
            let (slope_cut, secant_cut) = (released.map(|r| r.1), released.map(|r| r.2));
            println!(
                "Solitro [{variant}] {side}: intact slope {} N·m/° (1.52 ± 0.51) {} [{}]; AOL cut slope {} (0.94-1.58) {}, neutral zone +{}° (2.04-5.34) {}, secant at 2 N·m {} (≤ 0.41) {} [{}]",
                shown(intact_slope),
                mark(in_band(intact_slope, 1.01, 2.03)),
                flex(&intact),
                shown(slope_cut),
                mark(in_band(slope_cut, 0.94, 1.58)),
                shown(neutral_zone),
                mark(in_band(neutral_zone, 2.04, 5.34)),
                shown(secant_cut),
                mark(in_band(secant_cut, 0.0, 0.41)),
                flex(&released)
            );
            passed &= in_band(slope_cut, 0.94, 1.58) && in_band(secant_cut, 0.0, 0.41);
        }
    }
    assert!(passed);
    Ok(())
}
