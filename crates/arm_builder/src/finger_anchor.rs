//! Hand round H2r (R45a section 5, steps 3 to 5): what the long finger
//! muscles' slack lengths need from the hand with its digits (stage H2), set
//! once the digits are built.
//!
//! - **An operating length with the digits straight.** An `[operating]`
//!   entry with `digits_straight` states the fibres' length in a posture
//!   whose digits are straight (every digit coordinate of H2 at zero), where
//!   the arm without digits holds them as the atlas draws them. The fibres
//!   may be stated with the tendon stretched in balance at an `activation`.
//!   The muscle's slack length then puts its fibres there: in H2 each slip
//!   keeps the muscle's fibre length at the atlas posture, so the muscle's
//!   path in that posture is the share-weighted mean of its slips' paths,
//!   each taken back to the atlas posture's length of the muscle. The lumped
//!   grasp (H1) keeps the same fibres at its reference angle.
//! - **The PIP and DIP's excursion in H1.** The lumped grasp turns the
//!   fingers only at the knuckles, so its tendons leave out what the fingers'
//!   other joints take up between the atlas posture and the grip. With
//!   `[grasp] interphalangeal_note`, each H1 tendon carries that remainder,
//!   from H2 in its measured grip posture (`shimawaki2019` on the handle),
//!   and its slack length takes it up when the grasp is added
//!   (`biomech_arm::grasp`).

use biomech::model::Tendon;
use biomech_arm::definition::{ArmDefinition, CamDefinition, Provenance, Surface as WrapSurface};
use biomech_arm::hand::grip_pose;
use biomech_arm::Arm;
use nalgebra::DVector;

use crate::spec::{OperatingSpec, Spec};
use crate::BuildError;

fn round(value: f64) -> f64 {
    (value * 1e10).round() / 1e10
}

fn spec_error(message: impl Into<String>) -> BuildError {
    BuildError::Spec(format!("finger anchor: {}", message.into()))
}

fn length(arm: &Arm, muscle: &str, q: &DVector<f64>) -> Result<f64, BuildError> {
    let index = arm
        .muscle(muscle)
        .ok_or_else(|| spec_error(format!("no muscle {muscle}")))?;
    Ok(arm.model.muscles()[index]
        .path
        .state(arm.model.skeleton(), q)
        .map_err(|source| {
            BuildError::Assemble(biomech_arm::ArmError::Path {
                muscle: muscle.into(),
                source,
            })
        })?
        .length)
}

/// The slips H2 splits `muscle` into, with their shares of its force.
fn slips(definition: &ArmDefinition, muscle: &str) -> Result<Vec<(String, f64)>, BuildError> {
    let hand = definition
        .hand
        .as_ref()
        .ok_or_else(|| spec_error("an operating length with the digits straight needs the hand"))?;
    let found: Vec<(String, f64)> = hand
        .tendons
        .iter()
        .filter(|tendon| tendon.from == muscle)
        .map(|tendon| (tendon.name.clone(), tendon.share))
        .collect();
    if found.is_empty() {
        return Err(spec_error(format!(
            "the hand carries no tendon of {muscle}"
        )));
    }
    Ok(found)
}

/// `arm`'s pose with every coordinate zero but those `degrees` names.
fn pose(
    arm: &Arm,
    degrees: &std::collections::BTreeMap<String, f64>,
) -> Result<DVector<f64>, BuildError> {
    let mut q = DVector::zeros(arm.coordinates.len());
    for (name, value) in degrees {
        let index = arm
            .coordinate(name)
            .ok_or_else(|| spec_error(format!("unknown coordinate `{name}`")))?;
        q[index] = value.to_radians();
    }
    Ok(q)
}

