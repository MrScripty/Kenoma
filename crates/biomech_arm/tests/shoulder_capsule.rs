//! The glenohumeral capsule's passive moment against measured end-range
//! checks (capsule round C1, `reports/capsule-c1.md`): the committed lines
//! with their calibrated sheet factor, and the staged membrane
//! ([`biomech_arm::capsule_membrane`]) with none.
//!
//! **The checks.** Capsule-only cadaver rigs, every muscle removed:
//! - `southgate2009` (full; author's postprint): 9 unpaired shoulders, 5
//!   men, 47 to 70 years (one lost, 8 analysed; not split by sex). The
//!   humerus turned by ±1 N·m about its long axis, no compression, at 0, 30,
//!   60 and 90° of glenohumeral abduction in the plane of the scapula
//!   (Table 1). Rotation is counted from where the joint rests unloaded,
//!   offset so that each specimen's neutral curve averages to nought.
//! - `moore2010` and `drury2011` (full): 3 N·m turned two male shoulders
//!   to 52 and 57.3° of external rotation at 60° of abduction (the lines'
//!   fitted point; a check for the membrane).
//!
//! Capsule round C2 (`reports/capsule-c2.md`) adds the fibre-reinforced
//! membrane, staged in `models/arm/capsule-fibre-membrane.json`, and runs
//! every check on the three models.
//!
//! **How the model is read.** Postures are against the scapula as the
//! builder reads them (`biomech_arm::scapular_posture`: abduction in the
//! plane of the glenoid's long axis and its normal, about the plane of the
//! scapula; rotation of the elbow's axis from the glenoid's normal). The
//! moment about that rotation is the capsule's joint forces times the
//! pose's change with rotation (a finite difference), so the shoulder's
//! moving girdle is included. Southgate's neutral is the humerus along the
//! scapula's medial border; the model's is along the glenoid's long axis
//! (judged close enough: the totals do not depend on it). Southgate's rig
//! left the head free to translate; the model's joint is a ball.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::model::Tendon;
use biomech_arm::capsule_membrane::{BalanceSettings, CapsuleMembrane};
use biomech_arm::definition::{ArmDefinition, CapsuleMembraneDefinition};
use biomech_arm::girdle::capsule_lines;
use biomech_arm::scapular_posture::ScapularPosture;
use biomech_arm::{Arm, Girdle};
use common::TestResult;
use nalgebra::{DVector, Vector3};

/// Within this many SD of the measured mean, as the other measured tests.
const Z_BAND: f64 = 2.0;

/// The arm with the moving girdle, read through the variants.
fn girdle_arm() -> Result<Arm, Box<dyn Error>> {
    Ok(Arm::assemble_with(
        common::variant::arm_definition()?,
        Tendon::Rigid,
        Girdle::Rhythm,
    )?)
}

/// The committed membrane of `model`, staged in
/// `models/arm/capsule-membrane.json` (isotropic) or
/// `models/arm/capsule-fibre-membrane.json` (fibre-reinforced) while it is
/// off (the builder keeps both out of `arm.json`), or the one in the
/// definition (a variant with it on) if it is of that kind.
fn membrane_definition(
    definition: &ArmDefinition,
    model: Model,
) -> Result<CapsuleMembraneDefinition, Box<dyn Error>> {
    let fibre = model == Model::FibreMembrane;
    if let Some(found) = definition
        .girdle
        .as_ref()
        .and_then(|g| g.capsule_membrane.as_ref())
        .filter(|m| m.triangles.first().is_some_and(|t| t.fibre.is_some()) == fibre)
    {
        return Ok(found.clone());
    }
    let file = if fibre {
        "capsule-fibre-membrane.json"
    } else {
        "capsule-membrane.json"
    };
    let mut path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../models/arm")
        .join(file);
    // A fibre-reinforced membrane built elsewhere (another construction
    // posture, for the report's sensitivity runs), when named.
    if let (true, Ok(other)) = (fibre, std::env::var("KENOMA_CAPSULE_FIBRE_JSON")) {
        path = std::path::PathBuf::from(other);
    }
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(serde_json::from_str(&text)?)
}

/// Which capsule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Model {
    /// The six lines, the four tissue-law ones scaled by the sheet factor.
    Lines,
    /// The membrane, with the lines it does not replace (the superior
    /// glenohumeral and coracohumeral ligaments, measured stiffnesses).
    Membrane,
    /// Capsule round C2: the fibre-reinforced membrane, with the same lines.
    FibreMembrane,
}

