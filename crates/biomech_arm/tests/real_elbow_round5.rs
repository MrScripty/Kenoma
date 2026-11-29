//! Joint round 5 on the seated elbow: seating under valgus
//! (`docs/plans/accurate-arm-baseline/reports/r18h-elbow-followups.md`,
//! R18h; the owner's approval of 2026-11-18).
//!
//! - Solitro's rig as a closed chain (R18h section 5): the humerus hung from
//!   a pivot free about a medio-lateral axis, turned about its own long axis
//!   by the actuator's torque; the forearm on a stage that slides in the
//!   horizontal plane and turns about the forearm's own axis, its height,
//!   pitch and turn about the vertical held. The hinge's height held or free.
//!   It logs what keeps the humero-ulnar joint seated: the notch's gap at its
//!   coronoid and olecranon halves, the joint forces and the posterior
//!   bundle.
//! - The open-chain rig of joint round 4 (humerus fixed, flexion held), for
//!   comparison.
//!
//! The long tests are ignored; run them with
//! `cargo test --release -p biomech_arm --test real_elbow_round5 -- --ignored --nocapture`.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;
use std::sync::Arc;

use biomech::joint::statics::StaticsError;
use biomech::joint::{ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState};
use biomech::model::Tendon;
use biomech::multibody::Kinematics;
use biomech_arm::definition::{ArmDefinition, JointDefinition, JointKind};
use biomech_arm::elbow_incongruity::NotchCell;
use biomech_arm::elbow_seating::ATLAS_SEATED_ELBOW_JSON;
use biomech_arm::real_elbow::{
    BodyForce, ElbowDefinition, ElbowError, ElbowOptions, Loads, RealElbow, ATLAS_ELBOW_JSON,
};
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;
use nalgebra::{DVector, Vector3, Vector6};

/// Every joint but the elbow and the forearm's rotation is held (as joint
/// round 4's rig).
const HELD: [&str; 5] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "wrist_flexion",
    "wrist_deviation",
];

fn seated() -> Result<ElbowDefinition, Box<dyn Error>> {
    Ok(serde_json::from_str(ATLAS_SEATED_ELBOW_JSON)?)
}

/// `ELBOW_VARIANT` switches parts of the seated elbow for experiments
/// (`common::elbow_variant`).
fn variant(definition: &mut ElbowDefinition) -> String {
    common::elbow_variant::apply(definition)
}

fn model(cut: &[&str], groups: &[&str]) -> Result<RealElbow, Box<dyn Error>> {
    let mut definition = seated()?;
    variant(&mut definition);
    let mut arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    arm.gravity = [0.0; 3];
    let options = ElbowOptions {
        cut: cut.iter().map(|n| n.to_string()).collect(),
        ligament_groups: groups.iter().map(|g| g.to_string()).collect(),
        // `FOREARM_PATHS` (joint round 10).
        forearm: common::forearm_variant::paths(),
        ..ElbowOptions::cadaver()
    };
    Ok(RealElbow::assemble(
        arm.holding(&HELD),
        definition,
        Tendon::Rigid,
        &options,
    )?)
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

/// The unloaded rest at `flexion` (degrees), neutral rotation, the loose
/// coordinates and the play free, in steps of at most 15°.
fn rest(elbow: &RealElbow, flexion: f64) -> Result<DVector<f64>, Box<dyn Error>> {
    let c = elbow.coordinates;
    let mut q = DVector::zeros(elbow.arm.coordinates.len());
    let steps = (flexion / 15.0).ceil().max(1.0) as usize;
    for step in 1..=steps {
        q[c.flexion] = (flexion * step as f64 / steps as f64).to_radians();
        q = balance(elbow, &q, &c.free(), &Loads::default())?.ok_or("no rest pose")?;
    }
    Ok(q)
}

// ---------------------------------------------------------------------------
// The definitions.

#[test]
fn the_definitions_carry_the_ramp_the_tip_cap_and_the_large_strain_law() -> TestResult {
    // R18h section 2.4: the trochlea continues beyond its crests by a 2 mm
    // curvature ramp, in both elbows.
    let atlas: ElbowDefinition = serde_json::from_str(ATLAS_ELBOW_JSON)?;
    let definition = seated()?;
    for notch in [&atlas.humeroulnar, &definition.humeroulnar] {
        assert_eq!(notch.profile_ramp, Some(0.002));
    }
    // eckstein1993: under 0.3 mm at the front and back of the notch.
    let gap = definition
        .humeroulnar
        .incongruity
        .as_ref()
        .ok_or("the seated notch is incongruent")?;
    assert_eq!(gap.tip_cap, Some(0.0003));
    for arc in [0.0, 10.0, 30.0, 170.0, 180.0] {
        for across in [-1.0, 0.0, 1.0] {
            assert!(gap.gap(&NotchCell { arc, across }) <= 0.0003 + 1e-15);
        }
    }
    // bei2004's large-strain law for both elbows' cartilage (the atlas
    // elbow's since joint round 6).
    for elbow in [&atlas, &definition] {
        assert!(elbow.humeroulnar.cartilage.large_strain);
        assert!(elbow.humeroradial.cartilage.large_strain);
    }
    // The seated elbow assembles with them, and the trochlea's surface is
    // C² across its crests.
    let elbow = model(&[], &[])?;
    let biomech::joint::contact::ArticularSurface::Revolution(trochlea) =
        &elbow.humeroulnar.surface
    else {
        return Err("the trochlea is a solid of revolution".into());
    };
    let (_, last) = trochlea.profile.range();
    let (inside, outside) = (
        trochlea.profile.at(last - 1e-12),
        trochlea.profile.at(last + 1e-12),
    );
    assert!((inside.2 - outside.2).abs() < 1e-6 * inside.2.abs());
    Ok(())
}

fn mark(pass: bool) -> &'static str {
    if pass {
        "pass"
    } else {
        "FAIL"
    }
}

