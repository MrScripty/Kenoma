//! Why the elbow moment differs on the labelled volume's surfaces (round
//! P18, `docs/plans/accurate-arm-baseline/reports/p18-volume-moment.md`).
//!
//! Round P13 found that with `TISSUE_PATH=surfaces=volume` the curl's
//! elbow moment after its first 12 steps is about half the atlas's. These
//! measurements take that moment apart, body by body:
//!
//! - `the_bodies_as_built_side_by_side`: for the atlas and the volume
//!   definitions, each body's lattice, bound and tied nodes by link, the
//!   footprints' vertices and areas, the fill of its cubes, its volumes, its
//!   fibre and tendon facts, and the line muscle the controller reasons
//!   with;
//! - `measure_the_moment_body_by_body`: the curl's setup and first steps
//!   (as `solver_cost.rs`), printing after the first balance, the turn and
//!   every step each body's activation, pull, share of the elbow moment
//!   through its attachments and through its contact with each bone, its
//!   line muscle's tension and moment arm, and the totals.
//!
//! Both are ignored tests; run them optimised:
//!
//! ```text
//! cargo measure -p biomech_arm --test volume_moment -- --ignored --nocapture --test-threads 1
//! ```
//!
//! `TISSUE_PATH` chooses the surfaces and the solver's ways as everywhere
//! (`surfaces=volume`, `interfaces=shared`, ...), `SOLVER_STEPS` the steps
//! (12) and `SOLVER_SPACING` the lattice spacing (0.008 m).

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;

use biomech::multibody::Multibody;
use biomech::tissue::material::FibreLaw;
use biomech::tissue::regions::Region;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_arm::{BodySettings, Contact, MuscleContact, SolveSettings, TissueArm};
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::tissue_elbow::{CurlPlan, ElbowError, ElbowSettings, TissueElbow};
use biomech_arm::tissue_surfaces::TissueSurfaces;
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;
use nalgebra::{DVector, Vector3, Vector6};

/// The lattice spacing, 8 mm unless `SOLVER_SPACING` (metres) says.
fn spacing() -> Result<f64, Box<dyn Error>> {
    Ok(match std::env::var("SOLVER_SPACING") {
        Ok(text) => text.parse()?,
        Err(_) => 0.008,
    })
}

/// The elbow's share of a force and its moment about `link`'s origin (both
/// in world coordinates) applied to `link`, in newton metres.
fn elbow_share(
    skeleton: &Multibody,
    q: &DVector<f64>,
    link: usize,
    force: &Vector3<f64>,
    moment: &Vector3<f64>,
) -> Result<f64, Box<dyn Error>> {
    let kinematics = skeleton.kinematics(q)?;
    let to_link = kinematics.rotation(link)?.transpose();
    let (m, f) = (to_link * moment, to_link * force);
    let mut external = vec![Vector6::zeros(); skeleton.link_count()];
    external[link] = Vector6::new(m.x, m.y, m.z, f.x, f.y, f.z);
    Ok(skeleton.generalized_force(q, &external)?[0])
}

/// The name of each link of the arm's skeleton, from the arm's bodies.
fn link_names(elbow: &TissueElbow) -> Vec<String> {
    let mut names = vec![String::new(); elbow.model.skeleton().link_count()];
    for body in &elbow.arm.bodies {
        if let Some(slot) = names.get_mut(body.link) {
            if slot.is_empty() {
                *slot = body.name.clone();
            }
        }
    }
    names
}

