//! The seated elbow (issue I16) and the joint round's ligament groups
//! (issues I18, I19), against the validation tests of R14m (joint geometry)
//! and R14l (ligaments and capsule), each with its pass band.
//!
//! `models/arm/elbow-seated.json` is the atlas elbow with the forearm bones
//! moved onto the humerus; its optional groups of line bundles (`pb_fan`,
//! `pb_wrap`, `pb_wrap_late`,
//! `extensor`, `capsule`, `capsule_lead`) are off unless asked for. The atlas
//! elbow (`elbow.json`) is unchanged and is printed beside it.
//!
//! Run with `--nocapture` to see the tables. A test whose band the model
//! misses is marked ignored with the reason, as in `real_elbow.rs`.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::joint::statics::StaticsError;
use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::elbow_seating::ATLAS_SEATED_ELBOW_JSON;
use biomech_arm::real_elbow::{
    BodyForce, ElbowDefinition, ElbowError, ElbowOptions, ElbowState, Loads, RealElbow,
    ATLAS_ELBOW_JSON,
};
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;
use nalgebra::{DVector, Vector3};

/// Every joint but the elbow is held in the atlas pose (as `real_elbow.rs`).
const HELD: [&str; 6] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "forearm_pronation",
    "wrist_flexion",
    "wrist_deviation",
];

#[derive(Clone, Copy, PartialEq)]
enum Which {
    Atlas,
    Seated,
}

fn definition(which: Which) -> Result<ElbowDefinition, Box<dyn Error>> {
    Ok(serde_json::from_str(match which {
        Which::Atlas => ATLAS_ELBOW_JSON,
        Which::Seated => ATLAS_SEATED_ELBOW_JSON,
    })?)
}

fn name(which: Which) -> &'static str {
    match which {
        Which::Atlas => "atlas ",
        Which::Seated => "seated",
    }
}

/// The arm with the chosen elbow, other joints held, no gravity.
fn model(which: Which, groups: &[&str], cut: &[&str]) -> Result<RealElbow, Box<dyn Error>> {
    model_with(which, groups, cut, None)
}

/// [`model`] with both pairs' clearance replaced (metres).
fn model_with(
    which: Which,
    groups: &[&str],
    cut: &[&str],
    clearance: Option<f64>,
) -> Result<RealElbow, Box<dyn Error>> {
    model_of(definition(which)?, groups, cut, clearance)
}

/// [`model_with`] for a given elbow definition.
fn model_of(
    elbow: ElbowDefinition,
    groups: &[&str],
    cut: &[&str],
    clearance: Option<f64>,
) -> Result<RealElbow, Box<dyn Error>> {
    let mut arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    arm.gravity = [0.0; 3];
    let options = ElbowOptions {
        cut: cut.iter().map(|n| n.to_string()).collect(),
        ligament_groups: groups.iter().map(|g| g.to_string()).collect(),
        clearance,
        // ELBOW_NOTCH=congruent leaves out the seated notch's incongruity.
        congruent_notch: std::env::var("ELBOW_NOTCH").as_deref() == Ok("congruent"),
        // ELBOW_RADIUS=rigid leaves out the seated radius's play (joint
        // round 4: on by default for the seated elbow).
        rigid_radius: std::env::var("ELBOW_RADIUS").as_deref() == Ok("rigid"),
        ..ElbowOptions::cadaver()
    };
    Ok(RealElbow::assemble(
        arm.holding(&HELD),
        elbow,
        Tendon::Rigid,
        &options,
    )?)
}

fn at_flexion(elbow: &RealElbow, degrees: f64) -> DVector<f64> {
    let mut q = DVector::zeros(elbow.arm.coordinates.len());
    q[elbow.coordinates.flexion] = degrees.to_radians();
    q
}

fn apart(error: &ElbowError) -> bool {
    matches!(
        error,
        ElbowError::Statics(StaticsError::NotConverged { .. } | StaticsError::Element(_))
    )
}

/// The balance along `free` from `start` under `loads`; `None` when there is none.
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

/// Valgus turn (degrees, valgus positive) and the coupled axial turn
/// (degrees) from rest to `moment` (N·m, valgus positive) at `angle`, with
/// the loose coordinates `free`, as `real_elbow.rs`'s `laxity`; `None` when
/// no balance exists.
fn opening(
    elbow: &RealElbow,
    angle: f64,
    moment: f64,
    free: &[usize],
) -> Result<Option<(f64, f64)>, Box<dyn Error>> {
    let c = elbow.coordinates;
    let Some(rest) = balance(elbow, &at_flexion(elbow, angle), free, &Loads::default())? else {
        return Ok(None);
    };
    let loads = Loads {
        coordinate_forces: vec![(c.valgus, moment)],
        ..Loads::default()
    };
    Ok(balance(elbow, &rest, free, &loads)?.map(|q| {
        (
            (q[c.valgus] - rest[c.valgus]).to_degrees(),
            (q[c.axial] - rest[c.axial]).to_degrees(),
        )
    }))
}

fn valgus(elbow: &RealElbow, angle: f64, moment: f64) -> Result<Option<f64>, Box<dyn Error>> {
    let free = elbow.coordinates.loose();
    Ok(opening(elbow, angle, moment, &free)?.map(|(v, _)| v))
}

fn shown(value: Option<f64>) -> String {
    value.map_or_else(|| "no balance".into(), |v| format!("{v:+.2}°"))
}

/// Pass or fail against a band, for the tables.
fn mark(value: Option<f64>, low: f64, high: f64) -> &'static str {
    match value {
        Some(v) if (low..=high).contains(&v) => "pass",
        _ => "FAIL",
    }
}

// ---------------------------------------------------------------------------
// The definition.

