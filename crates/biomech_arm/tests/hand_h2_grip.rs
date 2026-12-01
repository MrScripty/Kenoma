//! Hand stage H2b: the handle held by the individual phalanges
//! (`biomech_arm::hand::handle`) and the grip and pinch targets of R22c
//! section 8 (T-G1 to T-G4, T-P1 and T-P2), on the arm assembled with the
//! digits (`ArmDefinition::with_hand`). Run with `--nocapture` to see each
//! comparison printed.
//!
//! The strength tests are linear programmes like T-F2's (`hand_h2.rs`): the
//! muscles of the digits, each at most its capacity in the pose (full
//! activation, rigid tendon), and the contact forces, which only push, hold
//! the digits still; the largest grip or pinch they can hold is the answer.
//! Since hand H2c the grip's posture is measured (`shimawaki2019`, through
//! [`grip_pose`]) and each phalanx's contact pushes within its friction cone
//! (μ 0.45, the handle's), not only along its normal.
//! The joints' own passive moments are left out, as in T-F2 and in H1's grip
//! (`grasp.rs`), but for the thumb CMC's: since hand H2h its measured
//! restraint (`kalshoven2024`) enters the thumb's LPs ([`Restraint`]), and the
//! thumb's strength is also tested against `valerocuevas2003`'s thumb-tip
//! forces (T-P3) and `li2004block`'s envelope and median block (T-P4, T-P5).

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::control::share_load;
use biomech::joint::{element_forces, ForceElement, SkeletonState};
use biomech::model::Tendon;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::hand::{
    contact_shares, grip_pose, phalanx, CmcAngles, FingerGrip, GripPosture, Handle, HandleContacts,
    JcsAngle, JointMomentDefinition, PassiveLaw, PhalanxContact, FINGERS,
};
use biomech_arm::Arm;
use common::TestResult;
use nalgebra::{DMatrix, DVector, Vector3};

fn hand_arm() -> Result<Arm, Box<dyn Error>> {
    let definition: ArmDefinition = common::variant::arm_definition()?;
    Ok(Arm::assemble(definition.with_hand()?, Tendon::Rigid)?)
}

/// The coordinates of the four fingers.
fn finger_coordinates(arm: &Arm) -> Result<Vec<usize>, Box<dyn Error>> {
    let mut out = Vec::new();
    for finger in FINGERS {
        for joint in ["mcp_flexion", "mcp_deviation", "pip_flexion", "dip_flexion"] {
            out.push(
                arm.coordinate(&format!("{finger}_{joint}"))
                    .ok_or("no coordinate")?,
            );
        }
    }
    Ok(out)
}

/// The muscles that cross any of `coordinates` in pose `q`.
fn crossing(
    arm: &Arm,
    coordinates: &[usize],
    q: &DVector<f64>,
) -> Result<Vec<String>, Box<dyn Error>> {
    let mut out = Vec::new();
    for muscle in arm.model.muscles() {
        let state = muscle
            .path
            .state(arm.model.skeleton(), q)
            .map_err(|error| format!("{}: {error}", muscle.name))?;
        if coordinates
            .iter()
            .any(|&c| state.moment_arms[c].abs() > 1e-6)
        {
            out.push(muscle.name.clone());
        }
    }
    Ok(out)
}

/// The generalised force of `force` (world) at `point` on `body`.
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
    Ok(skeleton.point_jacobian(q, link, &local)?.transpose() * force)
}

/// How near the handle a phalanx's pad must lie, in the measured posture on
/// the fitted handle, to touch it (judgement: half the pad's 6 mm of soft
/// tissue, which a grip presses together).
const REACH: f64 = 3e-3;

/// The fingers at the measured grip posture ([`grip_pose`]: `shimawaki2019`,
/// interpolated to the 48 mm handle) and the handle placed where it fits
/// their pads best ([`Handle::fitted`]), with the elbow at 90° (as H1's grip
/// test).
fn settled(arm: &Arm) -> Result<(Handle, DVector<f64>), Box<dyn Error>> {
    let mut q = arm.reference_pose();
    q[arm.coordinate("elbow_flexion").ok_or("no elbow")?] = 90.0_f64.to_radians();
    let q = grip_pose(arm, &q)?;
    let (handle, _) = Handle::of(arm)?.fitted(arm, &q)?;
    Ok((handle, q))
}

/// The grip posture with the wrist at `wrist` degrees of flexion.
fn at_wrist(arm: &Arm, base: &DVector<f64>, wrist: f64) -> Result<DVector<f64>, Box<dyn Error>> {
    let mut q = base.clone();
    q[arm.coordinate("wrist_flexion").ok_or("no wrist")?] = wrist.to_radians();
    Ok(q)
}

/// The largest grip, the fingers' push on the handle along the squeeze (what
/// a dynamometer reads), that the finger muscles can hold in pose `q`, with
/// the muscles named in `blocked` off: the grip, each contact's normal force
/// and the muscles' forces.
#[allow(clippy::type_complexity)]
fn largest_grip(
    arm: &Arm,
    handle: &Handle,
    q: &DVector<f64>,
    blocked: &[&str],
    deviation_held: bool,
    friction: bool,
) -> Result<(f64, Vec<(PhalanxContact, f64)>, Vec<(String, f64)>), Box<dyn Error>> {
    largest_grip_by(
        arm,
        handle,
        q,
        blocked,
        deviation_held,
        friction,
        Measure::Squeeze,
    )
}

/// What a grip LP maximises (hand H2s's diagnosis): the push along the
/// squeeze, as a dynamometer reads it, or the contacts' summed normal
/// forces, as a glove of pressure sensors reads it (`kong2005grip`).
#[derive(Clone, Copy, PartialEq)]
enum Measure {
    Squeeze,
    Normal,
    /// A handle split along its axis square to the squeeze, as an
    /// instrumented split handle reads it (`welcome2004`): the push of the
    /// contacts on the far half only; a pad on the palm's half presses the
    /// half the palm does.
    Split,
    /// A two-bar dynamometer (hand round H2t; Jamar, MIE): the fingers
    /// close on the moving bar, the palm rests on the fixed one, and the
    /// space between them holds nothing. The push along the squeeze of the
    /// contacts on the far half (the moving bar's face); a pad on the palm's
    /// half has nothing to press on and takes no force.
    TwoBar,
}

/// [`largest_grip`], maximising `measure`. The grip is the LP's optimum;
/// the contact and muscle forces returned are those of least squared
/// activation among the optima ([`grip_by_least_activation`]).
#[allow(clippy::type_complexity)]
fn largest_grip_by(
    arm: &Arm,
    handle: &Handle,
    q: &DVector<f64>,
    blocked: &[&str],
    deviation_held: bool,
    friction: bool,
    measure: Measure,
) -> Result<(f64, Vec<(PhalanxContact, f64)>, Vec<(String, f64)>), Box<dyn Error>> {
    let chosen = grip_by_least_activation(
        arm,
        handle,
        q,
        blocked,
        deviation_held,
        friction,
        measure,
        REACH,
    )?;
    Ok((chosen.grip, chosen.forces, chosen.pattern))
}

/// How far below the LP's optimum the least-activation choice holds the
/// grip, as a fraction of it (judged: far below anything printed, and
/// above the simplex's rounding so that the optimum's face is reached).
const OPTIMUM_SLACK: f64 = 1e-7;

/// The largest shortfall of the least-activation choice from its request,
/// as a fraction of the grip (judged: far below the printed precision;
/// hand round H2u raised it from 1e-5, which a solved posture at 35° of
/// extension missed by 2.2e-3 N of 218 N, unconverged). Reviewed in hand
/// round H2v with the robust LP: kept. The misses are the load sharing's,
/// not the LP's: with every LP answer checked, two solved postures still
/// miss by 1.0e-5 of the grip (2.2e-3 N of 218.1 N in the posture survey,
/// 3.9e-3 N of 373.1 N on the two-bar handle at 20° of extension), both
/// reported converged; at 1e-5 those two tests stop with an error.
const CHOICE_TOLERANCE: f64 = 1e-4;

/// The scale of a contact's column in the least-activation choice, in
/// newtons (judged): a contact's force counts in the summed squares as
/// (force / this)², per newton squared a hundredth to a thousandth of a
/// muscle's (whose capacity is a few hundred newtons), so the choice is the
/// muscles' least squared activation, the contacts' smallest forces
/// breaking ties. At 3e3 and 1e4 the shares printed agree to every digit;
/// at 3e4 and above the load sharing no longer converges (its scaled joint
/// equations grow too ill-conditioned).
const CONTACT_SCALE: f64 = 1e4;

/// One grip chosen among the LP's optima ([`grip_by_least_activation`]).
struct GripChoice {
    /// The LP's optimum (N).
    grip: f64,
    /// Each contact's normal force (N), of the least-activation choice.
    forces: Vec<(PhalanxContact, f64)>,
    /// Each contact's tangential (friction) force along its cone's plane,
    /// signed, as a fraction of μ times its normal force: ±1 on the cone's
    /// edge, 0 along the normal.
    tilt: Vec<f64>,
    /// The share of the grip that the contacts' tangential forces give.
    friction_share: f64,
    /// Each muscle's force (N), of the least-activation choice.
    pattern: Vec<(String, f64)>,
    /// The summed squared activations (force over capacity) of the choice,
    /// and of the LP's own vertex.
    effort: f64,
    vertex_effort: f64,
    /// Each contact's normal force (N) at the LP's own vertex.
    vertex_forces: Vec<f64>,
}

/// The grip LP's pieces in pose `q` ([`grip_by_least_activation`]): the
/// contacts within reach (on a [`Measure::TwoBar`] handle only those on its
/// far half), each contact's two friction-cone edges (its index, the push's
/// direction and its tangential part), the muscles crossing the finger
/// joints, the joints balanced, and the rows: one per joint (muscle moment
/// arms, then each edge's generalised force), and last the measure's
/// reading of each edge (zero for the muscles). Also the squeeze's
/// direction (world).
struct GripRows {
    contacts: Vec<PhalanxContact>,
    edges: Vec<(usize, Vector3<f64>, Vector3<f64>)>,
    muscles: Vec<String>,
    coordinates: Vec<usize>,
    rows: DMatrix<f64>,
    reading: Vec<f64>,
    normal: Vector3<f64>,
}

fn grip_rows(
    arm: &Arm,
    handle: &Handle,
    q: &DVector<f64>,
    deviation_held: bool,
    friction: bool,
    measure: Measure,
    reach: f64,
) -> Result<GripRows, Box<dyn Error>> {
    let kinematics = arm.model.skeleton().kinematics(q)?;
    let hand = arm.body("hand").ok_or("no hand")?;
    let normal = kinematics.rotation(hand.link)? * handle.normal;
    let axis = kinematics.rotation(hand.link)? * handle.axis;
    let contacts: Vec<PhalanxContact> = handle
        .contacts(arm, q)?
        .into_iter()
        .filter(|c| c.gap < reach)
        .filter(|c| measure != Measure::TwoBar || c.normal.dot(&normal) > 0.0)
        .collect();
    let mut coordinates = finger_coordinates(arm)?;
    if deviation_held {
        coordinates.retain(|&c| !arm.coordinates[c].name.ends_with("mcp_deviation"));
    }
    let muscles = crossing(arm, &coordinates, q)?;
    // Each contact pushes within its friction cone, in the plane square to
    // the handle's axis (hand H2c): along the normal, tilted by ± μ towards
    // the handle's tangent; μ = 0 leaves the normal alone.
    let mu = if friction { handle.friction } else { 0.0 };
    let edges: Vec<(usize, Vector3<f64>, Vector3<f64>)> = contacts
        .iter()
        .enumerate()
        .flat_map(|(k, c)| {
            let tangent = axis.cross(&c.normal).normalize();
            [
                (k, c.normal + tangent * mu, tangent * mu),
                (k, c.normal - tangent * mu, -tangent * mu),
            ]
        })
        .collect();
    let (m, n) = (muscles.len(), edges.len());
    let mut rows = DMatrix::zeros(coordinates.len() + 1, m + n);
    for (j, muscle) in muscles.iter().enumerate() {
        for (i, &c) in coordinates.iter().enumerate() {
            rows[(i, j)] = common::moment_arm(arm, muscle, &arm.coordinates[c].name, q)?;
        }
    }
    let mut reading = vec![0.0; n];
    for (e, (k, direction, _)) in edges.iter().enumerate() {
        let contact = &contacts[*k];
        let push = generalised(arm, &contact.body, &contact.point, direction, q)?;
        for (i, &c) in coordinates.iter().enumerate() {
            rows[(i, m + e)] = push[c];
        }
        reading[e] = match measure {
            Measure::Squeeze | Measure::TwoBar => direction.dot(&normal),
            Measure::Normal => 1.0,
            Measure::Split if contact.normal.dot(&normal) > 0.0 => direction.dot(&normal),
            Measure::Split => 0.0,
        };
        rows[(coordinates.len(), m + e)] = reading[e];
    }
    Ok(GripRows {
        contacts,
        edges,
        muscles,
        coordinates,
        rows,
        reading,
        normal,
    })
}

/// The largest grip (`measure`) the finger muscles can hold in pose `q`,
/// and among the muscle and contact forces that hold it, those of least
/// summed squared activation (hand round H2t; the lead's decision on H2s).
///
/// The grip LP's optimum is a vertex, and its optimum is not unique: many
/// sets of muscle and contact forces hold the same largest grip. H2s found
/// the vertex's per-finger phalanx loads far from `neumann2019grip`'s. The
/// model's own criterion for sharing a load among muscles is least summed
/// squared activation (`biomech::control::share_load`, which the
/// controller uses), so the choice among the optima is made by it: the
/// joint balances and the grip at the optimum (less [`OPTIMUM_SLACK`]) are
/// the request, each muscle's column its moment arms times its capacity
/// (activation 0 to 1, rigid tendon, no passive force, as the LP has), and
/// each friction-cone edge a column scaled by [`CONTACT_SCALE`].
#[allow(clippy::too_many_arguments)]
fn grip_by_least_activation(
    arm: &Arm,
    handle: &Handle,
    q: &DVector<f64>,
    blocked: &[&str],
    deviation_held: bool,
    friction: bool,
    measure: Measure,
    reach: f64,
) -> Result<GripChoice, Box<dyn Error>> {
    let GripRows {
        contacts,
        edges,
        muscles,
        coordinates,
        rows,
        reading,
        normal,
    } = grip_rows(arm, handle, q, deviation_held, friction, measure, reach)?;
    let (m, n) = (muscles.len(), edges.len());
    let mut goal = DVector::zeros(coordinates.len() + 1);
    goal[coordinates.len()] = 1.0;
    let mut upper = Vec::with_capacity(m + n);
    for muscle in &muscles {
        upper.push(if blocked.contains(&muscle.as_str()) {
            0.0
        } else {
            common::lp::capacity(arm, muscle, q)?
        });
    }
    upper.extend(std::iter::repeat_n(1e4, n));
    let (grip, x) = common::lp::largest(&rows, &goal, &upper).ok_or("no solution")?;
    // The least squared activation among the optima: columns in units of
    // activation (muscles) and of CONTACT_SCALE (contacts).
    let mut columns = rows.clone();
    for (j, capacity) in upper.iter().enumerate().take(m) {
        let scaled = columns.column(j) * *capacity;
        columns.set_column(j, &scaled);
    }
    for e in 0..n {
        let scaled = columns.column(m + e) * CONTACT_SCALE;
        columns.set_column(m + e, &scaled);
    }
    let wanted = &goal * (grip * (1.0 - OPTIMUM_SLACK));
    let shared = share_load(&columns, &DVector::zeros(rows.nrows()), &wanted);
    let missed = shared.shortfall.amax();
    // The request is the optimum's own face, so it is met to rounding or
    // nearly: a shortfall within CHOICE_TOLERANCE of the grip is accepted
    // whether or not the load sharing reports convergence (at 40° of wrist
    // flexion it stops 5.6e-4 N short of 197 N, unconverged).
    if missed > CHOICE_TOLERANCE * grip.max(1.0) {
        return Err(format!(
            "no least-activation grip at the optimum {grip:.3} N (shortfall {missed:.3e})"
        )
        .into());
    }
    let chosen: Vec<f64> = (0..m + n)
        .map(|j| shared.activations[j] * if j < m { upper[j] } else { CONTACT_SCALE })
        .collect();
    let effort_of = |f: &[f64]| -> f64 {
        (0..m)
            .filter(|&j| upper[j] > 0.0)
            .map(|j| (f[j] / upper[j]).powi(2))
            .sum()
    };
    // Each contact's normal force and tilt, and the grip its tangential
    // forces give.
    let mut normals = vec![0.0; contacts.len()];
    let mut vertex_normals = vec![0.0; contacts.len()];
    let mut signed = vec![0.0; contacts.len()];
    let mut from_friction = 0.0;
    for (e, (k, _, tangential)) in edges.iter().enumerate() {
        normals[*k] += chosen[m + e];
        vertex_normals[*k] += x[m + e];
        signed[*k] += if e % 2 == 0 {
            chosen[m + e]
        } else {
            -chosen[m + e]
        };
        from_friction += chosen[m + e]
            * match measure {
                Measure::Normal => 0.0,
                _ if reading[e] == 0.0 => 0.0,
                _ => tangential.dot(&normal),
            };
    }
    let tilt = normals
        .iter()
        .zip(&signed)
        .map(|(n, s)| if *n > 1e-9 { s / n } else { 0.0 })
        .collect();
    Ok(GripChoice {
        grip,
        effort: effort_of(&chosen),
        vertex_effort: effort_of(&x),
        friction_share: from_friction / grip.max(1e-12),
        forces: contacts.into_iter().zip(normals).collect(),
        tilt,
        pattern: muscles
            .into_iter()
            .zip(chosen[..m].iter().copied())
            .collect(),
        vertex_forces: vertex_normals,
    })
}

/// Hand round H2u: how near a solved posture's pad must lie to the handle
/// to touch it (judged: ten times `CLOSED_TOLERANCE`, a tenth of a
/// millimetre). The closed pads lie on the handle to rounding; a pad
/// further off does not touch, where the measured posture's [`REACH`]
/// would count it.
const SOLVED_REACH: f64 = 1e-4;

/// The step of the knuckle's search grid in [`solve_posture`] (judged).
const KNUCKLE_GRID_DEG: f64 = 2.0;

/// Where the golden-section refinement of a knuckle stops (judged: far
/// below any printed angle).
const KNUCKLE_TOLERANCE_DEG: f64 = 0.01;

/// The fingers' posture on the handle in a strength test (hand round H2u).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Posture {
    /// The measured grip posture ([`grip_pose`]: `shimawaki2019`) at every
    /// wrist angle, its pads within [`REACH`] of the fitted handle.
    Measured,
    /// Solved under load ([`solve_posture`]).
    UnderLoad,
}

impl Posture {
    /// The arm's own ([`GripPosture::solved_in`]; staged, off by default).
    fn of(arm: &Arm) -> Self {
        if GripPosture::solved_in(arm) {
            Self::UnderLoad
        } else {
            Self::Measured
        }
    }

    fn other(self) -> Self {
        match self {
            Self::Measured => Self::UnderLoad,
            Self::UnderLoad => Self::Measured,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Measured => "measured posture",
            Self::UnderLoad => "posture solved under load",
        }
    }
}

/// What [`solve_posture`] maximises in a pose: the whole value and each
/// finger's part of it.
type PostureValue<'a> = dyn Fn(&DVector<f64>) -> Result<(f64, [f64; 4]), Box<dyn Error>> + 'a;

/// A finger posture solved under load ([`solve_posture`]).
struct SolvedPosture {
    /// The pose.
    q: DVector<f64>,
    /// The value maximised there.
    value: f64,
}

/// Hand round H2u: the fingers' posture on `handle` under load, the wrist
/// and every other joint as in `q`.
///
/// Each finger wraps the handle ([`Handle::close_finger`]): its PIP and
/// then its DIP close from the open end of their measured ranges
/// (`bk2024`) until their pads touch it, so that the finger's one free
/// angle is its knuckle's, from the open end of its measured range to
/// where its proximal pad touches the handle (with `far_half`, a two-bar
/// handle's moving bar: only its far half). The knuckle is put where
/// `value` (a strength LP's reading, and each finger's part of it) is
/// greatest: the posture is chosen as the LP chooses the muscles' forces,
/// for the largest reading, which is what a subject asked to squeeze as
/// hard as possible seeks. With `separable` no muscle or limit is shared
/// between fingers, so each finger's part depends on its own posture only
/// and the four are searched together; otherwise one finger at a time,
/// `rounds` times round, from the measured posture's knuckles.
fn solve_posture(
    arm: &Arm,
    handle: &Handle,
    q: &DVector<f64>,
    far_half: bool,
    separable: bool,
    rounds: usize,
    value: &PostureValue<'_>,
) -> Result<SolvedPosture, Box<dyn Error>> {
    let mut ranges = [(0.0, 0.0); 4];
    let mut measured = [0.0; 4];
    for (f, finger) in FINGERS.iter().enumerate() {
        let c = arm
            .coordinate(&format!("{finger}_mcp_flexion"))
            .ok_or("no knuckle")?;
        let [low, high] = arm.coordinates[c].range;
        let touch = handle.closed_joint(arm, q, c, &phalanx(finger, "proximal"), far_half)?;
        ranges[f] = (low, touch.map_or(high, |t| t.min(high)));
        measured[f] = q[c].clamp(ranges[f].0, ranges[f].1);
    }
    // The pose with each finger closed on the handle at its knuckle angle,
    // and which fingers could be (a finger that cannot keeps `q`'s).
    let pose_of = |knuckles: &[f64; 4]| -> Result<(DVector<f64>, [bool; 4]), Box<dyn Error>> {
        let mut out = q.clone();
        let mut wraps = [false; 4];
        for (f, finger) in FINGERS.iter().enumerate() {
            if let Some(closed) = handle.close_finger(arm, &out, finger, knuckles[f], far_half)? {
                out = closed;
                wraps[f] = true;
            }
        }
        Ok((out, wraps))
    };
    // Each finger's part (or, not separable, the whole value) at a set of
    // knuckles; minus infinity where a finger cannot wrap the handle.
    let parts_at = |knuckles: &[f64; 4]| -> Result<[f64; 4], Box<dyn Error>> {
        let (pose, wraps) = pose_of(knuckles)?;
        let (total, parts) = value(&pose)?;
        let mut out = [f64::NEG_INFINITY; 4];
        for f in 0..4 {
            if separable && wraps[f] {
                out[f] = parts[f];
            } else if !separable && wraps.iter().all(|w| *w) {
                out[f] = total;
            }
        }
        Ok(out)
    };
    let grid = |f: usize| -> Vec<f64> {
        let (low, high) = ranges[f];
        let step = KNUCKLE_GRID_DEG.to_radians();
        let mut out = Vec::new();
        let mut t = low;
        while t < high - 1e-9 {
            out.push(t);
            t += step;
        }
        out.push(high);
        out
    };
    // Golden-section refinement of the fingers in `which` together, each
    // in its own bracket round its best grid point; returns the best seen.
    let golden = |which: &[usize],
                  knuckles: &mut [f64; 4],
                  best: &mut [(f64, f64); 4],
                  brackets: [(f64, f64); 4]|
     -> Result<(), Box<dyn Error>> {
        let ratio = (5.0_f64.sqrt() - 1.0) / 2.0;
        let mut a = [0.0; 4];
        let mut b = [0.0; 4];
        let mut c = [0.0; 4];
        let mut d = [0.0; 4];
        for &f in which {
            (a[f], b[f]) = brackets[f];
            c[f] = b[f] - ratio * (b[f] - a[f]);
            d[f] = a[f] + ratio * (b[f] - a[f]);
        }
        let probe = |points: &[f64; 4],
                     knuckles: &mut [f64; 4],
                     best: &mut [(f64, f64); 4]|
         -> Result<[f64; 4], Box<dyn Error>> {
            for &f in which {
                knuckles[f] = points[f];
            }
            let parts = parts_at(knuckles)?;
            for &f in which {
                if parts[f] > best[f].0 {
                    best[f] = (parts[f], points[f]);
                }
            }
            Ok(parts)
        };
        let mut fc = probe(&c, knuckles, best)?;
        let mut fd = probe(&d, knuckles, best)?;
        while which
            .iter()
            .any(|&f| b[f] - a[f] > KNUCKLE_TOLERANCE_DEG.to_radians())
        {
            let mut next = [0.0; 4];
            let mut left = [false; 4];
            for &f in which {
                if fc[f] >= fd[f] {
                    b[f] = d[f];
                    d[f] = c[f];
                    fd[f] = fc[f];
                    c[f] = b[f] - ratio * (b[f] - a[f]);
                    next[f] = c[f];
                    left[f] = true;
                } else {
                    a[f] = c[f];
                    c[f] = d[f];
                    fc[f] = fd[f];
                    d[f] = a[f] + ratio * (b[f] - a[f]);
                    next[f] = d[f];
                }
            }
            let parts = probe(&next, knuckles, best)?;
            for &f in which {
                if left[f] {
                    fc[f] = parts[f];
                } else {
                    fd[f] = parts[f];
                }
            }
        }
        for &f in which {
            knuckles[f] = best[f].1;
        }
        Ok(())
    };
    let grids: Vec<Vec<f64>> = (0..4).map(grid).collect();
    let mut knuckles = measured;
    let mut best = [(f64::NEG_INFINITY, 0.0); 4];
    // Each finger's best grid point and the bracket round it.
    let bracket = |g: &[f64], at: usize| -> (f64, f64) {
        (
            g[at.saturating_sub(1)],
            g[(at + 1).min(g.len().saturating_sub(1))],
        )
    };
    if separable {
        let longest = grids.iter().map(Vec::len).max().unwrap_or(0);
        let mut at = [0usize; 4];
        for k in 0..longest {
            let mut trial = [0.0; 4];
            for f in 0..4 {
                trial[f] = grids[f][k.min(grids[f].len() - 1)];
            }
            let parts = parts_at(&trial)?;
            for f in 0..4 {
                if parts[f] > best[f].0 {
                    best[f] = (parts[f], trial[f]);
                    at[f] = k.min(grids[f].len() - 1);
                }
            }
        }
        if best.iter().any(|(v, _)| !v.is_finite()) {
            return Err("a finger cannot wrap the handle anywhere in its range".into());
        }
        let mut brackets = [(0.0, 0.0); 4];
        for f in 0..4 {
            brackets[f] = bracket(&grids[f], at[f]);
            knuckles[f] = best[f].1;
        }
        golden(&[0, 1, 2, 3], &mut knuckles, &mut best, brackets)?;
    } else {
        // From the measured posture's knuckles, or the first that wraps.
        if !parts_at(&knuckles)?[0].is_finite() {
            for f in 0..4 {
                for &t in &grids[f] {
                    let mut trial = knuckles;
                    trial[f] = t;
                    if pose_of(&trial)?.1[f] {
                        knuckles[f] = t;
                        break;
                    }
                }
            }
        }
        for _ in 0..rounds {
            for f in 0..4 {
                let mut own = [(f64::NEG_INFINITY, knuckles[f]); 4];
                let mut at = 0;
                for (k, &t) in grids[f].iter().enumerate() {
                    let mut trial = knuckles;
                    trial[f] = t;
                    let parts = parts_at(&trial)?;
                    if parts[f] > own[f].0 {
                        own[f] = (parts[f], t);
                        at = k;
                    }
                }
                if !own[f].0.is_finite() {
                    return Err("the fingers cannot wrap the handle together".into());
                }
                knuckles[f] = own[f].1;
                let mut brackets = [(0.0, 0.0); 4];
                brackets[f] = bracket(&grids[f], at);
                golden(&[f], &mut knuckles, &mut own, brackets)?;
                best[f] = own[f];
            }
        }
    }
    let (pose, wraps) = pose_of(&knuckles)?;
    if !wraps.iter().all(|w| *w) {
        return Err("the solved posture does not wrap the handle".into());
    }
    let (total, _) = value(&pose)?;
    Ok(SolvedPosture {
        q: pose,
        value: total,
    })
}

