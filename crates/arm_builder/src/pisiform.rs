//! The pisiform as its own body (carpus round 2, item 5, approved by the
//! owner on 2026-11-19): a sesamoid in the tendon of flexor carpi ulnaris.
//!
//! **Anatomy.** The pisiform lies on the palmar face of the triquetrum, on
//! the pisotriquetral facet, inside the tendon of flexor carpi ulnaris
//! (FCU). Beyond it the tendon continues as the pisohamate ligament, to the
//! hook of the hamate, and the pisometacarpal ligament, to the base of the
//! fifth metacarpal (R18d section 4.1; the stage-2 plan of carpus round 1,
//! section 4.1, step 6). FCU therefore pulls the hand through the pisiform
//! and its ligaments, while the pisiform itself rides on the proximal row.
//!
//! **Its motion.** No source in hand measures the pisiform's motion (the
//! open 4-D CT data do not track it; the Brown carpal database,
//! `akhbari2019`, would). By default it rides on the triquetrum with the
//! proximal row (R19a section 5.5, judgement): two driven turns from the
//! radius with the row's coupling about the radiocarpal centre. FCU's path
//! then runs to it, through it and on to the hand, and the ligaments'
//! change of length with the midcarpal joint's motion is taken as the
//! tendon's.
//!
//! **A sensitivity rule** (`pisiform_slides`, off): the pisiform keeps the
//! triquetrum's attitude and its contact with the facet, and slides on the
//! facet just as far as keeps the ligaments at their length. Its distal
//! pole `D` then lies on the circle where the facet's plane (through `D` as
//! the row carries it) meets the sphere of the ligaments' length about
//! their end `H` on the hand, at the point of the circle nearest where the
//! row alone would carry it. Two driven turns with four coefficients and a
//! centre are fitted to it (Levenberg–Marquardt); the rule moves the bone
//! by up to 18 mm and the fit leaves several millimetres, so it is not the
//! default. Both are recorded in the definition's note.

use biomech::model::Tendon;
use biomech::spatial::rotation_about;
use biomech_arm::carpus::{PisiformDefinition, RowCoupling, PROXIMAL_ROW};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::Arm;
use nalgebra::{DMatrix, DVector, Vector3};

use crate::atlas::Atlas;
use crate::carpus::PisiformCouplingSpec;
use crate::skeleton::{round, Frames};
use crate::BuildError;

/// Atlas files.
const PISIFORM: &str = "FJ3382";
const TRIQUETRUM: &str = "FJ3390";
const HAMATE: &str = "FJ3367";
const FIFTH_METACARPAL: &str = "FJ3358";
/// Vertices within this distance of a bone's extreme make its pole or hook.
const POLE: f64 = 0.002;
/// Triquetrum vertices within this distance of the pisiform make the facet.
const FACET: f64 = 0.003;
/// The base of the fifth metacarpal: within this distance of its proximal end.
const BASE: f64 = 0.006;

fn error(message: impl Into<String>) -> BuildError {
    BuildError::Spec(format!("pisiform: {}", message.into()))
}

fn mean(points: &[Vector3<f64>]) -> Result<Vector3<f64>, BuildError> {
    if points.is_empty() {
        return Err(error("an empty set of surface points"));
    }
    Ok(points.iter().sum::<Vector3<f64>>() / points.len() as f64)
}

/// The vertices of `points` within `POLE` of the furthest along `direction`.
fn extreme(points: &[Vector3<f64>], direction: &Vector3<f64>) -> Vec<Vector3<f64>> {
    let furthest = points
        .iter()
        .map(|p| p.dot(direction))
        .fold(f64::NEG_INFINITY, f64::max);
    points
        .iter()
        .filter(|p| furthest - p.dot(direction) <= POLE)
        .copied()
        .collect()
}

/// The pisiform's geometry on the seated atlas, world metres.
#[derive(Clone)]
struct Geometry {
    vertices: Vec<Vector3<f64>>,
    /// The facet's normal, from the triquetrum towards the pisiform.
    normal: Vector3<f64>,
    distal_pole: Vector3<f64>,
    ligament_end: Vector3<f64>,
    hook: Vector3<f64>,
    base: Vector3<f64>,
    facet_points: usize,
}