#[test]
fn the_seated_elbow_moves_the_forearm_and_keeps_its_groups_optional() -> TestResult {
    let atlas = definition(Which::Atlas)?;
    let seated = definition(Which::Seated)?;
    // The atlas elbow has no seating and no optional bundles.
    assert!(atlas.seating.is_none() && atlas.humeroradial.dish.is_none());
    assert!(atlas
        .ligaments
        .iter()
        .all(|l| l.group.is_none() && l.replaced_by.is_empty()));
    let seating = seated
        .seating
        .as_ref()
        .ok_or("the seated elbow has no seating")?;
    let slide = Vector3::from(seating.radius_slide);
    println!(
        "seated: ulna turned {:.2}°, radius slid {:.2} mm; dish radius {:.2} mm (half-angle {:.1}°); notch clearance {:.2} mm, dish clearance {:.2} mm",
        {
            let r = &seating.ulna.rotation;
            (0.5 * (r[0][0] + r[1][1] + r[2][2] - 1.0)).clamp(-1.0, 1.0).acos().to_degrees()
        },
        1e3 * slide.norm(),
        1e3 * seated.humeroradial.dish.as_ref().map_or(f64::NAN, |d| d.radius),
        seated.humeroradial.dish_half_angle.to_degrees(),
        1e3 * seated.humeroulnar.clearance,
        1e3 * seated.humeroradial.clearance
    );
    // The radius slides towards the elbow, along the forearm's axis.
    let axis = Vector3::from(seating.forearm_axis);
    assert!(slide.dot(&axis) > 0.0 && slide.cross(&axis).norm() < 1e-9);
    // The groups are off by default, and the fan replaces the single
    // posterior bundle when asked for. Joint round 18: the anterior
    // capsule's three lines are in the default seated elbow, and its lead
    // replaces them.
    let count = |groups: &[&str]| -> Result<usize, Box<dyn Error>> {
        Ok(model(Which::Seated, groups, &[])?.ligaments.len())
    };
    let anterior_capsule = 3;
    assert_eq!(count(&[])?, atlas.ligaments.len() + anterior_capsule);
    for group in ["pb_fan", "pb_wrap", "pb_wrap_late"] {
        assert_eq!(
            count(&[group])?,
            atlas.ligaments.len() + anterior_capsule - 1 + 5
        );
    }
    assert_eq!(count(&["capsule_lead"])?, atlas.ligaments.len() + 6);
    let unknown = model(Which::Seated, &["no_such_group"], &[]).err();
    assert!(matches!(
        unknown
            .as_ref()
            .and_then(|e| e.downcast_ref::<ElbowError>()),
        Some(ElbowError::UnknownGroup(_))
    ));
    Ok(())
}

// ---------------------------------------------------------------------------
// R14m section 5: geometry.

/// Flexion axis (of the fitted joint surfaces), humeral long axis and the
/// forearm's rotation axis of an elbow, in the reference pose.
struct Axes {
    flexion: Vector3<f64>,
    flexion_point: Vector3<f64>,
    humeral: Vector3<f64>,
    forearm: Vector3<f64>,
    forearm_point: Vector3<f64>,
    anterior: Vector3<f64>,
}

fn axes(elbow: &RealElbow) -> Result<Axes, Box<dyn Error>> {
    let mark = |name: &str| -> Result<Vector3<f64>, Box<dyn Error>> {
        elbow
            .arm
            .definition
            .landmarks
            .iter()
            .find(|m| m.name == name)
            .map(|m| Vector3::from(m.at))
            .ok_or_else(|| format!("no landmark {name}").into())
    };
    let radius = elbow
        .arm
        .definition
        .bodies
        .iter()
        .find(|b| b.name == "radius")
        .ok_or("no radius")?;
    let flexion = Vector3::from(elbow.definition.humeroulnar.axis).normalize();
    let humeral = (mark("shoulder_centre")? - mark("elbow_centre")?).normalize();
    let forearm = Vector3::from(elbow.definition.joints[5].axis).normalize();
    Ok(Axes {
        flexion,
        flexion_point: Vector3::from(elbow.definition.humeroulnar.axis_point),
        humeral,
        forearm,
        forearm_point: Vector3::from(radius.joint_centre),
        anterior: humeral.cross(&flexion).normalize(),
    })
}

/// Angle of the fitted flexion axis to the humeral long axis in the
/// frontal plane (degrees; bottlang2000 86.1 ± 2.5°).
fn axis_to_humerus(a: &Axes) -> f64 {
    let frontal = |v: &Vector3<f64>| v - a.anterior * v.dot(&a.anterior);
    // Measured on the medial side, from the distal humeral axis. The fitted
    // axis points laterally (`elbow-spec.toml`: lateral positive; the
    // carrying angle below takes it as lateral), so the medial side is its
    // negative. Own-mesh stage 4a: until then this read the lateral side,
    // 180° less the medial reading. bottlang2000's 86.1° to the humerus and
    // 85.4° to the ulna are both acute, and their complements add to about
    // 8.5° of valgus, a carrying angle, which only the medial reading of a
    // valgus axis gives; the lateral reading had passed an axis tilted into
    // varus (reports/ownmesh-stage4a.md).
    frontal(&-a.flexion)
        .angle(&frontal(&-a.humeral))
        .to_degrees()
}

/// Angle between the flexion and forearm axes (degrees) and their least
/// distance (mm).
fn axis_to_forearm(a: &Axes) -> (f64, f64) {
    let across = a.flexion.cross(&a.forearm);
    let distance = ((a.forearm_point - a.flexion_point).dot(&across) / across.norm()).abs();
    (a.flexion.angle(&a.forearm).to_degrees(), 1e3 * distance)
}