fn vector(v: &[f64; 3]) -> Vector3<f64> {
    Vector3::new(v[0], v[1], v[2])
}

/// Adds a world force and its moment about the world origin to `link`
/// (as `biomech::joint`'s own elements do).
fn add_wrench(
    kinematics: &Kinematics,
    link: usize,
    force: &Vector3<f64>,
    moment_about_origin: &Vector3<f64>,
    forces: &mut [Vector6<f64>],
) -> Result<(), ElementError> {
    let to_link = kinematics.rotation(link)?.transpose();
    let origin = kinematics.origin(link)?;
    let moment = to_link * (moment_about_origin - origin.cross(force));
    let force = to_link * force;
    if let Some(entry) = forces.get_mut(link) {
        *entry += Vector6::new(moment.x, moment.y, moment.z, force.x, force.y, force.z);
    }
    Ok(())
}

/// Solitro's stage (R18h section 5): holds a point of the forearm at its
/// height and the forearm's axis at its direction (pitch and the turn about
/// the vertical), leaving the forearm free to slide horizontally and to turn
/// about its own axis. Stiff springs stand for the rig's slides and
/// bearings.
#[derive(Debug)]
struct Stage {
    link: usize,
    /// The potted point, in the link's frame.
    point: Vector3<f64>,
    /// The forearm's axis, in the link's frame.
    axis: Vector3<f64>,
    /// The rig's vertical (unit, world).
    up: Vector3<f64>,
    height: f64,
    /// The forearm's axis held (unit, world).
    held_axis: Vector3<f64>,
    /// N/m and N·m/rad.
    stiffness: (f64, f64),
}

/// The stage's stiffness: 1 N moves the potted point 0.1 µm, and 1 N·m
/// turns the forearm 0.006°; both far stiffer than the joint.
const STAGE_STIFFNESS: (f64, f64) = (1e7, 1e4);

impl ForceElement for Stage {
    fn name(&self) -> &str {
        "stage"
    }

    fn kind(&self) -> ElementKind {
        ElementKind::Ligament
    }

    fn apply(
        &self,
        state: &SkeletonState<'_>,
        forces: &mut [Vector6<f64>],
    ) -> Result<ElementLoad, ElementError> {
        let k = state.kinematics;
        let rotation = k.rotation(self.link)?;
        let at = k.origin(self.link)? + rotation * self.point;
        let rise = at.dot(&self.up) - self.height;
        let force = -self.up * (self.stiffness.0 * rise);
        let axis = rotation * self.axis;
        // E = k |a − a₀|² / 2; a turn δφ changes a by δφ × a, so the moment
        // is k (a × a₀).
        let moment = axis.cross(&self.held_axis) * self.stiffness.1;
        add_wrench(k, self.link, &force, &(at.cross(&force) + moment), forces)?;
        Ok(ElementLoad {
            energy: 0.5 * self.stiffness.0 * rise * rise
                + 0.5 * self.stiffness.1 * (axis - self.held_axis).norm_squared(),
            dissipation: 0.0,
        })
    }
}