/// The capsule of one model on one arm, with the last balance kept as the
/// next one's start.
struct Capsule<'a> {
    arm: &'a Arm,
    model: Model,
    membrane: Option<CapsuleMembrane>,
    replaced: Vec<String>,
    posture: ScapularPosture,
    warm: Option<Vec<Vector3<f64>>>,
}

impl<'a> Capsule<'a> {
    fn new(arm: &'a Arm, model: Model) -> Result<Self, Box<dyn Error>> {
        arm.definition.girdle.as_ref().ok_or("no girdle")?;
        let (membrane, replaced) = match model {
            Model::Lines => (None, Vec::new()),
            Model::Membrane | Model::FibreMembrane => {
                let definition = membrane_definition(&arm.definition, model)?;
                (
                    Some(CapsuleMembrane::new(
                        &definition,
                        &arm.bodies,
                        arm.model.skeleton().link_count(),
                    )?),
                    definition.replaces.clone(),
                )
            }
        };
        Ok(Self {
            arm,
            model,
            membrane,
            replaced,
            posture: ScapularPosture::of(arm)?,
            warm: None,
        })
    }

    /// The capsule's joint forces in pose `q`.
    fn joint_forces(&mut self, q: &DVector<f64>) -> Result<DVector<f64>, Box<dyn Error>> {
        let girdle = self.arm.definition.girdle.as_ref().ok_or("no girdle")?;
        let skeleton = self.arm.model.skeleton();
        let mut total = DVector::zeros(q.len());
        for line in capsule_lines(girdle, &self.arm.bodies)? {
            if self.replaced.contains(&line.name) {
                continue;
            }
            let state = line.path.state(skeleton, q)?;
            let (tension, _) = line.tension(state.length);
            for (t, m) in total.iter_mut().zip(state.moment_arms.iter()) {
                *t += tension * m;
            }
        }
        if let Some(membrane) = &self.membrane {
            let (forces, balance) = match membrane.joint_forces(skeleton, q, self.warm.as_deref()) {
                Ok(found) => found,
                Err(_) => membrane.joint_forces(skeleton, q, None)?,
            };
            total += forces;
            self.warm = Some(balance.positions);
        }
        Ok(total)
    }

    /// The pose at `abduction` and `rotation` against the scapula
    /// (degrees, internal positive).
    fn pose(&self, abduction: f64, rotation: f64) -> Result<DVector<f64>, Box<dyn Error>> {
        Ok(self
            .posture
            .pose(self.arm, abduction.to_radians(), rotation.to_radians())?)
    }

    /// The capsule's moment towards internal rotation against the scapula
    /// (N·m) at `abduction` and `rotation` (degrees): the joint forces'
    /// work per radian of that rotation.
    fn moment(&mut self, abduction: f64, rotation: f64) -> Result<f64, Box<dyn Error>> {
        let step = 0.05;
        let q = self.pose(abduction, rotation)?;
        let plus = self.pose(abduction, rotation + step)?;
        let minus = self.pose(abduction, rotation - step)?;
        let rate = (plus - minus) / (2.0 * step.to_radians());
        let forces = self.joint_forces(&q)?;
        Ok(forces.dot(&rate))
    }

    /// The rotation (degrees) nearest the middle of the slack range at
    /// `abduction`: the coarse grid point of smallest moment.
    fn slack_middle(&mut self, abduction: f64) -> Result<f64, Box<dyn Error>> {
        let mut best = (f64::INFINITY, 0.0);
        let mut rotation = 90.0;
        self.warm = None;
        while rotation >= -100.0 {
            let m = self.moment(abduction, rotation)?.abs();
            if m < best.0 {
                best = (m, rotation);
            }
            rotation -= 10.0;
        }
        self.warm = None;
        Ok(best.1)
    }

    /// The moment curve at `abduction`: rotations (degrees, internal
    /// positive) and moments, swept from the slack middle in steps of
    /// [`STEP`] each way until the moment passes `external` against external
    /// rotation and `internal` against internal rotation, each balance
    /// started from the last; sorted by rotation.
    fn curve(
        &mut self,
        abduction: f64,
        external: f64,
        internal: f64,
    ) -> Result<Curve, Box<dyn Error>> {
        let middle = self.slack_middle(abduction)?;
        let mut points = Vec::new();
        for (direction, limit) in [(-1.0, external), (1.0, -internal)] {
            self.warm = None;
            let mut rotation = middle;
            let mut reached = false;
            for _ in 0..90 {
                let m = self.moment(abduction, rotation)?;
                points.push((rotation, m));
                if (direction < 0.0 && m >= limit) || (direction > 0.0 && m <= limit) {
                    reached = true;
                    break;
                }
                rotation += direction * STEP;
            }
            if !reached {
                return Err(format!(
                    "{:?}: at {abduction}° of abduction the moment does not reach {limit} N·m \
                     within 90 steps of {middle}°",
                    self.model
                )
                .into());
            }
        }
        points.sort_by(|a, b| a.0.total_cmp(&b.0));
        points.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-9);
        Ok(Curve { middle, points })
    }
}

