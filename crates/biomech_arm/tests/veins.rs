//! Vessels round 3: the deep veins as compressible channels read from the
//! tissue elbow (`biomech_arm::veins`). One static state per flexor
//! activation named in `VEIN_ACTIVATIONS` (default 0.02, 0.3 and 0.6; the
//! other bodies at rest), the arm upright and hanging, on the lattice
//! spacing `TISSUE_SPACING` (default 8 mm); for each, every deep vein's
//! lumen volume against its resting supine volume, how many stations are
//! under half their area, and the transmural pressure range.
//!
//! The coupling reads the tissue and changes nothing in it, so the states
//! are those of `tests/tissue_stress.rs`.
//!
//! ```text
//! cargo test --profile measure --features biomech/parallel -p biomech_arm \
//!     --test veins -- --ignored --nocapture
//! ```

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::time::Instant;

use biomech::vessel::hydrostatic::MMHG;
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_arm::{BodySettings, Contact, MuscleContact, SolveSettings};
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::tissue_elbow::{ElbowSettings, TissueElbow};
use biomech_arm::tissue_stress::StressRecorder;
use biomech_arm::veins::{summary, VeinBinding, VeinSet};
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;
use nalgebra::DVector;

const FLEXORS: [&str; 4] = [
    "biceps_long",
    "biceps_short",
    "brachialis",
    "brachioradialis",
];