/// The rig's humerus: its weight and where it hangs.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hanging {
    /// Kilograms of humerus and pot.
    mass: f64,
    /// Their centre's distance below the pivot, in metres.
    below: f64,
}

/// The humerus and pot with their weight carried by the actuator (an axial
/// channel in load control at the fixture's weight; R18h section 5).
const CARRIED: Hanging = Hanging {
    mass: 0.0,
    below: 0.0,
};

/// R18h's bracket for the humerus and its pot (derived): 1.5 kg 0.05 m
/// below the pivot to 5 kg 0.15 m below it.
const HANGING: [Hanging; 2] = [
    Hanging {
        mass: 1.5,
        below: 0.05,
    },
    Hanging {
        mass: 5.0,
        below: 0.15,
    },
];

/// The pivot's height above the elbow's centre (R18h section 5: 0.15-0.20
/// m, read from Solitro's Figure 1; the middle taken).
const PIVOT_ABOVE_ELBOW: f64 = 0.175;

const GRAVITY: f64 = 9.80665;

/// How the rig holds the specimen.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Chain {
    /// Joint round 4's rig: humerus fixed, flexion held, ulna free.
    Open,
    /// Solitro's closed chain, with the hinge's height held or free.
    Closed { height_free: bool, hanging: Hanging },
}

impl Chain {
    fn name(&self) -> String {
        match self {
            Chain::Open => "open chain, flexion held".into(),
            Chain::Closed {
                height_free,
                hanging,
            } => format!(
                "closed chain, hinge height {}, {:.1} kg {:.2} m below the pivot",
                if *height_free { "free" } else { "held" },
                hanging.mass,
                hanging.below
            ),
        }
    }
}

/// The rig's vertical, its medio-lateral axis and the elbow's centre.
type RigFrame = (Vector3<f64>, Vector3<f64>, Vector3<f64>);

/// The rig's frame: the vertical is the humerus's long axis (shoulder to
/// elbow centre, made square to the flexion axis), as Solitro hung it; the
/// medio-lateral axis is the elbow's flexion axis.
fn rig_frame(arm: &ArmDefinition, elbow: &ElbowDefinition) -> Result<RigFrame, Box<dyn Error>> {
    let mark = |name: &str| -> Result<Vector3<f64>, Box<dyn Error>> {
        Ok(vector(
            &arm.landmarks
                .iter()
                .find(|l| l.name == name)
                .ok_or(format!("no landmark {name}"))?
                .at,
        ))
    };
    let (shoulder, centre) = (mark("shoulder_centre")?, mark("elbow_centre")?);
    let lateral = vector(&elbow.joints[3].axis).normalize();
    let up = shoulder - centre;
    let up = (up - lateral * up.dot(&lateral)).normalize();
    Ok((up, lateral, centre))
}