/// The membrane the ignored diagnostics read: `KENOMA_CAPSULE_MODEL=fibre`
/// for the fibre-reinforced one, otherwise the isotropic one.
fn diagnostic_model() -> Model {
    match std::env::var("KENOMA_CAPSULE_MODEL").as_deref() {
        Ok("fibre") => Model::FibreMembrane,
        _ => Model::Membrane,
    }
}

/// Rotation step of the swept curves, degrees.
const STEP: f64 = 2.0;

/// A swept moment curve: rotations (degrees, internal positive) and the
/// capsule's moment towards internal rotation (N·m), sorted by rotation.
struct Curve {
    middle: f64,
    points: Vec<(f64, f64)>,
}

impl Curve {
    /// The rotation at which the moment first reaches `target`, going out
    /// from the slack middle (towards external rotation for a positive
    /// target), by linear interpolation between swept points.
    fn rotation_at(&self, target: f64) -> Result<f64, Box<dyn Error>> {
        let start = self
            .points
            .iter()
            .position(|(r, _)| (*r - self.middle).abs() < 1e-9)
            .ok_or("the slack middle is not on the curve")?;
        let order: Vec<usize> = if target >= 0.0 {
            (0..=start).rev().collect()
        } else {
            (start..self.points.len()).collect()
        };
        for pair in order.windows(2) {
            let (a, b) = (self.points[pair[0]], self.points[pair[1]]);
            if (a.1 - target) * (b.1 - target) <= 0.0 && a.1 != b.1 {
                return Ok(a.0 + (target - a.1) / (b.1 - a.1) * (b.0 - a.0));
            }
        }
        Err(format!("no swept rotation reaches {target} N·m").into())
    }

    /// The ends of the ±1 N·m range: (external end, internal end).
    fn ends(&self) -> Result<(f64, f64), Box<dyn Error>> {
        Ok((self.rotation_at(1.0)?, self.rotation_at(-1.0)?))
    }
}

fn z(found: f64, (mean, sd): MeanSd) -> f64 {
    (found - mean) / sd
}

/// Southgate's Table 1, the plane of the scapula, ±1 N·m: abduction, then
/// external rotation, internal rotation (negative) and the total, each a
/// mean and SD in degrees.
/// A measured mean and SD, degrees.
type MeanSd = (f64, f64);

const SOUTHGATE: [(f64, MeanSd, MeanSd, MeanSd); 4] = [
    (0.0, (60.0, 12.0), (-58.0, 11.0), (118.0, 22.0)),
    (30.0, (73.0, 20.0), (-67.0, 13.0), (140.0, 31.0)),
    (60.0, (79.0, 26.0), (-55.0, 22.0), (134.0, 46.0)),
    (90.0, (75.0, 30.0), (-18.0, 24.0), (93.0, 50.0)),
];

/// The mean of the rotations at −1.0, −0.9, … , +1.0 N·m on `neutral`, the
/// rest (0 N·m) halfway between its ±0.1 N·m rotations.
fn neutral_zero(neutral: &Curve) -> Result<f64, Box<dyn Error>> {
    let mut sum = 0.5 * (neutral.rotation_at(0.1)? + neutral.rotation_at(-0.1)?);
    for k in 1..=10 {
        let target = 0.1 * f64::from(k);
        sum += neutral.rotation_at(target)? + neutral.rotation_at(-target)?;
    }
    Ok(sum / 21.0)
}

