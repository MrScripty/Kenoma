//! Helpers shared by the tests of the atlas arm: reading the published
//! measurements in `reference/measurements` and evaluating the model.

#![allow(dead_code)] // each test file uses its own subset

pub mod elbow_variant;
pub mod forearm_variant;
pub mod hand;
pub mod lp;
pub mod relaxed;
pub mod shape;
pub mod soft;
pub mod solver;
pub mod validity;
pub mod variant;

use std::collections::HashMap;
use std::error::Error;
use std::path::Path;

use biomech_arm::Arm;
use nalgebra::DVector;

pub type TestResult = Result<(), Box<dyn Error>>;

/// Tissue round 13's toggle `TISSUE_BIND` (`BodySettings::bind_by_area`):
/// `area` binds every attachment on bone by its footprint's area per cube
/// (cubes holding at least 0.1 of a face), `area:SHARE` at another share,
/// `vertex` by the cubes the footprint's vertices fall in. Unset, the
/// settings' own choice, `default`, stands (the vertex rule in
/// `BodySettings::with_spacing`).
pub fn bind_by_area(default: Option<f64>) -> Option<f64> {
    let Ok(text) = std::env::var("TISSUE_BIND") else {
        return default;
    };
    match text.split_once(':') {
        Some(("area", share)) => share.parse().ok().or(default),
        None if text == "area" => Some(biomech_arm::tissue_binding::DEFAULT_SHARE),
        None if text == "vertex" => None,
        _ => default,
    }
}

/// Tissue round 17's toggle `TISSUE_BIND_REACH` (`BodySettings::bind_reach`):
/// cube edges from the footprint's surface within which a chosen cube's
/// corners are bound, for the insertions held at their enthesis; `all:N`
/// for every insertion on bone; `cube` binds every corner (the rule
/// before). Unset, `default` stands. Returns the reach and whether it
/// applies everywhere.
pub fn bind_reach(default: Option<f64>) -> (Option<f64>, bool) {
    match std::env::var("TISSUE_BIND_REACH").as_deref() {
        Ok("cube") => (None, false),
        Ok(text) => match text.strip_prefix("all:") {
            Some(number) => (number.parse::<f64>().ok().or(default), true),
            None => (text.parse::<f64>().ok().or(default), false),
        },
        Err(_) => (default, false),
    }
}

/// Tissue round T29's toggle `TISSUE_ORIGIN_REACH`
/// (`BodySettings::bind_reach_origins`): `fleshy` holds the fleshy origins
/// on bone only at the corners within the bind reach of their footprint's
/// surface, `all` every origin on bone, `off` binds through every corner of
/// the cubes chosen (the rule before). Unset, `default` stands.
pub fn bind_reach_origins(
    default: biomech_arm::tissue_arm::OriginBinding,
) -> Result<biomech_arm::tissue_arm::OriginBinding, Box<dyn Error>> {
    use biomech_arm::tissue_arm::OriginBinding;
    match std::env::var("TISSUE_ORIGIN_REACH").as_deref() {
        Ok("fleshy") => Ok(OriginBinding::FleshyAtSurface),
        Ok("all") => Ok(OriginBinding::AllAtSurface),
        Ok("off") => Ok(OriginBinding::WholeCubes),
        Ok(text) => Err(format!("TISSUE_ORIGIN_REACH: `{text}` is not fleshy, all or off").into()),
        Err(_) => Ok(default),
    }
}

/// Tissue round T30's toggle `TISSUE_INSERTION`
/// (`BodySettings::anchored_insertions`): `anchor` holds the insertions of
/// `biomech_arm::tissue_arm::ANCHORED_INSERTIONS` by an anchor over their
/// footprint, `nodes` by bound nodes (the rule before). Unset, `default`
/// stands.
pub fn anchored_insertions(
    default: &'static [&'static str],
) -> Result<&'static [&'static str], Box<dyn Error>> {
    match std::env::var("TISSUE_INSERTION").as_deref() {
        Ok("anchor") => Ok(&biomech_arm::tissue_arm::ANCHORED_INSERTIONS),
        Ok("nodes") => Ok(&[]),
        Ok(text) => Err(format!("TISSUE_INSERTION: `{text}` is not anchor or nodes").into()),
        Err(_) => Ok(default),
    }
}