/// The arm, as the rig holds it: for the closed chain the humerus turns
/// about the rig's vertical (the actuator) and about a medio-lateral axis
/// through the pivot, and slides along the vertical when the hinge's height
/// is free; gravity acts along the rig's vertical on the humerus and pot
/// only (a body force), the forearm's weight being taken by the stage.
fn rig_model(chain: Chain, cut: &[&str]) -> Result<RealElbow, Box<dyn Error>> {
    // RIG_GROUPS: the optional line-bundle groups in the rig (`,`-separated;
    // the capsule by default, R16's reading closest to Solitro's preparation).
    let groups: Vec<String> = std::env::var("RIG_GROUPS")
        .unwrap_or_else(|_| "capsule".into())
        .split(',')
        .filter(|g| !g.is_empty())
        .map(String::from)
        .collect();
    if chain == Chain::Open {
        let named: Vec<&str> = groups.iter().map(String::as_str).collect();
        return model(cut, &named);
    }
    let mut definition = seated()?;
    variant(&mut definition);
    let mut arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let (up, lateral, centre) = rig_frame(&arm, &definition)?;
    arm.gravity = [0.0; 3];
    let pivot = centre + up * PIVOT_ABOVE_ELBOW;
    let height_free = matches!(
        chain,
        Chain::Closed {
            height_free: true,
            ..
        }
    );
    let turn = |name: &str, axis: &Vector3<f64>| JointDefinition {
        coordinate: name.into(),
        kind: JointKind::Turn,
        axis: [axis.x, axis.y, axis.z],
        reference_angle: 0.0,
        range: [-1.0, 1.0],
        source: String::new(),
    };
    let humerus = arm
        .bodies
        .iter_mut()
        .find(|b| b.name == definition.humerus)
        .ok_or("no humerus")?;
    humerus.joint_centre = [pivot.x, pivot.y, pivot.z];
    let mut joints = Vec::new();
    if height_free {
        joints.push(JointDefinition {
            kind: JointKind::Slide,
            range: [-0.01, 0.01],
            ..turn("rig_height", &up)
        });
    }
    joints.push(turn("shoulder_rotation", &up));
    joints.push(turn("shoulder_flexion", &lateral));
    humerus.joints = joints;
    let options = ElbowOptions {
        cut: cut.iter().map(|n| n.to_string()).collect(),
        ligament_groups: groups,
        // `FOREARM_PATHS` (joint round 10).
        forearm: common::forearm_variant::paths(),
        ..ElbowOptions::cadaver()
    };
    Ok(RealElbow::assemble(
        arm.holding(&["wrist_flexion", "wrist_deviation"]),
        definition,
        Tendon::Rigid,
        &options,
    )?)
}

/// What the rig logs at one moment.
struct RigStep {
    moment: f64,
    /// The joint's valgus coordinate above the rig's start, degrees.
    valgus: f64,
    /// The actuator's turn above the rig's start, degrees (closed chain).
    actuator: f64,
    flexion: f64,
    pb_strain: f64,
    pb_tension: f64,
    humeroulnar: f64,
    radial: f64,
    /// The notch's smallest gap (mm; negative in contact) over its coronoid
    /// half and its olecranon half.
    gaps: (f64, f64),
    /// The ulna's slides on the humerus above the start (mm).
    slides: [f64; 3],
}

/// The smallest gap of the notch's patch over its coronoid half (arc below
/// 90°) and its olecranon half, in mm.
fn notch_gaps(elbow: &RealElbow, q: &DVector<f64>) -> Result<(f64, f64), Box<dyn Error>> {
    let k = elbow.arm.model.skeleton().kinematics(q)?;
    let pair = &elbow.humeroulnar;
    let (rs, os) = (k.rotation(pair.surface_link)?, k.origin(pair.surface_link)?);
    let (rp, op) = (k.rotation(pair.patch_link)?, k.origin(pair.patch_link)?);
    let notch = &elbow.definition.humeroulnar;
    let around = notch.notch_grid[1];
    let [first, last] = notch.notch_angles;
    let coronoid = notch
        .incongruity
        .as_ref()
        .map_or(last, |gap| gap.coronoid_angle);
    let olecranon = if (coronoid - first).abs() > (coronoid - last).abs() {
        first
    } else {
        last
    };
    let step = (last - first) / around as f64;
    let (mut front, mut back) = (f64::INFINITY, f64::INFINITY);
    for (i, p) in pair.points.iter().enumerate() {
        let angle = first + ((i % around) as f64 + 0.5) * step;
        let arc = 180.0 * (angle - coronoid) / (olecranon - coronoid);
        let gap = pair
            .surface
            .gap(&(rs.transpose() * (op + rp * p.position - os)))
            .0;
        if arc < 90.0 {
            front = front.min(gap);
        } else {
            back = back.min(gap);
        }
    }
    Ok((1e3 * front, 1e3 * back))
}