/// Compares one model with `southgate2009`; the failures, by name.
fn against_southgate(model: Model) -> Result<Vec<String>, Box<dyn Error>> {
    let arm = girdle_arm()?;
    let mut capsule = Capsule::new(&arm, model)?;
    let mut outside = Vec::new();
    // The neutral's zero, as Southgate's: the mean of the rotations at
    // −1.0, −0.9, … , +1.0 N·m with the arm at 0° of abduction. The rest
    // (0 N·m) is the middle of the model's slack range, taken as halfway
    // between its ±0.1 N·m rotations (Southgate zeroed each joint where it
    // rested unloaded).
    let neutral = capsule.curve(0.0, 1.0, 1.0)?;
    let zero = match neutral_zero(&neutral) {
        Ok(zero) => {
            println!(
                "{model:?}: the neutral's zero (mean of the 21 rotations, internal positive) \
                 {zero:+.1}°"
            );
            Some(zero)
        }
        Err(error) => {
            // No slack range at 0°: the ends against the zero cannot be read.
            let smallest = neutral
                .points
                .iter()
                .map(|(_, m)| m.abs())
                .fold(f64::INFINITY, f64::min);
            println!(
                "{model:?}: no neutral zero ({error}); the smallest moment at 0° of abduction is \
                 {smallest:.2} N·m"
            );
            outside.push(format!(
                "no slack range at 0° (smallest moment {smallest:.2} N·m)"
            ));
            None
        }
    };
    println!(
        "{model:?}: abduction, external / internal / total against southgate2009 (degrees; z)"
    );
    for (abduction, er, ir, total) in SOUTHGATE {
        let found = if abduction == 0.0 {
            neutral.ends()
        } else {
            capsule.curve(abduction, 1.0, 1.0).and_then(|c| c.ends())
        };
        let (external, internal) = match found {
            Ok(ends) => ends,
            Err(error) => {
                println!("  {abduction:>4.0}°: not read ({error})");
                outside.push(format!("{abduction}° not read"));
                continue;
            }
        };
        // Southgate's external rotation is positive, internal negative.
        let zero = zero.unwrap_or(f64::NAN);
        let found_er = zero - external;
        let found_ir = zero - internal;
        let found_total = internal - external;
        let scores = [z(found_er, er), z(found_ir, ir), z(found_total, total)];
        println!(
            "  {abduction:>4.0}°: {found_er:6.1} ({:.0} ± {:.0}; z {:+.1}) / {found_ir:6.1} ({:.0} ± \
             {:.0}; z {:+.1}) / {found_total:6.1} ({:.0} ± {:.0}; z {:+.1})",
            er.0, er.1, scores[0], ir.0, ir.1, scores[1], total.0, total.1, scores[2]
        );
        for (label, score) in ["external", "internal", "total"].iter().zip(scores) {
            if score.is_nan() || score.abs() > Z_BAND {
                outside.push(format!("{abduction}° {label} z {score:+.1}"));
            }
        }
    }
    Ok(outside)
}

#[test]
fn the_capsule_lines_rotation_range_against_southgate_2009() -> TestResult {
    let outside = against_southgate(Model::Lines)?;
    assert!(
        outside.is_empty(),
        "the lines' ±1 N·m range outside two SD of southgate2009: {}",
        outside.join("; ")
    );
    Ok(())
}

#[test]
fn the_capsule_membrane_rotation_range_against_southgate_2009() -> TestResult {
    let outside = against_southgate(Model::Membrane)?;
    assert!(
        outside.is_empty(),
        "the membrane's ±1 N·m range outside two SD of southgate2009: {}",
        outside.join("; ")
    );
    Ok(())
}

#[test]
fn the_capsule_fibre_membrane_rotation_range_against_southgate_2009() -> TestResult {
    let outside = against_southgate(Model::FibreMembrane)?;
    assert!(
        outside.is_empty(),
        "the fibre-reinforced membrane's ±1 N·m range outside two SD of southgate2009: {}",
        outside.join("; ")
    );
    Ok(())
}

/// The external rotation (degrees) at which the capsule holds 3 N·m at
/// 60° of abduction, with the moment there of the measured 54.7°.
fn at_three_newton_metres(model: Model) -> Result<(f64, f64), Box<dyn Error>> {
    let arm = girdle_arm()?;
    let mut capsule = Capsule::new(&arm, model)?;
    let at_measured = capsule.moment(60.0, -54.7)?;
    let curve = capsule.curve(60.0, 3.0, 0.1)?;
    Ok((-curve.rotation_at(3.0)?, at_measured))
}
#[test]
fn the_capsule_membrane_holds_3_nm_where_moore_and_drury_measured_it() -> TestResult {
    // moore2010 (full): 52° of external rotation under 3 N·m at 60° of
    // abduction, capsule and coracohumeral ligament only, one male
    // shoulder; drury2011 (full): 51.8 and 57.3° in models of two male
    // shoulders, the first Moore's. Mean of the two shoulders 54.7°. The
    // spread of two shoulders is no SD, so the band is southgate2009's SD of
    // the external end at 60° of abduction, 26° (8 shoulders; judged: the
    // same quantity, the end of external rotation under a fixed moment).
    // The lines' sheet factor is fitted here, so for them this is no check.
    // Capsule round C2: the fibre-reinforced membrane too.
    let mut outside = Vec::new();
    for model in [Model::Lines, Model::Membrane, Model::FibreMembrane] {
        let (external, at_measured) = at_three_newton_metres(model)?;
        let score = z(external, (54.7, 26.0));
        println!(
            "{model:?}: 3 N·m at {external:.1}° of external rotation (measured 54.7; z {score:+.1}); \
             {at_measured:.2} N·m at 54.7°"
        );
        if model != Model::Lines && score.abs() > Z_BAND {
            outside.push(format!(
                "{model:?} holds 3 N·m at {external:.1}° of external rotation, z {score:+.1} \
                 against 54.7 (SD 26)"
            ));
        }
    }
    assert!(outside.is_empty(), "{}", outside.join("; "));
    Ok(())
}