#[test]
// Fails, and is left failing (lead, 2026-11-30): read on the medial side, as
// bottlang2000 measured it, the atlas gives 91.5° and the seated elbow 91.4°,
// against 81.1-91.1°. The atlas's axis tilts into varus; the earlier pass read
// the lateral side (88.5°), a fault pass (own-mesh stage 4a). The mean bones
// give 86.9°. A measured failure is counted, not ignored.
// Joint round J27: bottlang2000 read the humerus's axis on its diaphysis
// (its arms were cut at mid-shaft), not through the shoulder; read so, the
// seated axis lies 86.7° and passes
// (`flexion_axis_against_the_humeral_diaphysis_bottlang_j27`). This test's
// line from the shoulder centre reads 87.85 ± 3.09° on the nine MULTIS
// donors, and the atlas's humeral head lies 16 mm medial of its diaphysis's
// line (donors -3.4 ± 5.8 mm), which is most of the 92.0°. Left failing,
// unchanged, as the lead asked.
fn flexion_axis_against_the_humeral_shaft_bottlang() -> TestResult {
    // bottlang2000 (read in full): 86.1 ± 2.5°, seven cadavers. Band: 2 SD.
    let mut passed = true;
    for which in [Which::Atlas, Which::Seated] {
        let found = axis_to_humerus(&axes(&model(which, &[], &[])?)?);
        println!(
            "{}: flexion axis to humeral long axis {found:.1}° (86.1 ± 2.5°) {}",
            name(which),
            mark(Some(found), 81.1, 91.1)
        );
        passed &= (81.1..=91.1).contains(&found);
    }
    assert!(passed);
    Ok(())
}

/// The flexion axis's medial end against a bone's diaphysis (pointing
/// distally), in the plane the two lines span (degrees).
fn axis_to_diaphysis(flexion: &Vector3<f64>, diaphysis: &[[f64; 3]; 2]) -> f64 {
    (-flexion).angle(&Vector3::from(diaphysis[1])).to_degrees()
}

#[test]
// Joint round J27, like for like. bottlang2000 (read in full, p. 197-199;
// seven fresh-frozen arms "amputated at the mid-humeral shaft", sex and age
// not reported) took "the longitudinal axis of the humerus ... by fitting a
// line to the geometric center of the diaphyseal shaft" on AP radiographs
// and found the average screw axis at 86.1° (SD 2.5) to it in the frontal
// plane. `flexion_axis_against_the_humeral_shaft_bottlang` reads the line
// from the shoulder centre to the elbow centre instead, which on the nine
// MULTIS donors (multis-simtk; 4 F / 5 M, 39-65 y; the model's axis
// construction) reads 87.85 ± 3.09°, against 85.19 ± 2.94° (F 85.87, M
// 84.51) for the diaphysis by the builder's rule (the centres of the
// sections 30-50 % of the length above the distal end; sexes equal;
// `tools/research/j27/axis_shaft.py`). The diaphysis is written by the
// builder (`seating.humeral_diaphysis`). Band: Bottlang's mean ± 2 SD, as
// the shaft test's.
fn flexion_axis_against_the_humeral_diaphysis_bottlang_j27() -> TestResult {
    let definition = definition(Which::Seated)?;
    let seating = definition.seating.as_ref().ok_or("no seating")?;
    let flexion = Vector3::from(definition.humeroulnar.axis).normalize();
    let found = axis_to_diaphysis(
        &flexion,
        &seating.humeral_diaphysis.ok_or("no humeral diaphysis")?,
    );
    println!(
        "seated: flexion axis to the humeral diaphysis {found:.2}° (bottlang2000 86.1 ± 2.5°; MULTIS donors 85.19 ± 2.94°) {}",
        mark(Some(found), 81.1, 91.1)
    );
    assert!((81.1..=91.1).contains(&found));
    Ok(())
}

#[test]
// Joint round J27, like for like, and left failing (counted, as the
// humeral shaft test): bottlang2000 (as above) found the average screw axis
// at 85.4° (SD 3.8) to the ulna's diaphysis on the side Fig. 4 draws, so
// its medial end lies 180 - 85.4 = 94.6° from the ulna's distal diaphysis;
// the carrying angle between the diaphyses is the difference of the two
// readings, 94.6 - 86.1 = 8.5° (derived; Fig. 4: "The carrying angle is
// b1 + b2"). The angle between a line fixed to the ulna and the flexion
// axis does not change with flexion. On the nine MULTIS donors by the
// builder's rule (the ulna's sections 25-75 % of its length): 95.47 ±
// 4.39° (F 98.02, M 92.91), the carrying angle 10.28 ± 5.42° (F 12.15,
// M 8.40). Band: Bottlang's mean ± 2 SD. The atlas ulna's diaphysis lies
// about 12° into varus of the donors' against the flexion axis (and against
// the trochlea's own axis); turning the seated ulna that far would about
// double its notch's scatter about the trochlea, so it is the atlas ulna's
// shape, not its seat (reports/joints-j27.md section 1).
// Joint round J28: a measured ulna is staged behind `[ulna_shape]`
// (off; the variant measured-ulna): the atlas ulna's shaft turned below the
// coronoid to the donors' mean, the radius and hand with it. It reads
// 95.26° (pass) and a carrying angle between the diaphyses of +8.54°
// (reports/joints-j28.md). The default stays the atlas ulna (the lead's
// decision of 2026-12-01: the bones are replaced as a set).
fn ulnar_diaphysis_against_the_flexion_axis_bottlang_j27() -> TestResult {
    let definition = definition(Which::Seated)?;
    let seating = definition.seating.as_ref().ok_or("no seating")?;
    let flexion = Vector3::from(definition.humeroulnar.axis).normalize();
    let humeral = axis_to_diaphysis(
        &flexion,
        &seating.humeral_diaphysis.ok_or("no humeral diaphysis")?,
    );
    let ulnar = axis_to_diaphysis(
        &flexion,
        &seating.ulnar_diaphysis.ok_or("no ulnar diaphysis")?,
    );
    let band = (94.6 - 2.0 * 3.8, 94.6 + 2.0 * 3.8);
    println!(
        "seated: flexion axis's medial end to the ulnar diaphysis {ulnar:.2}° (bottlang2000 94.6 ± 3.8°; MULTIS donors 95.47 ± 4.39°) {}; carrying angle between the diaphyses {:+.2}° (bottlang2000 8.5°, derived; donors 10.28 ± 5.42°)",
        mark(Some(ulnar), band.0, band.1),
        ulnar - humeral
    );
    assert!((band.0..=band.1).contains(&ulnar));
    Ok(())
}