/// Tissue round T30's `TISSUE_ANCHOR_STIFFNESS` (pascals per metre,
/// `BodySettings::anchor_stiffness`). Unset, `default` stands.
pub fn anchor_stiffness(default: Option<f64>) -> Result<Option<f64>, Box<dyn Error>> {
    match std::env::var("TISSUE_ANCHOR_STIFFNESS") {
        Ok(text) => Ok(Some(text.parse().map_err(|_| {
            format!("TISSUE_ANCHOR_STIFFNESS: `{text}` is not a number")
        })?)),
        Err(_) => Ok(default),
    }
}

/// Tissue round 18's toggle `TISSUE_FASCIA` (`BodySettings::fascia`): the
/// parts of the fascia built as membranes, `sleeve`, `septa`, `forearm`,
/// `lacertus`, `all` or `none` (`biomech_arm::tissue_fascia::FasciaParts`).
/// Unset, `default` stands.
pub fn fascia(
    default: biomech_arm::tissue_fascia::FasciaParts,
) -> Result<biomech_arm::tissue_fascia::FasciaParts, Box<dyn Error>> {
    match std::env::var("TISSUE_FASCIA") {
        Ok(text) => biomech_arm::tissue_fascia::FasciaParts::parse(&text)
            .ok_or_else(|| format!("TISSUE_FASCIA: unknown part in `{text}`").into()),
        Err(_) => Ok(default),
    }
}

/// Soft-tissue round ST1's toggle `TISSUE_FILLER` (`BodySettings::filler`):
/// `on` or `off`. Unset, `default` stands.
pub fn filler(default: bool) -> Result<bool, Box<dyn Error>> {
    match std::env::var("TISSUE_FILLER").as_deref() {
        Ok("on") => Ok(true),
        Ok("off") => Ok(false),
        Ok(text) => Err(format!("TISSUE_FILLER: `{text}` is neither on nor off").into()),
        Err(_) => Ok(default),
    }
}

/// Soft-tissue rounds ST2/ST3's toggle `TISSUE_SOFT` (`BodySettings::soft`):
/// `skin`, `pads`, `all` or `none` (`biomech_arm::tissue_soft::SoftParts`).
/// Unset, `default` stands.
pub fn soft(
    default: biomech_arm::tissue_soft::SoftParts,
) -> Result<biomech_arm::tissue_soft::SoftParts, Box<dyn Error>> {
    match std::env::var("TISSUE_SOFT") {
        Ok(text) => biomech_arm::tissue_soft::SoftParts::parse(&text)
            .ok_or_else(|| format!("TISSUE_SOFT: unknown part in `{text}`").into()),
        Err(_) => Ok(default),
    }
}

/// Lane S1: `TISSUE_VOLUME=aggregate` gives each whole cube and the cut
/// cubes tied to it one volume law (`BodySettings::aggregate_volume`),
/// `cube` one per cube; unset, `default`.
pub fn aggregate_volume(default: bool) -> Result<bool, Box<dyn Error>> {
    match std::env::var("TISSUE_VOLUME").as_deref() {
        Ok("aggregate") => Ok(true),
        Ok("cube") => Ok(false),
        Ok(text) => Err(format!("TISSUE_VOLUME: `{text}` is neither aggregate nor cube").into()),
        Err(_) => Ok(default),
    }
}

/// Tissue round T26: `TISSUE_TENDON_FORCE=whole|inserted`, the force an
/// internal tendon's cubes are scaled to in each station
/// (`BodySettings::internal_tendon_force`); unset, `default`.
pub fn internal_tendon_force(
    default: biomech_arm::tissue_arm::InternalTendonForce,
) -> Result<biomech_arm::tissue_arm::InternalTendonForce, Box<dyn Error>> {
    use biomech_arm::tissue_arm::InternalTendonForce;
    match std::env::var("TISSUE_TENDON_FORCE").as_deref() {
        Ok("whole") => Ok(InternalTendonForce::Whole),
        Ok("inserted") => Ok(InternalTendonForce::Inserted),
        Ok(text) => {
            Err(format!("TISSUE_TENDON_FORCE: `{text}` is neither whole nor inserted").into())
        }
        Err(_) => Ok(default),
    }
}