/// The capsule's joint forces about the shoulder's coordinates at the
/// reference pose and in the whole-arm task's target posture.
fn at_rest_and_in_mid_range(model: Model) -> Result<(f64, f64), Box<dyn Error>> {
    let arm = girdle_arm()?;
    let mut capsule = Capsule::new(&arm, model)?;
    let rotation = arm.coordinate("shoulder_rotation").ok_or("no rotation")?;
    let rest = arm.reference_pose();
    let at_rest = capsule.joint_forces(&rest)?;
    let target = common::pose(
        &arm,
        &[
            ("shoulder_flexion", 50.0),
            ("shoulder_abduction", 20.0),
            ("shoulder_rotation", 20.0),
            ("elbow_flexion", 80.0),
        ],
    )?;
    capsule.warm = None;
    let in_target = capsule.joint_forces(&target)?;
    println!(
        "{model:?} and kept lines, N·m about the shoulder's coordinates: at rest {:?}; in the \
         target posture {:?}",
        at_rest
            .rows(0, 3)
            .iter()
            .map(|v| format!("{v:.3}"))
            .collect::<Vec<_>>(),
        in_target
            .rows(0, 3)
            .iter()
            .map(|v| format!("{v:.3}"))
            .collect::<Vec<_>>()
    );
    Ok((at_rest[rotation], in_target[rotation]))
}

#[test]
fn the_capsule_membrane_is_silent_at_rest_and_in_mid_range() -> TestResult {
    // As the lines (R18c: in situ force nought in mid-range; debski1999,
    // sekiya2012): at the reference pose and in the whole-arm task's target
    // posture the membrane holds next to nothing.
    let (at_rest, in_target) = at_rest_and_in_mid_range(Model::Membrane)?;
    assert!(at_rest.abs() < 0.05, "{at_rest}");
    assert!(in_target.abs() < 0.05, "{in_target}");
    Ok(())
}

#[test]
fn the_capsule_fibre_membrane_is_silent_at_rest_and_in_mid_range() -> TestResult {
    // Capsule round C2: the same check of the fibre-reinforced membrane.
    let (at_rest, in_target) = at_rest_and_in_mid_range(Model::FibreMembrane)?;
    assert!(at_rest.abs() < 0.05, "{at_rest}");
    assert!(in_target.abs() < 0.05, "{in_target}");
    Ok(())
}

#[test]
#[ignore = "a measurement for the report (about ten minutes): the membrane's ranges with the per-specimen coefficients"]
fn the_capsule_membrane_with_the_per_specimen_coefficients() -> TestResult {
    // The averaged-curve fits (rainis2012, voycheck2010) are the default.
    // The per-specimen means are larger in C1: rainis2012 0.71 MPa and 3.2;
    // voycheck2010 (abstract) by sex, weighted equally: the pouch 0.255 MPa
    // and 7.95, the posterior capsule 0.415 MPa and 7.5.
    let mut definition = common::variant::arm_definition()?;
    let mut membrane = membrane_definition(&definition, Model::Membrane)?;
    for triangle in &mut membrane.triangles {
        let (c1, c2) = if (triangle.c1 - 0.16e6).abs() < 1.0 {
            (0.255e6, 7.95)
        } else if (triangle.c1 - 0.34e6).abs() < 1.0 {
            (0.415e6, 7.5)
        } else {
            (0.71e6, 3.2)
        };
        triangle.c1 = c1;
        triangle.c2 = c2;
    }
    membrane.on = false;
    definition
        .girdle
        .as_mut()
        .ok_or("no girdle")?
        .capsule_membrane = Some(membrane);
    let arm = Arm::assemble_with(definition, Tendon::Rigid, Girdle::Rhythm)?;
    let mut capsule = Capsule::new(&arm, Model::Membrane)?;
    for abduction in [0.0, 30.0, 60.0, 90.0] {
        let (external, internal) = capsule.curve(abduction, 1.0, 1.0)?.ends()?;
        println!(
            "per-specimen coefficients, {abduction}°: ends {external:+.1}° / {internal:+.1}°, total \
             {:.1}°",
            internal - external
        );
    }
    let rotation = capsule.curve(60.0, 3.0, 0.1)?.rotation_at(3.0)?;
    println!(
        "per-specimen coefficients: 3 N·m at {:.1}° of external rotation",
        -rotation
    );
    Ok(())
}