/// The bounds of a grip LP's columns: each muscle's capacity in pose `q`
/// (0 when `blocked`), then each friction-cone edge's 1e4 N.
fn grip_bounds(
    arm: &Arm,
    muscles: &[String],
    edges: usize,
    blocked: &[&str],
    q: &DVector<f64>,
) -> Result<Vec<f64>, Box<dyn Error>> {
    let mut upper = Vec::with_capacity(muscles.len() + edges);
    for muscle in muscles {
        upper.push(if blocked.contains(&muscle.as_str()) {
            0.0
        } else {
            common::lp::capacity(arm, muscle, q)?
        });
    }
    upper.extend(std::iter::repeat_n(1e4, edges));
    Ok(upper)
}

/// The largest grip (`measure`) in pose `q` with the solved posture's
/// contacts ([`SOLVED_REACH`]), and each finger's part of it (the reading
/// of its contacts' forces at the LP's optimum; the fingers share no
/// muscle, so each part is that finger's own largest).
fn grip_parts(
    arm: &Arm,
    handle: &Handle,
    q: &DVector<f64>,
    blocked: &[&str],
    deviation_held: bool,
    friction: bool,
    measure: Measure,
) -> Result<(f64, [f64; 4]), Box<dyn Error>> {
    let GripRows {
        contacts,
        edges,
        muscles,
        coordinates,
        rows,
        reading,
        ..
    } = grip_rows(
        arm,
        handle,
        q,
        deviation_held,
        friction,
        measure,
        SOLVED_REACH,
    )?;
    let m = muscles.len();
    let mut goal = DVector::zeros(coordinates.len() + 1);
    goal[coordinates.len()] = 1.0;
    let upper = grip_bounds(arm, &muscles, edges.len(), blocked, q)?;
    let Some((grip, x)) = common::lp::largest(&rows, &goal, &upper) else {
        return Ok((f64::NEG_INFINITY, [f64::NEG_INFINITY; 4]));
    };
    let mut parts = [0.0; 4];
    for (e, (k, _, _)) in edges.iter().enumerate() {
        if let Some(f) = FINGERS
            .iter()
            .position(|finger| contacts[*k].body.starts_with(finger))
        {
            parts[f] += reading[e] * x[m + e];
        }
    }
    Ok((grip, parts))
}

/// Hand round H2u: the grip in `posture`. Measured: as
/// [`grip_by_least_activation`] in `q`. Under load: the fingers' posture
/// solved for the largest grip ([`solve_posture`]), then the
/// least-activation choice there. Also the pose used.
#[allow(clippy::too_many_arguments)]
fn grip_in(
    arm: &Arm,
    handle: &Handle,
    q: &DVector<f64>,
    blocked: &[&str],
    deviation_held: bool,
    friction: bool,
    measure: Measure,
    posture: Posture,
) -> Result<(GripChoice, DVector<f64>), Box<dyn Error>> {
    match posture {
        Posture::Measured => Ok((
            grip_by_least_activation(
                arm,
                handle,
                q,
                blocked,
                deviation_held,
                friction,
                measure,
                REACH,
            )?,
            q.clone(),
        )),
        Posture::UnderLoad => {
            let solved = solve_posture(
                arm,
                handle,
                q,
                measure == Measure::TwoBar,
                true,
                1,
                &|pose| {
                    grip_parts(
                        arm,
                        handle,
                        pose,
                        blocked,
                        deviation_held,
                        friction,
                        measure,
                    )
                },
            )?;
            let chosen = grip_by_least_activation(
                arm,
                handle,
                &solved.q,
                blocked,
                deviation_held,
                friction,
                measure,
                SOLVED_REACH,
            )?;
            Ok((chosen, solved.q))
        }
    }
}

/// The grip (`measure`) in `posture` with the wrist swept from 80° of
/// extension to 60° of flexion in 10° steps, each printed: the strongest
/// and the wrist's flexion there (degrees).
fn wrist_sweep(
    arm: &Arm,
    handle: &Handle,
    base: &DVector<f64>,
    measure: Measure,
    posture: Posture,
) -> Result<(f64, f64), Box<dyn Error>> {
    let mut best = (0.0_f64, 0.0);
    println!("wrist flexion: grip force N");
    for step in -8..=6 {
        let wrist = 10.0 * f64::from(step);
        let q = at_wrist(arm, base, wrist)?;
        let (chosen, _) = grip_in(arm, handle, &q, &[], true, true, measure, posture)?;
        println!("{wrist:.0}°: {:.0}", chosen.grip);
        if chosen.grip > best.0 {
            best = (chosen.grip, wrist);
        }
    }
    Ok(best)
}

/// What a grip LP adds to [`grip_parts`]' (hand round H2u's diagnosis of
/// the flexed wrist's gap).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Extras {
    /// Each muscle pulls at least its passive fibre force at its length
    /// (rigid tendon; the model's own passive force–length law): a muscle
    /// at rest is not slack where it is stretched. The LP's lower bound is
    /// otherwise 0.
    passive_muscles: bool,
    /// The finger joints' own passive moments (`hand.passive`: `shi2020`'s
    /// knuckles, `dionysian2005`'s PIP and DIP).
    passive_joints: bool,
    /// The wrist held by its own muscles: its flexion and deviation
    /// balanced by every muscle crossing it, the handle's push on the hand
    /// adding nothing there (the dynamometer is held in the hand, so the
    /// hand's pushes on it sum to nothing), as H1's held test.
    wrist_held: bool,
}

/// A muscle's passive fibre force along its tendon in pose `q` (rigid
/// tendon), as [`common::lp::capacity`] reckons its passive part.
fn passive_force(arm: &Arm, muscle: &str, q: &DVector<f64>) -> Result<f64, Box<dyn Error>> {
    let index = arm.muscle(muscle).ok_or("no muscle")?;
    let p = &arm.model.muscles()[index].parameters;
    let length = common::path_length(arm, muscle, q)?;
    let height = p.optimal_fiber_length * p.pennation_at_optimal.sin();
    let along = (length - p.tendon_slack_length).max(1e-6);
    let fibre = (along * along + height * height).sqrt();
    let norm = fibre / p.optimal_fiber_length;
    Ok(p.max_isometric_force * p.passive_force_length.value(norm).0 * along / fibre)
}

/// The largest grip (`measure`, contacts within `reach`) in pose `q` with
/// `extras`, the knuckles' deviation held, friction on; and each finger's
/// part of it (the reading of its contacts' forces at the optimum: each
/// finger's own largest when the fingers share no muscle, that is unless
/// the wrist is held).
fn grip_with(
    arm: &Arm,
    handle: &Handle,
    q: &DVector<f64>,
    measure: Measure,
    reach: f64,
    extras: Extras,
) -> Result<(f64, [f64; 4]), Box<dyn Error>> {
    let base = grip_rows(arm, handle, q, true, true, measure, reach)?;
    let wrist: Vec<usize> = if extras.wrist_held {
        vec![
            arm.coordinate("wrist_flexion").ok_or("no wrist")?,
            arm.coordinate("wrist_deviation").ok_or("no deviation")?,
        ]
    } else {
        Vec::new()
    };
    let mut muscles = base.muscles.clone();
    for name in crossing(arm, &wrist, q)? {
        if !muscles.contains(&name) {
            muscles.push(name);
        }
    }
    let (k, w, m, n) = (
        base.coordinates.len(),
        wrist.len(),
        muscles.len(),
        base.edges.len(),
    );
    let mut rows = DMatrix::zeros(k + w + 1, m + n);
    for (j, muscle) in muscles.iter().enumerate() {
        for (i, &c) in base.coordinates.iter().chain(&wrist).enumerate() {
            rows[(i, j)] = common::moment_arm(arm, muscle, &arm.coordinates[c].name, q)?;
        }
    }
    for e in 0..n {
        for i in 0..k {
            rows[(i, m + e)] = base.rows[(i, base.muscles.len() + e)];
        }
        rows[(k + w, m + e)] = base.reading[e];
    }
    let mut goal = DVector::zeros(k + w + 1);
    goal[k + w] = 1.0;
    let mut upper = grip_bounds(arm, &muscles, n, &[], q)?;
    let mut offset = DVector::zeros(k + w + 1);
    if extras.passive_muscles {
        for (j, muscle) in muscles.iter().enumerate() {
            let passive = passive_force(arm, muscle, q)?;
            upper[j] = (upper[j] - passive).max(0.0);
            offset += rows.column(j) * passive;
        }
    }
    if extras.passive_joints {
        let hand = arm.definition.hand.as_ref().ok_or("no hand")?;
        let value = |name: &str| arm.coordinate(name).map_or(0.0, |c| q[c]);
        for entry in &hand.passive {
            let (argument, slopes) = entry.argument(&value);
            let moment = entry.law.moment(argument);
            for (name, slope) in slopes {
                if let Some(i) = arm
                    .coordinate(&name)
                    .and_then(|c| base.coordinates.iter().position(|&b| b == c))
                {
                    offset[i] += moment * slope;
                }
            }
        }
    }
    let Some((grip, x)) = common::lp::largest_with(&rows, &goal, &offset, &upper) else {
        return Ok((f64::NEG_INFINITY, [f64::NEG_INFINITY; 4]));
    };
    let mut parts = [0.0; 4];
    for (e, (c, _, _)) in base.edges.iter().enumerate() {
        if let Some(f) = FINGERS
            .iter()
            .position(|finger| base.contacts[*c].body.starts_with(finger))
        {
            parts[f] += base.reading[e] * x[m + e];
        }
    }
    Ok((grip, parts))
}

/// [`grip_with`] in `posture` (solved for the same LP under load): the grip
/// and the pose.
fn grip_with_in(
    arm: &Arm,
    handle: &Handle,
    q: &DVector<f64>,
    measure: Measure,
    extras: Extras,
    posture: Posture,
) -> Result<(f64, DVector<f64>), Box<dyn Error>> {
    match posture {
        Posture::Measured => Ok((
            grip_with(arm, handle, q, measure, REACH, extras)?.0,
            q.clone(),
        )),
        Posture::UnderLoad => {
            let solved = solve_posture(
                arm,
                handle,
                q,
                measure == Measure::TwoBar,
                !extras.wrist_held,
                2,
                &|pose| grip_with(arm, handle, pose, measure, SOLVED_REACH, extras),
            )?;
            Ok((solved.value, solved.q))
        }
    }
}

/// The finger joints' flexion in pose `q`, degrees: per finger MCP, PIP,
/// DIP.
fn finger_angles(arm: &Arm, q: &DVector<f64>) -> Result<[[f64; 3]; 4], Box<dyn Error>> {
    let mut out = [[0.0; 3]; 4];
    for (f, finger) in FINGERS.iter().enumerate() {
        for (j, joint) in ["mcp_flexion", "pip_flexion", "dip_flexion"]
            .iter()
            .enumerate()
        {
            out[f][j] = q[arm
                .coordinate(&format!("{finger}_{joint}"))
                .ok_or("no finger joint")?]
            .to_degrees();
        }
    }
    Ok(out)
}

/// The finger angles of `q` as words.
fn angle_words(arm: &Arm, q: &DVector<f64>) -> Result<String, Box<dyn Error>> {
    Ok(finger_angles(arm, q)?
        .iter()
        .zip(FINGERS)
        .map(|(a, finger)| format!("{finger} {:.0}/{:.0}/{:.0}", a[0], a[1], a[2]))
        .collect::<Vec<_>>()
        .join(", "))
}

/// The intrinsic muscles of the fingers.
const INTRINSICS: [&str; 13] = [
    "first_dorsal_interosseous",
    "first_palmar_interosseous",
    "second_dorsal_interosseous",
    "third_dorsal_interosseous",
    "second_palmar_interosseous",
    "fourth_dorsal_interosseous",
    "third_palmar_interosseous",
    "lumbrical_1",
    "lumbrical_2",
    "lumbrical_3",
    "lumbrical_4",
    "abductor_digiti_minimi",
    "flexor_digiti_minimi",
];

/// The measured grip posture (hand H2c; `shimawaki2019`, 10 men, CT,
/// interpolated to the 48 mm handle) wraps the handle: placed where it fits
/// the twelve finger pads best, every phalanx lies within the pad's reach of
/// it (R22c section 7 step 2: contacts on the phalanges). The model's
/// finger geometry and the measured posture agree to the printed gaps.
#[test]
fn the_measured_grip_posture_wraps_the_handle_with_every_phalanx() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    let original = Handle::of(&arm)?;
    println!(
        "the handle sits {:.1} mm from the grip landmark, its axis turned {:.1}° from the knuckles' line",
        (handle.centre - original.centre).norm() * 1e3,
        handle.axis.angle(&original.axis).to_degrees()
    );
    let q = at_wrist(&arm, &base, 0.0)?;
    for finger in FINGERS {
        let angle = |j: &str| -> Result<f64, Box<dyn Error>> {
            Ok(q[arm.coordinate(&format!("{finger}_{j}")).ok_or("no")?].to_degrees())
        };
        println!(
            "{finger}: MCP {:.1}°, PIP {:.1}°, DIP {:.1}° on the 48 mm handle",
            angle("mcp_flexion")?,
            angle("pip_flexion")?,
            angle("dip_flexion")?
        );
    }
    let contacts = handle.contacts(&arm, &q)?;
    for contact in &contacts {
        println!("{}: gap {:.2} mm", contact.body, contact.gap * 1e3);
    }
    let rms = (contacts.iter().map(|c| c.gap * c.gap).sum::<f64>() / contacts.len() as f64).sqrt();
    println!("root mean square gap {:.2} mm", rms * 1e3);
    for finger in FINGERS {
        for bone in ["proximal", "middle", "distal"] {
            let body = phalanx(finger, bone);
            let found = contacts
                .iter()
                .find(|c| c.body == body)
                .ok_or("no contact")?;
            assert!(
                found.gap.abs() < REACH,
                "{body} is {:.1} mm off the handle",
                found.gap * 1e3
            );
        }
    }
    Ok(())
}

/// The knuckles' sideways deviation is held in the grip (judgement): with
/// the MCP flexed the collateral ligaments' dorsal and middle parts are taut
/// (`kataoka2011`, `minami1984`, abstracts), and H1's lumped grasp, the
/// comparison this test repeats, has no deviation; the grip with it left to
/// the muscles alone is printed.
///
/// T-G1 (R22c; odriscoll1992 via mcfarland2023): maximal grip with the wrist
/// where it is strongest, 402.1 (131.4) N, within 1 SD; weaker with the
/// wrist in 40° of flexion (H1's test, `grasp.rs`, like for like: elbow at
/// 90°, the wrist swept from 80° of extension to 60° of flexion, the
/// largest the finger muscles can hold). Reported: T-G2 the fingers' shares
/// (talsania1998, amis1987, abstracts: index, middle, ring, little 25, 35,
/// 26, 15 and 30, 30, 22, 18 per cent), T-G3 which phalanx carries most
/// (amis1987, abstract: the distal), T-G4 grip with the intrinsics blocked
/// (kozin1999, abstract: 49 per cent less with median and ulnar blocks).
#[test]
fn grip_on_the_phalanges_compared_with_measurements() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    // Hand round H2u: asserted in the arm's own posture (`Posture::of`;
    // the measured one while the solved posture is staged), the other
    // printed beside it.
    let posture = Posture::of(&arm);
    let mut asserted = (0.0, 0.0, 0.0);
    for shown in [posture, posture.other()] {
        println!("{}:", shown.label());
        let (strongest, at) = wrist_sweep(&arm, &handle, &base, Measure::Squeeze, shown)?;
        let (flexed, _) = grip_in(
            &arm,
            &handle,
            &at_wrist(&arm, &base, 40.0)?,
            &[],
            true,
            true,
            Measure::Squeeze,
            shown,
        )?;
        let flexed = flexed.grip;
        println!(
            "strongest {strongest:.0} N at {at:.0}° ({:+.2} SD of 402.1, 131.4); at 40° of flexion {flexed:.0} N, {:.0} per cent weaker",
            (strongest - 402.1) / 131.4,
            100.0 * (1.0 - flexed / strongest)
        );
        if shown == posture {
            asserted = (strongest, at, flexed);
        }
    }
    let (strongest, at, flexed) = asserted;
    println!("in the measured posture at {at:.0}°:");
    let q = at_wrist(&arm, &base, at)?;
    let (_, forces, pattern) = largest_grip(&arm, &handle, &q, &[], true, true)?;
    let normal = arm
        .model
        .skeleton()
        .kinematics(&q)?
        .rotation(arm.body("hand").ok_or("no hand")?.link)?
        * handle.normal;
    let total: f64 = forces.iter().map(|(c, f)| f * c.normal.dot(&normal)).sum();
    for finger in FINGERS {
        let share: f64 = forces
            .iter()
            .filter(|(c, _)| c.body.starts_with(finger))
            .map(|(c, f)| f * c.normal.dot(&normal))
            .sum::<f64>()
            / total;
        let phalanges: Vec<String> = forces
            .iter()
            .filter(|(c, _)| c.body.starts_with(finger))
            .map(|(c, f)| format!("{} {f:.0} N", c.body))
            .collect();
        println!(
            "{finger}: {:.0} per cent of the grip; normal forces {}",
            100.0 * share,
            phalanges.join(", ")
        );
        // Hand round H2s: each phalanx's share of the finger's normal force
        // beside neumann2019grip's pressure mat on a 47.75 mm cylinder (76
        // adults, 38 M and 38 F; Fig. 34, of the finger's force with its
        // MCP pad, which H2 has not: distal / middle / proximal / pad).
        // Printed: the LP's load is one optimal vertex, not a prediction
        // of how a person shares it.
        let measured = match finger {
            "index" => [45.4, 19.2, 21.3, 14.1],
            "middle" => [54.5, 25.8, 13.3, 6.5],
            "ring" => [60.3, 25.6, 8.7, 5.4],
            _ => [63.2, 17.5, 9.1, 10.3],
        };
        let on = |bone: &str| -> f64 {
            forces
                .iter()
                .filter(|(c, _)| c.body == phalanx(finger, bone))
                .map(|(_, f)| *f)
                .sum()
        };
        let finger_total = on("distal") + on("middle") + on("proximal");
        println!(
            "  of its normal force, distal / middle / proximal {:.0} / {:.0} / {:.0} per cent (neumann2019grip, the pad's share left out: {:.0} / {:.0} / {:.0})",
            100.0 * on("distal") / finger_total.max(1e-9),
            100.0 * on("middle") / finger_total.max(1e-9),
            100.0 * on("proximal") / finger_total.max(1e-9),
            100.0 * measured[0] / (100.0 - measured[3]),
            100.0 * measured[1] / (100.0 - measured[3]),
            100.0 * measured[2] / (100.0 - measured[3])
        );
    }
    println!(
        "muscles: {}",
        pattern
            .iter()
            .filter(|(_, f)| *f > 0.5)
            .map(|(m, f)| format!("{m} {f:.0}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    // Hand round H2t: the forces above are the least squared activation
    // among the optima (`grip_by_least_activation`).
    let chosen =
        grip_by_least_activation(&arm, &handle, &q, &[], true, true, Measure::Squeeze, REACH)?;
    let on_edge = chosen
        .tilt
        .iter()
        .zip(&chosen.forces)
        .filter(|(t, _)| t.abs() > 0.999)
        .count();
    println!(
        "least squared activation among the optima: {:.4} (the LP's vertex {:.4}); the contacts' friction gives {:.1} per cent of the grip; {on_edge} of {} contacts at the edge of their friction cones",
        chosen.effort,
        chosen.vertex_effort,
        100.0 * chosen.friction_share,
        chosen.forces.len()
    );
    let free = largest_grip(&arm, &handle, &q, &[], false, true)?.0;
    println!("with the knuckles' deviation free (balanced by the muscles alone) {free:.0} N");
    let frictionless = largest_grip(&arm, &handle, &q, &[], true, false)?.0;
    println!(
        "with the contacts pushing along their normals only (no friction) {frictionless:.0} N"
    );
    // Hand round H2u: the same in the posture solved under load (each
    // solved again for its own LP).
    let (solved, solved_q) = grip_in(
        &arm,
        &handle,
        &q,
        &[],
        true,
        true,
        Measure::Squeeze,
        Posture::UnderLoad,
    )?;
    let (solved_free, _) = grip_in(
        &arm,
        &handle,
        &q,
        &[],
        true,
        false,
        Measure::Squeeze,
        Posture::UnderLoad,
    )?;
    println!(
        "posture solved under load at {at:.0}°: {:.0} N, the contacts' friction gives {:.1} per cent; with no friction {:.0} N; {}",
        solved.grip,
        100.0 * solved.friction_share,
        solved_free.grip,
        angle_words(&arm, &solved_q)?
    );
    let blocked = largest_grip(&arm, &handle, &q, &INTRINSICS, true, true)?.0;
    println!(
        "with the intrinsics blocked {blocked:.0} N, {:.0} per cent less (kozin1999, abstract: 49 per cent with median and ulnar blocks, 38 with ulnar)",
        100.0 * (1.0 - blocked / strongest)
    );
    assert!(
        ((strongest - 402.1) / 131.4).abs() < 1.0,
        "{strongest:.0} N"
    );
    assert!(
        flexed < strongest,
        "grip with the wrist flexed {flexed:.0} N"
    );
    Ok(())
}

/// The span of a Jamar dynamometer at its second position, the standard
/// test setting: 47.6 mm at the middle of the gripping surfaces
/// (`wimer2009cyl`, measured; the maker's 1 7/8 in; `mcdowell2012handle`
/// measured 47 mm). `mogk2003`'s MIE dynamometer: 5.0 cm.
const JAMAR_SPAN: f64 = 0.0476;

/// The fingers at the measured grip posture and a two-bar dynamometer's
/// handle (hand round H2t): the moving bar's gripping face at the Jamar's
/// span from the palm's bar, fitted to the finger pads as the cylinder is.
///
/// Measured: the span. Not measured (searched by the H2t helper; data
/// request 1.H2t): the bars' cross-section, and the fingers' angles on a
/// two-bar handle, by either sex. So the moving bar's face is taken as the
/// round face of a cylinder as wide as the span (judged; `mcdowell2012handle`
/// cites the Jamar's grip as curved at its centre, second-hand), and the
/// posture is the nearest measured one, `shimawaki2019`'s on a 48 mm
/// cylinder (10 men; no women measured), as the cylinder test's. What makes
/// it a two-bar handle is [`Measure::TwoBar`]: only the pads on the moving
/// bar's half press, and its reading is their push along the squeeze.
fn two_bar(arm: &Arm) -> Result<(Handle, DVector<f64>), Box<dyn Error>> {
    two_bar_at(arm, JAMAR_SPAN)
}

/// [`two_bar`] with the bars `span` apart (metres; hand round H2u:
/// `mogk2003`'s MIE dynamometer at 5.0 cm).
fn two_bar_at(arm: &Arm, span: f64) -> Result<(Handle, DVector<f64>), Box<dyn Error>> {
    two_bar_with_elbow(arm, span, 90.0)
}

/// [`two_bar_at`] with the elbow at `elbow` degrees of flexion (hand round
/// H2v: `didomizio2008`'s protocol, `mogk2003`'s, at 105°).
fn two_bar_with_elbow(
    arm: &Arm,
    span: f64,
    elbow: f64,
) -> Result<(Handle, DVector<f64>), Box<dyn Error>> {
    let mut q = arm.reference_pose();
    q[arm.coordinate("elbow_flexion").ok_or("no elbow")?] = elbow.to_radians();
    let q = grip_pose(arm, &q)?;
    let mut handle = Handle::of(arm)?;
    handle.radius = span / 2.0;
    let (handle, _) = handle.fitted(arm, &q)?;
    Ok((handle, q))
}

/// Hand round H2t (the lead's decision 3 on H2s): the grip tests on a
/// two-bar dynamometer, like for like with the studies that set their
/// targets, all of which used one: `odriscoll1992grip` (Jamar; T-G1's
/// 402.1 (131.4) N through `mcfarland2023`), `bhardwaj2011` (Jamar, the
/// wrist splinted: 46.3 per cent weaker at 30° of flexion than neutral; 100
/// adults, 60 M, 40 F, not split), `mogk2003` (MIE, 5.0 cm; the wrist held
/// by the subject: 43.6 per cent at 45°, 5 M and 5 F weighted equally) and
/// the ulnar blocks (`wachter2018ulnar`: JAMAR; `kozin1999`: a
/// computerised dynamometer). Elbow 90°, forearm neutral.
///
/// Asserted: the strongest grip within 1 SD of 402.1 (131.4) N (T-G1's
/// window), and the loss at 30° of flexion within 10 points of
/// `bhardwaj2011`'s 46.3 per cent (the braced test's window in
/// `arm_catchup.rs`): H2's LP holds every joint but the fingers', as a
/// splint holds the wrist. Printed: the loss at 45° beside `mogk2003`'s
/// (held by the muscles there, braced here: not like for like), the ulnar
/// block at the self-selected wrist (abstracts), and what friction gives.
#[test]
fn the_grip_on_a_two_bar_dynamometer_against_the_jamar_studies() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = two_bar(&arm)?;
    // Hand round H2u: asserted in the arm's own posture (`Posture::of`;
    // the measured one while the solved posture is staged), the other
    // printed beside it.
    let posture = Posture::of(&arm);
    let mut misses = Vec::new();
    for shown in [posture, posture.other()] {
        let grip_at = |wrist: f64,
                       blocked: &[&str],
                       friction: bool|
         -> Result<(GripChoice, DVector<f64>), Box<dyn Error>> {
            let q = at_wrist(&arm, &base, wrist)?;
            grip_in(
                &arm,
                &handle,
                &q,
                blocked,
                true,
                friction,
                Measure::TwoBar,
                shown,
            )
        };
        println!(
            "{}; two-bar dynamometer, span {:.1} mm",
            shown.label(),
            JAMAR_SPAN * 1e3
        );
        let (strongest, at) = wrist_sweep(&arm, &handle, &base, Measure::TwoBar, shown)?;
        let neutral = grip_at(0.0, &[], true)?;
        let flexed30 = grip_at(30.0, &[], true)?;
        let flexed45 = grip_at(45.0, &[], true)?;
        let loss30 = 1.0 - flexed30.0.grip / neutral.0.grip;
        let loss45 = 1.0 - flexed45.0.grip / neutral.0.grip;
        println!(
            "strongest {strongest:.0} N at {at:.0}° ({:+.2} SD of 402.1, 131.4); neutral {:.0} N; 30° of flexion {:.0} N, {:.1} per cent less (bhardwaj2011, splinted: 46.3); 45° {:.0} N, {:.1} per cent less (mogk2003, held by the muscles: 43.6; held here in `the_grip_with_the_wrist_held_on_an_mie_handle_against_mogk2003`)",
            (strongest - 402.1) / 131.4,
            neutral.0.grip,
            flexed30.0.grip,
            100.0 * loss30,
            flexed45.0.grip,
            100.0 * loss45
        );
        for (wrist, (_, pose)) in [(0, &neutral), (30, &flexed30), (45, &flexed45)] {
            println!("  {wrist}°: MCP/PIP/DIP {}", angle_words(&arm, pose)?);
        }
        let ulnar: Vec<&str> = INTRINSICS
            .iter()
            .copied()
            .filter(|m| !matches!(*m, "lumbrical_1" | "lumbrical_2"))
            .collect();
        let (chosen, _) = grip_at(-35.0, &[], true)?;
        let blocked = grip_at(-35.0, &ulnar, true)?.0.grip;
        println!(
            "self-selected wrist (35° of extension): {:.1} N; the ulnar intrinsics off {blocked:.1} N ({:.1} per cent less; kozin1999 38, wachter2018ulnar 26.9, abstracts; motor floor about 6.0 to 13.5 points, derived)",
            chosen.grip,
            100.0 * (1.0 - blocked / chosen.grip)
        );
        println!(
            "  contacts on the moving bar: {}",
            chosen
                .forces
                .iter()
                .zip(&chosen.tilt)
                .filter(|((_, f), _)| *f > 0.5)
                .map(|((c, f), t)| format!("{} {f:.0} N ({t:+.2} of the cone)", c.body))
                .collect::<Vec<_>>()
                .join(", ")
        );
        println!(
            "  friction gives {:.1} per cent of the grip; with the contacts along their normals only {:.0} N",
            100.0 * chosen.friction_share,
            grip_at(-35.0, &[], false)?.0.grip
        );
        if shown == posture {
            if ((strongest - 402.1) / 131.4).abs() >= 1.0 {
                misses.push(format!("strongest {strongest:.0} N"));
            }
            if (loss30 - 0.463).abs() > 0.10 {
                misses.push(format!(
                    "the grip falls {:.1} per cent at 30° of flexion, where bhardwaj2011's subjects lost 46.3",
                    100.0 * loss30
                ));
            }
        }
    }
    println!("{}", common::lp::summary());
    assert!(misses.is_empty(), "{}", misses.join("; "));
    Ok(())
}

/// `shimawaki2019`'s grip posture on the 48 mm handle, degrees, mean (SD)
/// per finger (index to little) and joint (MCP, PIP, DIP): derived, the
/// Table 2 means and SDs at 10 and 60 mm interpolated linearly 0.76 of the
/// way, as the builder interpolates the means (`[hand.grip_posture]`; 10
/// men, CT, wrist neutral, grip force not reported; no women measured, so
/// the sexes cannot be weighted equally).
const SHIMAWAKI_48: [[(f64, f64); 3]; 4] = [
    [(45.92, 10.86), (61.80, 8.06), (38.32, 10.62)],
    [(53.40, 13.02), (61.71, 8.51), (41.77, 9.64)],
    [(47.80, 13.08), (63.53, 6.63), (34.32, 9.43)],
    [(42.14, 14.99), (47.25, 11.78), (38.59, 9.43)],
];

/// Hand round H2u: the finger posture solved under load against the
/// measured grip posture.
///
/// No study found reports the fingers' joint angles on a two-bar
/// dynamometer, or how they change as the wrist flexes in a power grip
/// (`caumes2019` measured the index's but did not report them; data request
/// 1.H2u). The like-for-like measurement there is is the cylinder's:
/// `shimawaki2019`'s posture interpolated to the 48 mm handle
/// ([`SHIMAWAKI_48`]), wrist neutral, angles between the bones' long axes
/// as the model's. Its grip force was not reported, the one difference.
/// Asserted: the posture solved on the 48 mm cylinder with the wrist
/// neutral has every joint within 1 SD of it (the grip tests' window).
/// Printed: the posture solved on the two-bar handle at 0, 30 and 45° of
/// flexion and how far it moves (`goislard2023forcelength`: in maximal pinch and
/// press, 9 M and 9 F, the index's joints moved under 10-15° across wrist
/// postures from about 68° of extension to 38° of flexion, PIP and DIP not
/// significantly; not a grip, so not like for like); and `goislard2012`'s
/// maximal grip on a 33 mm cylinder (11 M, markers, wrist 34° extended: MCP
/// 77.6, PIP 59.7, DIP 49.8° on the four fingers' mean), another size.
#[test]
fn the_posture_solved_under_load_against_the_measured_grip_posture() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    let q = at_wrist(&arm, &base, 0.0)?;
    let (chosen, pose) = grip_in(
        &arm,
        &handle,
        &q,
        &[],
        true,
        true,
        Measure::Squeeze,
        Posture::UnderLoad,
    )?;
    let angles = finger_angles(&arm, &pose)?;
    println!(
        "48 mm cylinder, wrist neutral, posture solved under load ({:.0} N): joint, solved | shimawaki2019 at 48 mm, derived, mean (SD), z",
        chosen.grip
    );
    let mut outside = Vec::new();
    for (f, finger) in FINGERS.iter().enumerate() {
        for (j, joint) in ["MCP", "PIP", "DIP"].iter().enumerate() {
            let (mean, sd) = SHIMAWAKI_48[f][j];
            let z = (angles[f][j] - mean) / sd;
            println!(
                "  {finger} {joint}: {:.1}° | {mean:.1} ({sd:.1}), {z:+.2}",
                angles[f][j]
            );
            if z.abs() > 1.0 {
                outside.push(format!("{finger} {joint} {z:+.2} SD"));
            }
        }
    }
    let (bar, bar_base) = two_bar(&arm)?;
    let mut solved = Vec::new();
    for wrist in [0.0, 30.0, 45.0] {
        let (_, pose) = grip_in(
            &arm,
            &bar,
            &at_wrist(&arm, &bar_base, wrist)?,
            &[],
            true,
            true,
            Measure::TwoBar,
            Posture::UnderLoad,
        )?;
        println!(
            "two-bar handle, wrist {wrist:.0}° of flexion: {}",
            angle_words(&arm, &pose)?
        );
        solved.push(finger_angles(&arm, &pose)?);
    }
    let moved = solved[0]
        .iter()
        .flatten()
        .zip(solved[2].iter().flatten())
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max);
    println!(
        "from 0 to 45° of flexion no finger joint moves more than {moved:.1}° (goislard2023forcelength, pinch and press: under 10-15°)"
    );
    assert!(outside.is_empty(), "outside 1 SD: {}", outside.join(", "));
    Ok(())
}