#[test]
fn both_surfaces_bind_the_long_head_to_the_humerus_only_by_its_tendon_of_origin() -> TestResult {
    // Round P18: on the volume's surfaces the long head of biceps touches
    // the humerus with its internal and distal tendons as well; bound there,
    // they took 117 of the 190 N of its belly off before the radius after
    // the curl's first 12 steps. Its definition binds only the tendon of
    // origin, as the rule behind `held_on` means. Tissue round 13 (owner,
    // 2026-11-18): the atlas's definition too, where the rule bound 6 nodes
    // of the belly's first station to the humerus.
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    for surfaces in [TissueSurfaces::Volume, TissueSurfaces::Atlas] {
        let tissue = surfaces.definition()?;
        let muscle = tissue.muscle("biceps_long").ok_or("no long head")?;
        assert!(muscle.held_tendon_of_origin_only, "{surfaces:?}");
        let line =
            biomech_arm::tissue_arm::line_definition(&definition, &tissue, &["biceps_long"])?
                .holding(&biomech_arm::tissue_elbow::HELD_JOINTS);
        let arm = biomech_arm::Arm::assemble(line, biomech::model::Tendon::Rigid)?;
        let body = biomech_arm::tissue_arm::MuscleBody::build(
            &arm,
            &tissue,
            muscle,
            &BodySettings::with_spacing(0.008),
        )?;
        let humerus = arm.body("humerus").ok_or("no humerus")?.link;
        let belly_start = (0..body.lattice.cells().len())
            .filter(|&cell| body.regions.cells[cell] == Region::Muscle)
            .map(|cell| body.station_of_cube[cell])
            .min()
            .ok_or("no belly")?;
        // A node is bound through the cubes it is a corner of; one shared
        // with a belly cube may lie a station into the belly, none further.
        let on_humerus: Vec<usize> = body
            .attachments
            .iter()
            .filter(|a| a.link == humerus)
            .map(|a| body.stations.station_of(body.field.potential()[a.node]))
            .collect();
        assert!(!on_humerus.is_empty(), "the tendon in the groove is bound");
        let furthest = on_humerus.iter().copied().max().unwrap_or(0);
        assert!(
            furthest <= belly_start + 1,
            "a node bound to the humerus at station {furthest}, the belly starting at {belly_start}"
        );
    }
    Ok(())
}

#[test]
#[ignore = "a diagnosis: builds the nine bodies twice, about a minute optimised"]
fn the_bodies_as_built_side_by_side() -> TestResult {
    let spacing = spacing()?;
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    for surfaces in [TissueSurfaces::Atlas, TissueSurfaces::Volume] {
        let tissue = surfaces.definition()?;
        let elbow = TissueElbow::new(
            &definition,
            &tissue,
            &Contact {
                bones: true,
                muscles: MuscleContact::Near,
            },
            &BodySettings::with_spacing(spacing),
            &SolveSettings::default(),
            ElbowSettings::default(),
        )?;
        println!(
            "\n## {surfaces:?} surfaces, {:.0} mm lattice",
            spacing * 1e3
        );
        print_bodies(&elbow, &tissue)?;
    }
    Ok(())
}