#[test]
#[ignore = "a diagnostic for the report: the membrane's strain by region under external rotation at 60° of abduction"]
fn the_capsule_membrane_under_external_rotation_by_region() -> TestResult {
    let arm = girdle_arm()?;
    let model = diagnostic_model();
    let mut capsule = Capsule::new(&arm, model)?;
    let definition = membrane_definition(&arm.definition, model)?;
    let region = |c1: f64, t: f64| -> usize {
        if (c1 - 0.16e6).abs() < 1.0 {
            2
        } else if (c1 - 0.34e6).abs() < 1.0 {
            3
        } else if t < 1.8e-3 {
            0
        } else {
            1
        }
    };
    let names = ["superior", "anterior", "inferior", "posterior"];
    let skeleton = arm.model.skeleton();
    let rotation = arm.coordinate("shoulder_rotation").ok_or("no rotation")?;
    let mut warm: Option<Vec<Vector3<f64>>> = None;
    let membrane = capsule.membrane.take().ok_or("no membrane")?;
    for k in 0..=26 {
        let external = 10.0 + 2.5 * f64::from(k);
        let q = capsule.pose(60.0, -external)?;
        let (forces, balance) = membrane.joint_forces(skeleton, &q, warm.as_deref())?;
        // The same balance carried on with a strict tolerance and no
        // acceptance of a stalled energy: how much the moment moves.
        let strict = membrane.clone().with_settings(BalanceSettings {
            tolerance: 1e-6,
            max_iterations: 1500,
            stall_decrease: 0.0,
        });
        match strict.joint_forces(skeleton, &q, Some(&balance.positions)) {
            Ok((f, b)) => println!(
                "  strict: {:.4} N·m after {} more iterations (residual {:.1e} N); default {:.4}",
                f[rotation], b.iterations, b.residual, forces[rotation]
            ),
            Err(error) => println!("  strict: {error}"),
        }
        let strains = membrane.strains(&balance);
        let mut by_region = [(0.0_f64, 0.0_f64, 0usize); 4];
        for (t, e) in definition.triangles.iter().zip(&strains) {
            let r = region(t.c1, t.thickness);
            by_region[r].0 = by_region[r].0.max(*e);
            by_region[r].1 += e.max(0.0);
            by_region[r].2 += 1;
        }
        println!(
            "ER {external:5.1}°: {:7.3} N·m, E {:.3e} J, {} iterations, residual {:.1e} N, \
             states {:?}, penetration {:.2} mm; largest / mean strain {}",
            forces[rotation],
            balance.energy,
            balance.iterations,
            balance.residual,
            balance.states,
            balance.penetration * 1e3,
            names
                .iter()
                .zip(by_region)
                .map(|(n, (m, s, c))| format!("{n} {:.3}/{:.3}", m, s / c.max(1) as f64))
                .collect::<Vec<_>>()
                .join(", ")
        );
        warm = Some(balance.positions);
    }
    Ok(())
}

#[test]
#[ignore = "a diagnostic for the report: meridian lengths of the membrane against the lines"]
fn the_capsule_membrane_meridians_against_the_lines() -> TestResult {
    let arm = girdle_arm()?;
    let model = diagnostic_model();
    let mut capsule = Capsule::new(&arm, model)?;
    let definition = membrane_definition(&arm.definition, model)?;
    let girdle = arm.definition.girdle.as_ref().ok_or("no girdle")?;
    let skeleton = arm.model.skeleton();
    let membrane = capsule.membrane.take().ok_or("no membrane")?;
    let along = definition
        .nodes
        .iter()
        .position(|n| n.bound.as_deref() == Some("humerus"))
        .ok_or("no humeral node")?;
    let around = definition.nodes.len() / (along + 1);
    let mut warm: Option<Vec<Vector3<f64>>> = None;
    for external in [10.0, 20.0, 30.0, 40.0, 54.7] {
        let q = capsule.pose(60.0, -external)?;
        let (_, balance) = membrane.joint_forces(skeleton, &q, warm.as_deref())?;
        let mut row = Vec::new();
        for k in (0..around).step_by(4) {
            let length = |x: &dyn Fn(usize) -> Vector3<f64>| -> f64 {
                (0..along)
                    .map(|j| (x(k * (along + 1) + j + 1) - x(k * (along + 1) + j)).norm())
                    .sum()
            };
            let now = length(&|n| balance.positions[n]);
            let reference = length(&|n| Vector3::from(definition.nodes[n].reference));
            // Straight chord between the ends now.
            let chord = (balance.positions[k * (along + 1) + along]
                - balance.positions[k * (along + 1)])
                .norm();
            row.push(format!(
                "{:.1}h {:.1}/{:.1}/{:.1}",
                12.0 * k as f64 / around as f64,
                now * 1e3,
                reference * 1e3,
                chord * 1e3
            ));
        }
        let mut lines = Vec::new();
        for line in capsule_lines(girdle, &arm.bodies)? {
            let state = line.path.state(skeleton, &q)?;
            lines.push(format!(
                "{} {:.1}/{:.1}",
                line.name,
                state.length * 1e3,
                line.zero_load_length * 1e3
            ));
        }
        println!(
            "ER {external}: meridians now/reference/chord mm: {}",
            row.join(", ")
        );
        println!("   lines now/zero-load mm: {}", lines.join(", "));
        warm = Some(balance.positions);
    }
    Ok(())
}

