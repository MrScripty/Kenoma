//! The lumped grasp's geometry from the atlas and its research values from
//! the specification (`[grasp]` of `spec.toml`; stage H1 of R18e). What it
//! builds is turned into a body, a joint and muscles by
//! `biomech_arm::grasp` when the arm is assembled with the grasp.

use std::f64::consts::{PI, TAU};

use biomech_arm::definition::{
    ArmDefinition, JointDefinition, JointKind, MuscleDefinition, PointDefinition, Provenance,
    Surface, WrapDefinition, WrapSense,
};
use biomech_arm::grasp::{GraspDefinition, GraspTendon, HandleDefinition, GRASP};
use nalgebra::{Matrix3, Rotation3, Unit, Vector3};

use crate::atlas::Atlas;
use crate::forearm_mass::solid;
use crate::skeleton::{angle_about, end_centre, Frames};
use crate::spec::Spec;
use crate::BuildError;

fn list(v: &Vector3<f64>) -> [f64; 3] {
    [round(v.x), round(v.y), round(v.z)]
}

fn round(value: f64) -> f64 {
    (value * 1e10).round() / 1e10
}

fn vector(v: &[f64; 3]) -> Vector3<f64> {
    Vector3::new(v[0], v[1], v[2])
}

/// The part of `v` perpendicular to the unit vector `axis`, as a unit vector.
fn across(v: &Vector3<f64>, axis: &Vector3<f64>) -> Vector3<f64> {
    (v - axis * v.dot(axis)).normalize()
}

fn spec_error(message: impl Into<String>) -> BuildError {
    BuildError::Spec(format!("grasp: {}", message.into()))
}

/// Volume, centroid and inertia per unit density (about the centroid) of
/// several closed atlas surfaces together.
fn solids(
    atlas: &Atlas,
    files: &[String],
) -> Result<(f64, Vector3<f64>, Matrix3<f64>), BuildError> {
    let parts = files
        .iter()
        .map(|file| atlas.mesh(file).and_then(|mesh| solid(&mesh)))
        .collect::<Result<Vec<_>, _>>()?;
    let volume: f64 = parts.iter().map(|part| part.0).sum();
    let centroid = parts.iter().map(|(v, c, _)| c * *v).sum::<Vector3<f64>>() / volume;
    let inertia = parts
        .iter()
        .map(|(v, c, i)| {
            let offset = c - centroid;
            i + (Matrix3::identity() * offset.norm_squared() - offset * offset.transpose()) * *v
        })
        .sum();
    Ok((volume, centroid, inertia))
}

