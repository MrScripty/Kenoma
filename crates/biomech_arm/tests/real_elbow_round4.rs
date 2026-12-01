//! Joint round 4 on the seated elbow: R17's checks
//! (`docs/plans/accurate-arm-baseline/reports/r17-radial-head-valgus.md`),
//! with the radial head's play on by default (the owner's approval).
//!
//! - the seated definition carries the play (R17's oval orientation and the
//!   head's centre 1 mm off the axis) and the notch's articular outline;
//! - T5 with the muscles acting: the head's travel against `kim2011`'s
//!   static 1.17 mm and `baeyens2006`'s active 1.96 mm;
//! - Solitro's rig with flexion freed, logging the posterior bundle's
//!   strain, the radiocapitellar force and the valgus pivot (R17 section 3);
//! - T3 over the notch's articular outline at gap thresholds of 0, 0.05 and
//!   0.1 mm (R17 section 4).
//!
//! The long tests are ignored; run them with
//! `cargo test --release -p biomech_arm --test real_elbow_round4 -- --ignored --nocapture`.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::joint::contact::ContactPair;
use biomech::joint::statics::StaticsError;
use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::elbow_seating::ATLAS_SEATED_ELBOW_JSON;
use biomech_arm::radial_play::RadialPlay;
use biomech_arm::real_elbow::ATLAS_ELBOW_JSON;
use biomech_arm::real_elbow::{
    BodyForce, ElbowDefinition, ElbowError, ElbowOptions, Loads, RealElbow, RelaxedMuscles,
};
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;
use nalgebra::{DVector, Matrix3, Rotation3, Vector3};

/// Every joint but the elbow and the forearm's rotation is held.
const HELD: [&str; 5] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "wrist_flexion",
    "wrist_deviation",
];

/// The atlas's supination, the reference pose of `forearm_pronation` (degrees).
const ATLAS_ROTATION: f64 = -77.39;

/// The radius as the tests build it: the seated default (the definition's
/// play), rigid, or a given play.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Radius {
    Default,
    Rigid,
    Play(RadialPlay),
}

impl Radius {
    fn name(&self) -> String {
        match self {
            Radius::Default => "default (the definition's play)".into(),
            Radius::Rigid => "rigid".into(),
            Radius::Play(play) if *play == RadialPlay::r16() => "play-r16".into(),
            Radius::Play(_) => "play".into(),
        }
    }
}

#[derive(Clone)]
struct Setup {
    radius: Radius,
    radial_head: bool,
    congruent: bool,
    cut: Vec<&'static str>,
    groups: Vec<&'static str>,
}

impl Setup {
    fn seated(radius: Radius) -> Self {
        Self {
            radius,
            radial_head: true,
            congruent: false,
            cut: Vec::new(),
            groups: Vec::new(),
        }
    }
}

fn seated() -> Result<ElbowDefinition, Box<dyn Error>> {
    let mut definition: ElbowDefinition = serde_json::from_str(ATLAS_SEATED_ELBOW_JSON)?;
    // `ELBOW_VARIANT` (joint round 16: the play's head, for the weighted fit).
    common::elbow_variant::apply(&mut definition);
    Ok(definition)
}