#[test]
#[ignore = "a diagnostic for the report: where the membrane is loaded with the arm at the side"]
fn the_capsule_membrane_at_rest_by_region() -> TestResult {
    let arm = girdle_arm()?;
    let model = diagnostic_model();
    let mut capsule = Capsule::new(&arm, model)?;
    let definition = membrane_definition(&arm.definition, model)?;
    let skeleton = arm.model.skeleton();
    let membrane = capsule.membrane.take().ok_or("no membrane")?;
    let along = definition
        .nodes
        .iter()
        .position(|n| n.bound.as_deref() == Some("humerus"))
        .ok_or("no humeral node")?;
    let around = definition.nodes.len() / (along + 1);
    let rest = arm.reference_pose();
    let (abduction, rotation) = capsule.posture.angles(&arm, &rest)?;
    println!(
        "rest: {:.1}° of abduction and {:.1}° of rotation against the scapula",
        abduction.to_degrees(),
        rotation.to_degrees()
    );
    for (label, q) in [
        ("rest", rest),
        ("0° abduction, 0° rotation", capsule.pose(0.0, 0.0)?),
        ("0° abduction, 30° internal", capsule.pose(0.0, 30.0)?),
        ("30° abduction, 0° rotation", capsule.pose(30.0, 0.0)?),
    ] {
        let (forces, balance) = membrane.joint_forces(skeleton, &q, None)?;
        let strains = membrane.strains(&balance);
        // Largest strain and tension-bearing triangles by meridian (every
        // sixth), with each meridian's length over its reference.
        let mut row = Vec::new();
        for k in (0..around).step_by(around / 12) {
            let first = 2 * k * along;
            let largest = strains[first..first + 2 * along]
                .iter()
                .copied()
                .fold(f64::NEG_INFINITY, f64::max);
            let length = |x: &dyn Fn(usize) -> Vector3<f64>| -> f64 {
                (0..along)
                    .map(|j| (x(k * (along + 1) + j + 1) - x(k * (along + 1) + j)).norm())
                    .sum()
            };
            let ratio = length(&|n| balance.positions[n])
                / length(&|n| Vector3::from(definition.nodes[n].reference));
            row.push(format!(
                "{:.0}h {:.2}/{:.2}",
                12.0 * k as f64 / around as f64,
                largest,
                ratio
            ));
        }
        println!(
            "{label}: joint forces {:?} N·m, E {:.3} J, states {:?}; by meridian, largest strain / \
             length over reference: {}",
            forces.rows(0, 3).iter().map(|v| format!("{v:.2}")).collect::<Vec<_>>(),
            balance.energy,
            balance.states,
            row.join(", ")
        );
    }
    Ok(())
}