/// `mogk2003`'s MIE dynamometer's span (5.0 cm, its protocol).
const MIE_SPAN: f64 = 0.050;

/// Hand round H2u: H2's grip with the wrist held by its own muscles, like
/// for like with `mogk2003` (full; 5 M, 5 F; seated, elbow 105°, the hand
/// and wrist unsupported, so the subject held the wrist; MIE dynamometer,
/// 5.0 cm span; Table 2, forearm neutral: men 393 (97) N neutral and
/// 213 (69) N at 45° of flexion, women 249 (30) and 146 (19) N; the sexes
/// weighted equally, 43.6 per cent less at 45°, the neutral norm 321 (102)
/// N), as H1's held test (`grasp.rs`) compares it. Until now H2 printed its
/// braced 45° beside it as unlike.
///
/// The LP ([`grip_with`]): the finger joints and the wrist's flexion and
/// deviation balanced, the handle's push adding nothing at the wrist (the
/// dynamometer is held in the hand); every muscle at least its passive
/// fibre force and the finger joints with their passive moments (the
/// model's own laws; H2u found no balanced answer without them for the
/// measured posture at 45°, which was the small simplex's failure: with
/// the robust LP of hand round H2v it reads 256 and 179 N, 30.2 per cent
/// less, without them). Elbow 90°
/// (judged near enough, as H1's), the forearm at its zero, the knuckles'
/// deviation held.
///
/// Asserted in the arm's own posture: the neutral grip within 1 SD of the
/// pooled norm, and the loss at 45° within 10 points of 43.6 per cent (H1's
/// windows). The other posture printed.
#[test]
fn the_grip_with_the_wrist_held_on_an_mie_handle_against_mogk2003() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = two_bar_at(&arm, MIE_SPAN)?;
    let extras = Extras {
        passive_muscles: true,
        passive_joints: true,
        wrist_held: true,
    };
    let norm = pooled((393.0, 97.0), (249.0, 30.0));
    let measured_loss = ((1.0 - 213.0 / 393.0) + (1.0 - 146.0 / 249.0)) / 2.0;
    let posture = Posture::of(&arm);
    let mut misses = Vec::new();
    for shown in [posture, posture.other()] {
        let (neutral, at_neutral) = grip_with_in(
            &arm,
            &handle,
            &at_wrist(&arm, &base, 0.0)?,
            Measure::TwoBar,
            extras,
            shown,
        )?;
        let (flexed, at_flexed) = grip_with_in(
            &arm,
            &handle,
            &at_wrist(&arm, &base, 45.0)?,
            Measure::TwoBar,
            extras,
            shown,
        )?;
        let loss = 1.0 - flexed / neutral;
        println!(
            "{}, span {:.0} mm, wrist held by its muscles: neutral {neutral:.0} N ({:+.2} SD of the pooled {:.0} ({:.0}) N); 45° of flexion {flexed:.0} N, {:.1} per cent less (mogk2003, sexes equal: {:.1})",
            shown.label(),
            MIE_SPAN * 1e3,
            (neutral - norm.0) / norm.1,
            norm.0,
            norm.1,
            100.0 * loss,
            100.0 * measured_loss
        );
        println!(
            "  0°: {}; 45°: {}",
            angle_words(&arm, &at_neutral)?,
            angle_words(&arm, &at_flexed)?
        );
        if shown == posture {
            if !neutral.is_finite() || ((neutral - norm.0) / norm.1).abs() >= 1.0 {
                misses.push(format!("neutral grip {neutral:.0} N"));
            }
            if !loss.is_finite() || (loss - measured_loss).abs() > 0.10 {
                misses.push(format!(
                    "the grip falls {:.1} per cent at 45° of flexion, where mogk2003's subjects lost {:.1}",
                    100.0 * loss,
                    100.0 * measured_loss
                ));
            }
        }
    }
    // Hand round H2v: every LP answer is checked (`common::lp`); none is
    // skipped.
    println!("{}", common::lp::summary());
    assert!(misses.is_empty(), "{}", misses.join("; "));
    Ok(())
}

/// Hand round H2v: H2's grip with the wrist splinted at 30° of flexion,
/// like for like with `didomizio2008` (`common::hand::DIDOMIZIO_SPLINTED`:
/// 5 F, 5 M; an MIE dynamometer at 50 mm; dorsal splints; `mogk2003`'s
/// protocol, elbow 105°, forearm mid-prone; trials randomised; splinted
/// 30° of flexion 55.17 against splinted neutral 71.73 per cent of the
/// free neutral maximum, 23.1 per cent less). A target of its own beside
/// `bhardwaj2011`'s (46.3 per cent, Jamar, splinted, elbow 90°, one
/// attempt per posture in a fixed order;
/// `the_grip_on_a_two_bar_dynamometer_against_the_jamar_studies`), which
/// stays as it is: the two disagree, and a band holding both would loosen
/// each (`book/src/accuracy/disagreements.md`).
///
/// The LP as the Jamar test's (braced: only the finger joints balanced, as
/// a splint holds the wrist), on a two-bar handle at the MIE's 50 mm span
/// ([`MIE_SPAN`]), the elbow at 105° and the forearm at its zero, the
/// knuckles' deviation held. Asserted in the arm's own posture
/// (`Posture::of`): the loss at 30° within 10 points of 23.1 per cent
/// (`DIDOMIZIO_WINDOW`, judged, the Jamar test's window), decided before
/// the run. Printed: the other posture, and the free wrist beside the
/// subjects' free 35.8 per cent (the model's wrist held by its muscles as
/// in the `mogk2003` test; not asserted here).
#[test]
fn the_braced_grip_on_an_mie_handle_at_30_degrees_of_flexion_against_didomizio2008() -> TestResult {
    use common::hand::{didomizio_loss, DIDOMIZIO_FREE, DIDOMIZIO_SPLINTED, DIDOMIZIO_WINDOW};
    let arm = hand_arm()?;
    let (handle, base) = two_bar_with_elbow(&arm, MIE_SPAN, 105.0)?;
    let measured = didomizio_loss(DIDOMIZIO_SPLINTED);
    let measured_free = didomizio_loss(DIDOMIZIO_FREE);
    let held = Extras {
        passive_muscles: true,
        passive_joints: true,
        wrist_held: true,
    };
    let posture = Posture::of(&arm);
    let mut misses = Vec::new();
    for shown in [posture, posture.other()] {
        let braced = |wrist: f64| -> Result<(GripChoice, DVector<f64>), Box<dyn Error>> {
            let q = at_wrist(&arm, &base, wrist)?;
            grip_in(&arm, &handle, &q, &[], true, true, Measure::TwoBar, shown)
        };
        let (neutral, at_neutral) = braced(0.0)?;
        let (flexed, at_flexed) = braced(30.0)?;
        let loss = 1.0 - flexed.grip / neutral.grip;
        let (free_neutral, _) = grip_with_in(
            &arm,
            &handle,
            &at_wrist(&arm, &base, 0.0)?,
            Measure::TwoBar,
            held,
            shown,
        )?;
        let (free_flexed, _) = grip_with_in(
            &arm,
            &handle,
            &at_wrist(&arm, &base, 30.0)?,
            Measure::TwoBar,
            held,
            shown,
        )?;
        let free_loss = 1.0 - free_flexed / free_neutral;
        println!(
            "{}, span {:.0} mm, elbow 105°: braced neutral {:.0} N, 30° of flexion {:.0} N, {:.1} per cent less (didomizio2008, splinted: {:.1}, 5 F, 5 M); held by the muscles {free_neutral:.0} and {free_flexed:.0} N, {:.1} per cent less (didomizio2008, free: {:.1}; printed)",
            shown.label(),
            MIE_SPAN * 1e3,
            neutral.grip,
            flexed.grip,
            100.0 * loss,
            100.0 * measured,
            100.0 * free_loss,
            100.0 * measured_free
        );
        println!(
            "  0°: {}; 30°: {}",
            angle_words(&arm, &at_neutral)?,
            angle_words(&arm, &at_flexed)?
        );
        if shown == posture && (!loss.is_finite() || (loss - measured).abs() > DIDOMIZIO_WINDOW) {
            misses.push(format!(
                "the braced grip falls {:.1} per cent at 30° of flexion, where didomizio2008's splinted subjects lost {:.1}",
                100.0 * loss,
                100.0 * measured
            ));
        }
    }
    println!("{}", common::lp::summary());
    assert!(misses.is_empty(), "{}", misses.join("; "));
    Ok(())
}

/// One kgf in newtons.
const KGF: f64 = 9.80665;

/// The largest reading of a two-bar dynamometer that the long finger
/// flexors' slips alone give, FDS's slips together pulled with at most
/// `fds` newtons and FDP's with at most `fdp` (each one clamp over the four
/// tendons), every other muscle off, in pose `q`: the reading, and FDS's
/// and FDP's summed pulls used.
fn clamped_flexors_reading(
    arm: &Arm,
    handle: &Handle,
    q: &DVector<f64>,
    fds: f64,
    fdp: f64,
    reach: f64,
) -> Result<(f64, f64, f64), Box<dyn Error>> {
    let GripRows {
        edges,
        muscles,
        coordinates,
        rows,
        ..
    } = grip_rows(arm, handle, q, true, true, Measure::TwoBar, reach)?;
    let (m, n, k) = (muscles.len(), edges.len(), coordinates.len());
    let group = |name: &str| -> Option<usize> {
        if name.starts_with("flexor_digitorum_superficialis") {
            Some(0)
        } else if name.starts_with("flexor_digitorum_profundus") {
            Some(1)
        } else {
            None
        }
    };
    // Rows: the joints, the reading, and each clamp's sum with its slack
    // (sum + slack = pull).
    let mut full = DMatrix::zeros(k + 3, m + n + 2);
    full.view_mut((0, 0), (k + 1, m + n)).copy_from(&rows);
    let mut upper = vec![0.0; m + n + 2];
    for (j, muscle) in muscles.iter().enumerate() {
        if let Some(g) = group(muscle) {
            full[(k + 1 + g, j)] = 1.0;
            upper[j] = [fds, fdp][g];
        }
    }
    for value in upper.iter_mut().skip(m).take(n) {
        *value = 1e4;
    }
    for g in 0..2 {
        full[(k + 1 + g, m + n + g)] = 1.0;
        upper[m + n + g] = [fds, fdp][g];
    }
    let mut goal = DVector::zeros(k + 3);
    goal[k] = 1.0;
    let mut offset = DVector::zeros(k + 3);
    offset[k + 1] = -fds;
    offset[k + 2] = -fdp;
    // Hand round H2v: checked in `common::lp` (H2u verified it here).
    let (reading, x) = common::lp::largest_with(&full, &goal, &offset, &upper)
        .ok_or("the clamped flexors' LP found no balanced answer")?;
    Ok((reading, fds - x[m + n], fdp - x[m + n + 1]))
}

/// Hand round H2t (the lead's decision 1 on H2s): the squeeze test's band
/// (1.5 to 3.9 N of FDS + FDP per newton of a held load) was not like for
/// like: its top is `kursa2005`'s index fingertip press (an isometric pinch,
/// MCP 33 to 37°, PIP 49 to 54°; T-F1 tests it like for like), its bottom
/// an assumption. No living hand's FDS and FDP have been measured in a
/// power grip (the H2t helper's search). The like-for-like measurement of
/// how much a dynamometer reads per newton of the long flexors is
/// `kaufmann2007jamar` (full; 11 fresh-frozen arms, sex and age not
/// reported): FDS's and FDP's tendons each gathered in one clamp and pulled
/// pneumatically, the intrinsics not, the wrist wired at 35° of extension
/// and 7° of ulnar deviation, a Jamar at its second position. Its Table,
/// the maximum over the handle's tilt: both at 142 N, 11.4 (1.2) kgf; FDP
/// alone 5.9 (0.7), FDS alone 6.7 (1.0) kgf.
///
/// Printed, not asserted: not like for like in H2. The cadaver's fingers
/// close until they balance on the handle, at the handle's best tilt for
/// each mode (78° from the second metacarpal for FDP, 51° for FDS, 68° for
/// both), with the extensors passive; H2's fingers are held in the measured
/// grip posture. In that posture each flexor alone cannot balance the
/// fingers on the moving bar, and the reading is 0. Hand rounds H2t and
/// H2u read 0 with both clamps too: that was the small simplex's answer
/// (balanced, but not the largest); the robust LP of hand round H2v reads
/// 10.34 kgf with both (−0.88 SD), and 16.53 kgf (+4.28 SD; H2u 14.84) in
/// the posture solved under load, whose search had dropped the answers
/// the small simplex broke. H2t's probe (hand-h2t.md section 3), with the
/// knuckles' balance left out, read 13.6 kgf with both and 7.0 with FDS
/// alone, FDP alone needing its PIP or DIP released.
/// H1's lumped knuckle, which has no such posture, is compared and asserted
/// (`grasp.rs`).
#[test]
fn the_flexor_tendons_pulled_on_a_jamar_handle_printed_beside_kaufmann2007jamar() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = two_bar(&arm)?;
    let mut q = at_wrist(&arm, &base, -35.0)?;
    q[arm.coordinate("wrist_deviation").ok_or("no deviation")?] = 7.0_f64.to_radians();
    let pull = 142.0;
    for (label, fds, fdp, (mean, sd)) in [
        ("FDS and FDP", pull, pull, (11.4, 1.2)),
        ("FDP alone", 0.0, pull, (5.9, 0.7)),
        ("FDS alone", pull, 0.0, (6.7, 1.0)),
    ] {
        // Hand round H2u: in each posture; under load the fingers close on
        // the moving bar with their knuckles where the clamped flexors read
        // the most (one clamp over the four tendons, so one finger at a
        // time), as the cadavers' fingers closed to their balance at the
        // handle's best tilt.
        for posture in [Posture::Measured, Posture::UnderLoad] {
            let (pose, reach) = match posture {
                Posture::Measured => (q.clone(), REACH),
                Posture::UnderLoad => {
                    let solved = solve_posture(&arm, &handle, &q, true, false, 2, &|pose| {
                        let reading =
                            clamped_flexors_reading(&arm, &handle, pose, fds, fdp, SOLVED_REACH)
                                .map_or(f64::NEG_INFINITY, |r| r.0);
                        Ok((reading, [reading; 4]))
                    })?;
                    (solved.q, SOLVED_REACH)
                }
            };
            let (reading, used_fds, used_fdp) =
                clamped_flexors_reading(&arm, &handle, &pose, fds, fdp, reach)?;
            println!(
                "{label} at {pull:.0} N, {}: the dynamometer reads {reading:.1} N ({:.2} kgf; kaufmann2007jamar {mean} ({sd}) kgf, {:+.2} SD); FDS {used_fds:.0} N, FDP {used_fdp:.0} N used, {:.2} N of tendon per newton read; {}",
                posture.label(),
                reading / KGF,
                (reading / KGF - mean) / sd,
                (used_fds + used_fdp) / reading.max(1e-9),
                angle_words(&arm, &pose)?
            );
        }
    }
    // Hand round H2v: every LP answer is checked (`common::lp`); none is
    // skipped.
    println!("{}", common::lp::summary());
    Ok(())
}

/// `neumann2019grip` Fig. 31 (p. 59): each finger phalanx's share of the
/// whole hand's force in a maximal power grip on the 47.75 mm cylinder,
/// mean (SD) per cent; 76 healthy adults, 38 M and 38 F (so the sexes
/// weigh equally), dominant and non-dominant hands pooled; a capacitive
/// pressure mat, so normal forces; seated, elbow 90°, forearm half pronated,
/// the wrist free to extend as it would (`odriscoll1992grip`). Distal,
/// middle, proximal of index, middle, ring and little. The MCP pads (2.6,
/// 1.3, 0.8, 0.7), the thumb (9.1) and the palm (32.1) make up the rest.
const NEUMANN_PHALANGES: [[(f64, f64); 3]; 4] = [
    [(8.2, 2.1), (3.5, 1.7), (3.9, 1.6)],
    [(10.6, 2.0), (5.0, 1.7), (2.6, 1.2)],
    [(8.7, 1.6), (3.7, 1.5), (1.3, 0.9)],
    [(4.1, 1.3), (1.1, 0.8), (0.6, 0.6)],
];

/// Hand round H2t (the lead's decision on H2s): H2's grip, its optimum
/// chosen by least squared activation ([`grip_by_least_activation`]),
/// finger by finger and phalanx by phalanx against `neumann2019grip`.
///
/// Like for like: both are normal forces on the phalanges of a ~48 mm
/// cylinder in a maximal grip, elbow 90°, forearm neutral, the wrist where
/// the subject puts it (35° of extension in the model, `odriscoll1992grip`).
/// Not like for like, and left out: the MCP pads, the thumb and the palm,
/// which H2's handle does not touch. So each phalanx is compared as its
/// share of the twelve finger phalanges' summed normal force (derived from
/// Fig. 31's shares of the whole hand, which sum to 53.3 per cent there;
/// each SD divided by the same sum, which leaves out the sum's own
/// spread, derived). Asserted: every phalanx within 1 SD (the grip test's
/// window), and the distal phalanx the largest of each finger (the
/// thesis's finding at every cylinder size, section 5.1.7.3.1). Printed:
/// the LP's own vertex beside the chosen optimum, and how much of the grip
/// the contacts' friction gives.
#[test]
fn the_phalanx_loads_of_the_least_activation_grip_against_neumann2019grip() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    let q = at_wrist(&arm, &base, -35.0)?;
    // Hand round H2u: asserted in the arm's own posture (`Posture::of`;
    // the measured one while the solved posture is staged), the other
    // printed beside it.
    let posture = Posture::of(&arm);
    let mut outside = Vec::new();
    let mut not_distal = Vec::new();
    for shown in [posture, posture.other()] {
        let (chosen, pose) = grip_in(&arm, &handle, &q, &[], true, true, Measure::Squeeze, shown)?;
        println!("{}: {}", shown.label(), angle_words(&arm, &pose)?);
        let summed: f64 = NEUMANN_PHALANGES.iter().flatten().map(|(m, _)| m).sum();
        let model_sum: f64 = chosen.forces.iter().map(|(_, f)| f).sum();
        let vertex_sum: f64 = chosen.vertex_forces.iter().sum();
        println!(
            "wrist 35° of extension: grip {:.1} N; summed squared activation {:.4} (the LP's vertex {:.4}); the contacts' friction gives {:.1} per cent of the grip",
            chosen.grip,
            chosen.effort,
            chosen.vertex_effort,
            100.0 * chosen.friction_share
        );
        println!("phalanx: share of the finger phalanges' normal force, per cent: least activation (vertex) | neumann2019grip mean (SD), z");
        let mut outside_here = Vec::new();
        let mut not_distal_here = Vec::new();
        for (f, finger) in FINGERS.iter().enumerate() {
            let mut shares = [0.0; 3];
            for (b, bone) in ["distal", "middle", "proximal"].iter().enumerate() {
                let body = phalanx(finger, bone);
                let (on, vertex, tilt) = chosen
                    .forces
                    .iter()
                    .zip(&chosen.vertex_forces)
                    .zip(&chosen.tilt)
                    .filter(|(((c, _), _), _)| c.body == body)
                    .map(|(((_, n), v), t)| (*n, *v, *t))
                    .fold((0.0, 0.0, 0.0), |acc, x| (acc.0 + x.0, acc.1 + x.1, x.2));
                let share = 100.0 * on / model_sum;
                shares[b] = share;
                let (mean, sd) = NEUMANN_PHALANGES[f][b];
                let (mean, sd) = (100.0 * mean / summed, 100.0 * sd / summed);
                let z = (share - mean) / sd;
                println!(
                    "  {body}: {share:.1} ({:.1}) | {mean:.1} ({sd:.1}), {z:+.2}; normal {on:.0} N, friction at {:+.2} of the cone",
                    100.0 * vertex / vertex_sum,
                    tilt
                );
                if z.abs() > 1.0 {
                    outside_here.push(format!("{body} {z:+.2} SD"));
                }
            }
            let measured_finger: f64 = NEUMANN_PHALANGES[f].iter().map(|(m, _)| m).sum();
            println!(
                "  {finger}: {:.1} per cent of the finger phalanges' force ({:.1} measured, no SD given)",
                shares.iter().sum::<f64>(),
                100.0 * measured_finger / summed
            );
            if shares[0] < shares[1] || shares[0] < shares[2] {
                not_distal_here.push(format!(
                    "{finger} (distal / middle / proximal {:.1} / {:.1} / {:.1})",
                    shares[0], shares[1], shares[2]
                ));
            }
        }
        let on_edge: f64 = chosen
            .forces
            .iter()
            .zip(&chosen.tilt)
            .filter(|(_, t)| t.abs() > 0.999)
            .map(|((_, f), _)| f)
            .sum();
        println!(
            "{:.0} per cent of the normal force is on contacts at the edge of their friction cones",
            100.0 * on_edge / model_sum
        );
        if shown == posture {
            outside = outside_here;
            not_distal = not_distal_here;
        }
    }
    assert!(
        not_distal.is_empty(),
        "the distal phalanx is not the most loaded: {}",
        not_distal.join(", ")
    );
    assert!(outside.is_empty(), "outside 1 SD: {}", outside.join(", "));
    Ok(())
}

/// A digit's pad point on its distal phalanx, 0.8 of the way from the last
/// joint to the tip and a pad's thickness volar (judgement: the pulp's
/// centre), and its volar direction, in pose `q`.
fn pad(
    arm: &Arm,
    distal: &str,
    tip: &str,
    q: &DVector<f64>,
    thickness: f64,
) -> Result<(Vector3<f64>, Vector3<f64>), Box<dyn Error>> {
    let skeleton = arm.model.skeleton();
    let kinematics = skeleton.kinematics(q)?;
    let body = arm.body(distal).ok_or("no body")?;
    let mark = arm
        .definition
        .landmarks
        .iter()
        .find(|m| m.name == tip)
        .ok_or("no tip")?;
    let tip_at = arm.carried(body, &Vector3::from(mark.at), &kinematics)?;
    let joint = *kinematics.origin(body.link)?;
    let axis = skeleton
        .joint_axis(&kinematics, body.link)?
        .ok_or("fixed")?;
    let volar = axis.cross(&(tip_at - joint)).normalize();
    Ok((joint + (tip_at - joint) * 0.8 + volar * thickness, volar))
}