/// The slack length that puts `muscle`'s fibres at `norm` of optimal
/// length when its path is `path` long, with the tendon at slack length
/// (`activation` `None`) or stretched in balance at `activation`.
fn slack_for(
    arm: &Arm,
    muscle: &str,
    path: f64,
    norm: f64,
    activation: Option<f64>,
) -> Result<f64, BuildError> {
    let index = arm
        .muscle(muscle)
        .ok_or_else(|| spec_error(format!("no muscle {muscle}")))?;
    let mut parameters = arm.model.muscles()[index].parameters;
    let optimal = parameters.optimal_fiber_length;
    let height = optimal * parameters.pennation_at_optimal.sin();
    let along = ((norm * optimal).powi(2) - height * height).sqrt();
    let Some(activation) = activation else {
        return Ok(path - along);
    };
    // The fibres shorten as the slack length grows: bisect on it.
    let fibre = |slack: f64, parameters: &mut biomech::muscle::unit::MuscleParameters| {
        parameters.tendon_slack_length = slack;
        parameters
            .equilibrium(path, 0.0, activation)
            .map(|state| state.norm_fiber_length)
            .map_err(|error| spec_error(format!("{muscle}: {error}")))
    };
    // A tendon stretched 10 per cent is past any force it reaches here.
    let (mut low, mut high) = ((path - along) / 1.1, path - along);
    if fibre(low, &mut parameters)? < norm || fibre(high, &mut parameters)? > norm {
        return Err(spec_error(format!(
            "{muscle}: no slack length puts its fibres at {norm} of optimal length"
        )));
    }
    for _ in 0..100 {
        let middle = 0.5 * (low + high);
        if fibre(middle, &mut parameters)? > norm {
            low = middle;
        } else {
            high = middle;
        }
    }
    Ok(0.5 * (low + high))
}

/// A muscle's mean wrist flexion levers by excursion (metres), from 0 to
/// 40° of flexion and from 0 to 40° of extension, with the elbow at 90° and
/// everything else at zero (the grip tests' posture).
fn wrist_levers(arm: &Arm, muscle: &str) -> Result<(f64, f64), BuildError> {
    let mut q = DVector::zeros(arm.coordinates.len());
    let index = |name: &str| {
        arm.coordinate(name)
            .ok_or_else(|| spec_error(format!("no coordinate {name}")))
    };
    q[index("elbow_flexion")?] = 90.0_f64.to_radians();
    let wrist = index("wrist_flexion")?;
    let at = |degrees: f64| -> Result<f64, BuildError> {
        let mut q = q.clone();
        q[wrist] = degrees.to_radians();
        length(arm, muscle, &q)
    };
    let span = 40.0_f64.to_radians();
    let neutral = at(0.0)?;
    Ok(((neutral - at(40.0)?) / span, (at(-40.0)? - neutral) / span))
}

/// The lever cam's shape: the mean over 0 to 40° of a lever that changes
/// linearly over `blend` degrees from neutral and is constant beyond, per
/// unit slope (radians).
fn blend_weight(blend: f64) -> f64 {
    (blend * (40.0 - blend / 2.0) / 40.0).to_radians()
}