#[test]
#[ignore = "a diagnostic for the report (capsule round C2): which part of the fibre-reinforced law carries the moment"]
fn the_capsule_fibre_membrane_by_part_of_its_law() -> TestResult {
    // The committed fibre-reinforced membrane, then the same with its
    // fibres alone (the matrix a millionth) and with its matrix alone (no
    // fibres, the law over the ratio): the moment about rotation against the
    // scapula in four postures. A diagnostic, not a fit: nothing is kept.
    let base = common::variant::arm_definition()?;
    let fibre = membrane_definition(&base, Model::FibreMembrane)?;
    let mut fibres_alone = fibre.clone();
    for t in &mut fibres_alone.triangles {
        if let Some(f) = &mut t.fibre {
            f.transverse_ratio = 1e6;
        }
    }
    let mut matrix_alone = fibre.clone();
    for t in &mut matrix_alone.triangles {
        if let Some(f) = t.fibre.take() {
            t.c1 /= f.transverse_ratio;
        }
    }
    let postures = [
        ("0° abd, 0°", 0.0, 0.0),
        ("0° abd, 30° ER", 0.0, -30.0),
        ("0° abd, 30° IR", 0.0, 30.0),
        ("30° abd, 30° ER", 30.0, -30.0),
        ("60° abd, 54.7° ER", 60.0, -54.7),
    ];
    for (label, membrane) in [
        ("as built", fibre),
        ("fibres alone", fibres_alone),
        ("matrix alone", matrix_alone),
    ] {
        let mut definition = base.clone();
        let mut on = membrane;
        on.on = false;
        // Read through the isotropic slot when the fibres are gone.
        let is_fibre = on.triangles.first().is_some_and(|t| t.fibre.is_some());
        definition
            .girdle
            .as_mut()
            .ok_or("no girdle")?
            .capsule_membrane = Some(on);
        let arm = Arm::assemble_with(definition, Tendon::Rigid, Girdle::Rhythm)?;
        let model = if is_fibre {
            Model::FibreMembrane
        } else {
            Model::Membrane
        };
        let mut capsule = Capsule::new(&arm, model)?;
        let mut row = Vec::new();
        for (name, abduction, rotation) in postures {
            capsule.warm = None;
            row.push(format!(
                "{name} {:.3}",
                capsule.moment(abduction, rotation)?
            ));
        }
        println!("{label}: N·m towards internal rotation: {}", row.join(", "));
    }
    Ok(())
}

#[test]
#[ignore = "a diagnostic for the report (capsule round C2): the membrane at rest balanced from a fresh start and by continuation from mid-range"]
fn the_capsule_membrane_at_rest_by_continuation() -> TestResult {
    // A balance started afresh in a pose far from the construction posture
    // may find a tangled local minimum; carried there in small steps from a
    // mid-range posture it should not. Both are printed (moment about the
    // rotation against the scapula, energy, iterations).
    let arm = girdle_arm()?;
    let model = diagnostic_model();
    let mut capsule = Capsule::new(&arm, model)?;
    let skeleton = arm.model.skeleton();
    let membrane = capsule.membrane.take().ok_or("no membrane")?;
    let rest = arm.reference_pose();
    let (rest_abduction, rest_rotation) = capsule.posture.angles(&arm, &rest)?;
    let targets = [
        (
            "rest",
            rest_abduction.to_degrees(),
            rest_rotation.to_degrees(),
        ),
        ("0° abduction, 0° rotation", 0.0, 0.0),
        ("0° abduction, 30° external", 0.0, -30.0),
    ];
    for (label, abduction, rotation) in targets {
        let q = capsule.pose(abduction, rotation)?;
        let rate = (capsule.pose(abduction, rotation + 0.05)?
            - capsule.pose(abduction, rotation - 0.05)?)
            / (2.0 * 0.05_f64.to_radians());
        let (fresh, fresh_balance) = membrane.joint_forces(skeleton, &q, None)?;
        println!(
            "{model:?} {label}: fresh start {:.3} N·m, E {:.4} J, {} iterations, states {:?}",
            fresh.dot(&rate),
            fresh_balance.energy,
            fresh_balance.iterations,
            fresh_balance.states
        );
        for (from_abduction, from_rotation) in [(60.0, -10.0), (30.0, 0.0)] {
            let mut warm: Option<Vec<Vector3<f64>>> = None;
            let steps = 40;
            let mut last = None;
            let mut restarts = 0;
            for k in 0..=steps {
                let t = f64::from(k) / f64::from(steps);
                let a = from_abduction + t * (abduction - from_abduction);
                let r = from_rotation + t * (rotation - from_rotation);
                let qk = capsule.pose(a, r)?;
                // A step whose carried balance stalls starts afresh, as the
                // force element does; such restarts are counted.
                let (forces, balance) = match membrane.joint_forces(skeleton, &qk, warm.as_deref())
                {
                    Ok(found) => found,
                    Err(_) => {
                        restarts += 1;
                        match membrane.joint_forces(skeleton, &qk, None) {
                            Ok(found) => found,
                            // Neither balances: the step is skipped and the
                            // next carried from the last that did.
                            Err(_) if k < steps => continue,
                            Err(error) => return Err(error.into()),
                        }
                    }
                };
                warm = Some(balance.positions.clone());
                last = Some((forces, balance));
            }
            let (forces, balance) = last.ok_or("no step")?;
            println!(
                "  carried from {from_abduction}°/{from_rotation}°: {:.3} N·m, E {:.4} J, states {:?} \
                 ({restarts} steps restarted)",
                forces.dot(&rate),
                balance.energy,
                balance.states
            );
        }
    }
    Ok(())
}