#[test]
#[ignore = "fails: seated, the axes meet at 97.3° (atlas 97.7°) and pass 0.3 mm apart, against 94-96° and about 4 mm in one specimen; J26's like-for-like check on the MULTIS donors is forearm_axis_against_the_flexion_axis_multis_j26"]
fn forearm_axis_against_the_flexion_axis_veeger_nikooyan() -> TestResult {
    // veeger1997 (abstract) 94° and 4 mm; nikooyan2011 (full) 96.3°. Bands:
    // 94-96° (as R14m states it) and 2-6 mm (chosen about the one value).
    let mut passed = true;
    for which in [Which::Atlas, Which::Seated] {
        let (angle, distance) = axis_to_forearm(&axes(&model(which, &[], &[])?)?);
        // The axes' sense is arbitrary: the obtuse and acute readings are one angle.
        let angle = angle.max(180.0 - angle);
        println!(
            "{}: forearm axis to flexion axis {angle:.1}° (94-96°) {}; least distance {distance:.1} mm (about 4) {}",
            name(which),
            mark(Some(angle), 94.0, 96.0),
            mark(Some(distance), 2.0, 6.0)
        );
        passed &= which == Which::Atlas
            || ((94.0..=96.0).contains(&angle) && (2.0..=6.0).contains(&distance));
    }
    assert!(passed);
    Ok(())
}

#[test]
// Joint round J26. Like for like: on the nine MULTIS in vitro arms
// (multis-simtk, schimmoeller2020; own-mesh stage 1 bones; 4 F / 5 M,
// 39-65 y, cadavers, straight, unloaded) the flexion axis fitted by this
// model's own construction (the trochlea's polynomial profile and a ball for
// the capitellum centred on the axis, fitted together) and R52a's forearm
// axis (the radial head's centre to the ulnar head's) meet at 95.45 ± 1.95°
// and pass +0.03 ± 1.94 mm apart, positive where the forearm axis passes in
// front of the flexion axis, the sexes weighted equally (women 96.65° and
// -1.26 mm, men 94.26° and +1.31 mm; `tools/research/j26/capitellum_flexion.py`).
// veeger1997's "about 4 mm" is one specimen's; donor 009 reads 4.0 mm.
// Band: ±1 SD (judged). The donors' construction axis lies 86.0 ± 3.2°
// from the humeral shaft, as bottlang2000's kinematic axis (86.1 ± 2.5°).
//
// Joint round J28: the angle is read signed, as the other axes' angles
// are (`axis_to_diaphysis`): the flexion axis's medial end against the
// forearm axis's distal direction, more than 90° when the forearm runs
// into valgus. J26 read it unsigned (the larger of the angle and its
// supplement), which folded the atlas forearm's 82.8° (into varus) onto
// 97.2° and passed it: a fault pass (owner, 2026-11-29). Read signed on the
// same nine donors and axes (`tools/research/j28/ulna_profile.py`,
// "forearm axis (signed)"): 93.65 ± 4.73° (women 96.65 ± 1.05°, n 4; men
// 90.66 ± 5.08°, n 5; two men's forearms run into varus, 84.2° and 86.8°,
// which the unsigned reading folded to 95.8° and 93.2°, so its SD was
// 1.95°). Band: ±1 SD, as before. The default seated forearm now fails
// (counted, as the ulnar diaphysis's test); the staged measured ulna
// (`[ulna_shape]`, variant measured-ulna) reads 93.67° and passes.
fn forearm_axis_against_the_flexion_axis_multis_j26() -> TestResult {
    let a = axes(&model(Which::Seated, &[], &[])?)?;
    let distal = if a.forearm.dot(&a.humeral) > 0.0 {
        -a.forearm
    } else {
        a.forearm
    };
    let angle = (-a.flexion).angle(&distal).to_degrees();
    let across = a.flexion.cross(&a.forearm).normalize();
    let across = if across.dot(&a.anterior) < 0.0 {
        -across
    } else {
        across
    };
    let distance = 1e3 * (a.forearm_point - a.flexion_point).dot(&across);
    let (angle_band, distance_band) = ((93.65 - 4.73, 93.65 + 4.73), (0.03 - 1.94, 0.03 + 1.94));
    println!(
        "seated: the flexion axis's medial end to the forearm axis's distal direction {angle:.2}° ({:+.1} SD) {}; signed least distance {distance:+.2} mm ({:+.1} SD) {} (MULTIS, signed (J28): 93.65 ± 4.73°; J26: +0.03 ± 1.94 mm)",
        (angle - 93.65) / 4.73,
        mark(Some(angle), angle_band.0, angle_band.1),
        (distance - 0.03) / 1.94,
        mark(Some(distance), distance_band.0, distance_band.1),
    );
    assert!((angle_band.0..=angle_band.1).contains(&angle));
    assert!((distance_band.0..=distance_band.1).contains(&distance));
    Ok(())
}

/// The capitellum's centre against the seated forearm axis (mm, positive
/// anterior and lateral): its offset from the axis, side to side along the
/// flexion axis made square to the forearm's, front to back along their
/// cross product (R52a's construction, `tools/research/r52a/capitellum_axis.py`,
/// `model_offset`). The flexion axis points laterally.
fn capitellum_against_forearm_axis(
    definition: &ElbowDefinition,
    anterior: &Vector3<f64>,
) -> Result<(f64, f64), Box<dyn Error>> {
    let seating = definition.seating.as_ref().ok_or("no seating")?;
    let centre = Vector3::from(definition.humeroradial.centre);
    let point = Vector3::from(seating.forearm_point);
    let axis = Vector3::from(seating.forearm_axis).normalize();
    let flexion = Vector3::from(definition.humeroulnar.axis).normalize();
    let lateral = (flexion - axis * flexion.dot(&axis)).normalize();
    let front = axis.cross(&lateral);
    let front = if front.dot(anterior) < 0.0 {
        -front
    } else {
        front
    };
    let offset = centre - point;
    let off = offset - axis * offset.dot(&axis);
    Ok((1e3 * off.dot(&front), 1e3 * off.dot(&lateral)))
}