/// Hand round H2r (R45a section 5 step 2): each held wrist cylinder with
/// measured `levers` gets a cam ([`CamDefinition`]) that makes the path's
/// mean levers from 0 to 40° of flexion and of extension the measured ones.
/// The cam's angle is the turn of the path's point after the cylinder about
/// it, on the carpal row that carries it, so it turns by only part of the
/// wrist's flexion: that share is measured on the arm (the change of lever
/// a constant extra radius makes), and the cam is fitted by a few rounds of
/// correction on the assembled arm.
fn tunnel_levers(
    spec: &Spec,
    definition: &mut ArmDefinition,
    wrist_axis: &nalgebra::Vector3<f64>,
    notes: &mut Vec<String>,
) -> Result<(), BuildError> {
    for muscle in &spec.muscles {
        let Some(levers) = muscle.wraps.iter().find_map(|wrap| wrap.levers.as_ref()) else {
            continue;
        };
        let name = muscle.name.clone();
        let target = (levers.flexion_mm * 1e-3, levers.extension_mm * 1e-3);
        // The held cylinder on the wrist's flexion axis.
        let found = definition
            .muscles
            .iter()
            .position(|m| m.name == name)
            .ok_or_else(|| spec_error(format!("no muscle {name}")))?;
        let wrap = definition.muscles[found]
            .wraps
            .iter()
            .position(|wrap| match &wrap.surface {
                WrapSurface::Cylinder { axis, held, .. } => {
                    *held
                        && nalgebra::Vector3::from(*axis)
                            .normalize()
                            .dot(wrist_axis)
                            .abs()
                            > 0.999
                }
                _ => false,
            })
            .ok_or_else(|| spec_error(format!("{name} has no held wrist cylinder")))?;
        let after_point = definition.muscles[found].wraps[wrap].after_point;
        let (point, axis, radius) = match &definition.muscles[found].wraps[wrap].surface {
            WrapSurface::Cylinder {
                point,
                axis,
                radius,
                ..
            } => (
                nalgebra::Vector3::from(*point),
                nalgebra::Vector3::from(*axis).normalize(),
                *radius,
            ),
            _ => return Err(spec_error("not a cylinder")),
        };
        let after = nalgebra::Vector3::from(definition.muscles[found].points[after_point + 1].at);
        let out = after - point;
        let zero = (out - axis * out.dot(&axis)).normalize();
        let set_cam = |definition: &mut ArmDefinition, extra: f64, slope: f64, range: f64| {
            if let WrapSurface::Cylinder { cam, .. } =
                &mut definition.muscles[found].wraps[wrap].surface
            {
                *cam = Some(CamDefinition {
                    moment_arm: [0.0, round(slope), round(radius + extra)],
                    range: [round(-range), round(range)],
                    pulley: radius,
                    zero: [round(zero.x), round(zero.y), round(zero.z)],
                    source: levers.source.clone(),
                });
            }
        };
        let measure = |definition: &ArmDefinition| -> Result<(f64, f64), BuildError> {
            wrist_levers(
                &Arm::assemble_as_drawn(definition.clone(), Tendon::Rigid)?,
                &name,
            )
        };
        let before = measure(definition)?;
        // The share of the wrist's turn the cam's angle takes: a constant
        // extra radius of 1 mm changes the lever by that share of 1 mm.
        let probe = 1e-3;
        set_cam(definition, probe, 0.0, std::f64::consts::PI);
        let probed = measure(definition)?;
        let share = (probed.0 + probed.1 - before.0 - before.1) / 2.0 / probe;
        if share.abs() < 0.05 {
            return Err(spec_error(format!(
                "{name}: the wrist cylinder's cam turns with {share:.3} of the wrist"
            )));
        }
        let blend = levers.blend_deg.to_radians();
        let weight = blend_weight(levers.blend_deg);
        let (mut extra, mut slope) = (0.0, 0.0);
        let mut now = before;
        for _ in 0..6 {
            let (flexion, extension) = (target.0 - now.0, target.1 - now.1);
            extra += (flexion + extension) / 2.0 / share;
            slope += (flexion - extension) / 2.0 / (share * share * weight);
            set_cam(definition, extra, slope, share.abs() * blend);
            now = measure(definition)?;
        }
        let entry = &mut definition.muscles[found];
        entry.provenance.push(Provenance {
            of: "wrist levers".into(),
            kind: "measured".into(),
            source: levers.source.clone(),
            note: format!(
                "Held on the wrist cylinder (radius {:.1} mm) with a cam: mean levers by \
                 excursion {:.1} mm from 0 to 40° of flexion and {:.1} mm from 0 to 40° of \
                 extension (before the cam {:.1} and {:.1}), the measured {:.1} and {:.1}; the \
                 lever changes linearly within {:.0}° of neutral (judged). {}",
                radius * 1e3,
                now.0 * 1e3,
                now.1 * 1e3,
                before.0 * 1e3,
                before.1 * 1e3,
                levers.flexion_mm,
                levers.extension_mm,
                levers.blend_deg,
                levers.note
            ),
        });
        notes.push(format!(
            "Hand H2r: {name}'s wrist levers by excursion {:.1} mm in flexion and {:.1} mm in \
             extension (0 to 40°; before {:.1} and {:.1}; measured {:.1} and {:.1}, `{}`): a cam \
             on its held wrist cylinder, whose angle turns with {share:.3} of the wrist's \
             flexion, adds {:+.2} mm and {:+.2} mm per radian of its angle within {:.0}° of \
             neutral.",
            now.0 * 1e3,
            now.1 * 1e3,
            before.0 * 1e3,
            before.1 * 1e3,
            levers.flexion_mm,
            levers.extension_mm,
            levers.source,
            extra * 1e3,
            slope * 1e3,
            levers.blend_deg
        ));
    }
    Ok(())
}