/// The grasp, or `None` when the specification has none. `definition`
/// holds the bodies, landmarks and muscles already built.
pub fn build(
    atlas: &Atlas,
    spec: &Spec,
    definition: &ArmDefinition,
    frames: &Frames,
    notes: &mut Vec<String>,
) -> Result<Option<GraspDefinition>, BuildError> {
    let friction = &spec.sheath_friction;
    notes.push(format!(
        "Sheath friction, written on the surfaces that hold tendons and used only when tendon friction is asked for: synovial sheath or pulley {}, paratenon {}. {}",
        friction.synovial, friction.paratenon, friction.note
    ));
    let Some(grasp) = &spec.grasp else {
        return Ok(None);
    };
    let landmark = |name: &str| {
        definition
            .landmarks
            .iter()
            .find(|mark| mark.name == name)
            .map(|mark| vector(&mark.at))
            .ok_or_else(|| spec_error(format!("no landmark {name}")))
    };
    let grip = landmark("grip")?;
    // Along the hand, and across the palm towards the handle.
    let along = (frames.knuckle - frames.wrist).normalize();
    let palmar = across(&(grip - (frames.wrist + frames.knuckle) / 2.0), &along);

    // The knuckles: the heads of the second to fifth metacarpals.
    let mut heads = Vec::new();
    for file in &grasp.metacarpals {
        let mesh = atlas.mesh(file)?;
        let (head, _) = end_centre(&mesh, &along, (0.0, 0.008))
            .ok_or_else(|| spec_error(format!("no head on {file}")))?;
        heads.push(head);
    }
    let (Some(first), Some(last)) = (heads.first(), heads.last()) else {
        return Err(spec_error("no metacarpals"));
    };
    let centre = heads.iter().sum::<Vector3<f64>>() / heads.len() as f64;
    let mut axis = across(&(last - first), &along);
    // Positive turns the fingers towards the palm.
    let fingers_way = across(&(solids(atlas, &grasp.phalanges)?.1 - centre), &axis);
    if axis.dot(&fingers_way.cross(&palmar)) < 0.0 {
        axis = -axis;
    }
    // The fingers' line as drawn: the proximal phalanges from the knuckles;
    // the knuckles' flexion as drawn is its angle from the hand's line.
    let (_, proximal, _) = solids(atlas, &grasp.proximal_phalanges)?;
    let drawn = angle_about(&axis, &along, &(proximal - centre));
    let range = grasp.range_deg.map(f64::to_radians);
    if !(range[0]..=range[1]).contains(&drawn) {
        return Err(spec_error(format!(
            "the knuckles are drawn at {:.1}°, outside the range",
            drawn.to_degrees()
        )));
    }
    let finger = across(&(proximal - centre), &axis);
    let in_front = axis.cross(&finger);
    notes.push(format!(
        "Grasp: axis through the mean of the heads of {} metacarpals at ({:.1}, {:.1}, {:.1}) mm, along ({:.4}, {:.4}, {:.4}); the knuckles drawn at {:.1}° of flexion.",
        heads.len(),
        centre.x * 1e3,
        centre.y * 1e3,
        centre.z * 1e3,
        axis.x,
        axis.y,
        axis.z,
        drawn.to_degrees()
    ));

    // The fingers' mass: their share of the hand's bone volume.
    let hand = definition
        .bodies
        .iter()
        .find(|body| body.name == "hand")
        .ok_or_else(|| spec_error("no hand"))?;
    let (all, _, _) = solids(atlas, &hand.meshes)?;
    let (volume, centroid, unit) = solids(atlas, &grasp.phalanges)?;
    let mass = hand.mass * volume / all;
    let inertia = unit * (mass / volume);
    notes.push(format!(
        "Grasp: the fingers' phalanges are {:.3} of the hand's bone volume; fingers {:.4} kg of the hand's {:.4} kg. {}",
        volume / all,
        mass,
        hand.mass,
        grasp.mass_note
    ));
    let about_axis = axis.dot(&(inertia * axis))
        + mass * (centroid - centre - axis * (centroid - centre).dot(&axis)).norm_squared();

    // The handle in the grip, across the palm, squeezed along `palmar`.
    let radius = grasp.handle_diameter_m / 2.0;
    let closure = grasp.closure_deg.to_radians();
    let contact = grip + palmar * radius;
    let lever = (contact - centre - axis * (contact - centre).dot(&axis))
        .cross(&palmar)
        .dot(&axis)
        .abs();
    // Critically damped on the fingers' inertia about the knuckles.
    let damping = 2.0 * (grasp.contact_stiffness * about_axis).sqrt() / lever;
    notes.push(format!(
        "Grasp: handle {:.0} mm across at the grip, closed on at {:.0}° of flexion; the squeeze acts {:.1} mm from the knuckles' axis; contact {:.0} N/mm, damped critically on the fingers' {:.2e} kg·m² about the knuckles ({:.0} N·s/m).",
        grasp.handle_diameter_m * 1e3,
        grasp.closure_deg,
        lever * 1e3,
        grasp.contact_stiffness * 1e-3,
        about_axis,
        damping
    ));

    // The long tendons over the knuckles.
    //
    // A held cylinder takes the turn about its axis from the path's point
    // before it (`from`, on the hand) to the point after it (`to`, on the
    // fingers) within one full turn starting at `least_turn`
    // (`biomech::wrap`); the window is centred on the turns the grasp's
    // range gives, so the path never jumps a full turn inside the range.
    // Hand H2j (passive round M2's finding): those turns are the end
    // points' own. Until then they were taken from the hand's and the
    // fingers' lines, about 180° at the open hand where the extensors' end
    // points lie only 41-68° apart, so at grasp 0-4° extensor digitorum and
    // indicis fell below the window's start (+45°) and wound one full turn
    // more (46 mm round the 7.4 mm pulley).
    let pulley = |radius: f64,
                  side: &Vector3<f64>,
                  friction: f64,
                  (from, to): (&Vector3<f64>, &Vector3<f64>)|
     -> Result<Surface, BuildError> {
        let way = axis.dot(&side.cross(&finger)).signum();
        // The turn from `from` to `to` in the pulley's sense at the drawn
        // angle; it changes with the grasp by `way` per radian.
        let turn = (way * angle_about(&axis, &(from - centre), &(to - centre))).rem_euclid(TAU);
        let turn = |angle: f64| turn + way * (angle - drawn);
        let (low, high) = (turn(range[0]), turn(range[1]));
        if (high - low).abs() >= TAU {
            return Err(spec_error("the grasp's range turns a tendon a full turn"));
        }
        Ok(Surface::Cylinder {
            point: list(&centre),
            axis: list(&axis),
            radius: round(radius),
            sense: if way > 0.0 {
                WrapSense::Positive
            } else {
                WrapSense::Negative
            },
            least_turn: round((low.min(high) + low.max(high)) / 2.0 - PI),
            ends: None,
            held: true,
            rims: false,
            friction,
            cam: None,
        })
    };
    let mut tendons = Vec::new();
    for tendon in &grasp.tendons {
        let muscle = definition
            .muscles
            .iter()
            .find(|muscle| muscle.name == tendon.muscle)
            .ok_or_else(|| spec_error(format!("no muscle {}", tendon.muscle)))?;
        let first_on_hand = muscle
            .points
            .iter()
            .find(|point| point.body == "hand")
            .ok_or_else(|| spec_error(format!("{} does not reach the hand", tendon.muscle)))?;
        // A point the atlas puts at the knuckles, inside the pulley, is
        // lifted on the tendon's side until it lies just outside it: across
        // the hand and the deviation axis, so the wrist's leverage changes
        // least.
        let side = if tendon.closes { in_front } else { -in_front };
        let mut on_hand = vector(&first_on_hand.at);
        let out = on_hand - centre;
        let flat = out - axis * out.dot(&axis);
        let clear = tendon.moment_arm_m + grasp.tendon_clear_m;
        if flat.norm() < clear {
            // |flat + side t| = clear, the root on the tendon's side.
            let b = flat.dot(&side);
            let lift = -b + (b * b - flat.norm_squared() + clear * clear).sqrt();
            on_hand += side * lift;
        }
        let sideways = axis * (on_hand - centre).dot(&axis);
        let on_fingers =
            centre + sideways + finger * grasp.tendon_end_m + side * tendon.moment_arm_m;
        tendons.push(GraspTendon {
            muscle: tendon.muscle.clone(),
            on_hand: list(&on_hand),
            on_fingers: list(&on_fingers),
            knuckle: pulley(
                tendon.moment_arm_m,
                &side,
                if tendon.closes {
                    spec.sheath_friction.synovial
                } else {
                    spec.sheath_friction.paratenon
                },
                (&on_hand, &on_fingers),
            )?,
            // Set once the digits are built (`finger_anchor.rs`).
            interphalangeal_excursion: 0.0,
            source: tendon.source.clone(),
            note: format!(
                "Held over the knuckles at a moment arm of {:.1} mm ({}); its first point on the hand is kept (lifted on its side to {:.0} mm outside the pulley where the atlas puts it within), its later points give way to an end on the fingers, at least {:.0} mm beyond the knuckles' axis and as far as keeps the tendon's length. {}",
                tendon.moment_arm_m * 1e3,
                if tendon.closes { "flexes" } else { "extends" },
                grasp.tendon_clear_m * 1e3,
                grasp.tendon_end_m * 1e3,
                tendon.note
            ),
        });
    }

    // The intrinsic muscles, lumped.
    let intrinsic = &grasp.intrinsic;
    let strain = spec
        .tendons
        .get(&intrinsic.tendon)
        .ok_or_else(|| spec_error(format!("no tendon entry {}", intrinsic.tendon)))?;
    let peak_force = intrinsic.pcsa_m2 * spec.specific_tension.pa;
    let front = in_front * intrinsic.moment_arm_m;
    let intrinsic_origin = centre - along * intrinsic.origin_m + front;
    let intrinsic_insertion = centre + finger * intrinsic.insertion_m + front;
    let intrinsic_muscle = MuscleDefinition {
        parts: Vec::new(),
        slack_end: None,
        name: intrinsic.name.clone(),
        peak_force: round(peak_force),
        optimal_fibre_length: intrinsic.optimal_fibre_length_m,
        // Set when the grasp is added (the middle of its range of length).
        tendon_slack_length: intrinsic.optimal_fibre_length_m,
        pennation: 0.0,
        tendon_strain_at_peak_force: strain.strain_at_peak_force,
        points: vec![
            PointDefinition {
                body: "hand".into(),
                at: list(&intrinsic_origin),
            },
            PointDefinition {
                body: biomech_arm::grasp::FINGERS.into(),
                at: list(&intrinsic_insertion),
            },
        ],
        wraps: vec![WrapDefinition {
            after_point: 0,
            body: "hand".into(),
            surface: pulley(
                intrinsic.moment_arm_m,
                &in_front,
                0.0,
                (&intrinsic_origin, &intrinsic_insertion),
            )?,
        }],
        provenance: vec![Provenance {
            of: "peak_force".into(),
            kind: "derived".into(),
            source: intrinsic.source.clone(),
            note: format!(
                "{} {:.2} cm² times {} N/cm² ({}) = {:.0} N. {}",
                "PCSA of the seven interossei summed,",
                intrinsic.pcsa_m2 * 1e4,
                spec.specific_tension.pa * 1e-4,
                spec.specific_tension.source,
                peak_force,
                intrinsic.note
            ),
        }],
    };
    let turned = |point: &Vector3<f64>, angle: f64| {
        centre + Rotation3::from_axis_angle(&Unit::new_normalize(axis), angle) * (point - centre)
    };
    // A check that the handle's finger contact stays out of the knuckles.
    let finger_contact = turned(&contact, drawn - closure);
    if (finger_contact - centre).norm() < 0.01 {
        return Err(spec_error("the finger contact lies on the knuckles' axis"));
    }
    Ok(Some(GraspDefinition {
        joint_centre: list(&centre),
        joint: JointDefinition {
            coordinate: GRASP.into(),
            kind: JointKind::default(),
            axis: list(&axis),
            reference_angle: round(drawn),
            range: [round(range[0]), round(range[1])],
            // A registry id: the functional range the chosen one rests on
            // (the note goes to the grasp's provenance, "range").
            source: "bain2015".into(),
        },
        mass: round(mass),
        centre_of_mass: list(&centroid),
        inertia: [0, 1, 2].map(|r| [0, 1, 2].map(|c| round(inertia[(r, c)]))),
        meshes: grasp.phalanges.clone(),
        tendons,
        intrinsic: intrinsic_muscle,
        handle: HandleDefinition {
            centre: list(&grip),
            normal: list(&palmar),
            radius,
            closure: round(closure),
            friction: grasp.friction,
            wrap: grasp.wrap,
            stiffness: grasp.contact_stiffness,
            damping: round(damping),
        },
        provenance: vec![
            Provenance {
                of: "mass".into(),
                kind: "derived".into(),
                source: "deleva1996".into(),
                note: grasp.mass_note.clone(),
            },
            Provenance {
                of: "range".into(),
                kind: "chosen".into(),
                source: "bain2015".into(),
                note: grasp.range_note.clone(),
            },
            Provenance {
                of: "closure".into(),
                kind: "measured".into(),
                source: "hume1990".into(),
                note: grasp.closure_note.clone(),
            },
            Provenance {
                of: "handle".into(),
                kind: "chosen".into(),
                source: "mcfarland2023".into(),
                note: grasp.handle_note.clone(),
            },
            Provenance {
                of: "friction".into(),
                kind: "derived".into(),
                source: "seo2010".into(),
                note: grasp.friction_note.clone(),
            },
            Provenance {
                of: "wrap".into(),
                kind: "derived".into(),
                source: "welcome2004".into(),
                note: grasp.wrap_note.clone(),
            },
            Provenance {
                of: "contact".into(),
                kind: "measured".into(),
                source: "dong2013".into(),
                note: grasp.contact_note.clone(),
            },
        ],
        held: None,
    }))
}