#[test]
// Joint round J25. Like for like: R52a measured the capitellum's centre
// against the forearm axis (radial head's centre to ulnar head's) on the
// nine MULTIS in vitro arms (multis-simtk, schimmoeller2020; own-mesh stage 1
// bones; 4 F / 5 M, 39-65 y, cadavers, straight, unloaded), with the sexes
// weighted equally: +0.33 ± 1.94 mm anterior and +0.68 ± 0.77 mm lateral
// (women +1.59 / +1.17, men -0.93 / +0.20). The front-to-back reading follows
// the radial head's size (r = -0.81) and the women's arms are the smaller, so
// sex and size cannot be separated with nine donors (judged). Band: ±1 SD
// (judged). The atlas forearm as the notch's fit alone seats it reads -1.61 /
// +3.27 mm (+3.4 SD side to side); since J25 the atlas default's seat is made
// to put the centre at this mean ([seated.capitellum_offset]), so on the
// default this check is the seat's calibration, not an independent test. On
// the mean-bones variant (not re-seated) it is independent.
fn capitellum_centre_against_the_forearm_axis_r52a() -> TestResult {
    let definition = definition(Which::Seated)?;
    let a = axes(&model(Which::Seated, &[], &[])?)?;
    let (anterior, lateral) = capitellum_against_forearm_axis(&definition, &a.anterior)?;
    let (front_band, side_band) = ((0.33 - 1.94, 0.33 + 1.94), (0.68 - 0.77, 0.68 + 0.77));
    println!(
        "seated: capitellum's centre {anterior:+.2} mm anterior ({:+.1} SD) {}, {lateral:+.2} mm lateral ({:+.1} SD) {} of the forearm axis (R52a: +0.33 ± 1.94, +0.68 ± 0.77)",
        (anterior - 0.33) / 1.94,
        mark(Some(anterior), front_band.0, front_band.1),
        (lateral - 0.68) / 0.77,
        mark(Some(lateral), side_band.0, side_band.1),
    );
    assert!((front_band.0..=front_band.1).contains(&anterior));
    assert!((side_band.0..=side_band.1).contains(&lateral));
    Ok(())
}

/// Carrying angle (degrees, valgus positive) of the straight elbow: the
/// line from the shoulder centre to the elbow centre against the line from
/// the elbow centre to the wrist centre, seen from the front, with the
/// flexion coordinate at zero and the loose coordinates balanced unloaded.
fn carrying_angle(elbow: &RealElbow) -> Result<f64, Box<dyn Error>> {
    let a = axes(elbow)?;
    let c = elbow.coordinates;
    let q = balance(
        elbow,
        &at_flexion(elbow, 0.0),
        &c.loose(),
        &Loads::default(),
    )?
    .ok_or("no rest pose at full extension")?;
    let kinematics = elbow.arm.model.skeleton().kinematics(&q)?;
    let mark = |name: &str| -> Result<Vector3<f64>, Box<dyn Error>> {
        let m = elbow
            .arm
            .definition
            .landmarks
            .iter()
            .find(|m| m.name == name)
            .ok_or("no landmark")?;
        let body = elbow.arm.body(&m.body).ok_or("no body")?;
        Ok(elbow.arm.carried(body, &Vector3::from(m.at), &kinematics)?)
    };
    let (shoulder, elbow_centre, wrist) = (
        mark("shoulder_centre")?,
        mark("elbow_centre")?,
        mark("wrist_centre")?,
    );
    let lateral = a.flexion;
    let distal = -a.humeral;
    let seen = |v: &Vector3<f64>| v.dot(&lateral).atan2(v.dot(&distal));
    Ok((seen(&(wrist - elbow_centre)) - seen(&(elbow_centre - shoulder))).to_degrees())
}

#[test]
#[ignore = "fails: the carrying angle is -2.6° (atlas) and -1.9° (seated) against 14.2 ± 3.9° (sexes equal); J27: mostly the atlas ulna's shape, its diaphysis about 12° into varus of nine MULTIS donors' against the flexion axis (ulnar_diaphysis_against_the_flexion_axis_bottlang_j27); J28: the staged measured ulna (variant measured-ulna) reads 8.8° seated, inside"]
fn carrying_angle_against_van_roy() -> TestResult {
    // vanroy2005 (abstract): 20 volunteers without elbow pathology, 10 men
    // and 10 women, mean age 25; goniometer and electromagnetic tracking in
    // extension, supinated: 11.6 ± 3.2° in men, 16.7 ± 2.6° in women. Joint
    // round J27: the sexes weighted equally (the owner's rule of 2026-11-29),
    // 14.15 ± 3.87° (the mean of the two means; the SD of the equal mixture,
    // derived); band ± 2 SD, 6.4-21.9°. Until J27 the band was the men's
    // (5.2-18.0°): the lower edge, where the model fails, rises. The model's
    // reading (shoulder centre to elbow centre against elbow centre to
    // wrist centre) is not the skin's: J27 also reads the carrying angle
    // between the bones' diaphyses as bottlang2000 did
    // (`ulnar_diaphysis_against_the_flexion_axis_bottlang_j27`).
    let (men, women) = ((11.6_f64, 3.2_f64), (16.7_f64, 2.6_f64));
    let mean = 0.5 * (men.0 + women.0);
    let sd = (0.5 * (men.1.powi(2) + women.1.powi(2)) + (0.5 * (women.0 - men.0)).powi(2)).sqrt();
    let band = (mean - 2.0 * sd, mean + 2.0 * sd);
    let mut found = Vec::new();
    for which in [Which::Atlas, Which::Seated] {
        let angle = carrying_angle(&model(which, &[], &[])?)?;
        println!(
            "{}: carrying angle {angle:.1}° (vanroy2005, sexes equal, {mean:.2} ± {sd:.2}°; men 11.6 ± 3.2°, women 16.7 ± 2.6°) {}",
            name(which),
            mark(Some(angle), band.0, band.1)
        );
        found.push(angle);
    }
    assert!((band.0..=band.1).contains(&found[1]));
    Ok(())
}

// ---------------------------------------------------------------------------
// R14m section 5: contact.