/// Sets the slack lengths that need the digits (see the module's notes) in
/// `definition`, which holds its muscles, grasp and hand; first, the
/// measured wrist levers of the tendons in the carpal tunnel.
pub fn apply(
    spec: &Spec,
    definition: &mut ArmDefinition,
    wrist_axis: &nalgebra::Vector3<f64>,
    notes: &mut Vec<String>,
) -> Result<(), BuildError> {
    tunnel_levers(spec, definition, wrist_axis, notes)?;
    let anchored: Vec<(String, &OperatingSpec)> = spec
        .muscles
        .iter()
        .filter_map(|muscle| {
            spec.operating
                .get(&muscle.operating)
                .filter(|operating| operating.digits_straight)
                .map(|operating| (muscle.name.clone(), operating))
        })
        .collect();
    let excursions = spec
        .grasp
        .as_ref()
        .and_then(|grasp| grasp.interphalangeal_note.clone());
    if anchored.is_empty() && excursions.is_none() {
        return Ok(());
    }
    let base = Arm::assemble_as_drawn(definition.clone(), Tendon::Rigid)?;
    let hand = Arm::assemble_as_drawn(definition.clone().with_hand()?, Tendon::Rigid)?;
    let (base_reference, hand_reference) = (base.reference_pose(), hand.reference_pose());

    for (muscle, operating) in anchored {
        let norm = operating.norm_fibre_length.ok_or_else(|| {
            spec_error(format!(
                "{muscle}: the digits straight need `norm_fibre_length`"
            ))
        })?;
        let q = pose(&hand, &operating.pose_deg)?;
        // The muscle's path in the posture, as the mean of its slips' paths
        // each taken back to the muscle's length at the atlas posture.
        let mut path = length(&base, &muscle, &base_reference)?;
        let mut spread = (f64::INFINITY, f64::NEG_INFINITY);
        for (slip, share) in slips(definition, &muscle)? {
            let change = length(&hand, &slip, &q)? - length(&hand, &slip, &hand_reference)?;
            path += share * change;
            spread = (spread.0.min(change), spread.1.max(change));
        }
        let slack = slack_for(&base, &muscle, path, norm, operating.activation)?;
        let found = definition
            .muscles
            .iter_mut()
            .find(|m| m.name == muscle)
            .ok_or_else(|| spec_error(format!("no muscle {muscle}")))?;
        let before = found.tendon_slack_length;
        found.tendon_slack_length = round(slack);
        let rule =
            format!(
            "The path in the stated posture with the digits straight (the hand with its digits at \
             zero; its slips' changes from the atlas posture {:.1} to {:.1} mm, weighted by their \
             shares) is {:.1} mm; the fibres at {norm} of optimal length there{}.",
            spread.0 * 1e3,
            spread.1 * 1e3,
            path * 1e3,
            operating.activation.map_or(String::from(", the tendon at slack length"), |a| {
                format!(" at activation {a}, the tendon stretched in balance with them")
            }),
        );
        if let Some(entry) = found
            .provenance
            .iter_mut()
            .find(|entry| entry.of == "tendon_slack_length")
        {
            entry.kind = operating.kind.clone();
            entry.source = operating.source.clone();
            entry.note = format!("{rule} {}", operating.note);
        }
        notes.push(format!(
            "Hand H2r: {muscle}'s tendon slack length {:.1} mm (with the digits as the atlas draws \
             them {:.1} mm). {rule}",
            slack * 1e3,
            before * 1e3
        ));
    }

    if let Some(note) = excursions {
        let h1 = Arm::assemble_as_drawn(definition.clone().with_grasp()?, Tendon::Rigid)?;
        let grasp = definition
            .grasp
            .as_ref()
            .ok_or_else(|| spec_error("no grasp"))?;
        let closed = {
            let mut q = h1.reference_pose();
            let index = h1
                .coordinate(biomech_arm::grasp::GRASP)
                .ok_or_else(|| spec_error("no grasp coordinate"))?;
            q[index] = grasp.handle.closure;
            q
        };
        let gripped = grip_pose(&hand, &hand_reference)?;
        let mut found = Vec::new();
        for tendon in &grasp.tendons {
            let lumped = length(&h1, &tendon.muscle, &closed)?
                - length(&h1, &tendon.muscle, &h1.reference_pose())?;
            let mut digits = 0.0;
            for (slip, share) in slips(definition, &tendon.muscle)? {
                digits += share
                    * (length(&hand, &slip, &gripped)? - length(&hand, &slip, &hand_reference)?);
            }
            found.push((tendon.muscle.clone(), lumped - digits, lumped, digits));
        }
        let grasp = definition
            .grasp
            .as_mut()
            .ok_or_else(|| spec_error("no grasp"))?;
        let mut listed = Vec::new();
        for (muscle, excursion, lumped, digits) in found {
            if let Some(tendon) = grasp.tendons.iter_mut().find(|t| t.muscle == muscle) {
                tendon.interphalangeal_excursion = round(excursion);
            }
            listed.push(format!(
                "{muscle} {:+.1} mm (H1 {:+.1}, H2 {:+.1})",
                excursion * 1e3,
                lumped * 1e3,
                digits * 1e3
            ));
        }
        notes.push(format!(
            "Hand H2r: the lumped grasp's tendons take up the PIP and DIP's excursion it leaves \
             out, the change of path from the atlas posture to the grip in the hand with its \
             digits (measured grip posture) less the change from the grasp's reference angle to \
             its closure: {}. {note}",
            listed.join("; ")
        ));
    }
    Ok(())
}