/// Hand H2g: a pulp as a ball of a pad's thickness about the point 0.8 of
/// the way from the last joint to the tip on the bone's line (judgement, as
/// [`pad`]'s point, which is the ball's volar pole), and the volar
/// direction. Two curved pulps pressing a pinch gauge's two flat jaws push
/// along the line through the balls' centres (the jaws' normal passes
/// through each ball's centre), wherever on the pulps they touch.
fn pulp(
    arm: &Arm,
    distal: &str,
    tip: &str,
    q: &DVector<f64>,
    thickness: f64,
) -> Result<(Vector3<f64>, Vector3<f64>), Box<dyn Error>> {
    let (at, volar) = pad(arm, distal, tip, q, thickness)?;
    Ok((at - volar * thickness, volar))
}

/// Where the thumb pulp's centre must lie to touch the index, and the
/// contact's normal out of the index towards the thumb.
type Target = (Vector3<f64>, Vector3<f64>);

/// The thumb pulp centre's miss of the target `on` gives.
#[allow(clippy::type_complexity)]
fn pad_gap(
    arm: &Arm,
    q: &DVector<f64>,
    on: &dyn Fn(&DVector<f64>) -> Result<Target, Box<dyn Error>>,
    thickness: f64,
) -> Result<Vector3<f64>, Box<dyn Error>> {
    Ok(on(q)?.0 - pulp(arm, "thumb_distal", "thumb_tip", q, thickness)?.0)
}

/// Where on the thumb's pulp the contact lies: the angle from the pulp's
/// volar pole to the contact, degrees (over 90°, the contact is on the
/// nail's side).
#[allow(clippy::type_complexity)]
fn facing_miss(
    arm: &Arm,
    q: &DVector<f64>,
    on: &dyn Fn(&DVector<f64>) -> Result<Target, Box<dyn Error>>,
    thickness: f64,
) -> Result<f64, Box<dyn Error>> {
    let normal = on(q)?.1;
    let volar = pad(arm, "thumb_distal", "thumb_tip", q, thickness)?.1;
    Ok(volar.angle(&(-normal)).to_degrees())
}

/// Hand H2o: the thumb's and the index's pulp balls each on one of two
/// parallel flat jaws `gap` metres apart (an instrumented object's or a
/// gauge's; hand H2g's pad on pad is no gap: the contact along the line of
/// the balls' centres). A held object balances only if the two pushes share a line, so
/// that line, through both balls' centres, is the jaws' normal; the centres
/// lie the gap and two pads' thicknesses apart along it.
fn pulps_across(
    arm: &Arm,
    q: &DVector<f64>,
    thickness: f64,
    gap: f64,
) -> Result<Target, Box<dyn Error>> {
    let index = pulp(arm, "index_distal", "index_tip", q, thickness)?.0;
    let thumb = pulp(arm, "thumb_distal", "thumb_tip", q, thickness)?.0;
    let normal = (thumb - index).normalize();
    Ok((index + normal * (2.0 * thickness + gap), normal))
}

/// How a pinch's digits meet (hand H2p gathered the three).
#[derive(Clone, Copy, Debug)]
enum Grip {
    /// The thumb's pulp and the index's, each on one of two flat jaws
    /// `gap` metres apart ([`pulps_across`]; no gap: pad on pad).
    Pulps { gap: f64 },
    /// Hand H2p, the three-jaw chuck: the thumb's pulp on one flat jaw and
    /// the index's and the middle finger's pulps side by side on the other,
    /// `gap` metres apart, the middle finger taking `middle` of the load
    /// ([`chuck_across`]).
    Chuck { gap: f64, middle: f64 },
    /// The thumb's pad on the radial side of the index's middle phalanx
    /// ([`key_side`]).
    Key,
}

/// Hand H2p: the three-jaw chuck's target. The index's and the middle
/// finger's pulp balls touch one flat jaw, so its normal is square to the
/// line through their centres; the thumb's ball touches a parallel jaw
/// `gap` across. The jaws (a gauge or a held object, its weight left out)
/// balance only if the thumb's push, along the normal through its ball's
/// centre, meets the fingers' jaw where their two pushes' resultant does:
/// `middle` of the way from the index's contact to the middle finger's
/// when the middle finger takes `middle` of the load. So the thumb's
/// centre must lie the gap and two pads' thicknesses from that point along
/// the normal, the normal turned about the fingers' line towards the thumb.
fn chuck_across(
    arm: &Arm,
    q: &DVector<f64>,
    thickness: f64,
    gap: f64,
    middle: f64,
) -> Result<Target, Box<dyn Error>> {
    let index = pulp(arm, "index_distal", "index_tip", q, thickness)?.0;
    let other = pulp(arm, "middle_distal", "middle_tip", q, thickness)?.0;
    let thumb = pulp(arm, "thumb_distal", "thumb_tip", q, thickness)?.0;
    let along = (other - index).normalize();
    let at = index + (other - index) * middle;
    let out = thumb - at;
    let normal = (out - along * along.dot(&out)).normalize();
    Ok((at + normal * (2.0 * thickness + gap), normal))
}

/// The key pinch's place on the index (hand H2c): a point on the radial
/// side of the middle phalanx, halfway along it and 8 mm out from the
/// bone's line (judgement), and the radial direction there.
fn key_side(arm: &Arm, q: &DVector<f64>) -> Result<(Vector3<f64>, Vector3<f64>), Box<dyn Error>> {
    let kinematics = arm.model.skeleton().kinematics(q)?;
    let (pip, dip) = (
        *kinematics.origin(arm.body("index_middle").ok_or("no body")?.link)?,
        *kinematics.origin(arm.body("index_distal").ok_or("no body")?.link)?,
    );
    // Radial: from the middle finger's knuckle towards the index's.
    let towards = *kinematics.origin(arm.body("index_proximal").ok_or("no body")?.link)?
        - *kinematics.origin(arm.body("middle_proximal").ok_or("no body")?.link)?;
    let along = (dip - pip).normalize();
    let radial = (towards - along * along.dot(&towards)).normalize();
    Ok(((pip + dip) / 2.0 + radial * 0.008, radial))
}

/// Where the thumb pulp's centre must lie for `grip`, and the contact's
/// normal out of the fingers towards the thumb.
fn grip_target(
    arm: &Arm,
    grip: Grip,
    q: &DVector<f64>,
    thickness: f64,
) -> Result<Target, Box<dyn Error>> {
    match grip {
        Grip::Pulps { gap } => pulps_across(arm, q, thickness, gap),
        Grip::Chuck { gap, middle } => chuck_across(arm, q, thickness, gap, middle),
        // Hand H2g: the thumb's pulp ball touches the index's side at the
        // point its pad met before, so its centre lies a pad's thickness
        // further out.
        Grip::Key => {
            let (side, radial) = key_side(arm, q)?;
            Ok((side + radial * 2.0 * thickness, radial))
        }
    }
}

/// `grip`'s contact in pose `q` ([`Contact`]): the points where the pads
/// press, on the thumb and on each finger, and the push into the fingers.
fn grip_contact(
    arm: &Arm,
    grip: Grip,
    q: &DVector<f64>,
    thickness: f64,
) -> Result<Contact, Box<dyn Error>> {
    let normal = grip_target(arm, grip, q, thickness)?.1;
    let on = |distal: &str, tip: &str| -> Result<Vector3<f64>, Box<dyn Error>> {
        Ok(pulp(arm, distal, tip, q, thickness)?.0 + normal * thickness)
    };
    Ok(match grip {
        Grip::Pulps { gap } => {
            let at = on("index_distal", "index_tip")?;
            Contact::one(at + normal * gap, "index_distal", at, -normal)
        }
        Grip::Chuck { gap, middle } => {
            let index = on("index_distal", "index_tip")?;
            let other = on("middle_distal", "middle_tip")?;
            let thumb = index + (other - index) * middle + normal * gap;
            Contact {
                thumb,
                into: -normal,
                fingers: vec![
                    ("index_distal", index, 1.0 - middle),
                    ("middle_distal", other, middle),
                ],
            }
        }
        Grip::Key => {
            let (side, radial) = key_side(arm, q)?;
            Contact::one(side + radial * thickness, "index_middle", side, -radial)
        }
    })
}

/// The coordinates `moving` changed from `q` (least change, damped
/// Gauss–Newton) until the thumb's pad meets the target `on` gives in the
/// changed pose (hand H2e: the target moves with the index when the index's
/// coordinates are among them; since hand H2g the pulp's centre, [`pulp`]).
/// Hand H2o: the change is least in units of each moving coordinate's
/// `spread` (the weighted minimum-norm step W Jᵀ (J W Jᵀ)⁻¹ miss, W the
/// squared spreads over their mean square); equal spreads give the plain
/// least change.
#[allow(clippy::type_complexity)]
fn pads_to(
    arm: &Arm,
    q: &DVector<f64>,
    moving: &[usize],
    on: &dyn Fn(&DVector<f64>) -> Result<Target, Box<dyn Error>>,
    thickness: f64,
    spread: &[f64],
) -> Result<DVector<f64>, Box<dyn Error>> {
    let gap = |q: &DVector<f64>| -> Result<Vector3<f64>, Box<dyn Error>> {
        pad_gap(arm, q, on, thickness)
    };
    if spread.len() != moving.len() {
        return Err("one spread per moving coordinate".into());
    }
    let mean_square = spread.iter().map(|s| s * s).sum::<f64>() / spread.len() as f64;
    let weight = DMatrix::from_diagonal(&DVector::from_iterator(
        spread.len(),
        spread.iter().map(|s| s * s / mean_square),
    ));
    let mut q = q.clone();
    for _ in 0..80 {
        let miss = gap(&q)?;
        if miss.norm() < 1e-6 {
            break;
        }
        let mut jac = DMatrix::zeros(miss.len(), moving.len());
        for (k, &c) in moving.iter().enumerate() {
            let mut moved = q.clone();
            moved[c] += 1e-6;
            // The pad's approach: minus the gap's change.
            let column = (miss - gap(&moved)?) / 1e-6;
            jac.set_column(k, &column);
        }
        // Least change: W J^T (J W J^T + λ I)^-1 miss.
        let jjt =
            &jac * &weight * jac.transpose() + DMatrix::identity(miss.len(), miss.len()) * 1e-8;
        let step = &weight
            * jac.transpose()
            * jjt
                .lu()
                .solve(&DVector::from_column_slice(miss.as_slice()))
                .ok_or("singular")?;
        let scale = (0.1 / step.amax()).min(1.0);
        for (k, &c) in moving.iter().enumerate() {
            q[c] += step[k] * scale;
        }
        within_ranges(arm, &mut q, moving)?;
    }
    Ok(q)
}

/// `coordinates` of pose `q` held within their measured ranges: each
/// within its coordinate's range, but (hand H2q) the thumb CMC's flexion
/// and abduction within the measured ranges of the angles their laws are
/// of (`kalshoven2024`'s, [`CmcAngles`]), which the coordinates' own ranges
/// (each moved alone) only bound. Those two angles do not depend on the
/// axial rotation (the Euler sequence ends with it), so the rotation
/// coordinate keeps its own range.
fn within_ranges(
    arm: &Arm,
    q: &mut DVector<f64>,
    coordinates: &[usize],
) -> Result<(), Box<dyn Error>> {
    let laws = cmc_laws(arm)?;
    let measured: Vec<(usize, [f64; 2], usize)> = laws
        .iter()
        .filter_map(|law| {
            law.definition.jcs.as_ref().map(|jcs| {
                let row = match jcs.angle {
                    JcsAngle::Flexion => 0,
                    JcsAngle::Abduction => 1,
                    JcsAngle::Rotation => 2,
                };
                (law.coordinate, jcs.range, row)
            })
        })
        .collect();
    for &c in coordinates {
        if !measured.iter().any(|(k, _, _)| *k == c) {
            let [low, high] = arm.coordinates[c].range;
            q[c] = q[c].clamp(low, high);
        }
    }
    if measured.is_empty()
        || !coordinates
            .iter()
            .any(|c| measured.iter().any(|m| m.0 == *c))
    {
        return Ok(());
    }
    let cmc: Vec<usize> = THUMB[..3]
        .iter()
        .map(|n| arm.coordinate(n).ok_or("no coordinate"))
        .collect::<Result<_, _>>()?;
    let angles = CmcFrame::of(arm)?.0;
    let now = [q[cmc[0]], q[cmc[1]], q[cmc[2]]];
    let mut wanted = angles.of(now);
    for (_, [low, high], row) in &measured {
        wanted[*row] = wanted[*row].clamp(*low, *high);
    }
    if wanted != angles.of(now) {
        let found = angles
            .coordinates(wanted, now)
            .ok_or("the CMC's ranges cannot be met")?;
        for (k, &c) in cmc.iter().enumerate().take(2) {
            q[c] = found[k];
        }
    }
    Ok(())
}

/// How the thumb CMC's measured passive restraint (`kalshoven2024`, laid
/// in arm.json's `hand.passive`) enters a strength LP (hand H2h).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Restraint {
    /// Left out, as through hand H2g.
    Off,
    /// Its moment in the posture, a fixed load the muscles hold as well.
    Posed,
    /// Its moment free within what the joint gives over its measured range
    /// (about 1 N·m at the ends, where `kalshoven2024` measured the range),
    /// the second phase keeping it nearest its moment in the posture (the
    /// least deflection, each newton-metre weighted by the joint's local
    /// compliance); the posture then deflects to where the joint carries
    /// it ([`deflected`]).
    Free,
}

/// One of the thumb CMC's measured passive laws (`kalshoven2024`, laid in
/// arm.json's `hand.passive`): its own coordinate, its definition, and the
/// range of its argument at whose ends it was measured (about 1 N·m).
/// Hand H2q: the flexion and abduction laws are of the CMC's measured
/// angles ([`CmcAngles`]), not of their coordinates, so each loads all
/// three CMC coordinates, as its angle's slope along each.
struct CmcLaw {
    coordinate: usize,
    definition: JointMomentDefinition,
    range: [f64; 2],
}

impl CmcLaw {
    /// The law's argument in pose `q` and its slope along each coordinate.
    fn argument(&self, arm: &Arm, q: &DVector<f64>) -> (f64, Vec<(usize, f64)>) {
        let value = |name: &str| arm.coordinate(name).map_or(0.0, |c| q[c]);
        let (argument, slopes) = self.definition.argument(&value);
        (
            argument,
            slopes
                .into_iter()
                .filter_map(|(name, slope)| arm.coordinate(&name).map(|c| (c, slope)))
                .collect(),
        )
    }
}

/// The thumb CMC's measured passive laws.
fn cmc_laws(arm: &Arm) -> Result<Vec<CmcLaw>, Box<dyn Error>> {
    let hand = arm.definition.hand.as_ref().ok_or("no hand")?;
    let mut out = Vec::new();
    for entry in &hand.passive {
        if entry.coordinate.starts_with("thumb_cmc") {
            let coordinate = arm.coordinate(&entry.coordinate).ok_or("no coordinate")?;
            let range = entry
                .jcs
                .as_ref()
                .map_or(arm.coordinates[coordinate].range, |jcs| jcs.range);
            out.push(CmcLaw {
                coordinate,
                definition: entry.clone(),
                range,
            });
        }
    }
    Ok(out)
}

/// The CMC's passive generalised forces in pose `q` (N·m on each
/// coordinate): each law's moment times its argument's slope there.
fn cmc_passive(arm: &Arm, q: &DVector<f64>) -> Result<DVector<f64>, Box<dyn Error>> {
    let mut out = DVector::zeros(q.len());
    for law in cmc_laws(arm)? {
        let (argument, slopes) = law.argument(arm, q);
        let moment = law.definition.law.moment(argument);
        for (c, slope) in slopes {
            out[c] += moment * slope;
        }
    }
    Ok(out)
}

/// A law's argument where it carries `moment` (N·m): the law falls
/// monotonically, so by bisection.
fn law_inverse(law: &PassiveLaw, moment: f64) -> f64 {
    let (mut low, mut high) = (-std::f64::consts::PI, std::f64::consts::PI);
    for _ in 0..100 {
        let mid = 0.5 * (low + high);
        if law.moment(mid) > moment {
            low = mid;
        } else {
            high = mid;
        }
    }
    0.5 * (low + high)
}

/// An LP's answer with the CMC's restraint (hand H2h): the largest load,
/// the muscles' forces and each CMC law's passive moment about its
/// argument (by the law's own coordinate; N·m).
struct Restrained {
    load: f64,
    forces: Vec<f64>,
    passive: Vec<(usize, f64)>,
}

/// The largest `t` with `rows · f + passive = t · goal` over `coordinates`
/// (the rows' coordinates), `0 ≤ f ≤ upper`, the CMC's passive moment in
/// pose `q` entering as `restraint` says. `None` when no load is feasible.
fn restrained(
    arm: &Arm,
    q: &DVector<f64>,
    coordinates: &[usize],
    rows: &DMatrix<f64>,
    goal: &DVector<f64>,
    upper: &[f64],
    restraint: Restraint,
) -> Result<Option<Restrained>, Box<dyn Error>> {
    // Each law that loads a balanced coordinate, with its argument and its
    // slope along each balanced coordinate (by row).
    let mut laws = Vec::new();
    for law in cmc_laws(arm)? {
        let (argument, slopes) = law.argument(arm, q);
        let on_rows: Vec<(usize, f64)> = slopes
            .iter()
            .filter_map(|(c, slope)| {
                coordinates
                    .iter()
                    .position(|k| k == c)
                    .map(|row| (row, *slope))
            })
            .filter(|(_, slope)| slope.abs() > 1e-12)
            .collect();
        if !on_rows.is_empty() {
            laws.push((law, argument, on_rows));
        }
    }
    if restraint == Restraint::Off || laws.is_empty() {
        return Ok(
            common::lp::largest(rows, goal, upper).map(|(load, forces)| Restrained {
                load,
                forces,
                passive: Vec::new(),
            }),
        );
    }
    let mut offset = DVector::zeros(rows.nrows());
    let posed: Vec<f64> = laws
        .iter()
        .map(|(law, argument, _)| law.definition.law.moment(*argument))
        .collect();
    for ((_, _, on_rows), moment) in laws.iter().zip(&posed) {
        for (row, slope) in on_rows {
            offset[*row] += moment * slope;
        }
    }
    if restraint == Restraint::Posed {
        return Ok(
            common::lp::largest_with(rows, goal, &offset, upper).map(|(load, forces)| Restrained {
                load,
                forces,
                passive: laws
                    .iter()
                    .zip(&posed)
                    .map(|((law, _, _), moment)| (law.coordinate, *moment))
                    .collect(),
            }),
        );
    }
    // Free: each law's moment moves from its posed value by δ⁺ − δ⁻, within
    // its moments at its argument's measured ends.
    let (m, n) = (rows.nrows(), rows.ncols());
    let mut extended = DMatrix::zeros(m, n + 2 * laws.len());
    extended.view_mut((0, 0), (m, n)).copy_from(rows);
    let mut bounds = upper.to_vec();
    let mut compliance = Vec::new();
    for (k, ((law, argument, on_rows), now)) in laws.iter().zip(&posed).enumerate() {
        for (row, slope) in on_rows {
            extended[(*row, n + 2 * k)] = *slope;
            extended[(*row, n + 2 * k + 1)] = -slope;
        }
        let rule = &law.definition.law;
        let [low, high] = law.range;
        bounds.push((rule.moment(low) - now).max(0.0));
        bounds.push((now - rule.moment(high)).max(0.0));
        let h = 1e-5;
        let stiffness = (rule.moment(argument - h) - rule.moment(argument + h)) / (2.0 * h);
        compliance.push(1.0 / stiffness.max(1e-3));
    }
    let Some((load, first)) = common::lp::largest_with(&extended, goal, &offset, &bounds) else {
        return Ok(None);
    };
    // Second phase: at (just under) that load, the least deflection.
    let mut cost = DVector::zeros(n + 2 * laws.len());
    for (k, w) in compliance.iter().enumerate() {
        cost[n + 2 * k] = -w;
        cost[n + 2 * k + 1] = -w;
    }
    let held = load * (1.0 - 1e-7);
    let rhs = goal * held - &offset;
    let columns: Vec<Option<f64>> = bounds.iter().map(|&b| Some(b)).collect();
    let (load, x) = match common::lp::optimum(&extended, &rhs, &cost, &columns) {
        Some(x) => (held, x),
        None => (load, first),
    };
    Ok(Some(Restrained {
        load,
        forces: x[..n].to_vec(),
        passive: laws
            .iter()
            .zip(&posed)
            .enumerate()
            .map(|(k, ((law, _, _), now))| (law.coordinate, now + x[n + 2 * k] - x[n + 2 * k + 1]))
            .collect(),
    }))
}

/// Hand round H2w: the largest turn of any CMC coordinate in one Newton
/// step of [`deflected`] (radians; 2°, judged). The measured angles are
/// Euler angles of the coordinates, so the same angles are met again on
/// other branches far from the pose: with full Newton steps H2v's thumb
/// tests reached CMC coordinates of −215°, −564° and +580°, poses that
/// stretched thumb muscles' fibres to 3.4 times their optimal length.
/// Steps this short keep the search on the branch the pose lies on, and
/// reach the same solution where the full steps stayed near the pose.
const DEFLECTION_STEP: f64 = 2.0 * std::f64::consts::PI / 180.0;

/// The most Newton steps [`deflected`] takes: enough to cross the CMC's
/// whole range (about 90° per coordinate) in [`DEFLECTION_STEP`]s and then
/// converge.
const DEFLECTION_ITERATIONS: usize = 400;

/// Pose `q` with the CMC moved to where its laws carry the moments found
/// ([`Restrained::passive`]): each law's argument at its law's inverse,
/// the CMC's coordinates found by Newton's method (hand H2q: the
/// arguments are the measured angles, which move together), in steps of at
/// most [`DEFLECTION_STEP`] from `q` (hand round H2w). An error if the
/// arguments are not met.
fn deflected(
    arm: &Arm,
    q: &DVector<f64>,
    passive: &[(usize, f64)],
) -> Result<DVector<f64>, Box<dyn Error>> {
    let laws = cmc_laws(arm)?;
    let mut targets = Vec::new();
    for (c, moment) in passive {
        let law = laws
            .iter()
            .find(|law| law.coordinate == *c)
            .ok_or("no law")?;
        targets.push((law, law_inverse(&law.definition.law, *moment)));
    }
    let moving: Vec<usize> = targets.iter().map(|(law, _)| law.coordinate).collect();
    let mut out = q.clone();
    for _ in 0..DEFLECTION_ITERATIONS {
        let mut miss = DVector::zeros(targets.len());
        let mut slope = DMatrix::zeros(targets.len(), moving.len());
        for (i, (law, target)) in targets.iter().enumerate() {
            let (argument, slopes) = law.argument(arm, &out);
            miss[i] = target - argument;
            for (c, s) in slopes {
                if let Some(k) = moving.iter().position(|&m| m == c) {
                    slope[(i, k)] = s;
                }
            }
        }
        if miss.amax() < 1e-12 {
            return Ok(out);
        }
        let mut step = slope.lu().solve(&miss).ok_or("singular")?;
        let largest = step.amax();
        if largest > DEFLECTION_STEP {
            step *= DEFLECTION_STEP / largest;
        }
        for (k, &c) in moving.iter().enumerate() {
            out[c] += step[k];
        }
    }
    Err("the CMC's deflection did not meet its laws' arguments".into())
}

/// Hand round H2w: why a strength reading in pose `q` rests on more than
/// the model's measured ranges, one line per cause (none if it does not):
/// one of the thumb CMC's measured angles outside the range its law was
/// measured over (`kalshoven2024`; [`CmcLaw::range`]), the thumb's MCP or
/// IP outside its coordinate's measured range, or a muscle of `muscles`
/// whose fibres lie beyond the passive curve's measured range
/// (`persad2021`, l = 1.344), where its capacity is the curve's
/// extrapolation ([`common::lp::beyond_measured`]). A measured check read
/// in such a pose would be a fault pass and does not count (owner,
/// 2026-11-29), as a rig reading past the cartilage law's bound does not
/// (`common::validity`). The CMC's coordinates themselves are not checked
/// against the builder's ranges: those are derived, each from its measured
/// angle with the other coordinates at zero, and the measured angles are
/// what was measured.
fn outside_measured(
    arm: &Arm,
    q: &DVector<f64>,
    muscles: &[String],
) -> Result<Vec<String>, Box<dyn Error>> {
    // Rounding: the deflection meets a law's argument to 1e-12 rad
    // ([`deflected`]), a thousand times inside this.
    const ANGLE_TOLERANCE: f64 = 1e-9;
    let mut out = Vec::new();
    let laws = cmc_laws(arm)?;
    for law in &laws {
        let (argument, _) = law.argument(arm, q);
        let [low, high] = law.range;
        if argument < low - ANGLE_TOLERANCE || argument > high + ANGLE_TOLERANCE {
            out.push(format!(
                "the CMC's measured angle of {} at {:.1}°, outside its measured range {:.1} to {:.1}°",
                arm.coordinates[law.coordinate].name,
                argument.to_degrees(),
                low.to_degrees(),
                high.to_degrees()
            ));
        }
    }
    for name in &THUMB[3..] {
        let c = arm.coordinate(name).ok_or("no coordinate")?;
        let [low, high] = arm.coordinates[c].range;
        if q[c] < low - ANGLE_TOLERANCE || q[c] > high + ANGLE_TOLERANCE {
            out.push(format!(
                "{name} {:.1}° outside its range {:.1} to {:.1}°",
                q[c].to_degrees(),
                low.to_degrees(),
                high.to_degrees()
            ));
        }
    }
    let limit = biomech_arm::passive_range::measured_to(arm).unwrap_or(f64::INFINITY);
    for (muscle, norm) in common::lp::beyond_measured(arm, muscles, q)? {
        out.push(format!(
            "{muscle}'s fibres at l = {norm:.3}, beyond the passive curve's measured {limit} (persad2021)"
        ));
    }
    Ok(out)
}

/// Hand round H2w: the flags of [`outside_measured`] in one line for a
/// test's print.
fn flagged_line(flags: &[String]) -> String {
    if flags.is_empty() {
        "every reading within the measured ranges".into()
    } else {
        format!("OUTSIDE THE MEASURED RANGES: {}", flags.join("; "))
    }
}

/// Hand H2h, decision 2: the muscles' capacity about each balanced
/// coordinate against what a load asks there. For each coordinate, the
/// most the muscles can give either way (each at its ceiling on its
/// lever) and the load's moment at `load` newtons (`goal` per newton);
/// the largest contributors each way are named.
fn capacities(
    arm: &Arm,
    coordinates: &[usize],
    muscles: &[String],
    rows: &DMatrix<f64>,
    goal: &DVector<f64>,
    upper: &[f64],
    load: f64,
) -> String {
    let mut out = Vec::new();
    for (i, &c) in coordinates.iter().enumerate() {
        let mut parts: Vec<(f64, &str)> = (0..muscles.len())
            .map(|j| (rows[(i, j)] * upper[j], muscles[j].as_str()))
            .collect();
        let plus: f64 = parts.iter().map(|(v, _)| v.max(0.0)).sum();
        let minus: f64 = parts.iter().map(|(v, _)| v.min(0.0)).sum();
        parts.sort_by(|a, b| b.0.abs().total_cmp(&a.0.abs()));
        let top: Vec<String> = parts
            .iter()
            .take(3)
            .filter(|(v, _)| v.abs() > 1e-4)
            .map(|(v, m)| format!("{} {v:+.2}", m.replace("_pollicis", "")))
            .collect();
        out.push(format!(
            "{} asks {:+.2} N·m, the muscles give {plus:+.2} / {minus:+.2} ({})",
            arm.coordinates[c].name,
            goal[i] * load,
            top.join(", ")
        ));
    }
    out.join("; ")
}