/// Solitro's loading (`solitro2021`, full): a valgus moment of 0.5-5 N·m in
/// steps of 0.5 at 90°, neutral rotation, capsule and LCL on, no muscles.
/// Returns the steps (the first at 0 N·m) and why it stopped early.
fn solitro(chain: Chain, cut: &[&str]) -> Result<(Vec<RigStep>, Option<String>), Box<dyn Error>> {
    let mut elbow = rig_model(chain, cut)?;
    let c = elbow.coordinates;
    let start = rest(&elbow, 90.0)?;
    let mut free = c.free();
    // Radius and ulna potted as one unit (joint round 11).
    common::forearm_variant::potted(&mut free, c.radius_axial);
    let mut loads = Loads::default();
    let actuator = match chain {
        Chain::Open => None,
        Chain::Closed { hanging, .. } => {
            // The stage holds the forearm as it rests at 90°.
            let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
            let (up, _, centre) = rig_frame(&definition, &elbow.definition)?;
            let wrist = vector(
                &definition
                    .landmarks
                    .iter()
                    .find(|l| l.name == "wrist_centre")
                    .ok_or("no wrist")?
                    .at,
            );
            let ulna = elbow.arm.body(&elbow.definition.ulna).ok_or("ulna")?;
            let k = elbow.arm.model.skeleton().kinematics(&start)?;
            let point = wrist - ulna.reference_origin;
            let axis = vector(&elbow.definition.joints[5].axis).normalize();
            let stage = Stage {
                link: ulna.link,
                point,
                axis,
                up,
                height: (k.origin(ulna.link)? + k.rotation(ulna.link)? * point).dot(&up),
                held_axis: k.rotation(ulna.link)? * axis,
                stiffness: STAGE_STIFFNESS,
            };
            elbow.arm.model = elbow.arm.model.clone().with_elements(vec![Arc::new(stage)]);
            let pivot = centre + up * PIVOT_ABOVE_ELBOW;
            loads.body_forces.push(BodyForce {
                body: elbow.definition.humerus.clone(),
                at: pivot - up * hanging.below,
                force: -up * (hanging.mass * GRAVITY),
                follows: false,
            });
            free.push(c.flexion);
            let index = |name: &str| elbow.arm.coordinate(name);
            let rotation = index("shoulder_rotation").ok_or("no actuator")?;
            free.push(rotation);
            free.push(index("shoulder_flexion").ok_or("no pivot")?);
            if let Some(height) = index("rig_height") {
                free.push(height);
            }
            Some(rotation)
        }
    };
    let Some(zero) = balance(&elbow, &start, &free, &loads)? else {
        return Ok((Vec::new(), Some("no balance at rest in the rig".into())));
    };
    let fallen = (zero[c.flexion] - start[c.flexion]).to_degrees();
    {
        let state = elbow.state(&zero)?;
        let others: Vec<String> = free
            .iter()
            .filter(|i| !c.free().contains(i))
            .map(|&i| {
                format!(
                    "{} {:+.4}",
                    elbow.arm.coordinates[i].name,
                    zero[i] - start[i]
                )
            })
            .collect();
        let tied: Vec<String> = state
            .ligaments
            .iter()
            .filter(|(_, b)| b.tension > 1.0)
            .map(|(n, b)| format!("{n} {:.0} N", b.tension))
            .collect();
        println!(
            "{} {cut:?}: the rig's rest against the open-chain rest at 90°: slides {:+.2} {:+.2} {:+.2} mm, valgus {:+.2}°, axial {:+.2}°; {}; humero-ulnar {:.1} N, radiocapitellar {:.1} N; {}",
            chain.name(),
            1e3 * (zero[c.slides[0]] - start[c.slides[0]]),
            1e3 * (zero[c.slides[1]] - start[c.slides[1]]),
            1e3 * (zero[c.slides[2]] - start[c.slides[2]]),
            (zero[c.valgus] - start[c.valgus]).to_degrees(),
            (zero[c.axial] - start[c.axial]).to_degrees(),
            others.join(", "),
            state.humeroulnar.force_on_surface.norm(),
            state.humeroradial.map_or(0.0, |s| s.force_on_surface.norm()),
            tied.join(", ")
        );
    }
    if fallen.abs() > FALLEN {
        return Ok((
            Vec::new(),
            Some(format!(
                "the rig's rest is {fallen:+.0}° of flexion from 90°: the humerus has fallen over the elbow"
            )),
        ));
    }
    // The actuator's sense that opens the joint in valgus: a small probe.
    let torque_on = actuator.unwrap_or(c.valgus);
    let sense = {
        let mut probe = loads.clone();
        probe.coordinate_forces.push((torque_on, 0.2));
        match balance(&elbow, &zero, &free, &probe)? {
            Some(q) if q[c.valgus] < zero[c.valgus] => -1.0,
            _ => 1.0,
        }
    };
    let mut steps = Vec::new();
    let mut q = zero.clone();
    for step in 0..=10 {
        let moment = 0.5 * f64::from(step);
        let mut now = loads.clone();
        now.coordinate_forces.push((torque_on, sense * moment));
        match balance(&elbow, &q, &free, &now)? {
            Some(found) => q = found,
            None => return Ok((steps, Some(format!("no balance at {moment:.1} N·m")))),
        }
        let state = elbow.state(&q)?;
        let pb: Vec<_> = state
            .ligaments
            .iter()
            .filter(|(name, _)| name.starts_with("mcl_posterior_bundle"))
            .collect();
        steps.push(RigStep {
            moment,
            valgus: (q[c.valgus] - zero[c.valgus]).to_degrees(),
            actuator: actuator.map_or(0.0, |a| sense * (q[a] - zero[a]).to_degrees()),
            flexion: (q[c.flexion] - zero[c.flexion]).to_degrees(),
            pb_strain: pb
                .iter()
                .map(|(_, b)| b.strain)
                .fold(f64::NEG_INFINITY, f64::max),
            pb_tension: pb.iter().map(|(_, b)| b.tension).sum(),
            humeroulnar: state.humeroulnar.force_on_surface.norm(),
            radial: state
                .humeroradial
                .map_or(0.0, |s| s.force_on_surface.norm()),
            gaps: notch_gaps(&elbow, &q)?,
            slides: [0, 1, 2].map(|i| 1e3 * (q[c.slides[i]] - zero[c.slides[i]])),
        });
    }
    Ok((steps, None))
}