/// Tissue round T27: `TISSUE_TENDON_LAW=force|measured|measured-internal`,
/// the law of the tendon cubes' fibres (`BodySettings::tendon_law`); unset,
/// `default`.
pub fn tendon_law(
    default: biomech_arm::tissue_arm::TendonTissueLaw,
) -> Result<biomech_arm::tissue_arm::TendonTissueLaw, Box<dyn Error>> {
    use biomech_arm::tissue_arm::TendonTissueLaw;
    match std::env::var("TISSUE_TENDON_LAW").as_deref() {
        Ok("force") => Ok(TendonTissueLaw::Force),
        Ok("measured") => Ok(TendonTissueLaw::Measured),
        Ok("measured-internal") => Ok(TendonTissueLaw::MeasuredInternal),
        Ok(text) => Err(format!(
            "TISSUE_TENDON_LAW: `{text}` is none of force, measured, measured-internal"
        )
        .into()),
        Err(_) => Ok(default),
    }
}

/// Tissue round T26 (task B): `TISSUE_MIN_FILL=F`, the smallest weight a
/// body's cube is given (`BodySettings::min_fill`, the finite cell method's
/// α); unset, `default`.
pub fn min_fill(default: f64) -> Result<f64, Box<dyn Error>> {
    match std::env::var("TISSUE_MIN_FILL") {
        Ok(text) => Ok(text.trim().parse()?),
        Err(_) => Ok(default),
    }
}

/// Lane F1: `TISSUE_FILL=exact|sampled`, how the bodies' cubes' filled
/// fractions and their eighths' are found (`BodySettings::fill`); unset,
/// `default`.
pub fn fill(
    default: biomech::tissue::lattice::CubeFill,
) -> Result<biomech::tissue::lattice::CubeFill, Box<dyn Error>> {
    use biomech::tissue::lattice::CubeFill;
    match std::env::var("TISSUE_FILL").as_deref() {
        Ok("exact") => Ok(CubeFill::Exact),
        Ok("sampled") => Ok(CubeFill::Sampled),
        Ok(text) => Err(format!("TISSUE_FILL: `{text}` is neither exact nor sampled").into()),
        Err(_) => Ok(default),
    }
}

/// Splits one line of comma-separated values, honouring double quotes.
fn fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    let mut characters = line.chars().peekable();
    while let Some(character) = characters.next() {
        match character {
            '"' if quoted && characters.peek() == Some(&'"') => {
                characters.next();
                if let Some(last) = out.last_mut() {
                    last.push('"');
                }
            }
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(String::new()),
            other => {
                if let Some(last) = out.last_mut() {
                    last.push(other);
                }
            }
        }
    }
    out
}

/// The rows of a table in `reference/measurements`, each as column → value.
pub fn measurements(file: &str) -> Result<Vec<HashMap<String, String>>, Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../reference/measurements")
        .join(file);
    let text =
        std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let mut lines = text.lines();
    let header = fields(lines.next().ok_or("empty table")?);
    Ok(lines
        .filter(|line| !line.trim().is_empty())
        .map(|line| header.iter().cloned().zip(fields(line)).collect())
        .collect())
}

/// The row whose `column` equals `value`.
pub fn row<'a>(
    rows: &'a [HashMap<String, String>],
    column: &str,
    value: &str,
) -> Result<&'a HashMap<String, String>, Box<dyn Error>> {
    rows.iter()
        .find(|row| row.get(column).map(String::as_str) == Some(value))
        .ok_or_else(|| format!("no row with {column} = {value}").into())
}

pub fn number(row: &HashMap<String, String>, column: &str) -> Result<f64, Box<dyn Error>> {
    let text = row
        .get(column)
        .ok_or_else(|| format!("no column {column}"))?;
    text.trim()
        .parse()
        .map_err(|_| format!("column {column}: `{text}` is not a number").into())
}

/// Whether a long run is to include `value`: always, unless the environment
/// variable `var` is set, and then only if its comma-separated list names
/// `value`. Lets the parts of a long validation run separately.
pub fn wanted(var: &str, value: &str) -> bool {
    std::env::var(var).map_or(true, |list| {
        list.split(',').any(|item| item.trim() == value)
    })
}

/// A pose with the named coordinates set (degrees) and all others zero.
pub fn pose(arm: &Arm, degrees: &[(&str, f64)]) -> Result<DVector<f64>, Box<dyn Error>> {
    let mut q = DVector::zeros(arm.coordinates.len());
    // The lumped grasp, when the arm has one, at its reference angle: as
    // the atlas draws the fingers, or closed on the handle that holds an
    // object (grasp round 2).
    if let Some(index) = arm.coordinate(biomech_arm::grasp::GRASP) {
        q[index] = arm.coordinates[index].reference;
    }
    for (name, value) in degrees {
        let index = arm
            .coordinate(name)
            .ok_or_else(|| format!("no coordinate {name}"))?;
        q[index] = value.to_radians();
    }
    Ok(q)
}