fn geometry(atlas: &Atlas, frames: &Frames) -> Result<Geometry, BuildError> {
    let pisiform = atlas.mesh(PISIFORM)?.vertices().to_vec();
    let triquetrum = atlas.mesh(TRIQUETRUM)?.vertices().to_vec();
    let hamate = atlas.mesh(HAMATE)?.vertices().to_vec();
    let metacarpal = atlas.mesh(FIFTH_METACARPAL)?.vertices().to_vec();
    let centre = mean(&pisiform)?;
    let facet: Vec<Vector3<f64>> = triquetrum
        .iter()
        .filter(|t| pisiform.iter().any(|p| (p - *t).norm() < FACET))
        .copied()
        .collect();
    let normal = (centre - mean(&facet)?).normalize();
    let along_hand = (frames.knuckle - frames.wrist).normalize();
    // The hook of the hamate: its most palmar part.
    let hook = mean(&extreme(&hamate, &normal))?;
    // The palmar half of the base of the fifth metacarpal.
    let start = metacarpal
        .iter()
        .map(|p| p.dot(&along_hand))
        .fold(f64::INFINITY, f64::min);
    let base_points: Vec<Vector3<f64>> = metacarpal
        .iter()
        .filter(|p| p.dot(&along_hand) - start <= BASE)
        .copied()
        .collect();
    let base_centre = mean(&base_points)?;
    let palmar: Vec<Vector3<f64>> = base_points
        .iter()
        .filter(|p| (*p - base_centre).dot(&normal) > 0.0)
        .copied()
        .collect();
    let base = mean(&palmar)?;
    let ligament_end = (hook + base) / 2.0;
    let towards = (ligament_end - centre).normalize();
    let distal_pole = mean(&extreme(&pisiform, &towards))?;
    Ok(Geometry {
        vertices: pisiform,
        normal,
        distal_pole,
        ligament_end,
        hook,
        base,
        facet_points: facet.len(),
    })
}

/// Where the rule puts the pisiform's vertices in the pose `q`.
fn by_rule(arm: &Arm, g: &Geometry, q: &DVector<f64>) -> Result<Vec<Vector3<f64>>, BuildError> {
    let fail = |e: biomech::multibody::MultibodyError| error(e.to_string());
    let k = arm.model.skeleton().kinematics(q).map_err(fail)?;
    let row = arm
        .body(PROXIMAL_ROW)
        .ok_or_else(|| error("the arm has no proximal row"))?;
    let hand = arm
        .body("hand")
        .ok_or_else(|| error("the arm has no hand"))?;
    let rotation = *k.rotation(row.link).map_err(fail)?;
    let carried = |x: &Vector3<f64>| arm.carried(row, x, &k).map_err(|e| error(e.to_string()));
    let end = arm
        .carried(hand, &g.ligament_end, &k)
        .map_err(|e| error(e.to_string()))?;
    let length = (g.distal_pole - g.ligament_end).norm();
    let on_row = carried(&g.distal_pole)?;
    let n = rotation * g.normal;
    let height = (end - on_row).dot(&n);
    let centre = end - n * height;
    let radius = (length * length - height * height).max(0.0).sqrt();
    let outward = on_row - centre;
    let pole = if outward.norm() > 1e-12 {
        centre + outward.normalize() * radius
    } else {
        on_row
    };
    let shift = pole - on_row;
    g.vertices
        .iter()
        .map(|x| carried(x).map(|p| p + shift))
        .collect()
}

/// Where two driven turns with coefficients `c` about `centre` put the
/// vertices (only the wrist moves, so the radius stays as in the reference
/// pose and every link is parallel to the world there).
#[allow(clippy::too_many_arguments)]
fn by_turns(
    g: &Geometry,
    c: &[f64; 4],
    centre: &Vector3<f64>,
    axes: (&Vector3<f64>, &Vector3<f64>),
    reference: (f64, f64),
    angles: (f64, f64),
) -> Vec<Vector3<f64>> {
    let coupling = RowCoupling {
        fe_per_fe: c[0],
        fe_per_rud: c[1],
        rud_per_fe: c[2],
        rud_per_rud: c[3],
    };
    let [f, d] = coupling.row(angles.0, angles.1);
    let [f0, d0] = coupling.row(reference.0, reference.1);
    let r = rotation_about(axes.0, f - f0) * rotation_about(axes.1, d - d0);
    g.vertices
        .iter()
        .map(|x| centre + r * (x - centre))
        .collect()
}