/// The largest pinch the thumb's and the touched fingers' muscles can hold
/// in pose `q`: the thumb pushing the fingers at `contact`'s points along
/// its `into`, each finger taking its share (hand H2p: one finger, or the
/// index and the middle finger in the three-jaw chuck), every coordinate
/// of those digits balanced but those in `unbalanced`; with the CMC's
/// restraint as `restraint` says (hand H2h), the CMC's passive moments
/// last.
#[allow(clippy::type_complexity)]
fn largest_pinch(
    arm: &Arm,
    q: &DVector<f64>,
    contact: &Contact,
    unbalanced: &[&str],
    restraint: Restraint,
) -> Result<(f64, Vec<(String, f64)>, Vec<(usize, f64)>), Box<dyn Error>> {
    let mut coordinates = Vec::new();
    for name in contact.coordinates() {
        if unbalanced.contains(&name.as_str()) {
            continue;
        }
        coordinates.push(arm.coordinate(&name).ok_or("no coordinate")?);
    }
    let muscles = crossing(arm, &coordinates, q)?;
    let load = contact.load(arm, q)?;
    let rows = DMatrix::from_fn(coordinates.len(), muscles.len(), |i, j| {
        common::moment_arm(arm, &muscles[j], &arm.coordinates[coordinates[i]].name, q)
            .unwrap_or(f64::NAN)
    });
    if rows.iter().any(|v| !v.is_finite()) {
        return Err("a moment arm failed".into());
    }
    // rows · f + P load = 0.
    let goal = DVector::from_iterator(coordinates.len(), coordinates.iter().map(|&c| -load[c]));
    let upper = muscles
        .iter()
        .map(|m| common::lp::capacity(arm, m, q))
        .collect::<Result<Vec<_>, _>>()?;
    let found =
        restrained(arm, q, &coordinates, &rows, &goal, &upper, restraint)?.ok_or("no solution")?;
    Ok((
        found.load,
        muscles.into_iter().zip(found.forces).collect(),
        found.passive,
    ))
}

/// Hand H2h, decision 2: the pinch's capacity report ([`capacities`]) at
/// the norm's force.
fn pinch_capacities(
    arm: &Arm,
    q: &DVector<f64>,
    contact: &Contact,
    load: f64,
) -> Result<String, Box<dyn Error>> {
    let coordinates: Vec<usize> = contact
        .coordinates()
        .iter()
        .map(|n| arm.coordinate(n).ok_or("no coordinate"))
        .collect::<Result<_, _>>()?;
    let thumb_only: Vec<usize> = coordinates[..6].to_vec();
    let muscles = crossing(arm, &coordinates, q)?;
    let on = contact.load(arm, q)?;
    let rows = DMatrix::from_fn(thumb_only.len(), muscles.len(), |i, j| {
        common::moment_arm(arm, &muscles[j], &arm.coordinates[thumb_only[i]].name, q).unwrap_or(0.0)
    });
    let goal = DVector::from_iterator(thumb_only.len(), thumb_only.iter().map(|&c| -on[c]));
    let upper = muscles
        .iter()
        .map(|m| common::lp::capacity(arm, m, q))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(capacities(
        arm,
        &thumb_only,
        &muscles,
        &rows,
        &goal,
        &upper,
        load,
    ))
}

/// Hand H2g, a diagnosis: the pattern's muscles at their ceiling (at least
/// 99 per cent of what they can exert in pose `q`), each with its force, its
/// ceiling there, its peak isometric force and its fibres' normalised
/// length; and the thumb's long flexor and extensors (FPL, EPL), whose
/// balance holds the IP, whatever they carry.
fn limits(
    arm: &Arm,
    q: &DVector<f64>,
    pattern: &[(String, f64)],
) -> Result<String, Box<dyn Error>> {
    let mut out = Vec::new();
    for (muscle, force) in pattern {
        let ceiling = common::lp::capacity(arm, muscle, q)?;
        let at_ceiling = ceiling > 0.0 && *force >= 0.99 * ceiling;
        if !(at_ceiling
            || muscle == "flexor_pollicis_longus"
            || muscle == "extensor_pollicis_longus")
        {
            continue;
        }
        let index = arm.muscle(muscle).ok_or("no muscle")?;
        let p = &arm.model.muscles()[index].parameters;
        let length = common::path_length(arm, muscle, q)?;
        let norm = (length - p.tendon_slack_length) / p.optimal_fiber_length;
        let ip = common::moment_arm(arm, muscle, "thumb_ip_flexion", q).unwrap_or(0.0);
        out.push(format!(
            "{muscle}{} {force:.0} of {ceiling:.0} N (peak {:.0} N, fibres at {norm:.2} of optimal; IP lever {:+.1} mm)",
            if at_ceiling { " at its ceiling," } else { "" },
            p.max_isometric_force,
            ip * 1e3
        ));
    }
    Ok(out.join("; "))
}

/// Hand H2q: the thumb CMC's measured angles ([`CmcAngles`], which the
/// builder lays in arm.json with the CMC's flexion and abduction laws), in
/// degrees. `cooney1981` (full; 9 M, 10 F) and `goislard2014` give the
/// CMC's posture, and `kalshoven2024` its ranges, as Euler angles of the
/// first metacarpal on the trapezium in the joint coordinate system; the
/// model's coordinates are turns about `crisco2015`'s kinematic axes, so
/// they are not those angles (`cooney1981`'s tip pinch, flexion 28.0°,
/// abduction −18.2°, rotation 18.7°, is the coordinates 40.9°, −34.5°,
/// 14.0°). Through hand H2p the postures were set as the coordinates less
/// only the conjunct rotation (0.363 and 0.425 per unit of flexion and
/// abduction), which put that pinch's metacarpal 13.4° from where Cooney
/// measured it.
struct CmcFrame(CmcAngles);

impl CmcFrame {
    /// The angles the arm's CMC laws are of.
    fn of(arm: &Arm) -> Result<Self, Box<dyn Error>> {
        let hand = arm.definition.hand.as_ref().ok_or("no hand")?;
        hand.passive
            .iter()
            .find_map(|entry| entry.jcs.as_ref())
            .map(|jcs| Self(jcs.angles()))
            .ok_or_else(|| "no CMC law of a measured angle in arm.json".into())
    }

    /// The measured angles (flexion, abduction, internal rotation,
    /// degrees) of the model's coordinates `q` (degrees).
    fn angles(&self, q: [f64; 3]) -> [f64; 3] {
        self.0.of(q.map(f64::to_radians)).map(f64::to_degrees)
    }

    /// The model's coordinates (degrees) at the measured angles `angles`.
    fn coordinates(&self, angles: [f64; 3]) -> Result<[f64; 3], Box<dyn Error>> {
        let radians = angles.map(f64::to_radians);
        self.0
            .coordinates(radians, radians)
            .map(|q| q.map(f64::to_degrees))
            .ok_or_else(|| format!("no coordinates give the CMC angles {angles:?}").into())
    }
}

/// A pinch's measured posture (hand H2o gathered the pieces): the thumb's
/// CMC (flexion, abduction and pronation in Cooney's frame, degrees), its
/// MCP flexion, MCP abduction and IP, and each touched finger's MCP
/// flexion, MCP deviation, PIP and DIP (hand H2p: the index alone, or the
/// index and the middle finger in the three-jaw chuck); the measured SD of
/// each coordinate ([`THUMB`] then each finger's [`finger_joints`]), when
/// one study gives them all, so that the pads meet by the least change in
/// those SDs; and where it comes from.
struct PinchPosture {
    cmc: [f64; 3],
    thumb: [f64; 3],
    fingers: &'static [(&'static str, [f64; 4])],
    spread: Option<&'static [f64]>,
    source: &'static str,
}

impl PinchPosture {
    /// The coordinates the posture sets and the pads' search moves: the
    /// thumb's six, then each finger's four.
    fn coordinates(&self) -> Vec<String> {
        THUMB
            .iter()
            .map(|n| (*n).to_string())
            .chain(self.fingers.iter().flat_map(|(f, _)| finger_joints(f)))
            .collect()
    }

    /// The spreads the least change is weighed in, one per
    /// [`Self::coordinates`]: the measured SDs, or one degree each (the
    /// plain least change of hands H2c to H2n).
    fn weights(&self) -> Result<Vec<f64>, Box<dyn Error>> {
        let count = 6 + 4 * self.fingers.len();
        match self.spread {
            Some(spread) if spread.len() == count => Ok(spread.to_vec()),
            Some(_) => Err("one spread per posture coordinate".into()),
            None => Ok(vec![1.0; count]),
        }
    }
}

/// The thumb and index posed for a pinch from measured postures (hand
/// H2c; hand H2e): the index and the thumb at `posture`'s angles, the CMC's
/// at the coordinates that give its measured angles ([`CmcFrame`]; hand
/// H2q: before, the angles less the conjunct rotation); then the thumb's
/// six and each touched finger's four coordinates moved by least change
/// ([`pads_to`]; hand H2o: in the posture's measured SDs, when it has them;
/// the CMC's SDs, measured as angles, weigh its coordinates, judged)
/// until the thumb's pad meets the target `on` gives. Both digits move, so
/// that they meet halfway rather than the thumb alone. Returns the pose and
/// how far each moved coordinate moved from the measured posture (degrees).
#[allow(clippy::type_complexity)]
fn posed_pinch(
    arm: &Arm,
    posture: &PinchPosture,
    thickness: f64,
    on: &dyn Fn(&DVector<f64>) -> Result<Target, Box<dyn Error>>,
) -> Result<(DVector<f64>, Vec<(String, f64)>), Box<dyn Error>> {
    let thumb = posture.thumb;
    let cmc = CmcFrame::of(arm)?.coordinates(posture.cmc)?;
    let mut q = arm.reference_pose();
    let mut clamped = Vec::new();
    let mut set: Vec<(String, f64)> = [
        ("elbow_flexion", 90.0),
        ("thumb_cmc_flexion", cmc[0]),
        ("thumb_cmc_abduction", cmc[1]),
        ("thumb_cmc_rotation", cmc[2]),
        ("thumb_mcp_flexion", thumb[0]),
        ("thumb_mcp_abduction", thumb[1]),
        ("thumb_ip_flexion", thumb[2]),
    ]
    .into_iter()
    .map(|(n, d)| (n.to_string(), d))
    .collect();
    for (finger, angles) in posture.fingers {
        set.extend(finger_joints(finger).into_iter().zip(*angles));
    }
    let mut placed = Vec::new();
    for (name, degrees) in &set {
        let c = arm.coordinate(name).ok_or("no coordinate")?;
        q[c] = degrees.to_radians();
        placed.push(c);
    }
    within_ranges(arm, &mut q, &placed)?;
    for ((name, degrees), &c) in set.iter().zip(&placed) {
        if (q[c] - degrees.to_radians()).abs() > 1e-9 {
            clamped.push(format!(
                "{name} {degrees:.1}° held at {:.1}° by the ranges",
                q[c].to_degrees()
            ));
        }
    }
    let measured = q.clone();
    let names = posture.coordinates();
    let moving: Vec<usize> = names
        .iter()
        .map(|n| arm.coordinate(n).ok_or("no coordinate"))
        .collect::<Result<_, _>>()?;
    let spread = posture.weights()?;
    let at_measured = pad_gap(arm, &measured, on, thickness)?.norm();
    println!(
        "  at the measured posture ({}; CMC flexion, abduction, rotation {:?}°, the coordinates {cmc:.1?}°{}{}) the pulps are {:.1} mm from where they meet, the contact's line {:.0}° from the thumb pulp's volar pole",
        posture.source,
        posture.cmc,
        if clamped.is_empty() { "" } else { "; " },
        clamped.join(", "),
        at_measured * 1e3,
        facing_miss(arm, &measured, on, thickness)?
    );
    // From the measured posture, and from starts on a grid over the CMC's
    // ranges about it (hand H2d), so that the search does not stop at a
    // range's end; of the starts that meet the pad, the posture nearest the
    // measured one (least summed squared change, in the measured SDs when
    // the posture has them), or else the nearest approach.
    let cmc_index = &moving[..3];
    let mut best: Option<(bool, f64, DVector<f64>)> = None;
    for fe in (-2..=2).map(|k| f64::from(k) * 10.0) {
        for aa in (-2..=2).map(|k| f64::from(k) * 10.0) {
            for rot in (-2..=2).map(|k| f64::from(k) * 15.0) {
                let mut start = measured.clone();
                for (&c, by) in cmc_index.iter().zip([fe, aa, rot]) {
                    start[c] = measured[c] + by.to_radians();
                }
                within_ranges(arm, &mut start, cmc_index)?;
                let found = pads_to(arm, &start, &moving, on, thickness, &spread)?;
                let miss = pad_gap(arm, &found, on, thickness)?.norm();
                let change: f64 = moving
                    .iter()
                    .zip(&spread)
                    .map(|(&c, s)| ((found[c] - measured[c]).to_degrees() / s).powi(2))
                    .sum();
                // Hand H2g: met only with the contact on the thumb pulp's
                // volar half (not its nail's side).
                let met = miss < 1e-4 && facing_miss(arm, &found, on, thickness)? <= 90.0;
                let better = match &best {
                    None => true,
                    Some((was_met, score, _)) => match (met, was_met) {
                        (true, false) => true,
                        (false, true) => false,
                        (true, true) => change < *score,
                        (false, false) => miss < *score,
                    },
                };
                if better {
                    best = Some((met, if met { change } else { miss }, found));
                }
            }
        }
    }
    let q = best.ok_or("no posture")?.2;
    let moved = names
        .iter()
        .zip(&moving)
        .map(|(n, &c)| (n.clone(), (q[c] - measured[c]).to_degrees()))
        .collect();
    Ok((q, moved))
}

/// cooney1981's measured CMC postures (19 adults, 9 M and 10 F, 22-39 y,
/// biplane radiographs; Table III, flexion, abduction, pronation, degrees):
/// tip pinch 28.0 (13), -18.2 (10), 18.7 (9); lateral (key) pinch 20.5 (10),
/// -23.2 (5), 13.6 (9). The ISB's first-CMC frame is Cooney's
/// (wu-isb-upper-limb-2005), which halilaj2013's refines from the saddle's
/// curvature; since hand H2e the model's CMC axes are laid in it, so the
/// postures are taken as the model's (Cooney reconstructed his trapezial
/// frame from the third metacarpal with cadaver offsets, and finds the axial
/// rotation the least accurate). Cooney measured no pad-to-pad pinch; the
/// palmar pinch takes the tip pinch's CMC (judgement).
const COONEY_TIP: [f64; 3] = [28.0, -18.2, 18.7];
const COONEY_LATERAL: [f64; 3] = [20.5, -23.2, 13.6];

/// The thumb's six coordinates (the CMC's axial rotation since hand H2d).
const THUMB: [&str; 6] = [
    "thumb_cmc_flexion",
    "thumb_cmc_abduction",
    "thumb_cmc_rotation",
    "thumb_mcp_flexion",
    "thumb_mcp_abduction",
    "thumb_ip_flexion",
];

/// The pooled norm of men and women, equal weights (derived: the mixture's
/// mean and SD, its spread including the sexes' difference), kg.
fn pooled(men: (f64, f64), women: (f64, f64)) -> (f64, f64) {
    let mean = (men.0 + women.0) / 2.0;
    let variance = (men.1 * men.1 + women.1 * women.1) / 2.0 + ((men.0 - women.0) / 2.0).powi(2);
    (mean, variance.sqrt())
}

/// Hand H2h: the largest push the thumb's muscles can hold along
/// `direction` at `point` on `body` in pose `q`, balancing `coordinates`
/// (the muscles crossing them, those in `blocked` off), the CMC's
/// restraint as `restraint` says; with the muscles and the LP's rows, for
/// a capacity report.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn thumb_force(
    arm: &Arm,
    q: &DVector<f64>,
    coordinates: &[usize],
    body: &str,
    point: &Vector3<f64>,
    direction: &Vector3<f64>,
    blocked: &[&str],
    restraint: Restraint,
) -> Result<
    (
        Option<Restrained>,
        Vec<String>,
        DMatrix<f64>,
        DVector<f64>,
        Vec<f64>,
    ),
    Box<dyn Error>,