fn model(setup: &Setup) -> Result<RealElbow, Box<dyn Error>> {
    let mut arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    arm.gravity = [0.0; 3];
    let options = ElbowOptions {
        cut: setup.cut.iter().map(|n| n.to_string()).collect(),
        ligament_groups: setup.groups.iter().map(|g| g.to_string()).collect(),
        radial_head: setup.radial_head,
        congruent_notch: setup.congruent,
        radial_play: match setup.radius {
            Radius::Play(play) => Some(play),
            _ => None,
        },
        rigid_radius: setup.radius == Radius::Rigid,
        // `FOREARM_PATHS` (joint round 10).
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

/// The unloaded rest at `flexion` and `rotation`, in flexion steps of at
/// most 15°, the loose coordinates and the radius's play free.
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
fn the_seated_definition_carries_the_default_play_and_the_notch_outline() -> TestResult {
    let definition = seated()?;
    let play = definition
        .radial_play
        .ok_or("the seated elbow has its play")?;
    // Joint round 16: the default is R17's play with its head's centre
    // re-fitted (`RadialPlay::jr16`); joint round 17 re-fitted its pose
    // (`RadialPlay::jr17`); joint round J24 put the head's centre where the
    // measured axis passes it (`RadialPlay::j24`, `oki2019`).
    let r17 = RadialPlay::j24();
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs().max(1.0);
    assert!(near(play.stiffness[0], r17.stiffness[0]) && near(play.stiffness[1], r17.stiffness[1]));
    let (head, want) = (play.head.ok_or("oval")?, r17.head.ok_or("oval")?);
    assert!(near(head.long_axis_at_notch, want.long_axis_at_notch));
    assert!(
        near(head.semi_axes[0], want.semi_axes[0]) && near(head.semi_axes[1], want.semi_axes[1])
    );
    let (centre, want) = (play.centre.ok_or("centre")?, r17.centre.ok_or("centre")?);
    assert!(near(centre.offset, want.offset) && near(centre.lateral_at, want.lateral_at));
    // On by default; `rigid_radius` leaves it out; the atlas elbow has none.
    assert!(model(&Setup::seated(Radius::Default))?.annular.is_some());
    assert!(model(&Setup::seated(Radius::Rigid))?.annular.is_none());
    let atlas: ElbowDefinition = serde_json::from_str(ATLAS_ELBOW_JSON)?;
    assert!(atlas.radial_play.is_none() && atlas.humeroulnar.articular_cells.is_none());
    // The outline is a proper part of the notch's grid.
    let notch = &definition.humeroulnar;
    let cells = notch.articular_cells.as_ref().ok_or("the outline")?;
    let total = notch.notch_grid[0] * notch.notch_grid[1];
    assert!(!cells.is_empty() && cells.len() < total);
    assert!(cells.windows(2).all(|w| w[0] < w[1]) && cells.iter().all(|&c| c < total));
    Ok(())
}

// ---------------------------------------------------------------------------
// T5 with the muscles acting (R17 section 2.2, recommendation 2).

/// The supinators and the pronators of the arm model.
const SUPINATORS: [&str; 3] = ["biceps_long", "biceps_short", "supinator"];
const PRONATORS: [&str; 3] = [
    "pronator_teres",
    "pronator_teres_ulnar",
    "pronator_quadratus",
];

fn tensions(elbow: &RealElbow, active: &[&str], each: f64) -> Vec<f64> {
    elbow
        .arm
        .model
        .muscles()
        .iter()
        .map(|m| {
            if active.contains(&m.name.as_str()) {
                each
            } else {
                0.0
            }
        })
        .collect()
}

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round4-r17.md and joint-round5-seating.md"]
fn t5_head_travel_with_the_muscles_acting() -> TestResult {
    // The head's centre on the ulna, supination (the atlas's -77°) to
    // pronation (+76°), the elbow extended, the forearm's rotation held (as
    // kim2011's static CT positions), the loose coordinates and the play
    // free. The rotators that hold each position act: biceps (both heads)
    // and supinator in supination, the pronators in pronation, both in
    // neutral; 0, 10, 40 and 80 N each (the range of simulated muscle loads
    // in gordon2006, 10-80 N for biceps and pronator teres; chosen within
    // it). Bands: kim2011 1.17 ± 0.56 mm (static, n = 12; the like-for-like
    // test); baeyens2006 1.96 ± 0.24 (active, n = 3) and R17's target
    // 1.2-2.0 printed. Joint round 5 (R18h section 4; the owner's decision
    // of 2026-11-18): kim2011's CT positions were held and nearly unloaded,
    // so only the unloaded and 10 N runs decide; 40 and 80 N are printed
    // beside galik2007's 2.1 mm (abstract; tendon-actuated, loads not read)
    // as leads, not failures.
    let mut passed = true;
    let radii = [Radius::Play(RadialPlay::r16()), Radius::Default];
    for radius in radii {
        let elbow = model(&Setup::seated(radius))?;
        let c = elbow.coordinates;
        for each in [0.0, 10.0, 40.0, 80.0] {
            let mut heads = Vec::new();
            for (name, rotation, active) in [
                ("supination", ATLAS_ROTATION, SUPINATORS.to_vec()),
                (
                    "neutral",
                    0.0,
                    SUPINATORS.iter().chain(&PRONATORS).copied().collect(),
                ),
                ("pronation", 76.0, PRONATORS.to_vec()),
            ] {
                let start = rest(&elbow, 0.0, rotation)?;
                let loads = Loads {
                    muscle_tensions: tensions(&elbow, &active, each),
                    ..Loads::default()
                };
                let Some(q) = balance(&elbow, &start, &c.free(), &loads)? else {
                    println!("T5m {} {each:3.0} N {name}: no balance FAIL", radius.name());
                    passed = false;
                    continue;
                };
                let state = elbow.state(&q)?;
                let ring = state.annular.ok_or("no ring")?;
                let kinematics = elbow.arm.model.skeleton().kinematics(&q)?;
                let ulna = elbow.arm.body(&elbow.definition.ulna).ok_or("ulna")?.link;
                let to_ulna = kinematics.rotation(ulna)?.transpose();
                let local = to_ulna * ring.head_centre;
                println!(
                    "T5m {} {each:3.0} N {name:10}: head centre on the ulna ({:+.2}, {:+.2}, {:+.2}) mm (ulna axes); axis point {:.2} mm; ring force {:.1} N; radiocapitellar {:.1} N",
                    radius.name(),
                    1e3 * local.x,
                    1e3 * local.y,
                    1e3 * local.z,
                    1e3 * ring.displacement.norm(),
                    ring.force_on_radius.norm(),
                    state.humeroradial.map_or(0.0, |s| s.force_on_surface.norm()),
                );
                heads.push(local);
            }
            if let [first, .., last] = heads.as_slice() {
                let travel = 1e3 * (last - first).norm();
                let kim = (0.61..=1.73).contains(&travel);
                let deciding = each <= 10.0;
                println!(
                    // Joint round 16: R17's 1.2-2.0 mm runs from kim2011's
                    // static mean to baeyens2006's active one, so it is not a
                    // measured band; it is printed beside, not judged.
                    "T5m {} {each:3.0} N: travel supination to pronation {travel:.2} mm; {}; baeyens2006 1.96 ± 0.24 {}; R17's span of the two means 1.2-2.0 (static to active, not judged) {}",
                    radius.name(),
                    if deciding {
                        format!("kim2011 1.17 ± 0.56 (deciding) {}", mark(kim))
                    } else {
                        format!(
                            "lead, not decided: galik2007 2.1 mm under tendon loads not read ({:+.2} mm), kim2011 band {}",
                            travel - 2.1,
                            if kim { "inside" } else { "outside" }
                        )
                    },
                    mark((1.72..=2.20).contains(&travel)),
                    mark((1.2..=2.0).contains(&travel)),
                );
                if deciding && radius == Radius::Default {
                    passed &= kim;
                }
            }
        }
    }
    assert!(passed);
    Ok(())
}

// ---------------------------------------------------------------------------
// Solitro's rig with flexion freed (R17 section 3).

/// A screw: a point on its axis, the axis (unit), the angle (radians).
type Screw = (Vector3<f64>, Vector3<f64>, f64);

/// The finite screw of the ulna relative to the humerus from pose `a` to
/// pose `b`: a point on its axis and the axis (world axes in pose `b`'s
/// humerus frame turned to world), and the angle turned (radians).
fn screw(elbow: &RealElbow, a: &DVector<f64>, b: &DVector<f64>) -> Result<Screw, Box<dyn Error>> {
    let skeleton = elbow.arm.model.skeleton();
    let humerus = elbow
        .arm
        .body(&elbow.definition.humerus)
        .ok_or("humerus")?
        .link;
    let ulna = elbow.arm.body(&elbow.definition.ulna).ok_or("ulna")?.link;
    let relative = |q: &DVector<f64>| -> Result<(Matrix3<f64>, Vector3<f64>), Box<dyn Error>> {
        let k = skeleton.kinematics(q)?;
        let (rh, oh) = (k.rotation(humerus)?, k.origin(humerus)?);
        let (ru, ou) = (k.rotation(ulna)?, k.origin(ulna)?);
        Ok((rh.transpose() * ru, rh.transpose() * (ou - oh)))
    };
    let (ra, ta) = relative(a)?;
    let (rb, tb) = relative(b)?;
    // x_b = R x_a + t in the humerus frame.
    let r = rb * ra.transpose();
    let t = tb - r * ta;
    let rotation = Rotation3::from_matrix_unchecked(r);
    let (axis, angle) = rotation
        .axis_angle()
        .map_or((Vector3::x(), 0.0), |(axis, angle)| {
            (axis.into_inner(), angle)
        });
    let perpendicular = t - axis * t.dot(&axis);
    let point = 0.5 * (perpendicular + axis.cross(&t) / (0.5 * angle).tan());
    // Back to world axes with pose b's humerus.
    let k = skeleton.kinematics(b)?;
    let (rh, oh) = (k.rotation(humerus)?, k.origin(humerus)?);
    Ok((oh + rh * point, rh * axis, angle))
}

/// What the rig logs at one moment.
struct RigStep {
    moment: f64,
    valgus: f64,
    flexion: f64,
    pb_strain: f64,
    pb_tension: f64,
    pb_arm: Option<f64>,
    radial_force: f64,
    pivot_lateral: Option<f64>,
}

/// Solitro-type rig (solitro2021, full): valgus moment 0.5-5 N·m at 90°,
/// neutral rotation, slides, axial turn and play free; flexion free when
/// `flexion_free` (Solitro left the humerus free about its medio-lateral
/// axis), held otherwise (joint round 3).
fn solitro(
    elbow: &RealElbow,
    flexion_free: bool,
) -> Result<(Vec<RigStep>, Option<String>), Box<dyn Error>> {
    let c = elbow.coordinates;
    let mut free = c.free();
    // Radius and ulna potted as one unit (joint round 11).
    common::forearm_variant::potted(&mut free, c.radius_axial);
    if flexion_free {
        free.push(c.flexion);
    }
    let start = rest(elbow, 90.0, 0.0)?;
    let Some(at_rest) = balance(elbow, &start, &free, &Loads::default())? else {
        return Ok((Vec::new(), Some("no balance at rest".into())));
    };
    // The capitellum's centre and the trochlea's middle in the humerus, and
    // the subject's lateral direction (world axes, reference pose).
    let lateral = Vector3::from(elbow.definition.joints[2].axis).normalize();
    let capitellum = Vector3::from(elbow.definition.humeroradial.centre);
    let notch = &elbow.definition.humeroulnar;
    let trochlea = Vector3::from(notch.axis_point)
        + Vector3::from(notch.axis).normalize()
            * (0.5 * (notch.notch_along[0] + notch.notch_along[1]));
    let humerus = elbow.arm.body(&elbow.definition.humerus).ok_or("humerus")?;
    let mut steps = Vec::new();
    let (mut q, mut previous) = (at_rest.clone(), at_rest.clone());
    for step in 1..=10 {
        let moment = 0.5 * f64::from(step);
        let loads = Loads {
            coordinate_forces: vec![(c.valgus, moment)],
            ..Loads::default()
        };
        match balance(elbow, &q, &free, &loads)? {
            Some(found) => q = found,
            None => return Ok((steps, Some(format!("no balance at {moment:.1} N·m")))),
        }
        let state = elbow.state(&q)?;
        let pb: Vec<_> = state
            .ligaments
            .iter()
            .filter(|(name, _)| name.starts_with("mcl_posterior_bundle"))
            .collect();
        let pb_strain = pb
            .iter()
            .map(|(_, b)| b.strain)
            .fold(f64::NEG_INFINITY, f64::max);
        let pb_tension: f64 = pb.iter().map(|(_, b)| b.tension).sum();
        // The incremental pivot: the screw axis of this step's turn.
        let (point, axis, angle) = screw(elbow, &previous, &q)?;
        let k = elbow.arm.model.skeleton().kinematics(&q)?;
        let world = |p: &Vector3<f64>| -> Result<Vector3<f64>, Box<dyn Error>> {
            Ok(k.point(humerus.link, &(p - humerus.reference_origin))?)
        };
        let (cap, troch) = (world(&capitellum)?, world(&trochlea)?);
        let lateral_now = k.rotation(humerus.link)? * lateral;
        let pivot_lateral = (angle.abs() > 1e-5).then(|| {
            let nearest = point + axis * (troch - point).dot(&axis);
            1e3 * (nearest - troch).dot(&lateral_now)
        });
        // The bundle's lever about the pivot: tension-weighted, its line at
        // the ulna end.
        let pb_arm = (angle.abs() > 1e-5 && pb_tension > 1e-6).then(|| {
            let total: f64 = pb
                .iter()
                .map(|(_, b)| {
                    let n = b.points.len();
                    if n < 2 {
                        return 0.0;
                    }
                    let (end, before) = (b.points[n - 1], b.points[n - 2]);
                    let along = (before - end).normalize();
                    b.tension * axis.dot(&(end - point).cross(&along)).abs()
                })
                .sum();
            1e3 * total / pb_tension
        });
        let _ = cap;
        steps.push(RigStep {
            moment,
            valgus: (q[c.valgus] - at_rest[c.valgus]).to_degrees(),
            flexion: (q[c.flexion] - at_rest[c.flexion]).to_degrees(),
            pb_strain,
            pb_tension,
            pb_arm,
            radial_force: state
                .humeroradial
                .map_or(0.0, |s| s.force_on_surface.norm()),
            pivot_lateral,
        });
        previous = q.clone();
    }
    Ok((steps, None))
}

fn shown(value: Option<f64>) -> String {
    value.map_or_else(|| "-".into(), |v| format!("{v:.1}"))
}

/// Least-squares slope of moment against angle.
fn slope(steps: &[RigStep]) -> f64 {
    let n = steps.len() as f64;
    let (mx, my) = (
        steps.iter().map(|s| s.valgus).sum::<f64>() / n,
        steps.iter().map(|s| s.moment).sum::<f64>() / n,
    );
    let top: f64 = steps
        .iter()
        .map(|s| (s.valgus - mx) * (s.moment - my))
        .sum();
    let bottom: f64 = steps.iter().map(|s| (s.valgus - mx).powi(2)).sum();
    top / bottom
}

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round4-r17.md"]
fn solitro_rig_with_flexion_free_logs_the_tie_and_the_pivot() -> TestResult {
    // solitro2021 (full): AOL (and transverse ligament) cut, PB intact,
    // flexor-pronator detached: slope 1.26 ± 0.32 N·m/° (0.94-1.58) from
    // 0.5 to 5 N·m, about 7.3° at 5 N·m above the intact 0.5 N·m position
    // (4.9-10.1°, R17, computed there). R17 section 3.2: the radial head the
    // pivot, the posterior bundle the tie; to give 1.26 N·m/° at 52.2 N/mm
    // the bundle needs an effective lever of about 37 mm, and at least 31
    // mm to carry 5 N·m below its 158.9 N failure load. Capsule and LCL on
    // (the reading closest to Solitro's preparation). RIG_PB picks the
    // posterior-bundle variants ('+'-separated; `none` for the single bundle).
    let variants: Vec<String> = std::env::var("RIG_PB")
        .unwrap_or_else(|_| "none+pb_wrap".into())
        .split('+')
        .map(String::from)
        .collect();
    let mut passed = true;
    for variant in &variants {
        let mut groups: Vec<&'static str> = variant
            .split(',')
            .filter(|g| !g.is_empty() && *g != "none")
            .map(|g| &*Box::leak(g.to_string().into_boxed_str()))
            .collect();
        groups.push("capsule");
        for radius in [Radius::Rigid, Radius::Default] {
            for flexion_free in [false, true] {
                let mut intact_zero = None;
                for (state, cut) in [("intact", vec![]), ("AOL cut", vec!["mcl_anterior_bundle"])] {
                    let elbow = model(&Setup {
                        groups: groups.clone(),
                        cut,
                        ..Setup::seated(radius)
                    })?;
                    let (steps, failed) = solitro(&elbow, flexion_free)?;
                    let label = format!(
                        "Solitro [{variant}] {} flexion {} {state}",
                        radius.name(),
                        if flexion_free { "free" } else { "held" }
                    );
                    for s in &steps {
                        println!(
                            "{label} {:.1} N·m: valgus {:+.2}°, flexion {:+.1}°; PB strain {:+.2} %, tension {:.1} N, lever about the pivot {} mm; radiocapitellar {:.1} N; pivot {} mm lateral of the trochlea's middle",
                            s.moment,
                            s.valgus,
                            s.flexion,
                            100.0 * s.pb_strain,
                            s.pb_tension,
                            shown(s.pb_arm),
                            s.radial_force,
                            shown(s.pivot_lateral),
                        );
                    }
                    if let Some(why) = &failed {
                        println!("{label}: {why} FAIL");
                    }
                    if state == "intact" {
                        intact_zero = steps.first().map(|s| s.valgus);
                        continue;
                    }
                    let complete = failed.is_none() && steps.len() == 10;
                    let fitted = complete.then(|| slope(&steps));
                    let at_five = steps.last().filter(|_| complete).map(|s| s.valgus);
                    // The angle at 5 N·m above the intact 0.5 N·m position.
                    let above = at_five.zip(intact_zero).map(|(a, i)| a - i);
                    let tension_five = steps.last().filter(|_| complete).map(|s| s.pb_tension);
                    let slope_ok = fitted.is_some_and(|v| (0.94..=1.58).contains(&v));
                    let angle_ok = above.is_some_and(|v| (4.89..=10.13).contains(&v));
                    let tie_ok = tension_five.is_some_and(|t| t < 158.9);
                    println!(
                        "{label}: slope {} N·m/° (0.94-1.58) {}; at 5 N·m {}° above intact 0.5 N·m (4.9-10.1) {}; PB tension at 5 N·m {} N (< 158.9) {}",
                        fitted.map_or("-".into(), |v| format!("{v:.2}")),
                        mark(slope_ok),
                        shown(above),
                        mark(angle_ok),
                        shown(tension_five),
                        mark(tie_ok),
                    );
                    if radius == Radius::Default {
                        passed &= slope_ok && angle_ok && tie_ok;
                    }
                }
            }
        }
    }
    assert!(passed);
    Ok(())
}

// ---------------------------------------------------------------------------
// T3 over the articular outline (R17 section 4).

/// The gap (m) of each patch point of `pair` in pose `q`.
fn gaps(
    elbow: &RealElbow,
    pair: &ContactPair,
    q: &DVector<f64>,
) -> Result<Vec<f64>, Box<dyn Error>> {
    let k = elbow.arm.model.skeleton().kinematics(q)?;
    let (rs, os) = (k.rotation(pair.surface_link)?, k.origin(pair.surface_link)?);
    let (rp, op) = (k.rotation(pair.patch_link)?, k.origin(pair.patch_link)?);
    Ok(pair
        .points
        .iter()
        .map(|p| {
            pair.surface
                .gap(&(rs.transpose() * (op + rp * p.position - os)))
                .0
        })
        .collect())
}

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round4-r17.md"]
fn t3_against_eckstein_over_the_articular_outline() -> TestResult {
    // As joint round 3's T3 (90°, radius removed, ligaments cut, load on
    // the notch's bisector), with eckstein1994's denominator: the patch
    // cells on the notch's articular outline (the definition's
    // `articular_cells`). Contact counted at gap ≤ 0, 0.05 and 0.1 mm (R17:
    // chosen to bracket what a polyether cast shows). A band passes when the
    // bracket [≤ 0, ≤ 0.1 mm] meets it: 5-20 % at 10 N, 55-80 % at 1280 N
    // (eckstein1994: about 10 % and 64-73 %). The absolute area is printed
    // beside it, with eckstein1994's one notch (159 of 1090 mm² at 20 N)
    // scaled by the outline's area (derived).
    let mut passed = true;
    for congruent in [false, true] {
        let elbow = model(&Setup {
            radius: Radius::Rigid,
            radial_head: false,
            congruent,
            cut: vec!["mcl", "lcl"],
            groups: Vec::new(),
        })?;
        let label = if congruent {
            "congruent"
        } else {
            "incongruent"
        };
        let notch = &elbow.definition.humeroulnar;
        let outline = notch.articular_cells.clone().ok_or("no outline")?;
        let pair = elbow.humeroulnar.clone();
        let whole: f64 = pair.points.iter().map(|p| p.area).sum();
        let outlined: f64 = outline.iter().map(|&i| pair.points[i].area).sum();
        println!(
            "T3o {label}: outline {} of {} cells, {:.0} of {:.0} mm² ({:.0} %); eckstein1994's 159/1090 mm² at 20 N scaled: {:.0} mm²",
            outline.len(),
            pair.points.len(),
            1e6 * outlined,
            1e6 * whole,
            100.0 * outlined / whole,
            159.0 / 1090.0 * 1e6 * outlined
        );
        let axis = Vector3::from(notch.axis).normalize();
        let zero = Vector3::from(notch.zero_direction).normalize();
        let side = axis.cross(&zero);
        let middle = 0.5 * (notch.notch_angles[0] + notch.notch_angles[1]);
        let outward = zero * middle.cos() + side * middle.sin();
        let at = Vector3::from(notch.axis_point)
            + axis * (0.5 * (notch.notch_along[0] + notch.notch_along[1]));
        let mut q = pose(&elbow, 90.0, ATLAS_ROTATION)?;
        let free = elbow.coordinates.slides.to_vec();
        for force in [10.0, 20.0, 40.0, 80.0, 160.0, 640.0, 1280.0] {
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
                println!("T3o {label} {force:5.0} N: no balance FAIL");
                passed &= congruent;
                continue;
            };
            q = found;
            let gap = gaps(&elbow, &pair, &q)?;
            let fraction = |threshold: f64, cells: &[usize], of: f64| -> (f64, f64) {
                let area: f64 = cells
                    .iter()
                    .filter(|&&i| gap[i] <= threshold)
                    .map(|&i| pair.points[i].area)
                    .sum();
                (100.0 * area / of, 1e6 * area)
            };
            let all: Vec<usize> = (0..pair.points.len()).collect();
            // (threshold, (outline %, mm²), (whole patch %, mm²))
            type Row = (f64, (f64, f64), (f64, f64));
            let rows: Vec<Row> = [0.0, 0.05e-3, 0.1e-3]
                .iter()
                .map(|&t| (t, fraction(t, &outline, outlined), fraction(t, &all, whole)))
                .collect();
            let text: Vec<String> = rows
                .iter()
                .map(|(t, (f, a), (fw, _))| {
                    format!(
                        "≤{:.2} mm {f:.1} % ({a:.0} mm²; whole patch {fw:.1} %)",
                        1e3 * t
                    )
                })
                .collect();
            let (low, high) = (rows[0].1 .0, rows[2].1 .0);
            let band = if force == 10.0 {
                Some((5.0, 20.0))
            } else if force == 1280.0 {
                Some((55.0, 80.0))
            } else {
                None
            };
            let verdict = band.map_or(String::new(), |(lo, hi)| {
                let ok = high >= lo && low <= hi;
                if !congruent {
                    passed &= ok;
                }
                format!(
                    " bracket {low:.1}-{high:.1} % against {lo:.0}-{hi:.0} % {}",
                    mark(ok)
                )
            });
            println!("T3o {label} {force:5.0} N: {}{verdict}", text.join("; "));
        }
    }
    assert!(passed);
    Ok(())
}