/// The pisiform's definition: its geometry on the seated atlas and its two
/// turns fitted to the rule. `definition` must have its carpus (without the
/// pisiform) and no muscles yet.
pub fn build(
    atlas: &Atlas,
    frames: &Frames,
    definition: &ArmDefinition,
    slides: bool,
    measured: Option<&PisiformCouplingSpec>,
    ligament_slack: bool,
) -> Result<PisiformDefinition, BuildError> {
    if slides && measured.is_some() {
        return Err(error(
            "`pisiform_slides` and `pisiform_measured` are two rules for one motion; choose one",
        ));
    }
    let g = geometry(atlas, frames)?;
    let carpus = definition
        .carpus
        .as_ref()
        .ok_or_else(|| error("the arm has no carpus"))?;
    let arm = Arm::assemble_as_drawn(definition.clone(), Tendon::Rigid)?;
    let f = arm
        .coordinate(&carpus.flexion)
        .ok_or_else(|| error("no wrist flexion"))?;
    let d = arm
        .coordinate(&carpus.deviation)
        .ok_or_else(|| error("no wrist deviation"))?;
    // A grid over four fifths of each range, centred in it.
    let grid = |index: usize| -> Vec<f64> {
        let [low, high] = arm.coordinates[index].range;
        let middle = (low + high) / 2.0;
        let half = 0.4 * (high - low);
        (0..=8)
            .map(|i| middle - half + 2.0 * half * i as f64 / 8.0)
            .collect()
    };
    let mut poses = Vec::new();
    let mut targets = Vec::new();
    for &flexion in &grid(f) {
        for &deviation in &grid(d) {
            let mut q = arm.reference_pose();
            q[f] = flexion;
            q[d] = deviation;
            targets.push(by_rule(&arm, &g, &q)?);
            poses.push((flexion, deviation));
        }
    }
    let radiocarpal = Vector3::from(carpus.radiocarpal_centre);
    // Parameters: the four coefficients, then the centre's offset from the
    // radiocarpal centre in millimetres.
    let centre_of = |c: &[f64; 7]| radiocarpal + Vector3::new(c[4], c[5], c[6]) * 1e-3;
    let axes = (
        Vector3::from(carpus.flexion_axis).normalize(),
        Vector3::from(carpus.deviation_axis).normalize(),
    );
    let reference = (carpus.reference_angles[0], carpus.reference_angles[1]);
    let residual = |c: &[f64; 7]| -> DVector<f64> {
        let mut out = Vec::new();
        let centre = centre_of(c);
        let coefficients = [c[0], c[1], c[2], c[3]];
        for (pose, target) in poses.iter().zip(&targets) {
            let found = by_turns(
                &g,
                &coefficients,
                &centre,
                (&axes.0, &axes.1),
                reference,
                *pose,
            );
            for (a, b) in found.iter().zip(target) {
                out.extend_from_slice((a - b).as_slice());
            }
        }
        DVector::from_vec(out)
    };
    let row = carpus.coupling;
    // Levenberg–Marquardt from three starts (riding on the row; turning
    // with the hand about its centre; half way), keeping the best.
    let solve = |mut c: [f64; 7]| -> Result<([f64; 7], f64), BuildError> {
        let mut cost = residual(&c).norm_squared();
        let mut damping = 1e-3;
        for _ in 0..200 {
            let r = residual(&c);
            let mut jacobian = DMatrix::zeros(r.len(), 7);
            for j in 0..7 {
                let mut moved = c;
                moved[j] += 1e-6;
                jacobian.set_column(j, &((residual(&moved) - &r) / 1e-6));
            }
            let normal = jacobian.transpose() * &jacobian;
            let damped = &normal + DMatrix::from_diagonal(&normal.diagonal()) * damping;
            let step = damped
                .lu()
                .solve(&(jacobian.transpose() * -&r))
                .ok_or_else(|| error("the fit is singular"))?;
            let mut tried = c;
            for (value, change) in tried.iter_mut().zip(step.iter()) {
                *value += change;
            }
            let tried_cost = residual(&tried).norm_squared();
            if tried_cost < cost {
                c = tried;
                damping = (damping / 3.0).max(1e-9);
                if cost - tried_cost < 1e-14 * cost {
                    cost = tried_cost;
                    break;
                }
                cost = tried_cost;
            } else {
                damping *= 4.0;
                if damping > 1e6 {
                    break;
                }
            }
        }
        Ok((c, cost))
    };
    let midcarpal = (Vector3::from(carpus.midcarpal_centre) - radiocarpal) * 1e3;
    let starts = [
        [
            row.fe_per_fe,
            row.fe_per_rud,
            row.rud_per_fe,
            row.rud_per_rud,
            0.0,
            0.0,
            0.0,
        ],
        [1.0, 0.0, 0.0, 1.0, midcarpal.x, midcarpal.y, midcarpal.z],
        [
            (1.0 + row.fe_per_fe) / 2.0,
            row.fe_per_rud / 2.0,
            row.rud_per_fe / 2.0,
            (1.0 + row.rud_per_rud) / 2.0,
            midcarpal.x / 2.0,
            midcarpal.y / 2.0,
            midcarpal.z / 2.0,
        ],
    ];
    let mut best: Option<([f64; 7], f64)> = None;
    for start in starts {
        let found = solve(start)?;
        if best.is_none_or(|(_, cost)| found.1 < cost) {
            best = Some(found);
        }
    }
    let (fitted, _) = best.ok_or_else(|| error("no fit"))?;
    // Without `slides` (the default) the pisiform rides on the triquetrum
    // with the proximal row (R19a section 5.5): the fit is reported only.
    // With `measured` (carpus round 6) it turns by its own measured
    // coupling about the radiocarpal centre, the row's: in the Brown
    // database no centre fits the pisiform's vertices much better (3.6 to
    // 3.9 mm RMS, mostly the rotations' scatter), and a centre carried over
    // from the measured wrists' pisiforms to the atlas's spoils FCU's
    // flexion lever and the pisohamate span in extension
    // (`tools/research/cr6/out_pisiform_kinematics.json`;
    // reports/carpus-round6.md).
    let c = match (slides, measured) {
        (true, _) => fitted,
        (false, Some(m)) => [
            m.fe_per_fe,
            m.fe_per_rud,
            m.rud_per_fe,
            m.rud_per_rud,
            0.0,
            0.0,
            0.0,
        ],
        (false, None) => starts[0],
    };
    let centre = centre_of(&c);
    // Carpus round 7: the span from the distal pole to the ligaments' end
    // at the neutral wrist (both wrist coordinates zero), the slack length
    // when the ligaments may go slack. Judged: no source measures either
    // ligament's slack length; the Brown database holds the pole within
    // about 2 mm of the hook over the wrist's range (carpus round 6), which
    // reads as a ligament taut at the neutral wrist.
    let slack = if ligament_slack {
        let mut q = arm.reference_pose();
        q[f] = 0.0;
        q[d] = 0.0;
        let fail = |e: biomech::multibody::MultibodyError| error(e.to_string());
        let k = arm.model.skeleton().kinematics(&q).map_err(fail)?;
        let hand = arm
            .body("hand")
            .ok_or_else(|| error("the arm has no hand"))?;
        let end = arm
            .carried(hand, &g.ligament_end, &k)
            .map_err(|e| error(e.to_string()))?;
        let pole = Geometry {
            vertices: vec![g.distal_pole],
            ..g.clone()
        };
        let pole = by_turns(
            &pole,
            &[c[0], c[1], c[2], c[3]],
            &centre,
            (&axes.0, &axes.1),
            reference,
            (0.0, 0.0),
        );
        Some(round((pole[0] - end).norm()))
    } else {
        None
    };
    let stats = |c: &[f64; 7]| {
        let r = residual(c);
        let distances: Vec<f64> = r
            .as_slice()
            .chunks(3)
            .map(|v| Vector3::new(v[0], v[1], v[2]).norm())
            .collect();
        let rms = (distances.iter().map(|x| x * x).sum::<f64>() / distances.len() as f64).sqrt();
        (rms, distances.iter().copied().fold(0.0, f64::max))
    };
    // How far the chosen turns leave the pisiform from the sliding rule;
    // with `slides` off, how far the rule would move it from the row.
    let (rms, greatest) = stats(&c);
    let (fit_rms, fit_greatest) = stats(&fitted);
    let (_, slide) = stats(&starts[0]);
    let list = |v: &Vector3<f64>| [round(v.x), round(v.y), round(v.z)];
    let length = (g.distal_pole - g.ligament_end).norm() * 1e3;
    let motion = match (slides, measured) {
        (true, _) => "It turns by the fitted turns below (`pisiform_slides`).".to_string(),
        (false, Some(m)) => format!(
            "It turns by its own measured coupling (carpus round 6, `pisiform_measured`; {}): {:.3} \
             of a degree of flexion per degree of wrist flexion and {:.3} per degree of ulnar \
             deviation, {:.3} and {:.3} of a degree of ulnar deviation, about the radiocarpal \
             centre; the path's ligament stretch is taken as the tendon's. {}",
            m.source, m.fe_per_fe, m.fe_per_rud, m.rud_per_fe, m.rud_per_rud, m.note
        ),
        (false, None) => "It rides on the triquetrum with the proximal row (R19a section 5.5), by \
                          the row's coupling about the radiocarpal centre; the path's ligament \
                          stretch is taken as the tendon's."
            .to_string(),
    };
    let motion = match slack {
        None => motion,
        Some(length) => format!(
            "{motion} The ligaments go slack (carpus round 7, `pisiform_ligament_slack`): shorter than \
             their span at the neutral wrist, {:.1} mm (judged: no source measures their slack length), \
             they carry nothing and flexor carpi ulnaris pulls on the pisiform alone.",
            length * 1e3
        ),
    };
    Ok(PisiformDefinition {
        mesh: PISIFORM.into(),
        centre: list(&centre),
        coupling: RowCoupling {
            fe_per_fe: round(c[0]),
            fe_per_rud: round(c[1]),
            rud_per_fe: round(c[2]),
            rud_per_rud: round(c[3]),
        },
        distal_pole: list(&g.distal_pole),
        ligament_end: list(&g.ligament_end),
        fit_rms: round(rms),
        fit_greatest: round(greatest),
        ligament_slack: slack,
        note: format!(
            "Derived (carpus round 2, item 5; crates/arm_builder/src/pisiform.rs). The pisiform is its own \
             body, the sesamoid of flexor carpi ulnaris: FCU inserts on it and runs on from its distal pole \
             along the pisohamate and pisometacarpal ligaments, {length:.1} mm, to the middle of the hook of \
             the hamate and the palmar base of the fifth metacarpal ({:.1} mm apart) on the hand (R18d \
             section 4.1). {motion} Sensitivity (judgement): if the pisiform kept the triquetrum's attitude and its contact with \
             the pisotriquetral facet ({} triquetrum vertices within {:.0} mm of it) and slid on the facet \
             as far as keeps the ligaments at their length, it would move up to {:.1} mm from the row over \
             four fifths of the wrist's ranges ({} poses); two driven turns fitted to that rule (flexion \
             {:.3} per degree of wrist flexion and {:.3} per degree of ulnar deviation, ulnar deviation \
             {:.3} and {:.3}, about a centre {:.1} mm from the radiocarpal centre) leave its vertices \
             {:.2} mm (root mean square) and {:.2} mm (greatest) from the rule.",
            (g.hook - g.base).norm() * 1e3,
            g.facet_points,
            FACET * 1e3,
            slide * 1e3,
            poses.len(),
            fitted[0],
            fitted[1],
            fitted[2],
            fitted[3],
            (centre_of(&fitted) - radiocarpal).norm() * 1e3,
            fit_rms * 1e3,
            fit_greatest * 1e3
        ),
    })
}