> {
    let muscles = crossing(arm, coordinates, q)?;
    let rows = DMatrix::from_fn(coordinates.len(), muscles.len(), |i, j| {
        common::moment_arm(arm, &muscles[j], &arm.coordinates[coordinates[i]].name, q)
            .unwrap_or(f64::NAN)
    });
    if rows.iter().any(|v| !v.is_finite()) {
        return Err("a moment arm failed".into());
    }
    let upper = muscles
        .iter()
        .map(|m| {
            if blocked.contains(&m.as_str()) {
                Ok(0.0)
            } else {
                common::lp::capacity(arm, m, q)
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    // The thumb pushes along `direction`; the load pushes it back.
    let load = generalised(arm, body, point, &(-direction), q)?;
    let goal = DVector::from_iterator(coordinates.len(), coordinates.iter().map(|&c| -load[c]));
    let found = restrained(arm, q, coordinates, &rows, &goal, &upper, restraint)?;
    Ok((found, muscles, rows, goal, upper))
}

/// A push with the CMC deflected: the push, the pose, the rounds taken and
/// (hand round H2w) the pose's flags ([`outside_measured`]).
type Deflected = (f64, DVector<f64>, usize, Vec<String>);

/// Hand H2h: [`thumb_force`] with the CMC free to deflect: solved, the CMC
/// moved to where its laws carry the moments found ([`deflected`]), the
/// load's point and direction taken again in the moved pose, until the CMC
/// moves less than 0.05°. Returns the push, the pose, the rounds and the
/// pose's flags for the LP's muscles that are not blocked.
#[allow(clippy::too_many_arguments)]
fn thumb_force_deflected(
    arm: &Arm,
    start: &DVector<f64>,
    coordinates: &[usize],
    body: &str,
    point: &Of<'_, Vector3<f64>>,
    direction: &Of<'_, Vector3<f64>>,
    blocked: &[&str],
) -> Result<Option<Deflected>, Box<dyn Error>> {
    let cmc: Vec<usize> = THUMB[..3]
        .iter()
        .map(|n| arm.coordinate(n).ok_or("no coordinate"))
        .collect::<Result<_, _>>()?;
    let mut q = start.clone();
    let mut last = None;
    for round in 1..=30 {
        let (found, muscles, ..) = thumb_force(
            arm,
            &q,
            coordinates,
            body,
            &point(&q)?,
            &direction(&q)?,
            blocked,
            Restraint::Free,
        )?;
        let Some(found) = found else {
            return Ok(None);
        };
        let moved = deflected(arm, &q, &found.passive)?;
        let change = cmc
            .iter()
            .map(|&c| (moved[c] - q[c]).to_degrees().abs())
            .fold(0.0, f64::max);
        let acting: Vec<String> = muscles
            .into_iter()
            .filter(|m| !blocked.contains(&m.as_str()))
            .collect();
        let flags = outside_measured(arm, &q, &acting)?;
        last = Some((found.load, q.clone(), round, flags));
        if change < 0.05 {
            break;
        }
        q = moved;
    }
    Ok(last)
}

/// The thumb's coordinates' indices, the first `count` of [`THUMB`].
fn thumb_coordinates(arm: &Arm, count: usize) -> Result<Vec<usize>, Box<dyn Error>> {
    THUMB[..count]
        .iter()
        .map(|n| arm.coordinate(n).ok_or_else(|| "no coordinate".into()))
        .collect()
}

/// The thumb posed: every coordinate at its reference but the elbow at
/// 90°, the wrist at `wrist` degrees of flexion and the thumb's six at
/// `thumb` (degrees).
fn thumb_posed(arm: &Arm, wrist: f64, thumb: [f64; 6]) -> Result<DVector<f64>, Box<dyn Error>> {
    let mut q = arm.reference_pose();
    q[arm.coordinate("elbow_flexion").ok_or("no elbow")?] = 90.0_f64.to_radians();
    q[arm.coordinate("wrist_flexion").ok_or("no wrist")?] = wrist.to_radians();
    for (name, degrees) in THUMB.iter().zip(thumb) {
        let c = arm.coordinate(name).ok_or("no coordinate")?;
        let [low, high] = arm.coordinates[c].range;
        q[c] = degrees.to_radians().clamp(low, high);
    }
    Ok(q)
}

/// Hand H2g, reported (R28a section 4): the thumb's strength without its
/// IP, as `li2003thumbmotor` measured it (abstract only: 8 adults, the
/// largest isometric force at the thumb's IP in 16 directions in the
/// transverse plane; flexion 104.8 (14.2) N, the largest; extension,
/// abduction and adduction 24.8, 57.2 and 46.2 per cent of it). The force
/// is applied at the IP's centre, so only the CMC's and MCP's muscles hold
/// it (the IP balanced with no load). The posture is the CMC's zero with
/// the MCP and IP straight (judgement: the abstract gives none); flexion is
/// the way the IP's centre moves as the MCP flexes, abduction the way it
/// moves as the CMC abducts. Not a test until the full text is read; the
/// like-for-like test of the same lab's protocol is T-P4
/// (`the_thumbs_force_envelope_at_its_proximal_phalanx_against_li2004`).
/// Hand H2h: also with the CMC's restraint in the posture and free to
/// deflect ([`Restraint`]), and each coordinate's capacity against what
/// li2003's force asks ([`capacities`]).
#[test]
fn the_thumbs_force_at_its_ip_compared_with_li2003() -> TestResult {
    let arm = hand_arm()?;
    let mut q = arm.reference_pose();
    for name in THUMB {
        q[arm.coordinate(name).ok_or("no coordinate")?] = 0.0;
    }
    let coordinates = thumb_coordinates(&arm, 6)?;
    let skeleton = arm.model.skeleton();
    let distal = arm.body("thumb_distal").ok_or("no body")?.link;
    let ip_at = |q: &DVector<f64>| -> Result<Vector3<f64>, Box<dyn Error>> {
        Ok(*skeleton.kinematics(q)?.origin(distal)?)
    };
    // The IP centre's motion per radian of MCP flexion and of CMC abduction.
    let directions = |q: &DVector<f64>| -> Result<(Vector3<f64>, Vector3<f64>), Box<dyn Error>> {
        let ip = ip_at(q)?;
        let moved = |name: &str| -> Result<Vector3<f64>, Box<dyn Error>> {
            let mut turned = q.clone();
            turned[arm.coordinate(name).ok_or("no coordinate")?] += 1e-6;
            Ok((ip_at(&turned)? - ip) / 1e-6)
        };
        let flexion = moved("thumb_mcp_flexion")?.normalize();
        let abduction = moved("thumb_cmc_abduction")?;
        Ok((
            flexion,
            (abduction - flexion * flexion.dot(&abduction)).normalize(),
        ))
    };
    let mut found = Vec::new();
    for (label, sign, use_flexion, measured) in [
        ("flexion", 1.0, true, 104.8),
        ("extension", -1.0, true, 104.8 * 0.248),
        ("abduction", 1.0, false, 104.8 * 0.572),
        ("adduction", -1.0, false, 104.8 * 0.462),
    ] {
        let along = |q: &DVector<f64>| -> Result<Vector3<f64>, Box<dyn Error>> {
            let (flexion, abduction) = directions(q)?;
            Ok(sign * if use_flexion { flexion } else { abduction })
        };
        let direction = along(&q)?;
        let ip = ip_at(&q)?;
        let solve = |coordinates: &[usize], restraint: Restraint| -> Result<f64, Box<dyn Error>> {
            Ok(thumb_force(
                &arm,
                &q,
                coordinates,
                "thumb_proximal",
                &ip,
                &direction,
                &[],
                restraint,
            )?
            .0
            .map_or(f64::NAN, |r| r.load))
        };
        let force = solve(&coordinates, Restraint::Off)?;
        let posed = solve(&coordinates, Restraint::Posed)?;
        let free = thumb_force_deflected(
            &arm,
            &q,
            &coordinates,
            "thumb_proximal",
            &ip_at,
            &along,
            &[],
        )?
        .map_or((f64::NAN, 0, Vec::new()), |(f, _, rounds, flags)| {
            (f, rounds, flags)
        });
        // A diagnosis: with one coordinate held.
        let mut held = Vec::new();
        for (skip, name) in THUMB.iter().enumerate() {
            let keep: Vec<usize> = coordinates
                .iter()
                .enumerate()
                .filter(|&(i, _)| i != skip)
                .map(|(_, &c)| c)
                .collect();
            let f = solve(&keep, Restraint::Off)?;
            if f.is_finite() {
                held.push(format!("{name} {f:.1}"));
            }
        }
        let (_, muscles, rows, goal, upper) = thumb_force(
            &arm,
            &q,
            &coordinates,
            "thumb_proximal",
            &ip,
            &direction,
            &[],
            Restraint::Off,
        )?;
        // Hand round H2w: whether the posture and the deflected pose stay
        // within the measured ranges.
        let in_posture = outside_measured(&arm, &q, &muscles)?;
        found.push(format!(
            "{label} {force:.1} N (li2003thumbmotor {measured:.1}; with the CMC's restraint in the posture {posed:.1}, free to deflect {:.1} in {} rounds; with one held: {}); the posture: {}; deflected: {}; at li2003's force, by coordinate: {}",
            free.0,
            free.1,
            held.join(", "),
            flagged_line(&in_posture),
            flagged_line(&free.2),
            capacities(&arm, &coordinates, &muscles, &rows, &goal, &upper, measured)
        ));
    }
    println!(
        "the thumb's force at its IP, the CMC at zero (a report): {}",
        found.join("\n  ")
    );
    Ok(())
}

/// Hand H2h, decision 1, the in-vivo check: the CMC's measured passive
/// restraint (`kalshoven2024`, ten cadavers) against `valerio2024`'s laxity
/// tests in living thumbs (preprint read in full, CC BY 4.0; 8 adults, 4 M
/// and 4 F, 20–43 y): the hand on a splint in a neutral position, the
/// subject relaxed (EMG checked), a force on the metacarpal head's dorsal,
/// volar, radial or ulnar edge, 5.2 (1.0), 7.8 (3.3), 10.9 (1.2) and 8.0
/// (2.3) N in flexion, abduction, adduction and extension, turning the
/// metacarpal 0.10 (0.03), 0.20 (0.09), 0.12 (0.05) and 0.24 (0.06) rad.
/// The model: from the CMC's zero (judgement: the neutral posture is not
/// given in the model's frame), the mean force at the metacarpal's head (the
/// MCP's centre) along the way the head moves as the CMC flexes or abducts
/// (or the opposite way), held still by the CMC's three passive laws alone
/// (no muscle); the metacarpal's whole turn against the measured angle,
/// within 1 SD.
#[test]
fn the_cmc_yields_under_valerio2024s_laxity_loads_as_measured() -> TestResult {
    let arm = hand_arm()?;
    let q0 = thumb_posed(&arm, 0.0, [0.0; 6])?;
    let cmc = thumb_coordinates(&arm, 3)?;
    let skeleton = arm.model.skeleton();
    let (metacarpal, proximal) = (
        arm.body("thumb_metacarpal").ok_or("no body")?.link,
        arm.body("thumb_proximal").ok_or("no body")?.link,
    );
    let head = |q: &DVector<f64>| -> Result<Vector3<f64>, Box<dyn Error>> {
        Ok(*skeleton.kinematics(q)?.origin(proximal)?)
    };
    let moved = |c: usize| -> Result<Vector3<f64>, Box<dyn Error>> {
        let mut turned = q0.clone();
        turned[c] += 1e-6;
        Ok(((head(&turned)? - head(&q0)?) / 1e-6).normalize())
    };
    // The CMC's residual: its passive moments and the load's, per coordinate.
    let residual =
        |q: &DVector<f64>, force: &Vector3<f64>| -> Result<DVector<f64>, Box<dyn Error>> {
            let load = generalised(&arm, "thumb_proximal", &head(q)?, force, q)?;
            let passive = cmc_passive(&arm, q)?;
            Ok(DVector::from_iterator(
                cmc.len(),
                cmc.iter().map(|&c| passive[c] + load[c]),
            ))
        };
    let mut misses = Vec::new();
    for (label, along, sign, force, angle, sd) in [
        ("flexion", 0, 1.0, 5.2, 0.10, 0.03),
        ("abduction", 1, 1.0, 7.8, 0.20, 0.09),
        ("adduction", 1, -1.0, 10.9, 0.12, 0.05),
        ("extension", 0, -1.0, 8.0, 0.24, 0.06),
    ] {
        let load = moved(cmc[along])? * (sign * force);
        // Newton's method on the three CMC coordinates.
        let mut q = q0.clone();
        for _ in 0..50 {
            let r = residual(&q, &load)?;
            if r.amax() < 1e-9 {
                break;
            }
            let mut jac = DMatrix::zeros(3, 3);
            for (k, &c) in cmc.iter().enumerate() {
                let mut step = q.clone();
                step[c] += 1e-6;
                jac.set_column(k, &((residual(&step, &load)? - &r) / 1e-6));
            }
            let delta = jac.lu().solve(&(-r)).ok_or("singular")?;
            let scale = (0.05 / delta.amax()).min(1.0);
            for (k, &c) in cmc.iter().enumerate() {
                q[c] += delta[k] * scale;
            }
        }
        let kinematics = (skeleton.kinematics(&q0)?, skeleton.kinematics(&q)?);
        let turn = nalgebra::Rotation3::from_matrix_unchecked(
            kinematics.1.rotation(metacarpal)? * kinematics.0.rotation(metacarpal)?.transpose(),
        )
        .angle();
        let by: Vec<String> = cmc
            .iter()
            .map(|&c| {
                format!(
                    "{} {:+.1}°",
                    arm.coordinates[c].name,
                    (q[c] - q0[c]).to_degrees()
                )
            })
            .collect();
        println!(
            "valerio2024 {label}: {force} N at the metacarpal's head turns it {turn:.3} rad ({:+.2} SD of the living thumbs' {angle} ({sd}) rad); {}",
            (turn - angle) / sd,
            by.join(", ")
        );
        if (turn - angle).abs() > sd {
            misses.push(format!("{label} {turn:.3} rad against {angle} ({sd})"));
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("; "));
    Ok(())
}

/// One measured direction: its name, mean and SD (N).
type Cell = (&'static str, f64, f64);

/// valerocuevas2003's Table 3 (full; 7 adults, 5 F and 2 M, 28.6 (6.5) y;
/// right dominant thumb): the thumb tip's largest force in five directions
/// of the distal phalanx's frame, mean and SD (N), in two measured
/// postures (Table 1: CMC flexion and abduction, MCP flexion and
/// abduction, IP; clinical angles between the bones' axes).
const VALERO_TIP: [(&str, [f64; 5], [Cell; 5]); 2] = [
    (
        "key",
        [30.0, 0.0, 17.0, 0.0, 23.0],
        [
            ("dorsal", 11.0, 2.2),
            ("palmar", 51.9, 20.4),
            ("distal", 65.0, 27.9),
            ("medial", 21.3, 7.8),
            ("lateral", 19.5, 4.8),
        ],
    ),
    (
        "opposition",
        [24.0, 19.0, 24.0, 6.0, 51.0],
        [
            ("dorsal", 11.5, 2.7),
            ("palmar", 47.8, 27.2),
            ("distal", 56.0, 34.1),
            ("medial", 20.7, 6.9),
            ("lateral", 36.6, 21.5),
        ],
    ),
];

/// Hand H2h, T-P3 (R41a section 2.3; the lead's decision 2): the thumb
/// tip's largest force in five directions against `valerocuevas2003`'s
/// Table 3 ([`VALERO_TIP`]), each within 1 SD, beside the pinch norms (it
/// replaces none of them). It is the thumb's twin of T-F2, the same lab's
/// protocol for the index.
///
/// The protocol, as the paper gives it: wrist 45° extended, ulnar
/// deviation 0°, forearm neutral, elbow flexed in a trough, the fingers
/// round a fixed dowel (so the index is not in the loop); a thimble with
/// 5 mm beads gives a point contact with no tip torque, the force within
/// about 16° of the plate's normal; best of three 10 s trials. The model:
/// - the thumb's angles taken as the model's coordinates (judgement: the
///   paper's are clinical, between bones' axes, with abduction shared 3:1
///   between CMC and MCP), the CMC's axial rotation at zero (the paper's
///   CMC has two axes), the wrist at 45° of extension;
/// - the point load at the pulp's centre ([`pulp`]; judgement: the beads'
///   places are not given), along each direction exactly (stricter than
///   the paper's 16°, so the model's force is a lower bound of its
///   protocol's): palmar the distal phalanx's volar direction, distal along
///   it, lateral along the IP's axis away from the index, medial and dorsal
///   the opposites;
/// - only the thumb's six coordinates balanced, by the muscles crossing
///   them; the CMC free to deflect under its measured restraint
///   ([`thumb_force_deflected`]); without it, and with it fixed in the
///   posture, printed.
#[test]
fn the_thumb_tips_force_in_five_directions_against_valerocuevas2003() -> TestResult {
    let arm = hand_arm()?;
    let thickness = arm.definition.hand.as_ref().ok_or("no hand")?.handle_pad;
    let coordinates = thumb_coordinates(&arm, 6)?;
    let skeleton = arm.model.skeleton();
    let mut misses = Vec::new();
    for (posture, angles, cells) in VALERO_TIP {
        let q = thumb_posed(
            &arm,
            -45.0,
            [angles[0], angles[1], 0.0, angles[2], angles[3], angles[4]],
        )?;
        let point = |q: &DVector<f64>| -> Result<Vector3<f64>, Box<dyn Error>> {
            Ok(pulp(&arm, "thumb_distal", "thumb_tip", q, thickness)?.0)
        };
        for (label, mean, sd) in cells {
            let direction = |q: &DVector<f64>| -> Result<Vector3<f64>, Box<dyn Error>> {
                let kinematics = skeleton.kinematics(q)?;
                let body = arm.body("thumb_distal").ok_or("no body")?;
                let joint = *kinematics.origin(body.link)?;
                let mark = arm
                    .definition
                    .landmarks
                    .iter()
                    .find(|m| m.name == "thumb_tip")
                    .ok_or("no tip")?;
                let tip = arm.carried(body, &Vector3::from(mark.at), &kinematics)?;
                let along = (tip - joint).normalize();
                let (_, volar) = pad(&arm, "thumb_distal", "thumb_tip", q, thickness)?;
                let mut lateral = along.cross(&volar).normalize();
                let index =
                    *kinematics.origin(arm.body("index_proximal").ok_or("no body")?.link)?;
                if lateral.dot(&(joint - index)) < 0.0 {
                    lateral = -lateral;
                }
                Ok(match label {
                    "palmar" => volar,
                    "dorsal" => -volar,
                    "distal" => along,
                    "lateral" => lateral,
                    _ => -lateral,
                })
            };
            let at = point(&q)?;
            let toward = direction(&q)?;
            let fixed = |restraint: Restraint| -> Result<f64, Box<dyn Error>> {
                Ok(thumb_force(
                    &arm,
                    &q,
                    &coordinates,
                    "thumb_distal",
                    &at,
                    &toward,
                    &[],
                    restraint,
                )?
                .0
                .map_or(0.0, |r| r.load))
            };
            let (off, posed) = (fixed(Restraint::Off)?, fixed(Restraint::Posed)?);
            let free = thumb_force_deflected(
                &arm,
                &q,
                &coordinates,
                "thumb_distal",
                &point,
                &direction,
                &[],
            )?
            .map_or((0.0, 0, q.clone(), Vec::new()), |(f, at, rounds, flags)| {
                (f, rounds, at, flags)
            });
            // Hand H2q: where the CMC deflected to, as its measured angles.
            let cmc = thumb_coordinates(&arm, 3)?;
            let deflected = CmcFrame::of(&arm)?
                .angles([cmc[0], cmc[1], cmc[2]].map(|c| free.2[c].to_degrees()));
            let (_, muscles, rows, goal, upper) = thumb_force(
                &arm,
                &q,
                &coordinates,
                "thumb_distal",
                &at,
                &toward,
                &[],
                Restraint::Off,
            )?;
            println!(
                "T-P3 {posture} {label}: {:.1} N with the CMC free to deflect ({} rounds; the CMC then at flexion {:.1}°, abduction {:.1}°, rotation {:.1}° as measured angles; {}), {:+.2} SD of valerocuevas2003's {mean} ({sd}) N; without the CMC's restraint {off:.1} N, with it in the posture {posed:.1} N; at the measured force, by coordinate: {}",
                free.0,
                free.1,
                deflected[0],
                deflected[1],
                deflected[2],
                flagged_line(&free.3),
                (free.0 - mean) / sd,
                capacities(&arm, &coordinates, &muscles, &rows, &goal, &upper, mean)
            );
            if (free.0 - mean).abs() > sd {
                misses.push(format!(
                    "{posture} {label} {:.1} N against {mean} ({sd})",
                    free.0
                ));
            } else if !free.3.is_empty() {
                // Hand round H2w: within 1 SD, but read outside the
                // measured ranges: a fault pass, counted as a miss.
                misses.push(format!(
                    "{posture} {label} {:.1} N within 1 SD but outside the measured ranges",
                    free.0
                ));
            }
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("; "));
    Ok(())
}

/// The force envelope at the thumb's proximal phalanx in `li2004block`'s
/// protocol, its area (N²) and the largest force each way (flexion,
/// abduction, extension, adduction; N), with the muscles in `blocked` off
/// and the CMC free to deflect ([`thumb_force_deflected`]). The protocol
/// (full, CC BY; 6 men, 26.9 (5.1) y): wrist 20° extended and 0° ulnar
/// deviation, forearm mid-prone, elbow 90°; the IP braced straight (its
/// balance dropped); a ring at the middle of the proximal phalanx, the MCP
/// flexed about 15°; 15 maximal efforts round the plane square to the
/// thumb, flexion–extension parallel to the palm and abduction–adduction
/// square to it. The model: the CMC at its zero and the MCP's abduction
/// at zero (judgement: the paper gives neither); the ring at the midpoint
/// of the MCP's and IP's centres; flexion the way that point moves as the
/// MCP flexes, abduction the way it moves as the CMC abducts, both square
/// to the phalanx; the envelope from 72 directions 5° apart. Hand round
/// H2w: also each direction whose reading is outside the measured ranges
/// ([`outside_measured`]), with its flags.
fn li2004_envelope(arm: &Arm, blocked: &[&str]) -> Result<Envelope, Box<dyn Error>> {
    let q = thumb_posed(arm, -20.0, [0.0, 0.0, 0.0, 15.0, 0.0, 0.0])?;
    let coordinates = thumb_coordinates(arm, 5)?;
    let skeleton = arm.model.skeleton();
    let (proximal, distal) = (
        arm.body("thumb_proximal").ok_or("no body")?.link,
        arm.body("thumb_distal").ok_or("no body")?.link,
    );
    let ring = |q: &DVector<f64>| -> Result<Vector3<f64>, Box<dyn Error>> {
        let kinematics = skeleton.kinematics(q)?;
        Ok((*kinematics.origin(proximal)? + *kinematics.origin(distal)?) / 2.0)
    };
    let frame = |q: &DVector<f64>| -> Result<(Vector3<f64>, Vector3<f64>), Box<dyn Error>> {
        let kinematics = skeleton.kinematics(q)?;
        let along = (*kinematics.origin(distal)? - *kinematics.origin(proximal)?).normalize();
        let at = ring(q)?;
        let moved = |name: &str| -> Result<Vector3<f64>, Box<dyn Error>> {
            let mut turned = q.clone();
            turned[arm.coordinate(name).ok_or("no coordinate")?] += 1e-6;
            let v = (ring(&turned)? - at) / 1e-6;
            Ok((v - along * along.dot(&v)).normalize())
        };
        let flexion = moved("thumb_mcp_flexion")?;
        let abduction = moved("thumb_cmc_abduction")?;
        Ok((
            flexion,
            (abduction - flexion * flexion.dot(&abduction)).normalize(),
        ))
    };
    let steps = 72;
    let mut radii = Vec::with_capacity(steps);
    let mut flagged = Vec::new();
    for k in 0..steps {
        let angle = std::f64::consts::TAU * k as f64 / steps as f64;
        let direction = |q: &DVector<f64>| -> Result<Vector3<f64>, Box<dyn Error>> {
            let (flexion, abduction) = frame(q)?;
            Ok(flexion * angle.cos() + abduction * angle.sin())
        };
        let found = thumb_force_deflected(
            arm,
            &q,
            &coordinates,
            "thumb_proximal",
            &ring,
            &direction,
            blocked,
        )?;
        if let Some((_, _, _, flags)) = &found {
            if !flags.is_empty() {
                flagged.push(format!("{}°: {}", 5 * k, flags.join(", ")));
            }
        }
        radii.push(found.map_or(0.0, |(f, ..)| f));
    }
    let wedge = (std::f64::consts::TAU / steps as f64).sin() / 2.0;
    let area: f64 = (0..steps)
        .map(|k| radii[k] * radii[(k + 1) % steps] * wedge)
        .sum();
    Ok(Envelope {
        area,
        quadrants: [
            radii[0],
            radii[steps / 4],
            radii[steps / 2],
            radii[3 * steps / 4],
        ],
        flagged,
    })
}

/// [`li2004_envelope`]'s answer: the area (N²), the largest force each way
/// (flexion, abduction, extension, adduction; N) and (hand round H2w) the
/// directions read outside the measured ranges, with their flags.
struct Envelope {
    area: f64,
    quadrants: [f64; 4],
    flagged: Vec<String>,
}

impl Envelope {
    /// The flagged directions in one line for a print.
    fn flags(&self) -> String {
        if self.flagged.is_empty() {
            "every direction read within the measured ranges".into()
        } else {
            format!(
                "{} of 72 directions OUTSIDE THE MEASURED RANGES: {}",
                self.flagged.len(),
                self.flagged.join("; ")
            )
        }
    }
}

/// Hand H2h, T-P4 (R41a section 2.3): the thumb's force envelope at its
/// proximal phalanx with the IP braced, `li2004block`'s protocol
/// ([`li2004_envelope`]), against its area before the block, 20,628
/// (7,747) N² (6 men), within 1 SD. It replaces the posture of the
/// thumb-force-at-the-IP report, a judgement, by a measured protocol.
#[test]
fn the_thumbs_force_envelope_at_its_proximal_phalanx_against_li2004() -> TestResult {
    let arm = hand_arm()?;
    let envelope = li2004_envelope(&arm, &[])?;
    let (area, quadrants) = (envelope.area, envelope.quadrants);
    println!(
        "T-P4: the envelope's area {area:.0} N² ({:+.2} SD of li2004block's 20,628 (7,747) N²); flexion {:.1}, abduction {:.1}, extension {:.1}, adduction {:.1} N; {}",
        (area - 20_628.0) / 7_747.0,
        quadrants[0],
        quadrants[1],
        quadrants[2],
        quadrants[3],
        envelope.flags()
    );
    // Hand round H2w: an area read outside the measured ranges would be a
    // fault pass.
    assert!(
        ((area - 20_628.0) / 7_747.0).abs() <= 1.0 && envelope.flagged.is_empty(),
        "the envelope's area {area:.0} N²; {}",
        envelope.flags()
    );
    Ok(())
}

/// Hand H2h, T-P5 (R41a section 2.3): `li2004block`'s lower median nerve
/// block (at the carpal tunnel: abductor pollicis brevis, opponens
/// pollicis and the superficial head of flexor pollicis brevis) in the
/// T-P4 protocol. After it the envelope's area was 10,700 (4,474) N², 51.9
/// per cent of before, the force 27.9 per cent less on average (33.5
/// flexion, 41.2 abduction, 17.3 adduction, 21.2 extension). The model
/// with those three off: the area within 1 SD of 10,700 (4,474) N²; the
/// share kept and each direction's fall printed against the paper's.
#[test]
fn the_median_block_takes_its_measured_share_of_the_thumbs_force() -> TestResult {
    let arm = hand_arm()?;
    let whole = li2004_envelope(&arm, &[])?;
    let block = li2004_envelope(
        &arm,
        &[
            "abductor_pollicis_brevis",
            "opponens_pollicis",
            "flexor_pollicis_brevis_superficial",
        ],
    )?;
    let (before, intact) = (whole.area, whole.quadrants);
    let (after, blocked) = (block.area, block.quadrants);
    let fall = |k: usize| {
        if intact[k] > 0.0 {
            100.0 * (1.0 - blocked[k] / intact[k])
        } else {
            f64::NAN
        }
    };
    println!(
        "T-P5: after the median block the envelope's area {after:.0} N² ({:+.2} SD of li2004block's 10,700 (4,474) N²), {:.1} per cent of before (li2004block 51.9); the force falls {:.1} (flexion; li2004block 33.5), {:.1} (abduction; 41.2), {:.1} (extension; 21.2), {:.1} per cent (adduction; 17.3); after the block {}",
        (after - 10_700.0) / 4_474.0,
        if before > 0.0 { 100.0 * after / before } else { f64::NAN },
        fall(0),
        fall(1),
        fall(2),
        fall(3),
        block.flags()
    );
    // Hand round H2w: an area read outside the measured ranges would be a
    // fault pass.
    assert!(
        ((after - 10_700.0) / 4_474.0).abs() <= 1.0 && block.flagged.is_empty(),
        "the blocked envelope's area {after:.0} N²; {}",
        block.flags()
    );
    Ok(())
}

/// A pinch's contact in a pose: the thumb's pad point, the push into the
/// fingers (the thumb is pushed back along its opposite), and each finger
/// touched: its body, the point on it and its share of the load (hand
/// H2p: the three-jaw chuck shares the load between the index and the
/// middle finger; the shares sum to one).
struct Contact {
    thumb: Vector3<f64>,
    into: Vector3<f64>,
    fingers: Vec<(&'static str, Vector3<f64>, f64)>,
}

impl Contact {
    /// One finger taking the whole load (the tip and key pinches).
    fn one(thumb: Vector3<f64>, body: &'static str, at: Vector3<f64>, into: Vector3<f64>) -> Self {
        Self {
            thumb,
            into,
            fingers: vec![(body, at, 1.0)],
        }
    }

    /// The fingers whose coordinates the pinch balances, in order (a
    /// finger's bodies are named `{finger}_proximal`, `_middle`, `_distal`).
    fn digits(&self) -> Vec<&'static str> {
        let mut out: Vec<&'static str> = Vec::new();
        for (body, _, _) in &self.fingers {
            let digit = body.split('_').next().unwrap_or(body);
            if !out.contains(&digit) {
                out.push(digit);
            }
        }
        out
    }

    /// The coordinates the pinch balances: the thumb's six ([`THUMB`]),
    /// then each touched finger's four ([`finger_joints`]).
    fn coordinates(&self) -> Vec<String> {
        THUMB
            .iter()
            .map(|n| (*n).to_string())
            .chain(self.digits().into_iter().flat_map(finger_joints))
            .collect()
    }

    /// The load's generalised force per newton of pinch: the thumb pushed
    /// back, each finger pushed in by its share.
    fn load(&self, arm: &Arm, q: &DVector<f64>) -> Result<DVector<f64>, Box<dyn Error>> {
        let mut out = generalised(arm, "thumb_distal", &self.thumb, &(-self.into), q)?;
        for (body, at, share) in &self.fingers {
            out += generalised(arm, body, at, &(self.into * *share), q)?;
        }
        Ok(out)
    }
}

/// A finger's four coordinates, named as the hand names them.
fn finger_joints(finger: &str) -> Vec<String> {
    ["mcp_flexion", "mcp_deviation", "pip_flexion", "dip_flexion"]
        .iter()
        .map(|joint| format!("{finger}_{joint}"))
        .collect()
}

/// A pinch whose contact and target follow the pose.
type Of<'a, T> = dyn Fn(&DVector<f64>) -> Result<T, Box<dyn Error>> + 'a;

/// Hand H2h, decision 1: the pinch with the CMC's passive restraint free
/// ([`Restraint::Free`]): the largest pinch in the pose, the CMC moved to
/// where its laws carry the passive moments found ([`deflected`]), the
/// thumb's MCP and IP and each touched finger's coordinates moved by least
/// change until the pads meet again ([`pads_to`]), and again, until the
/// CMC moves less than 0.05°. Returns the pinch, the pose, the muscles'
/// forces, the CMC's passive moments, the rounds taken and (hand round
/// H2w) the pose's flags ([`outside_measured`]). Hand H2o: the
/// pads meet again by the least change in `spread`, the posture's spreads
/// of those coordinates ([`PinchPosture::weights`]).
#[allow(clippy::type_complexity)]
fn deflected_pinch(
    arm: &Arm,
    start: &DVector<f64>,
    contact: &Of<'_, Contact>,
    on: &Of<'_, Target>,
    thickness: f64,
    spread: &[f64],
) -> Result<
    (
        f64,
        DVector<f64>,
        Vec<(String, f64)>,
        Vec<(usize, f64)>,
        usize,
        Vec<String>,
    ),
    Box<dyn Error>,
> {
    let index = |n: &str| arm.coordinate(n).ok_or("no coordinate");
    // The thumb's MCP and IP, then each touched finger's coordinates.
    let moving: Vec<usize> = contact(start)?.coordinates()[3..]
        .iter()
        .map(|n| index(n))
        .collect::<Result<_, _>>()?;
    if moving.len() != spread.len() {
        return Err("one spread per moving coordinate".into());
    }
    let cmc: Vec<usize> = THUMB[..3]
        .iter()
        .map(|n| index(n))
        .collect::<Result<_, _>>()?;
    let mut q = start.clone();
    let mut last = None;
    for round in 1..=30 {
        let (force, pattern, passive) =
            largest_pinch(arm, &q, &contact(&q)?, &[], Restraint::Free)?;
        let moved = deflected(arm, &q, &passive)?;
        let change = cmc
            .iter()
            .map(|&c| (moved[c] - q[c]).to_degrees().abs())
            .fold(0.0, f64::max);
        let muscles: Vec<String> = pattern.iter().map(|(m, _)| m.clone()).collect();
        let flags = outside_measured(arm, &q, &muscles)?;
        last = Some((force, q.clone(), pattern, passive, round, flags));
        if change < 0.05 {
            break;
        }
        q = pads_to(arm, &moved, &moving, on, thickness, spread)?;
    }
    last.ok_or_else(|| "no round".into())
}

/// Hand H2o: `goislard2014`'s maximal thumb–index pulp pinch, the one
/// whole-hand study found with the thumb's CMC in Cooney's frame
/// (Goislard de Monsabert et al. 2014; read in full as chapter 3 of the
/// first author's thesis, Table 3.1, p. 86: 10 right-handed men, 25.5 (3.2)
/// y; Vicon, the trapezium's frame from the third metacarpal by
/// cooney1981's fixed rotation, Euler flexion, abduction, pronation; an
/// instrumented object whose two jaws are 5.5 cm apart, seized and raised
/// at a comfortable height and squeezed as hard as possible for 6 s, the
/// best of three, 66 N per digit). Mean (SD), degrees:
/// CMC flexion 8.8 (7.6), abduction -6.2 (8.3); MCP flexion 4.8 (7.3), MCP
/// abduction 13.5 (12.1); IP 22.4 (23.2); index MCP 58.4 (7.5), MCP
/// abduction -7.9 (8.3), PIP 4.4 (12.1), DIP 24.9 (10.2). The CMC's
/// pronation was not reported (their model has none), so it is
/// cooney1981's tip pinch's, 18.7 (9)° (judged: other subjects). Signs:
/// flexion and abduction positive, as the model's (their net MCP abduction
/// moment in the pinch, +1.70 N·m, has the sign the model's pinch asks).
/// Where on the pads they pressed was not measured.
const GOISLARD_PULP: PinchPosture = PinchPosture {
    cmc: [8.8, -6.2, 18.7],
    thumb: [4.8, 13.5, 22.4],
    fingers: &[("index", [58.4, -7.9, 4.4, 24.9])],
    spread: Some(&[7.6, 8.3, 9.0, 7.3, 12.1, 23.2, 7.5, 8.3, 12.1, 10.2]),
    source: "goislard2014's maximal pulp pinch, 10 men",
};

/// The gap between `goislard2014`'s jaws, metres (5.5 cm, chosen there as
/// the width of the greatest pinch, after Vigouroux et al. 2011).
const GOISLARD_JAWS: f64 = 0.055;

/// Hand H2p: the three-jaw chuck (Massy-Westropp's "3-point" pinch: the
/// thumb's pulp against the index's and the middle finger's together),
/// posed from measurements. No study measured every joint of this pinch
/// (hand H2p's search; data request), so the posture is gathered joint by
/// joint, each from the nearest measurement found, mean (SD), degrees:
/// - thumb MCP flexion 5.0 (19.2): `gryson2023`'s maximal palmar pinch on
///   a pinch dynamometer (goniometer during the press; 141 men and 159
///   women, 18–40 y; dominant hand men 10 (19), women 0 (18)), the sexes
///   weighted equally ([`pooled`]). Its registry names the palmar position
///   "tripod", so this is the like-for-like pinch, maximal, on a gauge;
/// - thumb IP −12 (7): `curran2019`'s tripod pick-up of a small ball (5
///   men and 5 women, 28 y, motion capture; Table 6, at the task's
///   achievement; submaximal, no gauge);
/// - thumb CMC 28.0 (13), −18.2 (10), 18.7 (9): `cooney1981`'s tip pinch,
///   in the model's (Cooney's) frame (9 men and 10 women; judged: a tip
///   pinch, not a chuck). `curran2019`'s tripod CMC, flexion 36 (5) and
///   abduction 9 (5), is in its own frame (the metacarpal on the hand), so
///   it is a cross-check only;
/// - thumb MCP abduction 13.5 (12.1): `goislard2014`'s maximal pulp pinch
///   (10 men; judged: the nearest maximal pinch that measured it);
/// - index MCP 48.4 (7.6), PIP 48.5 (12.6), DIP 40.7 (11.1):
///   `shimawaki2020`'s light tip pinch of a 10 mm cylinder (10 men, CT; SE
///   × √10); MCP deviation 0 (judged; SD goislard2014's 8.3);
/// - middle finger: the index's (judged: no chuck study measured it).
///
/// The SDs weigh the least change that meets the pads ([`pads_to`]); they
/// come from different studies, so they are weights, not one sample's
/// spread.
const CHUCK: PinchPosture = PinchPosture {
    cmc: COONEY_TIP,
    thumb: [5.0, 13.5, -12.0],
    fingers: &[
        ("index", [48.4, 0.0, 48.5, 40.7]),
        ("middle", [48.4, 0.0, 48.5, 40.7]),
    ],
    spread: Some(&[
        13.0, 10.0, 9.0, 19.2, 12.1, 7.0, 7.6, 8.3, 12.6, 11.1, 7.6, 8.3, 12.6, 11.1,
    ]),
    source: "the three-jaw chuck: the thumb MCP at gryson2023's maximal palmar pinch (141 M, 159 F), its IP at curran2019's tripod (5 M, 5 F), its CMC at cooney1981's tip pinch, its MCP abduction at goislard2014's pulp pinch; the index and middle at shimawaki2020's 10 mm tip pinch",
};

/// Hand H2p: how the chuck's digits meet. The jaws' gap is 10 mm, the
/// cylinder `shimawaki2020`'s finger angles were measured on (judged:
/// massywestropp2023 does not print its gauge's gap; data request). The
/// middle finger takes half the load: `baudbovy2001` (abstract) found the
/// thumb's force in a tripod grasp aimed midway between the index and the
/// middle finger, their forces mirror-symmetric about it.
const CHUCK_GRIP: Grip = Grip::Chuck {
    gap: 0.010,
    middle: 0.5,
};

/// The pinches the norms are compared with, posed as measured: the norm's
/// name, the posture, how the digits meet ([`Grip`]) and the norms
/// (massywestropp2023, 18–25 y, men and women, kg). Shared by the test and
/// the collapse analysis's export.
type MeasuredPinch = (&'static str, PinchPosture, Grip, (f64, f64), (f64, f64));

/// The three pinches, each a [`MeasuredPinch`].
fn measured_pinches() -> [MeasuredPinch; 3] {
    [
        // Massy-Westropp's "2-point (pincer or pulp)" pinch: the thumb's
        // pulp against the index's (hand H2o: the one whole-hand posture).
        (
            "tip",
            GOISLARD_PULP,
            Grip::Pulps { gap: GOISLARD_JAWS },
            (6.8, 2.1),
            (4.8, 1.7),
        ),
        // Massy-Westropp's "3-point (3 jaw chuck and palmar)" pinch: the
        // thumb against the index and the middle finger together (hand
        // H2p: like for like; before, the thumb against the index alone).
        ("palmar", CHUCK, CHUCK_GRIP, (8.5, 2.3), (6.5, 1.8)),
        (
            "key",
            PinchPosture {
                cmc: COONEY_LATERAL,
                thumb: [17.0, 0.0, 23.0],
                fingers: &[("index", [20.0, 0.0, 35.0, 20.0])],
                spread: None,
                source: "the index at chao1989's key pinch, the thumb's MCP and IP at valerocuevas2003's, its CMC at cooney1981's lateral pinch",
            },
            Grip::Key,
            (9.8, 2.2),
            (7.1, 1.6),
        ),
    ]
}

/// T-P1 and T-P2 (R22c; massywestropp2023, full, 520 adults; 18–25 y: tip
/// pinch men 6.8 (2.1), women 4.8 (1.7) kg; palmar pinch men 8.5 (2.3),
/// women 6.5 (1.8) kg; key pinch men 9.8 (2.2), women 7.1 (1.6) kg), each
/// within 1 SD of the two sexes' pooled norm (the default is the mean of the
/// measured distribution; the sexes are kept for personalisation). The
/// pinch gauge's paper gives no digit posture, so the postures are measured
/// ones from other studies (hand H2c; [`measured_pinches`]), and the thumb
/// and index meet by least change from them ([`posed_pinch`]):
/// - tip pinch, Massy-Westropp's "2-point (pincer or pulp)" pinch (hand
///   H2o): both digits at `goislard2014`'s maximal pulp pinch, one study's
///   posture with its CMC in Cooney's frame ([`GOISLARD_PULP`]), the pulps
///   on two flat jaws 5.5 cm apart as there ([`pulps_across`]), the pads
///   meeting them by the least change in that study's SDs. It differs from
///   the norms' protocol: 10 men against 250 men and 270 women; an object
///   raised freely with 5.5 cm jaws against a seated gauge test (the ASHT
///   position) whose jaws' gap is not printed; the best of three trials
///   against one. Before (hand H2h): the index and the thumb's MCP and IP
///   at nataraj2015's intercepts, the CMC at cooney1981's;
/// - palmar pinch, Massy-Westropp's "3-point (3 jaw chuck and palmar)"
///   pinch (hand H2p, like for like): the thumb's pulp on one jaw and the
///   index's and the middle finger's pulps side by side on the other, 10 mm
///   across, the middle finger taking half the load ([`CHUCK`],
///   [`CHUCK_GRIP`], [`chuck_across`]); the fourteen coordinates of the
///   three digits meet the jaws by the least change in the gathered SDs.
///   It differs from the norms' protocol in that the posture is gathered
///   from five studies (only the thumb MCP's, `gryson2023`'s, is a maximal
///   palmar pinch on a gauge, and in both sexes), and the gauge's gap is not
///   printed. Before (hands H2c to H2o): the thumb against the index alone,
///   not like for like (hand H2o), the index at chao1989's pulp pinch and the
///   thumb's MCP and IP at nataraj2015's fitted intercepts;
/// - key pinch: the index at chao1989's key pinch (20°, 35°, 20°), the
///   thumb at valerocuevas2003's key pinch (MCP 17°, abduction 0°, IP 23°),
///   its pad on the radial side of the index's middle phalanx, 8 mm out
///   from the bone's line (judgement), as that paper defines the key pinch.
///
/// Hand H2g: the contact is like for like with a gauge's flat jaws. Each
/// pulp is a ball ([`pulp`]); the force runs square to the jaws (tip and
/// palmar) or to the index's side (key), and the posture must put the
/// contact on the thumb pulp's volar half and on each finger pulp's.
///
/// Hand H2h: the CMC's measured passive restraint is in the LP
/// ([`Restraint`]). The test is on the model with it free to deflect
/// ([`deflected_pinch`]); the pinch without it (the LP of hand H2g) and with
/// it fixed at its moment in the posture are printed, with the deflection
/// against `kalshoven2024`'s ranges at 1 N·m and cooney1981's spread of
/// postures (13, 10, 9°), and each thumb coordinate's capacity against what
/// the norm's force asks ([`capacities`]).
#[test]
fn the_thumbs_pinches_against_the_norms() -> TestResult {
    let arm = hand_arm()?;
    let thickness = arm.definition.hand.as_ref().ok_or("no hand")?.handle_pad;
    let kg = 9.80665;
    let report_pose = |q: &DVector<f64>, moved: &[(String, f64)]| -> String {
        moved
            .iter()
            .map(|(n, by)| {
                let c = arm.coordinate(n).unwrap_or(0);
                format!("{n} {:.1}° (moved {by:+.1}°)", q[c].to_degrees())
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let pattern_of = |pattern: &[(String, f64)]| -> String {
        pattern
            .iter()
            .filter(|(_, f)| *f > 0.5)
            .map(|(m, f)| format!("{m} {f:.0} N"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let cmc: Vec<usize> = THUMB[..3]
        .iter()
        .map(|n| arm.coordinate(n).ok_or("no coordinate"))
        .collect::<Result<_, _>>()?;
    let mut misses = Vec::new();
    let laws = cmc_laws(&arm)?;
    let frame = CmcFrame::of(&arm)?;
    for (name, posture, grip, men, women) in measured_pinches() {
        let target = |q: &DVector<f64>| grip_target(&arm, grip, q, thickness);
        let touching = |q: &DVector<f64>| grip_contact(&arm, grip, q, thickness);
        let (on, contact): (&Of<'_, Target>, &Of<'_, Contact>) = (&target, &touching);
        println!("{name} pinch ({grip:?}):");
        let (q, moved) = posed_pinch(&arm, &posture, thickness, on)?;
        // Hand H2q: where the CMC ends, as the measured angles.
        let met = frame.angles([cmc[0], cmc[1], cmc[2]].map(|c| q[c].to_degrees()));
        println!(
            "{name} pinch: the CMC ends at flexion {:.1}°, abduction {:.1}°, rotation {:.1}° as measured angles (the posture's {:?}°; kalshoven2024's range at 1 N·m: flexion 35.47°, extension 32.45°, abduction 28.74°, adduction 43.16°)",
            met[0], met[1], met[2], posture.cmc
        );
        if let Some(spread) = posture.spread {
            let in_sd: Vec<String> = moved
                .iter()
                .zip(spread)
                .map(|((n, by), s)| format!("{n} {:+.2}", by / s))
                .collect();
            println!(
                "{name} pinch: moved from the measured posture in its SDs: {}",
                in_sd.join(", ")
            );
        }
        let apart = pad_gap(&arm, &q, on, thickness)?.norm();
        let thumb_side = facing_miss(&arm, &q, on, thickness)?;
        // Each finger pulp's contact angle from its volar pole (the key
        // pinch presses the index's side, so none).
        let mut finger_sides = Vec::new();
        if !matches!(grip, Grip::Key) {
            for finger in posture.fingers.iter().map(|(f, _)| *f) {
                let (distal, tip) = (format!("{finger}_distal"), format!("{finger}_tip"));
                let centre = pulp(&arm, &distal, &tip, &q, thickness)?;
                finger_sides.push((finger, centre.1.angle(&on(&q)?.1).to_degrees()));
            }
        }
        let sides = finger_sides
            .iter()
            .map(|(f, a)| format!("{a:.0}° from the {f}'s"))
            .collect::<Vec<_>>()
            .join(" and ");
        println!(
            "{name} pinch posture: {}; pulps {:.2} mm from meeting (each other or their jaws), the contact {thumb_side:.0}° from the thumb pulp's volar pole{}{sides}",
            report_pose(&q, &moved),
            apart * 1e3,
            if sides.is_empty() { "" } else { " and " }
        );
        if apart > 1e-3 || thumb_side > 90.0 || finger_sides.iter().any(|(_, a)| *a > 90.0) {
            misses.push(format!(
                "the {name} pinch's pulps stay {:.1} mm apart, the contact {thumb_side:.0}° from the thumb's volar pole{}{sides}",
                apart * 1e3,
                if sides.is_empty() { "" } else { " and " }
            ));
        }
        let touch = contact(&q)?;
        let (mean, sd) = pooled(men, women);
        // Hand H2d: in the nearest posture a tendon may lie inside a pulley
        // (the posture is at the ends of the CMC's ranges); that is reported
        // as a miss, not an error.
        let off = match largest_pinch(&arm, &q, &touch, &[], Restraint::Off) {
            Ok(found) => found,
            Err(error) => {
                println!("{name} pinch: no force computed in that posture ({error})");
                misses.push(format!("the {name} pinch cannot be computed ({error})"));
                continue;
            }
        };
        let posed = largest_pinch(&arm, &q, &touch, &[], Restraint::Posed)
            .map(|found| found.0)
            .unwrap_or(f64::NAN);
        println!(
            "{name} pinch without the CMC's restraint (hand H2g's LP) {:.1} N = {:.2} kg; with its moment in the posture {:.1} N = {:.2} kg; {}",
            off.0,
            off.0 / kg,
            posed,
            posed / kg,
            pattern_of(&off.1)
        );
        // Hand H2g, a diagnosis: the muscles at their ceiling, and the
        // pinch's own moment per newton at each thumb coordinate.
        println!("{name} pinch limits: {}", limits(&arm, &q, &off.1)?);
        let on_thumb = generalised(&arm, "thumb_distal", &touch.thumb, &(-touch.into), &q)?;
        println!(
            "{name} pinch's moment on the thumb per newton (mm, + the coordinate's way): {}",
            THUMB
                .iter()
                .map(|n| arm
                    .coordinate(n)
                    .map(|c| format!("{n} {:+.1}", on_thumb[c] * 1e3))
                    .unwrap_or_default())
                .collect::<Vec<_>>()
                .join(", ")
        );
        // Hand H2h, decision 2: each thumb coordinate's capacity against
        // what the norm's force asks.
        println!(
            "{name} pinch at the norm's {:.1} N, by coordinate: {}",
            mean * kg,
            pinch_capacities(&arm, &q, &touch, mean * kg)?
        );
        // A diagnosis: the pinch with one coordinate at a time held (not
        // balanced by the muscles), to show which binds; hand H2f: with the
        // CMC's axial rotation held, which binds next.
        let mut binding = Vec::new();
        let mut next = Vec::new();
        for held_one in touch.coordinates() {
            let held_one = held_one.as_str();
            if let Ok((held, _, _)) = largest_pinch(&arm, &q, &touch, &[held_one], Restraint::Off) {
                binding.push(format!("{held_one} {held:.1}"));
            }
            if held_one != "thumb_cmc_rotation" {
                if let Ok((held, _, _)) = largest_pinch(
                    &arm,
                    &q,
                    &touch,
                    &["thumb_cmc_rotation", held_one],
                    Restraint::Off,
                ) {
                    next.push(format!("{held_one} {held:.1}"));
                }
            }
        }
        println!(
            "{name} pinch with one coordinate held (a diagnosis), N: {}",
            binding.join(", ")
        );
        println!(
            "{name} pinch with the CMC rotation and one more held (a diagnosis), N: {}",
            next.join(", ")
        );
        // Hand H2h, decision 1: the CMC free to deflect under the pinch.
        let weights = posture.weights()?;
        let (force, at, pattern, passive, rounds, flags) =
            match deflected_pinch(&arm, &q, contact, on, thickness, &weights[3..]) {
                Ok(found) => found,
                Err(error) => {
                    misses.push(format!(
                        "the {name} pinch with the CMC free cannot be computed ({error})"
                    ));
                    continue;
                }
            };
        // Hand H2q: each law's argument (the measured flexion and abduction
        // angles, the rotation coordinate) at the deflected pose and at the
        // posture.
        let deflection: Vec<String> = cmc
            .iter()
            .zip(["flexion", "abduction", "rotation"])
            .zip([13.0, 10.0, 9.0])
            .map(|((&c, label), spread)| {
                let moment = passive.iter().find(|(k, _)| *k == c).map_or(0.0, |(_, m)| *m);
                let Some(law) = laws.iter().find(|law| law.coordinate == c) else {
                    return format!("{label}: no law");
                };
                let [low, high] = law.range;
                let rest = law_inverse(&law.definition.law, 0.0);
                let (now, before) = (law.argument(&arm, &at).0, law.argument(&arm, &q).0);
                format!(
                    "{label} {:+.1}° from the posture ({:+.2} of cooney1981's {spread}° SD), {:+.1}° from the joint's rest (kalshoven2024's range at 1 N·m {:.1} to {:.1}°), carrying {moment:+.3} N·m",
                    (now - before).to_degrees(),
                    (now - before).to_degrees() / spread,
                    (now - rest).to_degrees(),
                    low.to_degrees(),
                    high.to_degrees()
                )
            })
            .collect();
        let met = pad_gap(&arm, &at, on, thickness)?.norm();
        let facing = facing_miss(&arm, &at, on, thickness)?;
        println!(
            "{name} pinch with the CMC free to deflect ({rounds} rounds; {}): {force:.1} N = {:.2} kg ({:+.2} SD of the pooled {mean:.2} ({sd:.2}) kg; massywestropp2023, 18-25 y: men {} ({}), women {} ({}) kg); the CMC deflects {}; the pulps {:.2} mm from meeting, the contact {facing:.0}° from the thumb pulp's volar pole; {}",
            flagged_line(&flags),
            force / kg,
            (force / kg - mean) / sd,
            men.0,
            men.1,
            women.0,
            women.1,
            deflection.join("; "),
            met * 1e3,
            pattern_of(&pattern)
        );
        println!(
            "{name} pinch's push on each finger: {}",
            contact(&at)?
                .fingers
                .iter()
                .map(|(body, _, share)| format!("{body} {:.1} N ({share:.2})", force * share))
                .collect::<Vec<_>>()
                .join(", ")
        );
        if met > 1e-3 || facing > 90.0 {
            misses.push(format!(
                "with the CMC deflected the {name} pinch's pulps stay {:.1} mm apart, the contact {facing:.0}° from the thumb pulp's volar pole",
                met * 1e3
            ));
        }
        if (force / kg - mean).abs() > sd {
            misses.push(format!(
                "{name} pinch {:.2} kg against {mean:.2} ({sd:.2})",
                force / kg
            ));
        } else if !flags.is_empty() {
            // Hand round H2w: within 1 SD, but read outside the measured
            // ranges: a fault pass, counted as a miss.
            misses.push(format!(
                "{name} pinch {:.2} kg within 1 SD but outside the measured ranges",
                force / kg
            ));
        }
    }
    assert!(misses.is_empty(), "{}", misses.join("; "));
    Ok(())
}

/// The grip law with the contacts on the phalanges (hand H2b): each contact
/// takes an equal share of the whole hand's measured stiffness (27 N/mm,
/// dong2013), so that together they keep it; the margin is the friction μ
/// 0.45 at every contact and the palm's reaction over the load; and the
/// contacts' pull is the derivative of their energy (a conservative
/// element). The squeeze the law asks for the curl's 8.5 kg held still in
/// its worst orientation (S 1.67) is within the grip the fingers can hold.
#[test]
fn the_grip_law_shares_its_squeeze_among_the_phalanx_contacts() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    let q = at_wrist(&arm, &base, 0.0)?;
    let contacts = HandleContacts::new(&arm, &handle, &q, REACH)?;
    let count = contacts.bodies().len();
    println!(
        "{count} contacts ({}), {:.2} N/mm each",
        contacts.bodies().join(", "),
        contacts.stiffness_each() * 1e-3
    );
    assert!((contacts.stiffness_each() * count as f64 - handle.stiffness).abs() < 1e-6);
    // Pressed in: every finger joint 2° further closed.
    let mut pressed = q.clone();
    for finger in FINGERS {
        for joint in ["mcp_flexion", "pip_flexion", "dip_flexion"] {
            pressed[arm.coordinate(&format!("{finger}_{joint}")).ok_or("no")?] +=
                2.0_f64.to_radians();
        }
    }
    let skeleton = arm.model.skeleton();
    let energy_at = |q: &DVector<f64>| -> Result<f64, Box<dyn Error>> {
        let kinematics = skeleton.kinematics(q)?;
        let state = SkeletonState {
            skeleton,
            q,
            kinematics: &kinematics,
            motion: None,
        };
        let mut forces = vec![nalgebra::Vector6::zeros(); skeleton.link_count()];
        Ok(contacts.apply(&state, &mut forces)?.energy)
    };
    let kinematics = skeleton.kinematics(&pressed)?;
    let state = SkeletonState {
        skeleton,
        q: &pressed,
        kinematics: &kinematics,
        motion: None,
    };
    let normals = contacts.normal_forces(&state)?;
    let elements: Vec<std::sync::Arc<dyn ForceElement>> =
        vec![std::sync::Arc::new(contacts.clone())];
    let (on_links, _) = element_forces(&elements, &state)?;
    let generalized = skeleton.generalized_force(&pressed, &on_links)?;
    let c = arm.coordinate("index_mcp_flexion").ok_or("no")?;
    let h = 1e-7;
    let (mut up, mut down) = (pressed.clone(), pressed.clone());
    up[c] += h;
    down[c] -= h;
    let slope = (energy_at(&up)? - energy_at(&down)?) / (2.0 * h);
    println!(
        "pressed 2°: normal forces {} N; at the index MCP {:.4} N m against the energy's slope {:.4}",
        normals.iter().map(|f| format!("{f:.1}")).collect::<Vec<_>>().join(", "),
        generalized[c],
        -slope
    );
    assert!(normals.iter().sum::<f64>() > 0.0);
    assert!((generalized[c] + slope).abs() < 1e-4 * slope.abs().max(1e-3));
    // The law's squeeze for 8.5 kg, still, in the worst orientation: the
    // load across the squeeze, S W / (2 μ) (the load along it needs less).
    let weight = 8.5 * 9.80665;
    let needed = 1.67 * contacts.needed_squeeze(weight, 0.0);
    let margin = contacts.contact_margin(&[needed], weight, 0.0);
    let (grip, _, _) = largest_grip(&arm, &handle, &q, &[], true, true)?;
    println!(
        "8.5 kg: the law asks {needed:.0} N of the fingers' contacts (margin {margin:.2}); they can hold {grip:.0} N with the wrist straight"
    );
    assert!((margin - 1.67).abs() < 1e-9);
    assert!(grip > needed, "the fingers cannot hold the curl's squeeze");
    Ok(())
}

/// Hand H2e: the contacts' friction (`HandleContacts::with_friction`). With
/// the pads stuck in a pressed pose, the friction adds nothing there; moved
/// sideways (the index's knuckle deviated 1°), the stuck pads pull the
/// finger back, and the restoring moment is at most what μ 0.45 times the
/// pads' normal forces can give on their levers.
#[test]
fn the_stuck_pads_resist_sliding_within_their_friction() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    let q = at_wrist(&arm, &base, 0.0)?;
    let plain = HandleContacts::new(&arm, &handle, &q, REACH)?;
    let mut pressed = q.clone();
    for joint in ["mcp_flexion", "pip_flexion", "dip_flexion"] {
        pressed[arm.coordinate(&format!("index_{joint}")).ok_or("no")?] += 2.0_f64.to_radians();
    }
    let stuck = plain.clone().with_friction(&arm, &pressed)?;
    assert!(stuck.has_friction() && !plain.has_friction());
    let skeleton = arm.model.skeleton();
    let deviation = arm.coordinate("index_mcp_deviation").ok_or("no")?;
    let moment = |contacts: &HandleContacts, q: &DVector<f64>| -> Result<f64, Box<dyn Error>> {
        let kinematics = skeleton.kinematics(q)?;
        let state = SkeletonState {
            skeleton,
            q,
            kinematics: &kinematics,
            motion: None,
        };
        let elements: Vec<std::sync::Arc<dyn ForceElement>> =
            vec![std::sync::Arc::new(contacts.clone())];
        let (on_links, _) = element_forces(&elements, &state)?;
        Ok(skeleton.generalized_force(q, &on_links)?[deviation])
    };
    let at_rest = (moment(&stuck, &pressed)?, moment(&plain, &pressed)?);
    let mut moved = pressed.clone();
    moved[deviation] += 1.0_f64.to_radians();
    let after = (moment(&stuck, &moved)?, moment(&plain, &moved)?);
    let kinematics = skeleton.kinematics(&moved)?;
    let state = SkeletonState {
        skeleton,
        q: &moved,
        kinematics: &kinematics,
        motion: None,
    };
    let normal: f64 = plain.normal_forces(&state)?.iter().sum();
    println!(
        "index deviation moment, stuck pads against normal only: {:.4} / {:.4} N m in the stuck pose, {:.4} / {:.4} N m deviated 1° (the index's pads press {normal:.1} N)",
        at_rest.0, at_rest.1, after.0, after.1
    );
    assert!(
        (at_rest.0 - at_rest.1).abs() < 1e-9,
        "friction in the pose the pads stuck in"
    );
    let friction_part = after.0 - after.1;
    assert!(
        friction_part < 0.0,
        "the stuck pads do not pull the finger back"
    );
    // Each pad lies within the finger's length (0.1 m) of the knuckle.
    assert!(friction_part.abs() <= 0.45 * normal * 0.1 + 1e-9);
    Ok(())
}

/// Hand H2f: the grip law's steering presses each finger with its measured
/// share of the squeeze (`kong2005grip`, 24 adults, maximal grip on 45 and
/// 50 mm cylinders, interpolated to the 48 mm handle; the lead's decision),
/// not every contact equally far: closed on the handle for the 8.5 kg
/// curl's 155 N, each finger's summed normal force is its share within half
/// a percentage point and the contacts push 155 N within 2 per cent (the
/// steering is exact at squeezes 10 N apart and interpolated between).
/// Reported: how each finger's force falls on its phalanges, against the
/// same table's phalanges pooled over the fingers (48 mm, derived: distal
/// 55, middle 25, proximal 20 per cent of the phalanges').
#[test]
fn the_steering_presses_each_finger_in_its_measured_share() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    let q = at_wrist(&arm, &base, 0.0)?;
    let contacts = HandleContacts::new(&arm, &handle, &q, REACH)?;
    let shares = contact_shares(&arm, &contacts)?;
    assert!((shares.iter().sum::<f64>() - 1.0).abs() < 1e-9);
    let grip = FingerGrip::new(&arm, &contacts, &q)?;
    let squeeze = 155.0;
    let closed = grip.closed(&q, squeeze);
    let skeleton = arm.model.skeleton();
    let kinematics = skeleton.kinematics(&closed)?;
    let state = SkeletonState {
        skeleton,
        q: &closed,
        kinematics: &kinematics,
        motion: None,
    };
    let normals = contacts.normal_forces(&state)?;
    let total: f64 = normals.iter().sum();
    println!("closed for {squeeze:.0} N: the contacts push {total:.1} N");
    let mut misses = Vec::new();
    for finger in FINGERS {
        let (mut wanted, mut held) = (0.0, 0.0);
        let mut by_phalanx = Vec::new();
        for ((body, share), normal) in contacts.bodies().iter().zip(&shares).zip(&normals) {
            if body.starts_with(finger) {
                wanted += share;
                held += normal / total;
                by_phalanx.push(format!("{body} {normal:.1} N"));
            }
        }
        println!(
            "{finger}: {:.1} per cent of the squeeze (measured share {:.1}); {}",
            held * 100.0,
            wanted * 100.0,
            by_phalanx.join(", ")
        );
        if (held - wanted).abs() > 0.005 {
            misses.push(format!(
                "{finger} pushes {:.1} per cent against {:.1}",
                held * 100.0,
                wanted * 100.0
            ));
        }
    }
    assert!(
        (total - squeeze).abs() < 0.02 * squeeze,
        "{total:.1} N squeezed"
    );
    assert!(misses.is_empty(), "{}", misses.join("; "));
    Ok(())
}

/// Hand H2m: writes one pinch's balance as JSON for the collapse analysis
/// (`tools/research/h2m/pinch_collapse.py`): the balanced coordinates (the
/// thumb's six first, then each touched finger's four; hand H2p: fourteen
/// in the three-jaw chuck) and their angles in the posture, the muscles
/// crossing them, their moment arms (`rows`, m), the pinch's moment per
/// newton (`goal`, m: the muscles' moments must equal it times the load),
/// each muscle's capacity (N), peak force and fibre length (rigid tendon),
/// and the CMC's passive moment in the posture (`offset`, N·m) with each
/// CMC law sampled over its range.
fn write_pinch_balance(
    arm: &Arm,
    name: &str,
    q: &DVector<f64>,
    contact: &Contact,
    dir: &str,
) -> TestResult {
    let coordinate_names = contact.coordinates();
    let coordinates: Vec<usize> = coordinate_names
        .iter()
        .map(|n| arm.coordinate(n).ok_or("no coordinate"))
        .collect::<Result<_, _>>()?;
    let muscles = crossing(arm, &coordinates, q)?;
    let load = contact.load(arm, q)?;
    let list = |values: &[f64]| -> String {
        values
            .iter()
            .map(|v| format!("{v}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    let names = |items: &[&str]| -> String {
        items
            .iter()
            .map(|n| format!("\"{n}\""))
            .collect::<Vec<_>>()
            .join(",")
    };
    let mut rows = Vec::new();
    for &c in &coordinates {
        let mut row = Vec::new();
        for muscle in &muscles {
            row.push(common::moment_arm(
                arm,
                muscle,
                &arm.coordinates[c].name,
                q,
            )?);
        }
        rows.push(format!("[{}]", list(&row)));
    }
    let (mut upper, mut peak, mut fibre) = (Vec::new(), Vec::new(), Vec::new());
    for muscle in &muscles {
        upper.push(common::lp::capacity(arm, muscle, q)?);
        let p = &arm.model.muscles()[arm.muscle(muscle).ok_or("no muscle")?].parameters;
        peak.push(p.max_isometric_force);
        fibre.push(
            (common::path_length(arm, muscle, q)? - p.tendon_slack_length) / p.optimal_fiber_length,
        );
    }
    let mut offset = vec![0.0; coordinates.len()];
    let mut sampled = Vec::new();
    // Hand H2q: the passive generalised force on each coordinate; each law
    // sampled over its argument's measured range (the flexion and abduction
    // laws' arguments are the CMC's measured angles, not their coordinates).
    let passive = cmc_passive(arm, q)?;
    for (i, &c) in coordinates.iter().enumerate() {
        offset[i] = passive[c];
    }
    for law in &cmc_laws(arm)? {
        let [low, high] = law.range;
        let points: Vec<String> = (0..=200)
            .map(|k| {
                let a = low + (high - low) * f64::from(k) / 200.0;
                format!("[{a},{}]", law.definition.law.moment(a))
            })
            .collect();
        sampled.push(format!(
            "\"{}\":[{}]",
            arm.coordinates[law.coordinate].name,
            points.join(",")
        ));
    }
    let angles: Vec<f64> = coordinates.iter().map(|&c| q[c]).collect();
    let goal: Vec<f64> = coordinates.iter().map(|&c| -load[c]).collect();
    let muscle_names: Vec<&str> = muscles.iter().map(String::as_str).collect();
    let coordinate_names: Vec<&str> = coordinate_names.iter().map(String::as_str).collect();
    let json = format!(
        "{{\"pinch\":\"{name}\",\"coordinates\":[{}],\"q\":[{}],\"muscles\":[{}],\"rows\":[{}],\"goal\":[{}],\"upper\":[{}],\"peak\":[{}],\"fibre\":[{}],\"offset\":[{}],\"laws\":{{{}}}}}",
        names(&coordinate_names),
        list(&angles),
        names(&muscle_names),
        rows.join(","),
        list(&goal),
        list(&upper),
        list(&peak),
        list(&fibre),
        list(&offset),
        sampled.join(",")
    );
    std::fs::write(format!("{dir}/pinch_{name}.json"), json)?;
    Ok(())
}

/// Hand H2m: the three pinches' balances in their postures (posed as
/// `the_thumbs_pinches_against_the_norms` poses them),
/// written to the directory `KENOMA_PINCH_OUT` names, for
/// `tools/research/h2m/pinch_collapse.py`. Not a check; run on demand.
#[test]
#[ignore = "writes files for tools/research/h2m/pinch_collapse.py; set KENOMA_PINCH_OUT"]
fn export_the_pinch_balances_for_the_collapse_analysis() -> TestResult {
    let dir = std::env::var("KENOMA_PINCH_OUT").map_err(|_| "set KENOMA_PINCH_OUT")?;
    let arm = hand_arm()?;
    let thickness = arm.definition.hand.as_ref().ok_or("no hand")?.handle_pad;
    for (name, posture, grip, _, _) in measured_pinches() {
        let target = |q: &DVector<f64>| grip_target(&arm, grip, q, thickness);
        let (q, _) = posed_pinch(&arm, &posture, thickness, &target)?;
        write_pinch_balance(
            &arm,
            name,
            &q,
            &grip_contact(&arm, grip, &q, thickness)?,
            &dir,
        )?;
    }
    Ok(())
}

/// Hand H2q: `shimawaki2020`'s thumb in its light tip pinch (10 men, CT;
/// MCP 13.9 (SE 1.6)°, IP 46.8 (SE 2.1)°, pooled over the three cylinders),
/// the same hands whose index the chuck takes; the MCP's abduction, not
/// measured there, `goislard2014`'s.
const SHIMAWAKI_THUMB: [f64; 3] = [13.9, 13.5, 46.8];

/// Hand H2q: `shimawaki2020`'s 10 mm tip pinch, its thumb's MCP and IP and
/// its index (SE × √10 as SDs), with `cooney1981`'s tip-pinch CMC (the CT
/// gives the CMC only as a helical turn).
const SHIMAWAKI_TIP: PinchPosture = PinchPosture {
    cmc: COONEY_TIP,
    thumb: SHIMAWAKI_THUMB,
    fingers: &[("index", [48.4, 0.0, 48.5, 40.7])],
    spread: Some(&[13.0, 10.0, 9.0, 5.06, 12.1, 6.64, 7.59, 8.3, 12.65, 11.07]),
    source: "shimawaki2020's 10 mm tip pinch (thumb MCP and IP, index), cooney1981's tip CMC",
};

/// A digit's links in pose `q`: each link's name and its two ends (joint
/// centre to joint centre, the last to the tip; the thumb's first from
/// the CMC's FE axis).
#[allow(clippy::type_complexity)]
fn digit_links(
    arm: &Arm,
    q: &DVector<f64>,
    digit: &str,
) -> Result<Vec<(String, Vector3<f64>, Vector3<f64>)>, Box<dyn Error>> {
    let skeleton = arm.model.skeleton();
    let kinematics = skeleton.kinematics(q)?;
    let (bodies, names): (Vec<String>, [&str; 3]) = if digit == "thumb" {
        (
            vec![
                "thumb_cmc".into(),
                "thumb_proximal".into(),
                "thumb_distal".into(),
            ],
            [
                "metacarpal (FE axis to MCP)",
                "proximal",
                "distal (to the tip)",
            ],
        )
    } else {
        (
            ["proximal", "middle", "distal"]
                .iter()
                .map(|b| format!("{digit}_{b}"))
                .collect(),
            ["proximal", "middle", "distal (to the tip)"],
        )
    };
    let mut points = Vec::new();
    for body in &bodies {
        points.push(*kinematics.origin(arm.body(body).ok_or("no body")?.link)?);
    }
    let tip = format!("{digit}_tip");
    let mark = arm
        .definition
        .landmarks
        .iter()
        .find(|m| m.name == tip)
        .ok_or("no tip")?;
    let body = arm.body(&mark.body).ok_or("no body")?;
    points.push(arm.carried(body, &Vector3::from(mark.at), &kinematics)?);
    Ok(names
        .iter()
        .zip(points.windows(2))
        .map(|(n, w)| (format!("{digit} {n}"), w[0], w[1]))
        .collect())
}

/// Hand H2q, the lead's decision 1 on H2p: why every gathered pinch
/// posture closes its pads only with the thumb's CMC at its flexion stop.
/// Not a check (it prints a diagnosis): the model's link lengths; then for
/// each measured pinch, and for the chuck and the tip pinch with borrowed
/// pieces replaced by one study's measurements, how far the pads are from
/// meeting at the measured posture, the least change of the thumb's and the
/// touched fingers' link lengths that would close that miss (a length moves
/// the pulp only along its link), and where the least change of angle
/// meets them, the CMC as its measured angles ([`CmcFrame`]).
#[test]
#[ignore = "a diagnosis for hand H2q's report; run with --ignored --nocapture"]
fn why_the_gathered_pinches_meet_only_at_the_cmcs_flexion_stop() -> TestResult {
    let arm = hand_arm()?;
    let thickness = arm.definition.hand.as_ref().ok_or("no hand")?.handle_pad;
    let frame = CmcFrame::of(&arm)?;
    let reference = arm.reference_pose();
    for digit in ["thumb", "index", "middle"] {
        let lengths: Vec<String> = digit_links(&arm, &reference, digit)?
            .iter()
            .map(|(n, a, b)| format!("{n} {:.1}", (b - a).norm() * 1e3))
            .collect();
        println!("links, mm: {}", lengths.join(", "));
    }
    let mut cases: Vec<(String, PinchPosture, Grip)> = measured_pinches()
        .into_iter()
        .map(|(name, posture, grip, _, _)| (format!("{name} pinch as gathered"), posture, grip))
        .collect();
    cases.push((
        "chuck, the thumb's MCP and IP from the fingers' study".into(),
        PinchPosture {
            thumb: SHIMAWAKI_THUMB,
            ..CHUCK
        },
        CHUCK_GRIP,
    ));
    cases.push((
        "shimawaki2020's tip pinch (thumb and index of one study)".into(),
        SHIMAWAKI_TIP,
        Grip::Pulps { gap: 0.010 },
    ));
    let cmc: Vec<usize> = THUMB[..3]
        .iter()
        .map(|n| arm.coordinate(n).ok_or("no coordinate"))
        .collect::<Result<_, _>>()?;
    for (label, posture, grip) in cases {
        println!("{label}:");
        let on = |q: &DVector<f64>| grip_target(&arm, grip, q, thickness);
        let (q, _) = posed_pinch(&arm, &posture, thickness, &on)?;
        // The measured posture, unclamped.
        let mut measured = reference.clone();
        let mut set = vec![("elbow_flexion".to_string(), 90.0)];
        set.extend(
            THUMB.iter().map(|n| (*n).to_string()).zip(
                frame
                    .coordinates(posture.cmc)?
                    .into_iter()
                    .chain(posture.thumb),
            ),
        );
        for (finger, angles) in posture.fingers {
            set.extend(finger_joints(finger).into_iter().zip(*angles));
        }
        for (name, degrees) in set {
            measured[arm.coordinate(&name).ok_or("no coordinate")?] = degrees.to_radians();
        }
        let miss = pad_gap(&arm, &measured, &on, thickness)?;
        // Lengthening a thumb link moves the pulp along it (the distal
        // phalanx's by 0.8 of the change, where the pulp lies); a finger's
        // moves the target by that finger's share of the load.
        let scale = |k: usize| if k == 2 { 0.8 } else { 1.0 };
        let mut columns: Vec<(String, Vector3<f64>)> = digit_links(&arm, &measured, "thumb")?
            .into_iter()
            .enumerate()
            .map(|(k, (n, a, b))| (n, -(b - a).normalize() * scale(k)))
            .collect();
        let shares: Vec<(&str, f64)> = match grip {
            Grip::Chuck { middle, .. } => vec![("index", 1.0 - middle), ("middle", middle)],
            Grip::Pulps { .. } => vec![("index", 1.0)],
            Grip::Key => Vec::new(),
        };
        for (finger, share) in shares {
            for (k, (n, a, b)) in digit_links(&arm, &measured, finger)?
                .into_iter()
                .enumerate()
            {
                columns.push((n, (b - a).normalize() * share * scale(k)));
            }
        }
        let a = DMatrix::from_fn(3, columns.len(), |i, j| columns[j].1[i]);
        let change = a.transpose()
            * (&a * a.transpose())
                .lu()
                .solve(&(-DVector::from_column_slice(miss.as_slice())))
                .ok_or("singular")?;
        let change: Vec<String> = columns
            .iter()
            .zip(change.iter())
            .map(|((n, _), d)| format!("{n} {:+.0}", d * 1e3))
            .collect();
        println!(
            "  at the measured posture the pads are {:.1} mm from meeting; the least change of link lengths that closes it, mm: {}",
            miss.norm() * 1e3,
            change.join(", ")
        );
        let met = frame.angles([cmc[0], cmc[1], cmc[2]].map(|c| q[c].to_degrees()));
        // The flexion law's measured end (kalshoven2024's 35.47°).
        let stop = cmc_laws(&arm)?
            .iter()
            .find(|law| law.coordinate == cmc[0])
            .map_or(f64::INFINITY, |law| law.range[1].to_degrees());
        println!(
            "  met by least change ({:.2} mm left, the contact {:.0}° round the thumb's pulp) with the CMC at flexion {:.1}° ({}), abduction {:.1}°, rotation {:.1}° (the posture's {:?}; the coordinates {:.1?}°)",
            pad_gap(&arm, &q, &on, thickness)?.norm() * 1e3,
            facing_miss(&arm, &q, &on, thickness)?,
            met[0],
            if met[0] > stop - 1e-3 { "its measured end" } else { "inside its measured range" },
            met[1],
            met[2],
            posture.cmc,
            [cmc[0], cmc[1], cmc[2]].map(|c| q[c].to_degrees()),
        );
    }
    Ok(())
}

/// A finger muscle's group, for research lane R46a's breakdown.
fn group_of(muscle: &str) -> &'static str {
    if muscle.starts_with("flexor_digitorum_superficialis") {
        "FDS"
    } else if muscle.starts_with("flexor_digitorum_profundus") {
        "FDP"
    } else if muscle.contains("interosseous") {
        "interossei"
    } else if muscle.starts_with("lumbrical") {
        "lumbricals"
    } else if muscle.ends_with("digiti_minimi") && !muscle.starts_with("extensor") {
        "hypothenar"
    } else if muscle.starts_with("extensor") {
        "extensors"
    } else {
        "other"
    }
}

/// Research lane R46a: H2's grip broken down, to set beside H1's lumped
/// interossei (`finger_flexors.rs` (f)). At the measured grip posture, the
/// wrist at 35° of extension (`odriscoll1992grip`'s self-selected), 0, 30
/// and 45° of flexion: the largest grip; with the nerve blocks' muscles off
/// (an ulnar block at the wrist: the seven interossei, the third and fourth
/// lumbricals, ADM and FDM; a median block at the wrist: the first and
/// second lumbricals; both: every finger intrinsic); with the long flexors
/// off (the intrinsics alone); and the LP's force and MCP flexion moment by
/// group at the full grip (one optimal vertex; the blocks are the robust
/// measure).
#[test]
#[ignore = "a printed diagnosis (research lane R46a)"]
fn diagnose_the_intrinsics_share_of_the_grip() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    let ulnar: Vec<&str> = INTRINSICS
        .iter()
        .copied()
        .filter(|m| !matches!(*m, "lumbrical_1" | "lumbrical_2"))
        .collect();
    let median = ["lumbrical_1", "lumbrical_2"];
    let mcps: Vec<String> = FINGERS.iter().map(|f| format!("{f}_mcp_flexion")).collect();
    for wrist in [-35.0, 0.0, 30.0, 45.0] {
        let q = at_wrist(&arm, &base, wrist)?;
        let (full, _, pattern) = largest_grip(&arm, &handle, &q, &[], true, true)?;
        let long: Vec<&str> = pattern
            .iter()
            .map(|(m, _)| m.as_str())
            .filter(|m| matches!(group_of(m), "FDS" | "FDP"))
            .collect();
        let grip_without = |blocked: &[&str]| -> Result<f64, Box<dyn Error>> {
            Ok(largest_grip(&arm, &handle, &q, blocked, true, true)?.0)
        };
        let u = grip_without(&ulnar)?;
        let m = grip_without(&median)?;
        let b = grip_without(&INTRINSICS)?;
        let alone = grip_without(&long)?;
        println!(
            "wrist {wrist:.0}°: grip {full:.1} N; ulnar block {u:.1} ({:.1} % less), median block {m:.1} ({:.1} %), both {b:.1} ({:.1} %); the intrinsics alone {alone:.1} N",
            100.0 * (1.0 - u / full),
            100.0 * (1.0 - m / full),
            100.0 * (1.0 - b / full)
        );
        let mut groups: Vec<(&str, f64, f64, f64)> = Vec::new();
        for (muscle, force) in &pattern {
            let mut moment = 0.0;
            for mcp in &mcps {
                moment += common::moment_arm(&arm, muscle, mcp, &q)? * force;
            }
            let capacity = common::lp::capacity(&arm, muscle, &q)?;
            let group = group_of(muscle);
            match groups.iter_mut().find(|g| g.0 == group) {
                Some(g) => {
                    g.1 += force;
                    g.2 += moment;
                    g.3 += capacity;
                }
                None => groups.push((group, *force, moment, capacity)),
            }
        }
        let flexing: f64 = groups.iter().map(|g| g.2.max(0.0)).sum();
        for (group, force, moment, capacity) in &groups {
            println!(
                "  {group}: {force:.1} N of {capacity:.1} N capacity; MCP flexion moment {moment:.3} N m ({:.1} % of the flexing moment)",
                100.0 * moment.max(0.0) / flexing
            );
        }
        let extensors: Vec<&str> = pattern
            .iter()
            .map(|(m, _)| m.as_str())
            .filter(|m| group_of(m) == "extensors")
            .collect();
        let (_, forces, _) = largest_grip(&arm, &handle, &q, &[], true, true)?;
        println!(
            "  the extensors blocked: {:.1} N; contact normal forces {}",
            grip_without(&extensors)?,
            forces
                .iter()
                .map(|(c, f)| format!("{} {f:.0}", c.body))
                .collect::<Vec<_>>()
                .join(", ")
        );
        if wrist == 0.0 {
            for muscle in pattern.iter().map(|(m, _)| m.as_str()) {
                if !matches!(group_of(muscle), "interossei" | "lumbricals" | "hypothenar") {
                    continue;
                }
                let mut arms = Vec::new();
                for finger in FINGERS {
                    for joint in ["mcp_flexion", "pip_flexion", "dip_flexion"] {
                        let r = common::moment_arm(&arm, muscle, &format!("{finger}_{joint}"), &q)?;
                        if r.abs() > 1e-6 {
                            arms.push(format!("{finger} {joint} {:.2}", r * 1e3));
                        }
                    }
                }
                println!("  {muscle} levers, mm: {}", arms.join(", "));
            }
        }
    }
    Ok(())
}

/// Hand round H2s (R46a section 5 item 3; the lead's decision): the grip
/// with an ulnar nerve block at the wrist, printed against the measured
/// losses, H2's side (H1's is `grasp.rs`). A wrist-level ulnar block
/// paralyses the seven interossei, lumbricals 3 and 4, ADM and FDM, and
/// spares FDP. Measured, healthy volunteers, within-subject, mepivacaine at
/// the wrist, a dynamometer in the self-selected posture: `kozin1999` −38 %
/// (21, both sexes, the split not found) and `wachter2018ulnar` −26.9 % (25,
/// sex not reported), both read as abstracts only; both include the block's
/// loss of sensation, so they are upper bounds on the motor share, and a
/// median block's −32 and −13.4 % (`kozin1999`, `wachter2018median`) put
/// the motor floor at about 6.0 to 13.5 points (derived, rough). At the
/// measured grip posture, the self-selected wrist (35° of extension,
/// `odriscoll1992grip`), T-G1's measure.
///
/// It stays a print: by the registry's rule an abstract cannot be an
/// acceptance target. Once a full text is read the window becomes the
/// measured loss as the upper bound and the median-corrected floor as the
/// lower (judged; data request 1.R46a).
#[test]
fn the_grip_without_the_ulnar_intrinsics_against_the_nerve_blocks() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    let ulnar: Vec<&str> = INTRINSICS
        .iter()
        .copied()
        .filter(|m| !matches!(*m, "lumbrical_1" | "lumbrical_2"))
        .collect();
    let q = at_wrist(&arm, &base, -35.0)?;
    // Hand round H2u: in each posture (the solved one solved again with
    // the intrinsics off); the arm's own asserted.
    let posture = Posture::of(&arm);
    let mut loss = 0.0;
    for shown in [posture, posture.other()] {
        let full = grip_in(&arm, &handle, &q, &[], true, true, Measure::Squeeze, shown)?
            .0
            .grip;
        let blocked = grip_in(
            &arm,
            &handle,
            &q,
            &ulnar,
            true,
            true,
            Measure::Squeeze,
            shown,
        )?
        .0
        .grip;
        let lost = 1.0 - blocked / full;
        println!(
            "H2, {}, wrist at -35°: {full:.1} -> {blocked:.1} N with the ulnar intrinsics off ({:.1} % less)",
            shown.label(),
            100.0 * lost
        );
        if shown == posture {
            loss = lost;
        }
    }
    println!(
        "measured ulnar block at the wrist (abstracts): kozin1999 38 %, wachter2018ulnar 26.9 %; less the median block's 32 and 13.4 %: a motor floor of about 6.0 to 13.5 points (derived)"
    );
    assert!(loss >= -1e-9);
    Ok(())
}

/// Hand round H2s: why H2's proximal phalanges carry so little of the grip
/// and its intrinsics add nothing (R46a section 3). At the measured grip
/// posture on the fitted handle, wrist at 35° of extension and at 0: each
/// contact's gap, where on its pad it lies, how much of its push counts
/// along the squeeze, and its moment per newton at the finger's joints;
/// then the LP's phalanx loads maximising the squeeze (a dynamometer) and
/// the summed normal forces (a pressure glove, `kong2005grip`), with and
/// without the extensors and the ulnar intrinsics.
#[test]
#[ignore = "a printed diagnosis (hand round H2s)"]
fn diagnose_the_proximal_phalanges_in_the_grip() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = settled(&arm)?;
    let ulnar: Vec<&str> = INTRINSICS
        .iter()
        .copied()
        .filter(|m| !matches!(*m, "lumbrical_1" | "lumbrical_2"))
        .collect();
    for wrist in [-35.0, 0.0] {
        let q = at_wrist(&arm, &base, wrist)?;
        let kinematics = arm.model.skeleton().kinematics(&q)?;
        let hand = arm.body("hand").ok_or("no hand")?;
        let squeeze = kinematics.rotation(hand.link)? * handle.normal;
        println!("wrist {wrist:.0}°:");
        for finger in FINGERS {
            let joints: Vec<usize> = ["mcp_flexion", "pip_flexion", "dip_flexion"]
                .iter()
                .map(|j| {
                    arm.coordinate(&format!("{finger}_{j}"))
                        .ok_or("no coordinate")
                })
                .collect::<Result<_, _>>()?;
            println!(
                "  {finger}: MCP {:.1}°, PIP {:.1}°, DIP {:.1}°",
                q[joints[0]].to_degrees(),
                q[joints[1]].to_degrees(),
                q[joints[2]].to_degrees()
            );
            for contact in handle
                .contacts(&arm, &q)?
                .iter()
                .filter(|c| c.body.starts_with(finger))
            {
                let body = arm.body(&contact.body).ok_or("no body")?;
                let from_joint = (contact.point - kinematics.origin(body.link)?).norm();
                let push = generalised(&arm, &contact.body, &contact.point, &contact.normal, &q)?;
                println!(
                    "    {}: gap {:+.2} mm, {:.1} mm from its joint, normal along the squeeze {:+.3}; per N, MCP {:+.2} PIP {:+.2} DIP {:+.2} N mm",
                    contact.body,
                    contact.gap * 1e3,
                    from_joint * 1e3,
                    contact.normal.dot(&squeeze),
                    push[joints[0]] * 1e3,
                    push[joints[1]] * 1e3,
                    push[joints[2]] * 1e3
                );
            }
        }
        let extensors: Vec<String> = crossing(&arm, &finger_coordinates(&arm)?, &q)?
            .into_iter()
            .filter(|m| group_of(m) == "extensors")
            .collect();
        let extensors: Vec<&str> = extensors.iter().map(String::as_str).collect();
        let both: Vec<&str> = extensors.iter().chain(ulnar.iter()).copied().collect();
        for (label, blocked) in [
            ("all muscles", &[][..]),
            ("the extensors off", &extensors[..]),
            ("the ulnar intrinsics off", &ulnar[..]),
            ("the extensors and the ulnar intrinsics off", &both[..]),
        ] {
            for measure in [Measure::Squeeze, Measure::Normal, Measure::Split] {
                let (best, forces, pattern) =
                    largest_grip_by(&arm, &handle, &q, blocked, true, true, measure)?;
                let along: f64 = forces.iter().map(|(c, f)| f * c.normal.dot(&squeeze)).sum();
                let total: f64 = forces.iter().map(|(_, f)| f).sum();
                let mut by_bone = [0.0; 3];
                for (c, f) in &forces {
                    for (k, bone) in ["proximal", "middle", "distal"].iter().enumerate() {
                        if c.body.ends_with(bone) {
                            by_bone[k] += f;
                        }
                    }
                }
                let mut groups: Vec<(&str, f64)> = Vec::new();
                for (muscle, force) in &pattern {
                    let group = group_of(muscle);
                    match groups.iter_mut().find(|g| g.0 == group) {
                        Some(g) => g.1 += force,
                        None => groups.push((group, *force)),
                    }
                }
                println!(
                    "  {label}, {}: optimum {best:.1} N; squeeze {along:.1} N, normal forces {total:.1} N (proximal / middle / distal {:.1} / {:.1} / {:.1} %)",
                    match measure {
                        Measure::Squeeze => "the squeeze maximised",
                        Measure::Normal => "the normal forces maximised",
                        Measure::Split => "the split handle's reading maximised",
                        Measure::TwoBar => "the two-bar dynamometer's reading maximised",
                    },
                    100.0 * by_bone[0] / total,
                    100.0 * by_bone[1] / total,
                    100.0 * by_bone[2] / total
                );
                println!(
                    "    contacts: {}",
                    forces
                        .iter()
                        .map(|(c, f)| format!("{} {f:.0}", c.body))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                println!(
                    "    muscles: {}",
                    groups
                        .iter()
                        .map(|(g, f)| format!("{g} {f:.0}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            }
        }
    }
    Ok(())
}

/// Hand round H2u: what the two-bar grip's loss at a flexed wrist rests
/// on, in each posture: the muscles' passive forces, the finger joints'
/// passive moments, and the wrist held by its muscles.
#[test]
#[ignore = "a printed diagnosis (hand round H2u)"]
fn diagnose_the_flexed_wrists_loss() -> TestResult {
    let arm = hand_arm()?;
    let (handle, base) = two_bar(&arm)?;
    let cases = [
        ("the LP as it is", Extras::default()),
        (
            "muscles' passive forces",
            Extras {
                passive_muscles: true,
                ..Extras::default()
            },
        ),
        (
            "joints' passive moments",
            Extras {
                passive_joints: true,
                ..Extras::default()
            },
        ),
        (
            "both passive",
            Extras {
                passive_muscles: true,
                passive_joints: true,
                ..Extras::default()
            },
        ),
        (
            "wrist held",
            Extras {
                wrist_held: true,
                ..Extras::default()
            },
        ),
        (
            "wrist held, both passive",
            Extras {
                passive_muscles: true,
                passive_joints: true,
                wrist_held: true,
            },
        ),
    ];
    for posture in [Posture::Measured, Posture::UnderLoad] {
        println!("{}:", posture.label());
        for (label, extras) in cases {
            let mut grips = Vec::new();
            for wrist in [0.0, 30.0, 45.0] {
                let q = at_wrist(&arm, &base, wrist)?;
                let (grip, pose) =
                    grip_with_in(&arm, &handle, &q, Measure::TwoBar, extras, posture)?;
                grips.push((grip, angle_words(&arm, &pose)?));
            }
            println!(
                "  {label}: neutral {:.0} N, 30° {:.0} N ({:.1} per cent less), 45° {:.0} N ({:.1} per cent less)",
                grips[0].0,
                grips[1].0,
                100.0 * (1.0 - grips[1].0 / grips[0].0),
                grips[2].0,
                100.0 * (1.0 - grips[2].0 / grips[0].0)
            );
            if posture == Posture::UnderLoad {
                for (wrist, (_, words)) in [0, 30, 45].iter().zip(&grips) {
                    println!("    {wrist}°: {words}");
                }
            }
        }
    }
    // Hand round H2v: every LP answer is checked (`common::lp`); none is
    // skipped.
    println!("{}", common::lp::summary());
    Ok(())
}

/// Hand round H2u: a printed survey of the posture solved under load.
#[test]
#[ignore = "a printed diagnosis (hand round H2u)"]
fn survey_the_posture_solved_under_load() -> TestResult {
    let arm = hand_arm()?;
    for (label, (handle, base), measure) in [
        ("two-bar", two_bar(&arm)?, Measure::TwoBar),
        ("cylinder", settled(&arm)?, Measure::Squeeze),
    ] {
        println!("{label}:");
        for wrist in [-35.0, 0.0, 30.0, 45.0] {
            let q = at_wrist(&arm, &base, wrist)?;
            for posture in [Posture::Measured, Posture::UnderLoad] {
                let started = std::time::Instant::now();
                let (chosen, pose) = grip_in(&arm, &handle, &q, &[], true, true, measure, posture)?;
                println!(
                    "  wrist {wrist:.0}°, {}: {:.1} N, friction {:.1} %; {}; {:.2} s",
                    posture.label(),
                    chosen.grip,
                    100.0 * chosen.friction_share,
                    angle_words(&arm, &pose)?,
                    started.elapsed().as_secs_f64()
                );
                println!(
                    "    {}",
                    chosen
                        .forces
                        .iter()
                        .filter(|(_, f)| *f > 0.5)
                        .map(|(c, f)| format!("{} {f:.0}", c.body))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                // The long flexors' capacity there, as a fraction of their
                // peak isometric force (the force–length law's share).
                let mut capacities = Vec::new();
                for muscle in [
                    "flexor_digitorum_superficialis_middle",
                    "flexor_digitorum_profundus_middle",
                    "flexor_digitorum_profundus_index",
                ] {
                    let index = arm.muscle(muscle).ok_or("no muscle")?;
                    let peak = arm.model.muscles()[index].parameters.max_isometric_force;
                    capacities.push(format!(
                        "{muscle} {:.2}",
                        common::lp::capacity(&arm, muscle, &pose)? / peak
                    ));
                }
                println!("    capacity / peak: {}", capacities.join(", "));
                if measure == Measure::TwoBar && posture == Posture::UnderLoad && wrist == -35.0 {
                    let frictionless =
                        grip_in(&arm, &handle, &q, &[], true, false, measure, posture)?;
                    println!(
                        "    frictionless, the posture solved again: {:.1} N; {}",
                        frictionless.0.grip,
                        angle_words(&arm, &frictionless.1)?
                    );
                }
            }
        }
    }
    Ok(())
}