/// Least-squares slope of moment against angle over the steps from 0.5 N·m.
fn slope(steps: &[RigStep], angle: fn(&RigStep) -> f64) -> f64 {
    let used: Vec<&RigStep> = steps.iter().filter(|s| s.moment >= 0.5).collect();
    let n = used.len() as f64;
    let mx = used.iter().map(|s| angle(s)).sum::<f64>() / n;
    let my = used.iter().map(|s| s.moment).sum::<f64>() / n;
    let top: f64 = used.iter().map(|s| (angle(s) - mx) * (s.moment - my)).sum();
    let bottom: f64 = used.iter().map(|s| (angle(s) - mx).powi(2)).sum();
    top / bottom
}

fn chains() -> Vec<Chain> {
    let mut all = vec![Chain::Open];
    for height_free in [false, true] {
        for hanging in HANGING {
            all.push(Chain::Closed {
                height_free,
                hanging,
            });
        }
    }
    all.push(Chain::Closed {
        height_free: true,
        hanging: CARRIED,
    });
    all
}

/// A rig's rest that has left 90° by more than this (degrees) is not a
/// test of the joint: the specimen has fallen over in the rig.
const FALLEN: f64 = 30.0;

/// Why the rig with the hinge's height free is printed but not asserted
/// (joint round 6; the owner's approval of 2026-11-18 to assert only the
/// height-held rig).
const HEIGHT_FREE_IS_NOT_SOLITRO: &str = "with the hinge's height free no rig balances at 90° (with the humerus's weight on the joint it falls over the elbow, an inverted pendulum; with the weight carried by the actuator nothing holds flexion), so Solitro's specimens, which held 90° through 0.5-5 N·m, cannot have been tested so: their axial channel held position (joint-round5-seating.md section 3; joint-round6.md)";

/// The rigs whose bands are asserted: Solitro's closed chain with the
/// hinge's height held, both hanging weights (the weight is a derived
/// bracket, R18h section 5).
fn asserted(chain: Chain) -> bool {
    matches!(
        chain,
        Chain::Closed {
            height_free: false,
            ..
        }
    )
}