#[test]
#[ignore = "a measurement that takes several minutes per state"]
fn measure_the_deep_veins_in_the_tissue_elbow() -> TestResult {
    // the staging measurement: it reads the veins whatever `veins=` says
    // (off by default until the coupling meets the measurements)
    println!(
        "veins setting in TISSUE_PATH: {:?}",
        common::solver::veins()?
    );
    let spacing: f64 = std::env::var("TISSUE_SPACING")
        .unwrap_or_else(|_| "0.008".into())
        .parse()?;
    let levels: Vec<f64> = std::env::var("VEIN_ACTIVATIONS")
        .unwrap_or_else(|_| "0.02,0.3,0.6".into())
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let tissue = TissueDefinition::atlas()?;
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let started = Instant::now();
    let mut elbow = TissueElbow::new(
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
    let veins = VeinSet::atlas()?;
    // bound in the atlas pose, where the bodies are built
    let binding = VeinBinding::new(&veins, &elbow.bodies);
    let counts = binding.counts();
    println!(
        "\nspacing {:.1} mm; stations inside a body {}, against a body's wall {}, free {}",
        spacing * 1e3,
        counts.inside,
        counts.wall,
        counts.free
    );
    for (vein, readings) in veins.veins.iter().zip(&binding.readings) {
        let inside = readings
            .iter()
            .filter(|r| matches!(r, biomech_arm::veins::Reading::Inside { .. }))
            .count();
        let free = readings
            .iter()
            .filter(|r| matches!(r, biomech_arm::veins::Reading::Free))
            .count();
        println!(
            "  {}: {} stations, {inside} inside, {} against a wall, {free} free",
            vein.channel.name,
            readings.len(),
            readings.len() - inside - free
        );
    }
    println!("free of tissue (interstitial pressure only):");
    for line in summary(&veins, &veins.free()?) {
        println!("  {line}");
    }
    elbow.start()?;
    let recorder = StressRecorder::new(&elbow.bodies)?.with_lattice();
    for level in levels {
        let activations: Vec<f64> = elbow
            .bodies
            .bodies
            .iter()
            .map(|body| {
                if FLEXORS.contains(&body.name.as_str()) {
                    level
                } else {
                    elbow.activations[0].min(0.02)
                }
            })
            .collect();
        let angle = elbow.q;
        elbow.bring(angle, &activations, 0.01)?;
        let frame = recorder.frame(
            &elbow.bodies,
            elbow.model.skeleton(),
            &DVector::from_element(1, elbow.q),
            &elbow.activations,
        )?;
        let (_, outside) = binding.read(&veins, &elbow.bodies, &frame)?;
        let states = binding.states(&veins, &elbow.bodies, &frame)?;
        println!(
            "\nflexors at {level:.2}, elbow {:.1}°, {:.0} s:",
            elbow.q.to_degrees(),
            started.elapsed().as_secs_f64()
        );
        for ((line, out), readings) in summary(&veins, &states)
            .iter()
            .zip(&outside)
            .zip(&binding.readings)
        {
            let lo = out.iter().copied().fold(f64::INFINITY, f64::min) / MMHG;
            let hi = out.iter().copied().fold(f64::NEG_INFINITY, f64::max) / MMHG;
            let mean = out.iter().sum::<f64>() / out.len().max(1) as f64 / MMHG;
            // the normal contact pressure the solver finds at the wall points
            // (the larger of bone and muscle contact), for comparison
            let contact: Vec<f64> = readings
                .iter()
                .filter_map(|r| match r {
                    biomech_arm::veins::Reading::Wall { points, .. } => Some(
                        points
                            .iter()
                            .map(|&(b, i)| {
                                let c = &frame[b].channels;
                                c[c.len() - 2][i].max(c[c.len() - 1][i])
                            })
                            .fold(0.0, f64::max),
                    ),
                    _ => None,
                })
                .collect();
            let contact_max = contact.iter().copied().fold(0.0, f64::max) / MMHG;
            let contact_mean = contact.iter().sum::<f64>() / contact.len().max(1) as f64 / MMHG;
            println!(
                "  {line}; outside {lo:.1} to {hi:.1} mmHg (mean {mean:.1}); wall contact \
                 pressure mean {contact_mean:.1}, largest {contact_max:.1} mmHg"
            );
        }
    }
    Ok(())
}

/// The epicondylar line's height (world y, m): the mean of the two
/// epicondyles of the atlas humerus.
fn epicondylar_height() -> Result<f64, Box<dyn std::error::Error>> {
    let file: serde_json::Value = serde_json::from_str(biomech_arm::veins::ATLAS_LANDMARKS_JSON)?;
    let mut heights = Vec::new();
    for entry in file["landmarks"].as_array().ok_or("no landmarks")? {
        if entry["bone"] == "humerus"
            && (entry["landmark"] == "medial_epicondyle"
                || entry["landmark"] == "lateral_epicondyle")
        {
            let z = entry["release4_mesh_m"][2].as_f64().ok_or("no z")?;
            heights.push(z);
        }
    }
    if heights.len() != 2 {
        return Err("two epicondyles".into());
    }
    // the atlas's z (up) is the world's y
    Ok(0.5 * (heights[0] + heights[1]))
}

/// Brings the elbow's bodies to rest (every body at the resting 0.02) and
/// takes that balance as the channels' measured shape
/// (`WallReader::settle`), printing how far the first balance moved the
/// channels' walls from the built shape.
fn settle_at_rest(
    elbow: &mut TissueElbow,
    reader: &mut biomech_arm::veins::WallReader,
    veins: &VeinSet,
    binding: &VeinBinding,
) -> TestResult {
    let rest: Vec<f64> = elbow
        .bodies
        .bodies
        .iter()
        .map(|_| elbow.activations[0].min(0.02))
        .collect();
    let angle = elbow.q;
    elbow.bring(angle, &rest, 0.01)?;
    let shares = reader.settle(veins, binding, &elbow.bodies)?;
    for ((vein, readings), shares) in veins.veins.iter().zip(&binding.readings).zip(&shares) {
        let mut on: Vec<f64> = readings
            .iter()
            .zip(shares)
            .filter(|(r, _)| matches!(r, biomech_arm::veins::Reading::Walls { .. }))
            .map(|(_, s)| *s)
            .collect();
        if on.is_empty() {
            continue;
        }
        on.sort_by(f64::total_cmp);
        println!(
            "  {}: the resting balance leaves its wall stations {:.2} to {:.2} (median {:.2}) of \
             their built room",
            vein.channel.name,
            on[0],
            on[on.len() - 1],
            on[on.len() / 2]
        );
    }
    Ok(())
}

/// Vessels round 4: the deep veins on their channels' walls in the labelled
/// volume's bodies (`surfaces=volume`, `tissue-volume.json`'s
/// `channel_walls`), each station's outside pressure the normal traction of
/// its wall (`biomech_arm::veins::WallReader`). One static state per
/// activation of the flexors in `VEIN_ACTIVATIONS` (default 0.02 and 0.3),
/// the other bodies at rest, the arm hanging, on `TISSUE_SPACING` (8 mm).
///
/// Asserted against vessels round 3's measured targets, like for like:
///
/// - **resting lumen**: the brachial pair at `shima1992`'s site A′, 5 cm
///   above the epicondylar line, at rest, supine with the arm at heart
///   level (the resting supine venous pressure at every station): within
///   2.7 ± 0.75 mm (59 cadaver sides, the lumen's circumference over π);
/// - **distension when hanging**: the same stations, supine with the arm
///   hanging (the blood column down from the shoulder's centre,
///   `cappelletti2022`'s posture), against the arm at heart level: the
///   area rise between the basilic and cephalic veins' 27.2 % and 41.8 %
///   (`cappelletti2022`, 30 adults; a transfer from the superficial veins,
///   as in vessels round 3: no deep-vein posture study is known).
///
/// The rise of the outside pressure with activation (`vedsted2006`, 30–42
/// mmHg in biceps at 10–20 % MVC) is printed: it is an abstract, a lead.
///
/// ```text
/// TISSUE_PATH=surfaces=volume cargo measure -p biomech_arm --test veins -- \
///     --ignored --nocapture measure_the_deep_veins_on_their_channel_walls
/// ```
#[test]
#[ignore = "a measurement that takes several minutes per state"]
fn measure_the_deep_veins_on_their_channel_walls() -> TestResult {
    use biomech::vessel::channel::VenousPressure;
    use biomech_arm::tissue_surfaces::TissueSurfaces;
    use biomech_arm::veins::WallReader;

    let spacing: f64 = std::env::var("TISSUE_SPACING")
        .unwrap_or_else(|_| "0.008".into())
        .parse()?;
    let levels: Vec<f64> = std::env::var("VEIN_ACTIVATIONS")
        .unwrap_or_else(|_| "0.02,0.3".into())
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let tissue = TissueSurfaces::Volume.definition()?;
    assert!(
        !tissue.channel_walls.is_empty(),
        "tissue-volume.json has no channel walls: rebuild it (arm_volume, arm_builder --volume)"
    );
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let started = Instant::now();
    let mut elbow = TissueElbow::new(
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
    let veins = VeinSet::atlas()?;
    let binding = VeinBinding::from_walls(&veins, &elbow.bodies, &tissue.channel_walls)?;
    let counts = binding.counts();
    println!(
        "\nvolume surfaces, spacing {:.1} mm, {} channel walls; stations on a wall {}, free {}",
        spacing * 1e3,
        tissue.channel_walls.len(),
        counts.walls,
        counts.free
    );
    // The brachial pair's stations at shima1992's site A′.
    let site = epicondylar_height()? + 0.05;
    let at_site: Vec<usize> = veins.veins[..2]
        .iter()
        .map(|v| {
            (0..v.positions.len())
                .min_by(|&a, &b| {
                    (v.positions[a].y - site)
                        .abs()
                        .total_cmp(&(v.positions[b].y - site).abs())
                })
                .unwrap_or(0)
        })
        .collect();
    for (vein, readings) in veins.veins.iter().zip(&binding.readings) {
        let on_wall = readings
            .iter()
            .filter(|r| matches!(r, biomech_arm::veins::Reading::Walls { .. }))
            .count();
        println!(
            "  {}: {} stations, {on_wall} on a wall",
            vein.channel.name,
            readings.len()
        );
    }
    for (v, &s) in at_site.iter().enumerate() {
        println!(
            "  site A′ of {}: station {s}, {} a wall",
            veins.veins[v].channel.name,
            if matches!(
                binding.readings[v][s],
                biomech_arm::veins::Reading::Walls { .. }
            ) {
                "on"
            } else {
                "not on"
            }
        );
    }
    let mut reader = WallReader::new(&elbow.bodies, &binding)?;
    elbow.start()?;
    settle_at_rest(&mut elbow, &mut reader, &veins, &binding)?;
    let supine = veins.clone().with_venous(VenousPressure::supine());
    let mut resting: Option<(f64, f64)> = None;
    for level in levels {
        let activations: Vec<f64> = elbow
            .bodies
            .bodies
            .iter()
            .map(|body| {
                if FLEXORS.contains(&body.name.as_str()) {
                    level
                } else {
                    elbow.activations[0].min(0.02)
                }
            })
            .collect();
        let angle = elbow.q;
        elbow.bring(angle, &activations, 0.01)?;
        let reading = reader.read(&veins, &binding, &elbow.bodies, &elbow.activations)?;
        let (positions, outside) = &reading.stations;
        let hanging = veins.states(positions, outside)?;
        println!(
            "\nflexors at {level:.2}, elbow {:.1}°, {:.0} s; upright, the arm hanging:",
            elbow.q.to_degrees(),
            started.elapsed().as_secs_f64()
        );
        for ((line, walls), out) in summary(&veins, &hanging)
            .iter()
            .zip(&reading.walls)
            .zip(outside)
        {
            let on: Vec<f64> = walls
                .iter()
                .zip(out)
                .filter(|(w, _)| w.is_some())
                .map(|(_, p)| p / MMHG)
                .collect();
            let held = on.iter().filter(|p| **p > 0.0).count();
            let hi = on.iter().copied().fold(0.0, f64::max);
            let rooms: Vec<f64> = walls.iter().flatten().map(|w| w.room / w.free).collect();
            let room_lo = rooms.iter().copied().fold(f64::INFINITY, f64::min);
            let room_hi = rooms.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let tractions: Vec<f64> = walls.iter().flatten().map(|w| w.traction / MMHG).collect();
            let t_lo = tractions.iter().copied().fold(f64::INFINITY, f64::min);
            let t_hi = tractions.iter().copied().fold(f64::NEG_INFINITY, f64::max);
            let faces_lo = walls
                .iter()
                .flatten()
                .map(|w| w.lowest / MMHG)
                .fold(f64::INFINITY, f64::min);
            let faces_hi = walls
                .iter()
                .flatten()
                .map(|w| w.highest / MMHG)
                .fold(f64::NEG_INFINITY, f64::max);
            println!(
                "  {line}\n    {} wall stations: room {room_lo:.2} to {room_hi:.2} of the free \
                 lumen; {held} held by their walls, at up to {hi:.1} mmHg; (diagnostic) the \
                 recovered traction {t_lo:.1} to {t_hi:.1} mmHg by station, {faces_lo:.1} to \
                 {faces_hi:.1} by face",
                on.len()
            );
        }
        // Supine, the arm at heart level, and supine with the arm hanging,
        // at site A′ of the brachial pair: the lumen is the free lumen at
        // the posture's venous pressure, or the channel's room if that is
        // less (the walls then hold it there).
        let mut diameters = Vec::new();
        let mut rises = Vec::new();
        for (v, &s) in at_site.iter().enumerate() {
            let reference = veins.veins[v].channel.stations[s].reference_area;
            let room = reading.walls[v][s].map_or(f64::INFINITY, |w| w.room);
            let lumen = |venous: f64| (reference * supine.law.area_ratio(venous)).min(room);
            let heart = supine.venous.at_heart_level;
            let hanging = supine
                .venous
                .at_depth(supine.heart_height - positions[v][s].y);
            let (flat, down) = (lumen(heart), lumen(hanging));
            let d = 2.0 * (flat / std::f64::consts::PI).sqrt() * 1e3;
            diameters.push(d);
            rises.push(down / flat - 1.0);
            println!(
                "  {} at site A′ (station {s}): room {} mm²; supine at heart level {d:.2} mm \
                 across; arm hanging (venous {:.1} mmHg) area +{:.1} %",
                veins.veins[v].channel.name,
                if room.is_finite() {
                    format!("{:.2}", room * 1e6)
                } else {
                    "unbounded (no wall)".into()
                },
                hanging / MMHG,
                100.0 * (down / flat - 1.0)
            );
        }
        let mean = |list: &[f64]| list.iter().sum::<f64>() / list.len() as f64;
        if resting.is_none() {
            resting = Some((mean(&diameters), mean(&rises)));
        }
    }
    let (diameter, rise) = resting.ok_or("no state")?;
    println!(
        "\nat rest: the brachial pair at site A′ {diameter:.2} mm across (shima1992 2.7 ± 0.75); \
         area +{:.1} % with the arm hanging (cappelletti2022 27.2–41.8 %)",
        100.0 * rise
    );
    assert!(
        (diameter - 2.7).abs() <= 0.75,
        "resting lumen {diameter:.2} mm"
    );
    assert!(
        (0.272..=0.418).contains(&rise),
        "hanging distension {:.1} %",
        100.0 * rise
    );
    Ok(())
}

/// Vessels round 4, the two-way coupling (staged): where a channel's walls
/// hold its vein (the room less than the free lumen), the vein pushes back
/// on them with the pressure they hold it with
/// (`biomech_arm::veins::WallReader::wall_loads` into
/// `CoupledTissue::set_node_loads`, a load held through each balance), and
/// the tissue gives way. Per activation of the flexors in
/// `VEIN_ACTIVATIONS` (default 0.02 and 0.3), supine with the arm hanging,
/// on the volume's bodies: `VEIN_PASSES` passes (default 4), each reading
/// the walls, setting the load half way from the last to the new reading,
/// and balancing again. Printed: the stations held, the largest load, the
/// brachial pair at `shima1992`'s site A′, and every vein's volume against
/// the one-way coupling's (the first pass).
///
/// ```text
/// cargo measure -p biomech_arm --test veins -- --ignored --nocapture \
///     measure_the_deep_veins_pushing_on_their_walls
/// ```
#[test]
#[ignore = "a measurement that takes several minutes per pass"]
fn measure_the_deep_veins_pushing_on_their_walls() -> TestResult {
    use biomech::vessel::channel::VenousPressure;
    use biomech_arm::tissue_surfaces::TissueSurfaces;
    use biomech_arm::veins::WallReader;

    let spacing: f64 = std::env::var("TISSUE_SPACING")
        .unwrap_or_else(|_| "0.008".into())
        .parse()?;
    let passes: usize = std::env::var("VEIN_PASSES")
        .unwrap_or_else(|_| "4".into())
        .parse()?;
    let levels: Vec<f64> = std::env::var("VEIN_ACTIVATIONS")
        .unwrap_or_else(|_| "0.02,0.3".into())
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let tissue = TissueSurfaces::Volume.definition()?;
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let started = Instant::now();
    let mut elbow = TissueElbow::new(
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
    let veins = VeinSet::atlas()?.with_venous(VenousPressure::supine());
    let binding = VeinBinding::from_walls(&veins, &elbow.bodies, &tissue.channel_walls)?;
    let mut reader = WallReader::new(&elbow.bodies, &binding)?;
    let site = epicondylar_height()? + 0.05;
    let at_site: Vec<usize> = veins.veins[..2]
        .iter()
        .map(|v| {
            (0..v.positions.len())
                .min_by(|&a, &b| {
                    (v.positions[a].y - site)
                        .abs()
                        .total_cmp(&(v.positions[b].y - site).abs())
                })
                .unwrap_or(0)
        })
        .collect();
    elbow.start()?;
    settle_at_rest(&mut elbow, &mut reader, &veins, &binding)?;
    let angle = elbow.q;
    for level in levels {
        let activations: Vec<f64> = elbow
            .bodies
            .bodies
            .iter()
            .map(|body| {
                if FLEXORS.contains(&body.name.as_str()) {
                    level
                } else {
                    elbow.activations[0].min(0.02)
                }
            })
            .collect();
        for b in 0..elbow.bodies.bodies.len() {
            elbow.bodies.tissue.set_node_loads(b, None)?;
        }
        elbow.bring(angle, &activations, 0.01)?;
        let mut loads: Option<Vec<Vec<f64>>> = None;
        let mut first: Option<Vec<f64>> = None;
        println!("\nflexors at {level:.2}, supine, the arm hanging:");
        for pass in 0..=passes {
            let reading = reader.read(&veins, &binding, &elbow.bodies, &elbow.activations)?;
            let (positions, outside) = &reading.stations;
            let states = veins.states(positions, outside)?;
            // the lumen: the free lumen, or the room where the walls hold it
            let volumes: Vec<f64> = states
                .iter()
                .zip(&reading.walls)
                .zip(&veins.veins)
                .map(|((state, walls), vein)| {
                    state
                        .areas
                        .iter()
                        .zip(walls)
                        .zip(&vein.channel.stations)
                        .map(|((a, w), s)| a.min(w.map_or(f64::INFINITY, |w| w.room)) * s.length)
                        .sum::<f64>()
                        / state.reference_volume
                })
                .collect();
            let held = outside.iter().flatten().filter(|p| **p > 0.0).count();
            let largest = outside.iter().flatten().copied().fold(0.0, f64::max);
            let site: Vec<String> = at_site
                .iter()
                .enumerate()
                .map(|(v, &s)| match reading.walls[v][s] {
                    Some(w) => format!(
                        "{}: room {:.2} of the free lumen, held at {:.2} mmHg",
                        veins.veins[v].channel.name,
                        w.room / w.free,
                        outside[v][s] / MMHG
                    ),
                    None => format!("{}: no wall", veins.veins[v].channel.name),
                })
                .collect();
            println!(
                "  pass {pass}, {:.0} s: {held} stations held by their walls, the largest load \
                 {:.2} mmHg; volumes {}; {}",
                started.elapsed().as_secs_f64(),
                largest / MMHG,
                volumes
                    .iter()
                    .map(|v| format!("{v:.3}"))
                    .collect::<Vec<_>>()
                    .join(", "),
                site.join("; ")
            );
            if first.is_none() {
                first = Some(volumes.clone());
            }
            if pass == passes {
                if let Some(first) = &first {
                    println!(
                        "  two-way against one-way volume: {}",
                        volumes
                            .iter()
                            .zip(first)
                            .map(|(a, b)| format!("{:+.4}", a - b))
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                }
                break;
            }
            let next: Vec<Vec<f64>> = match &loads {
                None => outside.clone(),
                Some(last) => last
                    .iter()
                    .zip(outside)
                    .map(|(l, o)| l.iter().zip(o).map(|(l, o)| l + 0.5 * (o - l)).collect())
                    .collect(),
            };
            let forces = reader.wall_loads(&veins, &binding, &elbow.bodies, &next)?;
            for (b, list) in forces.into_iter().enumerate() {
                if list.is_some() {
                    elbow.bodies.tissue.set_node_loads(b, list)?;
                }
            }
            loads = Some(next);
            elbow.bring(angle, &activations, 0.01)?;
        }
    }
    Ok(())
}