/// Moment arm of a muscle about a coordinate in pose `q`, in metres.
pub fn moment_arm(
    arm: &Arm,
    muscle: &str,
    coordinate: &str,
    q: &DVector<f64>,
) -> Result<f64, Box<dyn Error>> {
    let index = arm
        .muscle(muscle)
        .ok_or_else(|| format!("no muscle {muscle}"))?;
    let coordinate = arm
        .coordinate(coordinate)
        .ok_or_else(|| format!("no coordinate {coordinate}"))?;
    let state = arm.model.muscles()[index]
        .path
        .state(arm.model.skeleton(), q)?;
    Ok(state.moment_arms[coordinate])
}

/// Path length of a muscle in pose `q`, in metres.
pub fn path_length(arm: &Arm, muscle: &str, q: &DVector<f64>) -> Result<f64, Box<dyn Error>> {
    let index = arm
        .muscle(muscle)
        .ok_or_else(|| format!("no muscle {muscle}"))?;
    Ok(arm.model.muscles()[index]
        .path
        .state(arm.model.skeleton(), q)?
        .length)
}

/// The atlas arm scaled in proportion to a person of the given stature
/// (metres) and body mass (kilograms), with tendons that do not stretch
/// (strength is evaluated with tendons in balance whichever is chosen).
pub fn scaled_atlas(stature: f64, body_mass: f64) -> Result<Arm, Box<dyn Error>> {
    // The committed arm, or the variant `KENOMA_VARIANT` names.
    let definition = variant::arm_definition()?;
    Ok(Arm::assemble(
        definition.scaled(stature, body_mass)?,
        biomech::model::Tendon::Rigid,
    )?)
}

/// The largest isometric torques the muscles can hold about a coordinate in
/// pose `q`, with stretching tendons in balance: first in the coordinate's
/// positive direction, then in its negative direction (both as positive
/// numbers). The muscles that turn the joint the wanted way are fully
/// active and the others at rest (activation 0.01), passive forces included.
pub fn strength(
    arm: &Arm,
    coordinate: &str,
    q: &DVector<f64>,
) -> Result<(f64, f64), Box<dyn Error>> {
    strength_at(arm, coordinate, q, 1.0)
}

/// As [`strength`], with the muscles that turn the joint the wanted way at
/// `activation` (the strength labs: `biomech_arm::strength::VOLUNTARY`).
pub fn strength_at(
    arm: &Arm,
    coordinate: &str,
    q: &DVector<f64>,
    activation: f64,
) -> Result<(f64, f64), Box<dyn Error>> {
    strength_about(arm, coordinate, q, activation, false)
}

/// As [`strength_at`], about the shoulder's ball joint with the shoulder
/// blade held where its rhythm puts it, which is what a dynamometer holding
/// the arm measures.
pub fn strength_at_the_ball_joint(
    arm: &Arm,
    coordinate: &str,
    q: &DVector<f64>,
    activation: f64,
) -> Result<(f64, f64), Box<dyn Error>> {
    strength_about(arm, coordinate, q, activation, true)
}

fn strength_about(
    arm: &Arm,
    coordinate: &str,
    q: &DVector<f64>,
    activation: f64,
    blade_held: bool,
) -> Result<(f64, f64), Box<dyn Error>> {
    let index = arm
        .coordinate(coordinate)
        .ok_or_else(|| format!("no coordinate {coordinate}"))?;
    flag_passive_range(arm, q, &format!("strength about {coordinate}"))?;
    let kinematics = arm.model.skeleton().kinematics(q)?;
    let (mut positive, mut negative) = (0.0, 0.0);
    for muscle in arm.model.muscles() {
        let path = muscle.path.state_in(arm.model.skeleton(), q, &kinematics)?;
        let lever = if blade_held {
            let unit = muscle
                .path
                .unit_tension_forces(arm.model.skeleton(), &kinematics)?;
            arm.model
                .skeleton()
                .generalized_force_held(q, &unit.forces)?[index]
        } else {
            path.moment_arms[index]
        };
        let pull = |activation: f64| {
            muscle
                .parameters
                .equilibrium(path.length, 0.0, activation)
                .map(|state| state.tendon_force)
                .map_err(|error| format!("{}: {error}", muscle.name))
        };
        let (active, resting) = (lever * pull(activation)?, lever * pull(0.01)?);
        if lever > 0.0 {
            positive += active;
            negative += resting;
        } else {
            negative += active;
            positive += resting;
        }
    }
    Ok((positive, -negative))
}