/// A balanced pose and what the joint is doing in it.
type Loaded = (DVector<f64>, ElbowState);

/// An axial load of `force` newtons along the forearm towards the elbow,
/// at a point 200 mm distal of the joint on the forearm's axis, the slides
/// and varus-valgus free and the other turns held. Joint round 3: the
/// cadaver experiments behind the share left varus-valgus free (markolf1998,
/// shepard2001jbjs; R15 section 5); before it, every turn was held (as
/// `cartilage_layers.rs`).
fn axial(
    elbow: &RealElbow,
    rest: &DVector<f64>,
    force: f64,
) -> Result<Option<Loaded>, Box<dyn Error>> {
    let definition = &elbow.definition;
    let axis = Vector3::from(definition.joints[5].axis).normalize();
    let centre = Vector3::from(definition.humeroulnar.axis_point);
    let loads = Loads {
        body_forces: vec![BodyForce {
            body: definition.ulna.clone(),
            at: centre - axis * 0.2,
            force: axis * force,
            follows: true,
        }],
        ..Loads::default()
    };
    let c = elbow.coordinates;
    let free = [c.slides[0], c.slides[1], c.slides[2], c.valgus];
    Ok(match balance(elbow, rest, &free, &loads)? {
        Some(q) => {
            let state = elbow.state(&q)?;
            Some((q, state))
        }
        None => None,
    })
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

/// The unloaded rest pose at `angle`, reached in steps of at most 15°.
fn rest(elbow: &RealElbow, angle: f64) -> Result<DVector<f64>, Box<dyn Error>> {
    let c = elbow.coordinates;
    let mut q = at_flexion(elbow, 0.0);
    let steps = (angle / 15.0).ceil().max(1.0) as usize;
    for step in 1..=steps {
        q[c.flexion] = (angle * step as f64 / steps as f64).to_radians();
        q = balance(elbow, &q, &c.loose(), &Loads::default())?.ok_or("no rest pose")?;
    }
    Ok(q)
}

#[test]
fn radiocapitellar_gap_at_rest_against_lee() -> TestResult {
    // lee2016mra (read in full): 0.23 ± 0.32 mm under traction, an upper
    // bound; band ≤ 0.55 mm (R14m).
    for which in [Which::Atlas, Which::Seated] {
        let elbow = model(which, &[], &[])?;
        let q = rest(&elbow, 30.0)?;
        let state = elbow.state(&q)?;
        let gap = state.humeroradial.ok_or("no radial head")?.smallest_gap;
        println!(
            "{}: radiocapitellar gap at rest, 30° {:.2} mm (≤ 0.55) {}; humero-ulnar {:.2} mm",
            name(which),
            1e3 * gap,
            mark(Some(1e3 * gap), f64::NEG_INFINITY, 0.55),
            1e3 * state.humeroulnar.smallest_gap
        );
        assert!(gap <= 0.55e-3);
    }
    Ok(())
}

#[test]
#[ignore = "long: run with --ignored --nocapture; the outputs are logged in docs/plans/accurate-arm-baseline/reports/joint-round-seating-ligaments.md"]
fn contact_area_and_radial_share_against_smithson_and_kahmann() -> TestResult {
    // smithson2021 (full): at 100 N over 0-90°, radiocapitellar 76 ± 27 and
    // ulnotrochlear 77 ± 33 mm² (SD = SE x √8, R14m); radial share 50-60 %
    // at 100-1000 N (smithson2021, kahmann2023, asik2022; R14m section 5).
    // CLEARANCES=0.26,0.1 (mm) also runs one clearance at both pairs.
    let mut variants: Vec<(Which, Option<f64>)> = vec![(Which::Atlas, None), (Which::Seated, None)];
    if let Ok(list) = std::env::var("CLEARANCES") {
        for value in list.split(',').filter_map(|v| v.parse::<f64>().ok()) {
            variants.push((Which::Seated, Some(value * 1e-3)));
        }
    }
    for (which, clearance) in variants {
        let elbow = model_with(which, &[], &[], clearance)?;
        let name = |which| match clearance {
            Some(c) => format!("{} gap {:.2} mm", name(which), 1e3 * c),
            None => name(which).to_string(),
        };
        for angle in [0.0, 30.0, 60.0, 90.0] {
            let at_rest = rest(&elbow, angle)?;
            let forces: &[f64] = if angle == 0.0 {
                &[100.0, 250.0, 500.0, 1000.0]
            } else {
                &[100.0]
            };
            for force in forces {
                match axial(&elbow, &at_rest, *force)? {
                    Some((q, state)) => {
                        let share = 100.0 * radial_share(&elbow, &q, &state)?;
                        let radial = state.humeroradial.map_or(0.0, |c| c.area * 1e6);
                        let ulnar = state.humeroulnar.area * 1e6;
                        println!(
                            "{} {angle:3.0}° {force:4.0} N: radial share {share:.1} % (50-60) {}; area radiocapitellar {radial:.0} mm² (76 ± 27) {}, ulnotrochlear {ulnar:.0} mm² (77 ± 33) {}; peak pressure {:.2} / {:.2} MPa",
                            name(which),
                            mark(Some(share), 50.0, 60.0),
                            if *force == 100.0 { mark(Some(radial), 49.0, 103.0) } else { "-" },
                            if *force == 100.0 { mark(Some(ulnar), 44.0, 110.0) } else { "-" },
                            state.humeroradial.map_or(0.0, |c| c.peak_pressure * 1e-6),
                            state.humeroulnar.peak_pressure * 1e-6
                        );
                    }
                    None => println!("{} {angle:3.0}° {force:4.0} N: no balance", name(which)),
                }
            }
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// R14l: the posterior-bundle fan (section 2.3), issue I18.

fn strains(elbow: &RealElbow, q: &DVector<f64>) -> Result<Vec<(String, f64)>, Box<dyn Error>> {
    Ok(elbow
        .state(q)?
        .ligaments
        .into_iter()
        .map(|(name, bundle)| (name, bundle.strain))
        .collect())
}

#[test]
#[ignore = "long: run with --ignored --nocapture; the outputs are logged in docs/plans/accurate-arm-baseline/reports/joint-round-seating-ligaments.md"]
fn posterior_bundle_fan_against_r14l() -> TestResult {
    // (a) unloaded, every sub-band slack up to 60° (camp2018, regan1991);
    // (b) dropped as a bundle-only criterion in joint round 3 (R16 section
    //     3: the 0.9-1.3 N·m/° was a post-slack slope of whole cadaver
    //     preparations, the model's a secant from rest); the 90° test is now
    //     `valgus_rigs_at_90_against_roth_and_solitro`;
    // (c) at 145° under 2 N·m either way every sub-band below the derived
    //     9.4 % (R14l section 2.2, derived);
    // (d) unloaded, every sub-band recruited (first strained, 5° steps)
    //     between 80° and 120° (terzini2017's 80 and 100°, extended as
    //     R14l section 2.3 recommends; constructed).
    // PB_GROUPS picks the variants ('+'-separated, `none` for the single
    // bundle); by default the single bundle, the fan, the wrapped fan
    // (joint round 2) and its late sensitivity variant. A variant ending in
    // `@θ` is a bound, not a model: every posterior sub-band's zero-load
    // length is set to its length in the balanced rest at θ degrees, so all
    // of them are just taut there with no pretension.
    let variants: Vec<String> = std::env::var("PB_GROUPS")
        .unwrap_or_else(|_| "none+pb_fan+pb_wrap+pb_wrap_late+pb_fan@90+pb_wrap@90".into())
        .split('+')
        .map(String::from)
        .collect();
    for label in &variants {
        let (names, taut_at) = match label.split_once('@') {
            Some((names, angle)) => (names, Some(angle.parse::<f64>()?)),
            None => (label.as_str(), None),
        };
        let groups: Vec<&str> = names
            .split(',')
            .filter(|g| !g.is_empty() && *g != "none")
            .collect();
        let groups = groups.as_slice();
        let mut seated = definition(Which::Seated)?;
        if let Some(angle) = taut_at {
            let elbow = model_of(seated.clone(), groups, &[], None)?;
            let state = elbow.state(&rest(&elbow, angle)?)?;
            for ligament in &mut seated.ligaments {
                if let Some((_, bundle)) = state
                    .ligaments
                    .iter()
                    .find(|(n, _)| *n == ligament.name && n.starts_with("mcl_posterior_bundle"))
                {
                    ligament.zero_load_length = bundle.length;
                }
            }
        }
        let elbow = model_of(seated.clone(), groups, &[], None)?;
        let c = elbow.coordinates;
        let posterior = |found: &[(String, f64)]| -> f64 {
            found
                .iter()
                .filter(|(n, _)| n.starts_with("mcl_posterior_bundle"))
                .map(|(_, s)| *s)
                .fold(f64::NEG_INFINITY, f64::max)
        };
        // (a) and (d)
        let mut q = at_flexion(&elbow, 0.0);
        let mut slack_to_60 = true;
        let mut table = String::new();
        let mut recruited: Vec<(String, Option<f64>)> = Vec::new();
        for step in 2..=28 {
            let angle = 5.0 * f64::from(step);
            q[c.flexion] = f64::to_radians(angle);
            q = balance(&elbow, &q, &c.loose(), &Loads::default())?.ok_or("no rest")?;
            let found = strains(&elbow, &q)?;
            for (band, strain) in found
                .iter()
                .filter(|(n, _)| n.starts_with("mcl_posterior_bundle"))
            {
                let taut = (*strain > 0.0).then_some(angle);
                match recruited.iter_mut().find(|(n, _)| n == band) {
                    Some(entry) => entry.1 = entry.1.or(taut),
                    None => recruited.push((band.clone(), taut)),
                }
            }
            let largest = posterior(&found);
            if angle <= 60.0 {
                slack_to_60 &= largest < 0.0;
            }
            if [10.0, 30.0, 60.0, 90.0, 120.0, 140.0].contains(&angle) {
                table.push_str(&format!(" {angle:.0}° {:+.1}%", 100.0 * largest));
            }
        }
        let recruitment: Vec<String> = recruited
            .iter()
            .map(|(_, at)| at.map_or("never".into(), |a| format!("{a:.0}°")))
            .collect();
        let in_band = recruited
            .iter()
            .all(|(_, at)| at.is_some_and(|a| (80.0..=120.0).contains(&a)));
        // (c)
        let end = elbow.arm.coordinates[c.flexion].range[1].to_degrees();
        let mut worst: f64 = f64::NEG_INFINITY;
        let mut unbalanced = 0;
        for moment in [0.0, 2.0, -2.0] {
            let loads = Loads {
                coordinate_forces: vec![(c.valgus, moment)],
                ..Loads::default()
            };
            let start = rest(&elbow, 140.0)?;
            let mut at = start.clone();
            at[c.flexion] = end.to_radians();
            match balance(&elbow, &at, &c.loose(), &loads)? {
                Some(q) => worst = worst.max(posterior(&strains(&elbow, &q)?)),
                None => unbalanced += 1,
            }
        }
        println!(
            "[{label}]: largest posterior strain unloaded:{table}; (a) slack to 60° {}; (c) at {end:.1}° under ±2 N·m largest strain {:.1} % (< 9.4 % derived) {}{}; (d) recruited at {} (80-120°) {}",
            if slack_to_60 { "pass" } else { "FAIL" },
            100.0 * worst,
            mark(Some(worst), f64::NEG_INFINITY, 0.094),
            if unbalanced > 0 {
                format!(" ({unbalanced} of 3 loads found no balance: FAIL)")
            } else {
                String::new()
            },
            recruitment.join(", "),
            if in_band { "pass" } else { "FAIL" }
        );
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// R14l sections 1.3 and 3.5: cut states, capsule and the lateral side;
// issue I19.

#[test]
#[ignore = "long: run with --ignored --nocapture; the outputs are logged in docs/plans/accurate-arm-baseline/reports/joint-round-seating-ligaments.md"]
fn how_much_of_the_cut_anterior_bundle_laxity_is_free_internal_rotation() -> TestResult {
    // I19: with the anterior bundle cut the atlas elbow opened 25.8° under
    // 2 N·m at 30°. Cutting it couples valgus with internal rotation
    // (floris1998, abstract: 18.5° internal-rotation laxity). Here the same
    // test with the axial turn free (as in real_elbow.rs) and held at rest.
    for which in [Which::Atlas, Which::Seated] {
        let cut = model(which, &[], &["mcl_anterior_bundle"])?;
        let c = cut.coordinates;
        let free = c.loose();
        let held: Vec<usize> = free.iter().copied().filter(|i| *i != c.axial).collect();
        for angle in [30.0, 60.0, 90.0] {
            let with = opening(&cut, angle, 2.0, &free)?;
            let without = opening(&cut, angle, 2.0, &held)?;
            println!(
                "{} AB cut, {angle:.0}°, 2 N·m: axial turn free: valgus {} with axial turn {}; axial turn held: valgus {}",
                name(which),
                shown(with.map(|(v, _)| v)),
                shown(with.map(|(_, a)| a)),
                shown(without.map(|(v, _)| v)),
            );
        }
    }
    Ok(())
}

#[test]
#[ignore = "long: run with --ignored --nocapture; the outputs are logged in docs/plans/accurate-arm-baseline/reports/joint-round-seating-ligaments.md"]
fn cut_states_against_r14l() -> TestResult {
    // GROUPS picks the variants (comma-separated lists joined by '+', e.g.
    // GROUPS=none+pb_fan+capsule+pb_fan,capsule,extensor); ELBOWS=atlas,seated.
    let variants: Vec<Vec<String>> = std::env::var("GROUPS")
        .unwrap_or_else(|_| "none+pb_fan+capsule+extensor+pb_fan,capsule,extensor".into())
        .split('+')
        .map(|v| {
            v.split(',')
                .filter(|g| !g.is_empty() && *g != "none")
                .map(String::from)
                .collect()
        })
        .collect();
    for which in [Which::Atlas, Which::Seated] {
        if !common::wanted("ELBOWS", name(which).trim()) {
            continue;
        }
        for groups in variants
            .iter()
            .filter(|g| which == Which::Seated || g.is_empty())
        {
            let g: Vec<&str> = groups.iter().map(String::as_str).collect();
            let label = format!("{} [{}]", name(which), g.join(","));
            let intact = model(which, &g, &[])?;
            // C3 and the intact values: 2 N·m at 30/60/90/120°.
            let ab_cut = model(which, &g, &["mcl_anterior_bundle"])?;
            for (angle, gain) in [(30.0, 1.6), (60.0, 2.8), (90.0, 3.2), (120.0, 3.0)] {
                let base = valgus(&intact, angle, 2.0)?;
                let opened = valgus(&ab_cut, angle, 2.0)?;
                let added = base.zip(opened).map(|(b, o)| o - b);
                println!(
                    "{label} C3 {angle:3.0}°: intact valgus {}, AB cut {} (gain {}; Callaway {gain:.1}°{})",
                    shown(base),
                    shown(opened),
                    shown(added),
                    if angle == 30.0 {
                        format!("; total 6.4-12.2° derived {}", mark(opened, 6.4, 12.2))
                    } else {
                        String::new()
                    }
                );
            }
            // C4 (AB lost at 90°) is replaced by the copies of the two
            // cadaver rigs in `valgus_rigs_at_90_against_roth_and_solitro`
            // (joint round 3, R16 section 3).
            // C5: whole MCL cut: finite, ≤ about 20° at 60-70°.
            let mcl_cut = model(which, &g, &["mcl"])?;
            let at_65 = valgus(&mcl_cut, 65.0, 2.0)?;
            println!(
                "{label} C5 whole MCL cut 65°: valgus {} (finite, ≤ 20°) {}",
                shown(at_65),
                mark(at_65, 0.0, 20.0)
            );
            // C1: capsule cut, ligaments intact, 0.75 N·m: no change (0.5°,
            // chosen); only where the capsule is a group.
            if g.contains(&"capsule") {
                let without: Vec<&str> = g.iter().copied().filter(|x| *x != "capsule").collect();
                let uncapsuled = model(which, &without, &[])?;
                for (angle, moment) in [(30.0, 0.75), (30.0, -0.75), (90.0, 0.75), (90.0, -0.75)] {
                    let with = valgus(&intact, angle, moment)?;
                    let cut = valgus(&uncapsuled, angle, moment)?;
                    let change = with.zip(cut).map(|(a, b)| (b - a).abs());
                    println!(
                        "{label} C1 capsule cut {angle:.0}° {moment:+.2} N·m: {} → {} (no change, ≤ 0.5° chosen) {}",
                        shown(with),
                        shown(cut),
                        mark(change, 0.0, 0.5)
                    );
                }
            }
            // L1: RCL alone, LUCL alone cut: no significant change (1°, chosen).
            for (cut_name, angle) in [("lcl_radial", 30.0), ("lcl_lateral_ulnar", 30.0)] {
                let cut = model(which, &g, &[cut_name])?;
                for moment in [2.0, -2.0] {
                    let a = valgus(&intact, angle, moment)?;
                    let b = valgus(&cut, angle, moment)?;
                    let change = a.zip(b).map(|(a, b)| (b - a).abs());
                    println!(
                        "{label} L1 {cut_name} cut {angle:.0}° {moment:+.0} N·m: {} → {} (no significant change, ≤ 1° chosen) {}",
                        shown(a),
                        shown(b),
                        mark(change, 0.0, 1.0)
                    );
                }
            }
            // The lateral side: intact varus and whole LCL cut at 30°.
            let lcl_cut = model(which, &g, &["lcl"])?;
            println!(
                "{label} varus 30° 2 N·m: intact {}; whole LCL cut {} (olsen1996: finite)",
                shown(valgus(&intact, 30.0, -2.0)?),
                shown(valgus(&lcl_cut, 30.0, -2.0)?)
            );
        }
    }
    Ok(())
}