#[test]
#[ignore = "long: run with --ignored --nocapture; logged in reports/joint-round5-seating.md"]
fn solitro_rig_as_a_closed_chain() -> TestResult {
    // solitro2021 (full): intact 1.52 ± 0.51 N·m/°; AOL (and transverse
    // ligament) cut 1.26 ± 0.32 N·m/° (0.94-1.58), from 0.5 to 5 N·m, about
    // 7° at 5 N·m above the intact 0.5 N·m position (4.9-10.1°, R17). R18h
    // section 5 (derived): with the humeral shaft's twist in series
    // (verbruggen2007) the joint's own slope is 2.0-2.4 N·m/° intact and
    // 1.6-1.8 cut; the model's bones are rigid, so its slope is the joint's
    // own and is printed against both. The posterior bundle stays below its
    // 158.9 N failure load (vantrigt2021). The bands are asserted for the
    // closed chain with the hinge's height held and the cut anterior bundle
    // (the like-for-like reading of 1.26; joint round 6, the owner's
    // approval of 2026-11-18); every other row is printed.
    let variant_name = {
        let mut probe = seated()?;
        variant(&mut probe)
    };
    let mut passed = true;
    for chain in chains() {
        let mut intact_half = None;
        for (state, cut) in [("intact", vec![]), ("AOL cut", vec!["mcl_anterior_bundle"])] {
            let (steps, failed) = solitro(chain, &cut)?;
            let label = format!("Solitro [{variant_name}] {} {state}", chain.name());
            for s in &steps {
                println!(
                    "{label} {:.1} N·m: valgus {:+.2}° (actuator {:+.2}°), flexion {:+.1}°; slides ant {:+.2} prox {:+.2} lat {:+.2} mm; notch gap coronoid half {:+.3}, olecranon half {:+.3} mm; humero-ulnar {:.1} N, radiocapitellar {:.1} N; PB strain {:+.2} %, tension {:.1} N",
                    s.moment,
                    s.valgus,
                    s.actuator,
                    s.flexion,
                    s.slides[0],
                    s.slides[1],
                    s.slides[2],
                    s.gaps.0,
                    s.gaps.1,
                    s.humeroulnar,
                    s.radial,
                    100.0 * s.pb_strain,
                    s.pb_tension,
                );
            }
            if let Some(why) = &failed {
                println!("{label}: {why} FAIL");
            }
            let complete = failed.is_none() && steps.len() == 11;
            let fitted = complete.then(|| slope(&steps, |s| s.valgus));
            let at = |m: f64| {
                steps
                    .iter()
                    .find(|s| (s.moment - m).abs() < 1e-9)
                    .map(|s| s.valgus)
            };
            if state == "intact" {
                intact_half = at(0.5);
                println!(
                    "{label}: slope {} N·m/° (solitro2021 1.52 ± 0.51; R18h's series-corrected 2.0-2.4)",
                    fitted.map_or("-".into(), |v| format!("{v:.2}")),
                );
                continue;
            }
            let above = at(5.0).zip(intact_half).map(|(a, i)| a - i);
            let tension = steps.last().filter(|_| complete).map(|s| s.pb_tension);
            let slope_ok = fitted.is_some_and(|v| (0.94..=1.58).contains(&v));
            let corrected_ok = fitted.is_some_and(|v| (1.6..=1.8).contains(&v));
            let angle_ok = above.is_some_and(|v| (4.89..=10.13).contains(&v));
            let tie_ok = tension.is_some_and(|t| t < 158.9);
            println!(
                "{label}: slope {} N·m/° against solitro2021 0.94-1.58 {} and R18h's series-corrected 1.6-1.8 {}; at 5 N·m {}° above intact 0.5 N·m (4.9-10.1) {}; PB tension at 5 N·m {} N (< 158.9) {}",
                fitted.map_or("-".into(), |v| format!("{v:.2}")),
                mark(slope_ok),
                mark(corrected_ok),
                above.map_or("-".into(), |v| format!("{v:.1}")),
                mark(angle_ok),
                tension.map_or("-".into(), |v| format!("{v:.1}")),
                mark(tie_ok),
            );
            if asserted(chain) {
                passed &= slope_ok && angle_ok && tie_ok;
            } else if matches!(
                chain,
                Chain::Closed {
                    height_free: true,
                    ..
                }
            ) {
                println!("{label}: printed, not asserted: {HEIGHT_FREE_IS_NOT_SOLITRO}");
            }
        }
    }
    assert!(passed, "Solitro's rig: see the rows marked FAIL");
    Ok(())
}