/// Each body's facts as built (see the module description).
fn print_bodies(elbow: &TissueElbow, tissue: &TissueDefinition) -> TestResult {
    let links = link_names(elbow);
    let arm: &TissueArm = &elbow.bodies;
    println!(
        "pairs in contact: {}",
        arm.pairs
            .iter()
            .map(|(a, b)| format!("{}/{}", arm.bodies[*a].name, arm.bodies[*b].name))
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!(
        "| body | nodes | cubes | muscle cubes | internal-tendon cubes | fill: mean, cubes under 0.25 | \
         lattice ÷ surface volume | muscle volume cm³ | bound nodes by link | tied nodes | \
         surface points, active in contact | origin vertices, cm² | insertion vertices, cm² | \
         held vertices, cm² | length, origin tendon, belly, insertion tendon mm | fibre angle | \
         optimal lengths mm | line F₀ N, L₀ mm, slack mm |"
    );
    println!("|{}", "---|".repeat(18));
    for (index, info) in arm.bodies.iter().enumerate() {
        let Some(body) = arm.tissue.body(index) else {
            continue;
        };
        let muscle = tissue
            .muscle(&info.name)
            .ok_or_else(|| format!("{} is not in the definition", info.name))?;
        // Bound nodes by link, and by where along the body they lie: before
        // the belly's first station, in the belly, beyond its last.
        let mut by_link: Vec<(usize, [usize; 3])> = Vec::new();
        let (first, last) = info.belly_stations.unwrap_or((0, usize::MAX));
        for attachment in &body.attachments {
            let station = info.station_of_node[attachment.node];
            let part = if station < first {
                0
            } else if station <= last {
                1
            } else {
                2
            };
            match by_link
                .iter_mut()
                .find(|(link, _)| *link == attachment.link)
            {
                Some(entry) => entry.1[part] += 1,
                None => {
                    let mut counts = [0; 3];
                    counts[part] = 1;
                    by_link.push((attachment.link, counts));
                }
            }
        }
        let bound = by_link
            .iter()
            .map(|(link, [o, b, i])| format!("{} {} ({o}/{b}/{i})", links[*link], o + b + i))
            .collect::<Vec<_>>()
            .join(", ");
        let cubes = body.solid.elements().len();
        let fills: Vec<f64> = (0..cubes).map(|cube| body.solid.weight(cube)).collect();
        let mean_fill = fills.iter().sum::<f64>() / cubes.max(1) as f64;
        let thin = fills.iter().filter(|&&w| w < 0.25).count();
        let muscle_cubes = info
            .regions
            .iter()
            .filter(|r| **r == Region::Muscle)
            .count();
        let (points, active, areas) = body.touch.as_ref().map_or((0, 0, Vec::new()), |t| {
            (
                t.surface.points.len(),
                t.active.iter().filter(|a| **a).count(),
                t.surface.areas.clone(),
            )
        });
        let area = |vertices: &[u32]| -> f64 {
            vertices
                .iter()
                .map(|&v| areas.get(v as usize).copied().unwrap_or(0.0))
                .sum::<f64>()
                * 1e4
        };
        let held: Vec<u32> = muscle
            .held
            .iter()
            .flat_map(|h| h.vertices.iter().copied())
            .collect();
        let f = &info.facts;
        let p = &info.line.parameters;
        println!(
            "| {} | {} | {} | {muscle_cubes} | {} | {mean_fill:.3}, {thin} | {:.4} | {:.1} | {bound} | \
             {} | {points}, {active} | {}, {:.2} | {}, {:.2} | {}, {:.2} | {:.1}, {:.1}, {:.1}, {:.1} | \
             {:.1}° | {:.1}, {:.1}, {:.1} | {:.1}, {:.1}, {:.1} |",
            info.name,
            f.nodes,
            f.cubes,
            f.internal_tendon_cubes,
            f.volume_ratio,
            f.muscle_volume * 1e6,
            f.tied_nodes,
            muscle.origin.vertices.len(),
            area(&muscle.origin.vertices),
            muscle.insertion.vertices.len(),
            area(&muscle.insertion.vertices),
            held.len(),
            area(&held),
            f.length * 1e3,
            f.origin_tendon * 1e3,
            f.belly * 1e3,
            f.insertion_tendon * 1e3,
            f.mean_fibre_angle.to_degrees(),
            f.optimal_lengths[0] * 1e3,
            f.optimal_lengths[1] * 1e3,
            f.optimal_lengths[2] * 1e3,
            p.max_isometric_force,
            p.optimal_fiber_length * 1e3,
            p.tendon_slack_length * 1e3,
        );
    }
    Ok(())
}

#[test]
#[ignore = "a measurement: the curl's setup and first steps, 5-60 minutes optimised"]
fn measure_the_moment_body_by_body() -> TestResult {
    let spacing = spacing()?;
    let tissue = common::solver::tissue_definition()?;
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let mut elbow = TissueElbow::new(
        &definition,
        &tissue,
        &Contact {
            bones: true,
            muscles: MuscleContact::Near,
        },
        &BodySettings::with_spacing(spacing),
        &SolveSettings::default(),
        ElbowSettings {
            load: 2.0,
            ..ElbowSettings::default()
        },
    )?;
    elbow.bodies.tissue.path = common::solver::tissue_path()?;
    elbow.give_tissue_mass(&common::solver::tissue_mass()?)?;
    elbow.give_tissue_damping(&common::solver::tissue_damping()?)?;
    print_bodies(&elbow, &tissue)?;
    // The bones' links, in the order of the obstacles.
    let bone_links: Vec<usize> = tissue
        .bones
        .iter()
        .map(|bone| {
            elbow
                .arm
                .body(&bone.body)
                .map(|b| b.link)
                .ok_or_else(|| format!("no body {}", bone.body))
        })
        .collect::<Result<_, _>>()?;

    elbow.start()?;
    print_moments("first balance", &elbow, &bone_links)?;
    let plan = CurlPlan::atlas_lift();
    let resting = elbow.activations.clone();
    elbow.bring(plan.from, &resting, 0.01)?;
    print_moments("turned", &elbow, &bone_links)?;

    let steps: usize = std::env::var("SOLVER_STEPS")
        .ok()
        .and_then(|text| text.parse().ok())
        .unwrap_or(12);
    let mut taken = 0;
    let mut failed = None;
    let outcome = elbow.follow(&plan, |sample, elbow| {
        if sample.time > 0.0 {
            taken += 1;
            println!(
                "\nstep {taken}: {:.6}°, moment {:.6} N·m, line moment {:.6} N·m, wanted \
                 {:.6} N·m, model error {:.6} N·m",
                sample.q.to_degrees(),
                sample.moment,
                sample.line_moment,
                sample.wanted_moment,
                sample.model_error,
            );
            if let Err(error) = print_moments(&format!("step {taken}"), elbow, &bone_links) {
                failed = Some(error.to_string());
            }
        }
        if taken >= steps {
            return Err(ElbowError::NotAnElbow { found: usize::MAX });
        }
        Ok(())
    });
    match outcome {
        Err(ElbowError::NotAnElbow { found }) if found == usize::MAX => {}
        Err(error) => return Err(error.into()),
        Ok(_) => {}
    }
    if let Some(error) = failed {
        return Err(error.into());
    }
    Ok(())
}

/// Each body's share of the elbow moment now (see the module description).
fn print_moments(phase: &str, elbow: &TissueElbow, bone_links: &[usize]) -> TestResult {
    let Some(load) = &elbow.load else {
        return Ok(());
    };
    let links = link_names(elbow);
    let skeleton = elbow.model.skeleton();
    let q = DVector::from_element(1, elbow.q);
    // The line model in the same state at the same activations.
    let mut line_activations = vec![0.0; elbow.model.muscles().len()];
    for (body, a) in elbow.bodies.bodies.iter().zip(&elbow.activations) {
        line_activations[body.line.index] = *a;
    }
    let state = elbow.model.pack(
        &q,
        &DVector::from_element(1, elbow.qd),
        &line_activations,
        &[],
    )?;
    let evaluation = elbow.model.evaluate(&state, &line_activations)?;
    println!(
        "{phase}: elbow {:.4}°, tissue moment {:.4} N·m (of it by contact with bone {:.4}), \
         line moment {:.4} N·m",
        elbow.q.to_degrees(),
        load.joint_forces[0],
        load.contact_joint_forces[0],
        evaluation.muscle_joint_forces[0]
    );
    println!(
        "| body | activation | attachments: link nodes |F| N moment N·m | contact: bone |F| N \
         moment N·m (touching) | ties |F| N | body moment N·m | line tension N | line arm mm | line \
         moment N·m |"
    );
    println!("|{}", "---|".repeat(10));
    let (mut sum_attached, mut sum_contact) = (0.0, 0.0);
    let mut notes = Vec::new();
    // The tension each body carries along itself, station by station
    // (`TissueArm::slab_account`), and where its bound nodes take it off.
    let node_forces = elbow.bodies.tissue.node_forces(
        skeleton,
        &q,
        &elbow.bodies.activations(&elbow.activations),
    )?;
    let mut profiles = Vec::new();
    for (index, info) in elbow.bodies.bodies.iter().enumerate() {
        let Some(slabs) = node_forces
            .get(index)
            .and_then(|forces| elbow.bodies.slab_account(index, forces))
        else {
            continue;
        };
        let (first, last) = info.belly_stations.unwrap_or((0, usize::MAX));
        let in_belly = slabs
            .iter()
            .filter(|s| s.station >= first && s.station <= last)
            .map(|s| s.carried_after)
            .fold(f64::NEG_INFINITY, f64::max);
        let bound: Vec<String> = slabs
            .iter()
            .filter(|s| s.bound_nodes > 0)
            .map(|s| {
                format!(
                    "{}{}:{:+.1}({})",
                    if s.station < first {
                        "o"
                    } else if s.station <= last {
                        "b"
                    } else {
                        "i"
                    },
                    s.station,
                    s.binding,
                    s.bound_nodes
                )
            })
            .collect();
        profiles.push(format!(
            "  {}: largest tension in the belly {in_belly:.1} N, carried into the last station \
             {:.1} N; binding by station (part, station: N toward the origin (nodes)): {}",
            info.name,
            slabs.last().map_or(0.0, |s| s.carried_before),
            bound.join(" ")
        ));
    }
    for (index, (info, found)) in elbow.bodies.bodies.iter().zip(&load.bodies).enumerate() {
        let mut attached = Vec::new();
        let mut body_moment = 0.0;
        for entry in &found.attachments {
            let share = elbow_share(skeleton, &q, entry.link, &entry.force, &entry.moment)?;
            body_moment += share;
            sum_attached += share;
            attached.push(format!(
                "{} {} {:.1} {:+.4}",
                links[entry.link],
                entry.nodes,
                entry.force.norm(),
                share
            ));
        }
        let mut contact = Vec::new();
        for reaction in &found.obstacles {
            let link = bone_links[reaction.obstacle];
            // The reaction is what the body does to the bone.
            let share = elbow_share(skeleton, &q, link, &reaction.force, &reaction.moment)?;
            body_moment += share;
            sum_contact += share;
            if reaction.force.norm() > 1e-6 {
                contact.push(format!(
                    "{} {:.1} {:+.4} ({})",
                    elbow.bodies.obstacles[reaction.obstacle],
                    reaction.force.norm(),
                    share,
                    reaction.touching
                ));
            }
        }
        let ties: f64 = found.ties.iter().map(|t| t.force.norm()).sum();
        // What the body presses on its neighbours with, and its fibres:
        // the volume-weighted mean stretch and active stress (the belly
        // law's stress less its stress at no activation) over the muscle
        // cubes' points, and that stress times the mean belly area.
        let pressed: Vec<String> = found
            .bodies
            .iter()
            .filter(|r| r.force.norm() > 0.5)
            .map(|r| {
                format!(
                    "{} {:.1}",
                    elbow.bodies.bodies[r.other].name,
                    r.force.norm()
                )
            })
            .collect();
        let (mut weight, mut stretch, mut stress) = (0.0, 0.0, 0.0);
        if let Some(body) = elbow.bodies.tissue.body(index) {
            let history = body
                .solid
                .fibre_history(elbow.bodies.tissue.positions(index), 1.0)?;
            for (cube, points) in history.stretches().iter().enumerate() {
                let Some(Some(law)) = info.fibres.get(cube) else {
                    continue;
                };
                let volume = body.solid.weight(cube);
                for (point, share) in body.solid.point_shares(cube).iter().enumerate() {
                    let w = volume * share;
                    let s = points[point];
                    weight += w;
                    stretch += w * s;
                    stress += w
                        * (law.response(s, elbow.activations[index]).stress
                            - law.response(s, 0.0).stress);
                }
            }
        }
        let (stretch, stress) = (stretch / weight.max(1e-30), stress / weight.max(1e-30));
        notes.push(format!(
            "  {}: presses on {}; fibres: mean stretch {stretch:.4}, mean active stress {:.1} kPa, \
             times the mean belly area {:.1} N",
            info.name,
            pressed.join(", "),
            stress * 1e-3,
            stress * info.facts.mean_belly_area
        ));
        let report = &evaluation.muscles[info.line.index];
        let tension = report.state.tendon_force;
        let arm = report.moment_arms[0];
        println!(
            "| {} | {:.4} | {} | {} | {ties:.1} | {body_moment:+.4} | {tension:.1} | {:.2} | {:+.4} |",
            info.name,
            elbow.activations[index],
            attached.join("; "),
            contact.join("; "),
            arm * 1e3,
            tension * arm,
        );
    }
    println!(
        "sum of the bodies: attachments {sum_attached:+.4} N·m, contact {sum_contact:+.4} N·m, \
         together {:+.4} N·m",
        sum_attached + sum_contact
    );
    for note in notes.iter().chain(&profiles) {
        println!("{note}");
    }
    Ok(())
}