/// As [`strength`], with each muscle driven as `protocol` says the study
/// compared drove it (muscle refit round; `biomech_arm::strength`).
pub fn strength_as(
    arm: &Arm,
    coordinate: &str,
    q: &DVector<f64>,
    protocol: biomech_arm::strength::Protocol,
) -> Result<(f64, f64), Box<dyn Error>> {
    flag_passive_range(arm, q, &format!("strength about {coordinate}"))?;
    Ok(biomech_arm::strength::strength(
        arm, coordinate, q, protocol,
    )?)
}

/// The pose `q` in words: every coordinate away from zero, in degrees.
pub fn pose_words(arm: &Arm, q: &DVector<f64>) -> String {
    let words: Vec<String> = arm
        .coordinates
        .iter()
        .zip(q.iter())
        .filter(|(_, value)| value.abs() > 1e-9)
        .map(|(coordinate, value)| format!("{} {:.1}°", coordinate.name, value.to_degrees()))
        .collect();
    if words.is_empty() {
        "every coordinate at zero".into()
    } else {
        words.join(", ")
    }
}

/// Passive round M2: prints a flag for each muscle whose relaxed fibres are
/// longer in pose `q` than the passive curve was measured at
/// (`biomech_arm::passive_range`; tendons in balance, as the strength
/// helpers reckon them). `about` says what the test was doing there.
pub fn flag_passive_range(arm: &Arm, q: &DVector<f64>, about: &str) -> Result<(), Box<dyn Error>> {
    let pose = format!("{} ({about})", pose_words(arm, q));
    for line in biomech_arm::passive_range::flags(arm, q, biomech::model::Tendon::Stretchy, &pose)?
    {
        println!("{line}");
    }
    Ok(())
}

/// A muscle's fibre length divided by its optimal fibre length in pose `q`
/// with its tendon at slack length. A path shorter than the tendon gives a
/// length below zero.
pub fn norm_fibre_length(arm: &Arm, muscle: &str, q: &DVector<f64>) -> Result<f64, Box<dyn Error>> {
    let index = arm
        .muscle(muscle)
        .ok_or_else(|| format!("no muscle {muscle}"))?;
    let p = &arm.model.muscles()[index].parameters;
    let along = path_length(arm, muscle, q)? - p.tendon_slack_length;
    let width = p.optimal_fiber_length * p.pennation_at_optimal.sin();
    Ok(if along > 0.0 {
        along.hypot(width) / p.optimal_fiber_length
    } else {
        along / p.optimal_fiber_length
    })
}

/// The mean of a muscle's moment arm about `coordinate` over the angles
/// given (degrees), the joints named in `held` at the angles given and the
/// rest at zero.
pub fn mean_moment_arm(
    arm: &Arm,
    muscle: &str,
    coordinate: &str,
    angles: &[f64],
    held: &[(&str, f64)],
) -> Result<f64, Box<dyn Error>> {
    let mut sum = 0.0;
    for angle in angles {
        let mut pairs = held.to_vec();
        pairs.push((coordinate, *angle));
        sum += moment_arm(arm, muscle, coordinate, &pose(arm, &pairs)?)?;
    }
    Ok(sum / angles.len() as f64)
}

/// The elbow flexion moment arm of largest size between 20° and 120° of
/// elbow flexion with the forearm in neutral rotation, and the angle (in
/// degrees) at which it occurs.
pub fn peak_elbow_moment_arm(arm: &Arm, muscle: &str) -> Result<(f64, f64), Box<dyn Error>> {
    let mut peak = (0.0_f64, 0.0);
    for degrees in 20..=120 {
        let q = pose(arm, &[("elbow_flexion", f64::from(degrees))])?;
        let value = moment_arm(arm, muscle, "elbow_flexion", &q)?;
        if value.abs() > peak.0.abs() {
            peak = (value, f64::from(degrees));
        }
    }
    Ok(peak)
}
