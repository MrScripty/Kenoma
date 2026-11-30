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
use biomech::vessel::tube_law::{VenousTubeLaw, REFERENCE_VENOUS_PRESSURE_MMHG};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::tissue_arm::{BodySettings, Contact, MuscleContact, SolveSettings};
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::tissue_elbow::{ElbowSettings, TissueElbow};
use biomech_arm::tissue_stress::StressRecorder;
use biomech_arm::veins::{summary, VeinBinding, VeinSet, INTERSTITIAL};
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;
use nalgebra::DVector;

const FLEXORS: [&str; 4] = [
    "biceps_long",
    "biceps_short",
    "brachialis",
    "brachioradialis",
];

/// A wall station whose walls hold its vein: it reads more than the
/// interstitial pressure (Pa), which a station with room reads.
fn is_held(pressure: f64) -> bool {
    pressure > INTERSTITIAL + 1e-9
}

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

/// The like-for-like reading of an intramuscular pressure (`vedsted2006`'s
/// catheter in biceps): the pressure of the bricks wholly inside `name`'s
/// body (`−tr σ / 3`, the bricks' volume law; the full cubes, away from the
/// surface the recovery cannot read), mmHg: their tissue-weighted mean, and
/// the 10th, 50th and 90th percentiles. `None` for a body the arm lacks.
fn intramuscular_pressure(
    elbow: &TissueElbow,
    name: &str,
) -> Result<Option<[f64; 4]>, Box<dyn std::error::Error>> {
    let Some(b) = elbow
        .bodies
        .bodies
        .iter()
        .position(|body| body.name == name)
    else {
        return Ok(None);
    };
    let body = elbow.bodies.tissue.body(b).ok_or("no body")?;
    let groups = elbow.bodies.activations(&elbow.activations);
    let sampled = biomech::tissue::stress::sample(
        &body.solid,
        elbow.bodies.tissue.positions(b),
        &groups[b],
        None,
    )?;
    let mut full: Vec<f64> = body
        .solid
        .elements()
        .iter()
        .zip(&sampled.elements)
        .filter(|(e, _)| e.fill >= 1.0 - 1e-9)
        .map(|(_, s)| s.pressure / MMHG)
        .collect();
    if full.is_empty() {
        return Ok(None);
    }
    full.sort_by(f64::total_cmp);
    let at = |q: f64| full[((full.len() - 1) as f64 * q).round() as usize];
    let mean = full.iter().sum::<f64>() / full.len() as f64;
    Ok(Some([mean, at(0.1), at(0.5), at(0.9)]))
}

/// The skeleton's pose with the elbow where it is.
fn pose(elbow: &TissueElbow) -> Result<biomech::multibody::Kinematics, Box<dyn std::error::Error>> {
    Ok(elbow
        .model
        .skeleton()
        .kinematics(&DVector::from_element(1, elbow.q))?)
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
    let pose = pose(elbow)?;
    let shares = reader.settle(veins, binding, &elbow.bodies, &elbow.arm, &pose)?;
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
/// The rise of the outside pressure with activation is printed, and beside
/// it the like-for-like reading of `vedsted2006`'s lead (30–42 mmHg by a
/// catheter in biceps at 10–20 % MVC; an abstract): the pressure inside the
/// biceps and brachialis bodies (their full cubes). The brachial veins lie
/// outside the muscles, in the medial bicipital groove (`gray1918`), so an
/// intramuscular pressure is not what their walls press them with.
///
/// Vessels round 5: each channel's room is measured in its carrying bone's
/// frame (`biomech_arm::veins::carrying_bone`).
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
        let reading = reader.read(
            &veins,
            &binding,
            &elbow.bodies,
            &elbow.activations,
            &pose(&elbow)?,
        )?;
        let (positions, outside) = &reading.stations;
        let hanging = veins.states(positions, outside)?;
        println!(
            "\nflexors at {level:.2}, elbow {:.1}°, {:.0} s; upright, the arm hanging:",
            elbow.q.to_degrees(),
            started.elapsed().as_secs_f64()
        );
        for name in ["biceps_long", "biceps_short", "brachialis"] {
            if let Some([mean, p10, p50, p90]) = intramuscular_pressure(&elbow, name)? {
                println!(
                    "  {name}: the pressure inside (full cubes) mean {mean:.1} mmHg, 10th–50th–90th \
                     percentiles {p10:.1} / {p50:.1} / {p90:.1}"
                );
            }
        }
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
            let held = on.iter().filter(|p| is_held(**p * MMHG)).count();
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
            // The vein's transmural pressure: the venous pressure less the
            // interstitial pressure round it (neurovascular round 3).
            let lumen_by = |law: &VenousTubeLaw, outside: f64, venous: f64| {
                (reference * law.area_ratio(venous - outside)).min(room)
            };
            let lumen = |venous: f64| lumen_by(&supine.law, INTERSTITIAL, venous);
            let heart = supine.venous.at_heart_level;
            let depth = supine.heart_height - positions[v][s].y;
            let hanging = supine.venous.at_depth(depth);
            let (flat, down) = (lumen(heart), lumen(hanging));
            let d = 2.0 * (flat / std::f64::consts::PI).sqrt() * 1e3;
            diameters.push(d);
            rises.push(down / flat - 1.0);
            // Sensitivities (R40a B.1 and B.5 item 8): the law of rounds 3
            // to 5, the cuff pressure taken as the transmural pressure with
            // nothing outside; and that law with the tissue pressure outside
            // the model's vein only, not Oue's.
            let cuff_axis = VenousTubeLaw {
                intravenous_per_cuff: 1.0,
                intravenous_at_zero_cuff: 0.0,
                outside_in_fit: 0.0,
                reference_pressure: REFERENCE_VENOUS_PRESSURE_MMHG * MMHG,
                ..supine.law
            };
            let one_sided = VenousTubeLaw {
                reference_pressure: REFERENCE_VENOUS_PRESSURE_MMHG * MMHG - INTERSTITIAL,
                ..cuff_axis
            };
            let rise_by = |law: &VenousTubeLaw, outside: f64| {
                lumen_by(law, outside, hanging) / lumen_by(law, outside, heart) - 1.0
            };
            println!(
                "  {} at site A′ (station {s}), {:.4} m below the humeral head's centre (a column \
                 of {:.2} mmHg): room {} mm²; supine at heart level {d:.2} mm across; arm \
                 hanging (venous {:.1} mmHg) area +{:.1} % (the cuff-axis law of rounds 3–5 \
                 +{:.1} %; that law with the tissue pressure outside the model's vein only, \
                 not Oue's, +{:.1} %)",
                veins.veins[v].channel.name,
                depth,
                (hanging - heart) / MMHG,
                if room.is_finite() {
                    format!("{:.2}", room * 1e6)
                } else {
                    "unbounded (no wall)".into()
                },
                hanging / MMHG,
                100.0 * (down / flat - 1.0),
                100.0 * rise_by(&cuff_axis, 0.0),
                100.0 * rise_by(&one_sided, INTERSTITIAL)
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

/// Neurovascular round 2 (vessels round 5), the two-way coupling: where a
/// channel's walls close on its vein (the room less than the free lumen),
/// the vein presses back on them as a term of the balance
/// (`biomech::tissue::coupled::WallChannel` with `biomech::vessel::channel::
/// HeldVein`: the stored energy `L ∫ p dA`, its force and its stiffness),
/// so that one balance finds the tissue and the veins together. Per
/// activation of the flexors in `VEIN_ACTIVATIONS` (default 0.02 and 0.3),
/// supine with the arm hanging, on the volume's bodies (the walled bodies on
/// `VEIN_WALL_CUBES` cubes, default the arm's): the one-way balance, then
/// for each force tolerance in `VEIN_TOLERANCES` (default 10 and 5 mN) the
/// same step from the same shape one way and two way (the difference is the
/// veins' push alone; a state the elbow's steps reach still creeps a little
/// each step), each with the energy ledger kept: the channels' energy is
/// booked with the contact, so the ledger's unaccounted line less the
/// unbalanced force's work (its `newton` line) is the measure of the
/// booking.
///
/// ```text
/// cargo test --profile measure --features biomech/parallel -p biomech_arm \
///     --test veins -- --ignored --nocapture measure_the_deep_veins_pushing_on_their_walls
/// ```
#[test]
#[ignore = "a measurement that takes several minutes per state"]
fn measure_the_deep_veins_pushing_on_their_walls() -> TestResult {
    use biomech::tissue::coupled::EnergyStep;
    use biomech::vessel::channel::VenousPressure;
    use biomech_arm::tissue_surfaces::TissueSurfaces;
    use biomech_arm::veins::{WallReader, WallReading};

    let levels: Vec<f64> = std::env::var("VEIN_ACTIVATIONS")
        .unwrap_or_else(|_| "0.02,0.3".into())
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let tolerances: Vec<f64> = std::env::var("VEIN_TOLERANCES")
        .unwrap_or_else(|_| "0.01,0.005".into())
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let wall_cubes: Option<f64> = match std::env::var("VEIN_WALL_CUBES") {
        Ok(text) => Some(text.parse()?),
        Err(_) => None,
    };
    let mut tissue = TissueSurfaces::Volume.definition()?;
    if let Some(edge) = wall_cubes {
        let walled: Vec<String> = tissue
            .channel_walls
            .iter()
            .map(|w| w.muscle.clone())
            .collect();
        for muscle in &mut tissue.muscles {
            if walled.contains(&muscle.name) {
                muscle.cube_edge = Some(edge);
            }
        }
    }
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let started = Instant::now();
    let mut elbow = TissueElbow::new(
        &definition,
        &tissue,
        &Contact {
            bones: true,
            muscles: MuscleContact::Near,
        },
        &BodySettings::with_spacing(0.008),
        &SolveSettings::default(),
        ElbowSettings::default(),
    )?;
    println!(
        "\nwalled bodies on {} mm cubes",
        wall_cubes.map_or(8.0, |e| e * 1e3)
    );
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
    let tight = elbow.bodies.tissue.settings.newton.force_tolerance;
    // what one reading says: stations held, largest pressure, the brachial
    // pair at site A′ and every vein's volume over its reference
    let describe =
        |reading: &WallReading| -> Result<(String, Vec<f64>), Box<dyn std::error::Error>> {
            let (positions, outside) = &reading.stations;
            let states = veins.states(positions, outside)?;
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
            let held = outside.iter().flatten().filter(|p| is_held(**p)).count();
            let largest = outside.iter().flatten().copied().fold(0.0, f64::max);
            let site: Vec<String> = at_site
                .iter()
                .enumerate()
                .map(|(v, &s)| match reading.walls[v][s] {
                    Some(w) => format!(
                        "{}: room {:.3} of the free lumen, {:.2} mmHg",
                        veins.veins[v].channel.name,
                        w.room / w.free,
                        outside[v][s] / MMHG
                    ),
                    None => format!("{}: no wall", veins.veins[v].channel.name),
                })
                .collect();
            let tractions: Vec<f64> = reading
                .walls
                .iter()
                .zip(outside)
                .flat_map(|(walls, out)| {
                    walls
                        .iter()
                        .zip(out)
                        .filter(|(w, p)| w.is_some() && is_held(**p))
                        .map(|(w, p)| w.map_or(0.0, |w| (w.traction - p) / MMHG))
                })
                .collect();
            Ok((
                format!(
                    "{held} stations held, the largest {:.2} mmHg; volumes {}; {}; held walls' \
                 recovered traction less their pressure {}",
                    largest / MMHG,
                    volumes
                        .iter()
                        .map(|v| format!("{v:.4}"))
                        .collect::<Vec<_>>()
                        .join(", "),
                    site.join("; "),
                    if tractions.is_empty() {
                        "(none held)".to_string()
                    } else {
                        format!(
                            "{:.1} to {:.1} mmHg",
                            tractions.iter().copied().fold(f64::INFINITY, f64::min),
                            tractions.iter().copied().fold(f64::NEG_INFINITY, f64::max)
                        )
                    }
                ),
                volumes,
            ))
        };
    let ledger_since = |elbow: &TissueElbow, from: usize| -> String {
        let lines = elbow.bodies.tissue.ledger.as_deref().unwrap_or(&[]);
        let total = EnergyStep::total(lines.get(from..).unwrap_or(&[]));
        format!(
            "ledger over {} balances: in {:.3e} J, contact (with the channels) {:.4e} J (Δ \
             {:+.3e}), newton {:+.3e} J, unaccounted {:+.3e} J",
            lines.len().saturating_sub(from),
            total.work_in(),
            total.contact,
            total.d_contact,
            total.newton,
            total.residual
        )
    };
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
        elbow.bodies.tissue.set_channels(Vec::new())?;
        elbow.bodies.tissue.settings.newton.force_tolerance = tight;
        elbow.bring(angle, &activations, 0.01)?;
        let one_way = reader.read(
            &veins,
            &binding,
            &elbow.bodies,
            &elbow.activations,
            &pose(&elbow)?,
        )?;
        let (line, first) = describe(&one_way)?;
        println!(
            "\nflexors at {level:.2}, supine, the arm hanging, {:.0} s:\n  one way: {line}",
            started.elapsed().as_secs_f64()
        );
        for &tolerance in &tolerances {
            elbow.bodies.tissue.settings.newton.force_tolerance = tolerance;
            // The same step from the same shape, one way and then two way:
            // the elbow's solves are time steps, and a state reached by them
            // still creeps by a few thousandths of the veins' volume a step
            // (the fibres' rate laws), so only a pair of steps from one shape
            // shows the veins' push alone. (A static balance with the
            // fibres held still, `CoupledTissue::hold`, does not converge
            // from here: 2.5 N left after 400 iterations.)
            let start = elbow.bodies.tissue.shape();
            let reading = reader.read(
                &veins,
                &binding,
                &elbow.bodies,
                &elbow.activations,
                &pose(&elbow)?,
            )?;
            let mut paired: Vec<Vec<f64>> = Vec::new();
            let mut rooms: Vec<Vec<Option<f64>>> = Vec::new();
            for two_way in [false, true] {
                elbow.bodies.tissue.set_shape(&start)?;
                let channels = if two_way {
                    reader.channels(&veins, &reading)?.0
                } else {
                    Vec::new()
                };
                elbow.bodies.tissue.set_channels(channels)?;
                elbow.bodies.tissue.ledger = Some(Vec::new());
                let before = biomech::tissue::counters::snapshot();
                let clock = Instant::now();
                elbow.bring(angle, &activations, 0.01)?;
                let work = biomech::tissue::counters::snapshot().since(&before);
                let pose_now = pose(&elbow)?;
                let after = reader.read(
                    &veins,
                    &binding,
                    &elbow.bodies,
                    &elbow.activations,
                    &pose_now,
                )?;
                let inside = elbow.bodies.tissue.channel_readings(&pose_now)?;
                // The channels push with the excess over the interstitial
                // pressure (neurovascular round 3): add it back to compare
                // with the readings.
                let largest = inside.iter().map(|c| c.pressure).fold(0.0, f64::max) + INTERSTITIAL;
                let (line, volumes) = describe(&after)?;
                let lines = elbow.bodies.tissue.ledger.as_deref().unwrap_or(&[]);
                let total = EnergyStep::total(lines);
                println!(
                    "  {}, tolerance {:.0} mN ({:.0} s): {line}\n    the channels' own largest \
                     pressure {:.2} mmHg; {}; unaccounted less the unbalanced force's work \
                     {:+.2e} J\n    {work}",
                    if two_way { "two way" } else { "one way" },
                    tolerance * 1e3,
                    clock.elapsed().as_secs_f64(),
                    largest / MMHG,
                    ledger_since(&elbow, 0),
                    total.residual + total.newton
                );
                println!(
                    "    volume against the first one-way balance: {}",
                    volumes
                        .iter()
                        .zip(&first)
                        .map(|(a, b)| format!("{:+.5}", a - b))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                paired.push(volumes);
                rooms.push(
                    after
                        .walls
                        .iter()
                        .flatten()
                        .map(|w| w.map(|w| w.room))
                        .collect(),
                );
            }
            println!(
                "    the veins' push alone (two way less one way, the same step): volumes {}; \
                 the held stations' rooms {}",
                paired[1]
                    .iter()
                    .zip(&paired[0])
                    .map(|(a, b)| format!("{:+.5}", a - b))
                    .collect::<Vec<_>>()
                    .join(", "),
                rooms[1]
                    .iter()
                    .zip(&rooms[0])
                    .zip(reading.stations.1.iter().flatten())
                    .filter(|(_, p)| is_held(**p))
                    .filter_map(|((a, b), _)| Some((a.as_ref()?, b.as_ref()?)))
                    .map(|(a, b)| format!("{:+.2} %", 100.0 * (a / b - 1.0)))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }
    elbow.bodies.tissue.settings.newton.force_tolerance = tight;
    Ok(())
}

/// Neurovascular round 2 (vessels round 5): the recovered normal traction
/// on the channels' walls as the walled bodies' cubes shrink. A wall is a
/// free surface (the solver applies nothing there while the veins are one
/// way), so its traction must be nil: what the recovery reads there is its
/// error. One static state at rest per edge in `VEIN_WALL_CUBES` (default
/// 8, 6 and 4 mm): the bodies with a wall on cubes of that edge (lane T's
/// cubes of a body's own, `TissueMuscleDefinition::cube_edge`), the others
/// on the arm's 8 mm, the arm hanging, every body at the resting 0.02.
/// Printed per edge: the walled bodies' nodes, the faces' area-weighted
/// root mean square traction and its two parts (the recovered pressure and
/// the deviator's normal part), the stations' mean tractions' range, the
/// faces' extremes, the solver's counts and the time. `VEIN_TIES=no` builds
/// every body with its outer nodes as unknowns rather than tied to the whole
/// cubes beside them (`BodySettings::tie_outer_nodes`): against a closed
/// form the ties hold the recovery's error at a channel wall at about 0.4
/// of the load however fine the cubes (`biomech/tests/tissue_channel_walls.rs`).
///
/// ```text
/// TISSUE_PATH=surfaces=volume cargo test --profile measure --features \
///     biomech/parallel -p biomech_arm --test veins -- --ignored --nocapture \
///     measure_the_wall_traction_as_the_walls_cubes_shrink
/// ```
#[test]
#[ignore = "a measurement that takes many minutes per edge"]
fn measure_the_wall_traction_as_the_walls_cubes_shrink() -> TestResult {
    use biomech_arm::tissue_surfaces::TissueSurfaces;
    use biomech_arm::veins::WallReader;

    let edges: Vec<f64> = std::env::var("VEIN_WALL_CUBES")
        .unwrap_or_else(|_| "0.008,0.006,0.004".into())
        .split(',')
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    let base = TissueSurfaces::Volume.definition()?;
    let walled: std::collections::BTreeSet<String> = base
        .channel_walls
        .iter()
        .map(|w| w.muscle.clone())
        .collect();
    println!("\nbodies with a wall: {walled:?}");
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let veins = VeinSet::atlas()?;
    let mut rows = Vec::new();
    for edge in edges {
        let started = Instant::now();
        let before = biomech::tissue::counters::snapshot();
        let mut tissue = base.clone();
        for muscle in &mut tissue.muscles {
            if walled.contains(&muscle.name) {
                muscle.cube_edge = Some(edge);
            }
        }
        let mut elbow = TissueElbow::new(
            &definition,
            &tissue,
            &Contact {
                bones: true,
                muscles: MuscleContact::Near,
            },
            &BodySettings {
                tie_outer_nodes: std::env::var("VEIN_TIES").as_deref() != Ok("no"),
                // Lane S1: `TISSUE_VOLUME=aggregate|cube`.
                aggregate_volume: common::aggregate_volume(
                    BodySettings::with_spacing(0.008).aggregate_volume,
                )?,
                ..BodySettings::with_spacing(0.008)
            },
            &SolveSettings::default(),
            ElbowSettings::default(),
        )?;
        let nodes: usize = elbow
            .bodies
            .bodies
            .iter()
            .enumerate()
            .filter(|(_, b)| walled.contains(&b.name))
            .map(|(i, _)| elbow.bodies.tissue.positions(i).len())
            .sum();
        let binding = VeinBinding::from_walls(&veins, &elbow.bodies, &tissue.channel_walls)?;
        let mut reader = WallReader::new(&elbow.bodies, &binding)?;
        elbow.start()?;
        settle_at_rest(&mut elbow, &mut reader, &veins, &binding)?;
        let reading = reader.read(
            &veins,
            &binding,
            &elbow.bodies,
            &elbow.activations,
            &pose(&elbow)?,
        )?;
        let work = biomech::tissue::counters::snapshot().since(&before);
        let walls: Vec<_> = reading.walls.iter().flatten().flatten().collect();
        let area: f64 = walls.iter().map(|w| w.area).sum();
        let mean_square = |pick: fn(&&biomech_arm::veins::WallStation) -> f64| {
            (walls.iter().map(|w| pick(w).powi(2) * w.area).sum::<f64>() / area).sqrt() / MMHG
        };
        let rms = mean_square(|w| w.rms);
        let pressure = mean_square(|w| w.pressure_rms);
        let deviator = mean_square(|w| w.deviator_rms);
        let stations = walls
            .iter()
            .map(|w| w.traction / MMHG)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), t| {
                (lo.min(t), hi.max(t))
            });
        let faces = walls
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), w| {
                (lo.min(w.lowest / MMHG), hi.max(w.highest / MMHG))
            });
        let held = reading
            .stations
            .1
            .iter()
            .flatten()
            .filter(|p| is_held(**p))
            .count();
        let row = format!(
            "{:5.1} mm | {nodes:6} | {rms:8.1} | {pressure:8.1} | {deviator:8.1} | {:7.1} to \
             {:7.1} | {:8.1} to {:8.1} | {held} | {:.0} s",
            edge * 1e3,
            stations.0,
            stations.1,
            faces.0,
            faces.1,
            started.elapsed().as_secs_f64()
        );
        println!("\nedge {:.1} mm: {row}\n  {work}", edge * 1e3);
        rows.push(row);
    }
    println!(
        "\nwalled bodies' cubes | their nodes | faces' traction rms (mmHg) | its pressure part | \
         its deviator part | stations' mean traction | faces' extremes | stations held | time"
    );
    for row in rows {
        println!("{row}");
    }
    Ok(())
}

/// Neurovascular round 4: brings the elbow to `angle` and the bodies to
/// `activations` in the parts `TissueElbow::bring` would take (each within
/// the settings' largest turn and change of activation), re-basing every
/// wall channel's room after each part (`WallReader::rebase`), so that the
/// linear room never spans more than one part's wall motion. Returns how
/// many parts it took.
fn bring_rebasing(
    elbow: &mut TissueElbow,
    reader: &mut biomech_arm::veins::WallReader,
    angle: f64,
    activations: &[f64],
) -> Result<usize, Box<dyn std::error::Error>> {
    let (from_angle, from) = (elbow.q, elbow.activations.clone());
    let largest_change = from
        .iter()
        .zip(activations)
        .map(|(a, b)| (b - a).abs())
        .fold(0.0, f64::max);
    let parts = ((angle - from_angle).abs() / elbow.settings.turn_step)
        .max(largest_change / elbow.settings.activation_step)
        .ceil()
        .max(1.0) as usize;
    for part in 1..=parts {
        let share = part as f64 / parts as f64;
        let blended: Vec<f64> = from
            .iter()
            .zip(activations)
            .map(|(a, b)| a + (b - a) * share)
            .collect();
        elbow.bring(from_angle + (angle - from_angle) * share, &blended, 0.01)?;
        reader.rebase(&elbow.bodies, &pose(elbow)?)?;
    }
    Ok(parts)
}

/// Neurovascular round 2 (vessels round 5): the deep veins through the
/// curl's angles, in static states. The room of each channel is measured
/// in the frame of the vein's carrying bone (`biomech_arm::veins::
/// carrying_bone`), so a body that moves with the forearm leaves a forearm
/// vein's channel as it was; vessels round 4's room, measured against the
/// world, read the forearm bodies' turn as a squeeze. Upright, the arm
/// hanging (the model's posture), on the volume's bodies: settled at rest at
/// the starting angle, then at each angle of `VEIN_ANGLES` (degrees,
/// default 60, 90 and 120) at rest (every body at 0.02) and with the flexors
/// at `VEIN_CURL_ACTIVATION` (default 0.3), one way and then two way (the
/// channels as terms of the balance). Printed per state: each vein's
/// volume, the stations held and the largest pressure, the rooms' range,
/// and the brachial pair at `shima1992`'s site A′.
///
/// Neurovascular round 4 (R42a 6.1 item 4, T11 and T12):
/// - every motion is followed in the elbow's own parts with the rooms
///   re-based between them ([`bring_rebasing`]), and no room may be below
///   nought (T11, an invariant, asserted);
/// - the default angles are `salihov2022`'s 90° and 120° with NV3's 60°;
///   `VEIN_HALVINGS` sets how often a failing part may be halved (the
///   elbow's default 3; NV3's turn from 60° to 110° failed to converge);
/// - printed (T12): the brachial veins' move away from the humerus at the
///   site A′ (5 cm above the epicondylar line) and at the epicondylar line,
///   since the settle, along the forward direction square to the vein,
///   beside `salihov2022`'s brachial artery to the anterior humerus (30
///   unfixed cadaver elbows, 16 F 14 M, 22–65 y, lateral radiographs;
///   medians 26.9 / 28.6 / 27.8 mm 5 cm above the joint line and 15.3 /
///   16.8 / 15.8 mm at it, at 0° / 90° / 120°: +1.7 and +1.5 mm by 90°,
///   then −0.8 and −1.0 mm by 120°). The model starts at its settle angle,
///   not 0°, and reads the veins, not the artery they accompany.
///
/// ```text
/// cargo test --profile measure --features biomech/parallel -p biomech_arm \
///     --test veins -- --ignored --nocapture measure_the_deep_veins_through_the_curls_angles
/// ```
#[test]
#[ignore = "a measurement that takes an hour or more"]
fn measure_the_deep_veins_through_the_curls_angles() -> TestResult {
    use biomech_arm::tissue_surfaces::TissueSurfaces;
    use biomech_arm::veins::{WallReader, WallReading};

    let angles: Vec<f64> = std::env::var("VEIN_ANGLES")
        .unwrap_or_else(|_| "60,90,120".into())
        .split(',')
        .map(|a| a.parse::<f64>().map(f64::to_radians))
        .collect::<Result<_, _>>()?;
    let level: f64 = std::env::var("VEIN_CURL_ACTIVATION")
        .unwrap_or_else(|_| "0.3".into())
        .parse()?;
    let tissue = TissueSurfaces::Volume.definition()?;
    let definition: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let started = Instant::now();
    let mut settings = ElbowSettings::default();
    if let Ok(halvings) = std::env::var("VEIN_HALVINGS") {
        settings.max_halvings = halvings.parse()?;
    }
    let mut elbow = TissueElbow::new(
        &definition,
        &tissue,
        &Contact {
            bones: true,
            muscles: MuscleContact::Near,
        },
        &BodySettings::with_spacing(0.008),
        &SolveSettings::default(),
        settings,
    )?;
    let veins = VeinSet::atlas()?;
    let binding = VeinBinding::from_walls(&veins, &elbow.bodies, &tissue.channel_walls)?;
    let mut reader = WallReader::new(&elbow.bodies, &binding)?;
    let epicondyles = epicondylar_height()?;
    let site = epicondyles + 0.05;
    let nearest = |v: &biomech_arm::veins::Vein, height: f64| {
        (0..v.positions.len())
            .min_by(|&a, &b| {
                (v.positions[a].y - height)
                    .abs()
                    .total_cmp(&(v.positions[b].y - height).abs())
            })
            .unwrap_or(0)
    };
    let at_site: Vec<usize> = veins.veins[..2].iter().map(|v| nearest(v, site)).collect();
    let at_line: Vec<usize> = veins.veins[..2]
        .iter()
        .map(|v| nearest(v, epicondyles))
        .collect();
    // the forward direction square to each brachial vein at a station
    let forward = |v: &biomech_arm::veins::Vein, s: usize| {
        let (a, b) = (
            v.positions[s.saturating_sub(1)],
            v.positions[(s + 1).min(v.positions.len() - 1)],
        );
        let along = (b - a).normalize();
        let x = nalgebra::Vector3::x();
        (x - along * along.dot(&x)).normalize()
    };
    elbow.start()?;
    settle_at_rest(&mut elbow, &mut reader, &veins, &binding)?;
    println!("settled at {:.1}°", elbow.q.to_degrees());
    let settled = Some(reader.read(
        &veins,
        &binding,
        &elbow.bodies,
        &elbow.activations,
        &pose(&elbow)?,
    )?);
    let report =
        |label: &str, reading: &WallReading, settled: &Option<WallReading>| -> TestResult {
            let (positions, outside) = &reading.stations;
            let states = veins.states(positions, outside)?;
            println!("  {label}:");
            for (v, ((line, walls), out)) in summary(&veins, &states)
                .iter()
                .zip(&reading.walls)
                .zip(outside)
                .enumerate()
            {
                let rooms: Vec<f64> = walls.iter().flatten().map(|w| w.room / w.free).collect();
                let held = walls
                    .iter()
                    .zip(out)
                    .filter(|(w, p)| w.is_some() && is_held(**p))
                    .count();
                let hi = out.iter().copied().fold(0.0, f64::max) / MMHG;
                let site = at_site
                    .get(v)
                    .and_then(|&s| reading.walls[v][s])
                    .map_or(String::new(), |w| {
                        format!("; at site A′ room {:.2} of the free lumen", w.room / w.free)
                    });
                println!(
                "    {line}\n      {} wall stations, room {:.2} to {:.2} of the free lumen, {held} \
                 held, at up to {hi:.1} mmHg{site}",
                rooms.len(),
                rooms.iter().copied().fold(f64::INFINITY, f64::min),
                rooms.iter().copied().fold(f64::NEG_INFINITY, f64::max)
            );
                // T11: no room below nought
                assert!(
                    walls.iter().flatten().all(|w| w.room >= 0.0),
                    "{line}: a room below nought"
                );
                // T12: the brachial pair's move away from the humerus
                if let (Some(&s_site), Some(&s_line), Some(then)) =
                    (at_site.get(v), at_line.get(v), settled.as_ref())
                {
                    let vein = &veins.veins[v];
                    let moved = |s: usize| {
                        1e3 * (positions[v][s] - then.stations.0[v][s]).dot(&forward(vein, s))
                    };
                    println!(
                        "      away from the humerus since the settle: {:+.2} mm 5 cm above the \
                     epicondylar line, {:+.2} mm at it (salihov2022, the artery: +1.7 and +1.5 \
                     mm 0° → 90°, then −0.8 and −1.0 mm → 120°)",
                        moved(s_site),
                        moved(s_line)
                    );
                }
            }
            Ok(())
        };
    let rest: Vec<f64> = elbow
        .bodies
        .bodies
        .iter()
        .map(|_| elbow.activations[0].min(0.02))
        .collect();
    let curl: Vec<f64> = elbow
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
    for angle in angles {
        elbow.bodies.tissue.set_channels(Vec::new())?;
        let before = biomech::tissue::counters::snapshot();
        let parts = bring_rebasing(&mut elbow, &mut reader, angle, &rest)?;
        println!(
            "\nelbow {:.1}°, {:.0} s, {parts} parts re-based, {}",
            elbow.q.to_degrees(),
            started.elapsed().as_secs_f64(),
            biomech::tissue::counters::snapshot().since(&before)
        );
        let reading = reader.read(
            &veins,
            &binding,
            &elbow.bodies,
            &elbow.activations,
            &pose(&elbow)?,
        )?;
        report("at rest, one way", &reading, &settled)?;
        bring_rebasing(&mut elbow, &mut reader, angle, &curl)?;
        let reading = reader.read(
            &veins,
            &binding,
            &elbow.bodies,
            &elbow.activations,
            &pose(&elbow)?,
        )?;
        report(
            &format!("flexors at {level:.2}, one way"),
            &reading,
            &settled,
        )?;
        // the same step from the same shape one way, then two way (the
        // elbow's steps still creep a little; the pair shows the push alone)
        let start = elbow.bodies.tissue.shape();
        elbow.bring(angle, &curl, 0.01)?;
        let one_way = reader.read(
            &veins,
            &binding,
            &elbow.bodies,
            &elbow.activations,
            &pose(&elbow)?,
        )?;
        report(
            &format!("flexors at {level:.2}, one way, a step on"),
            &one_way,
            &settled,
        )?;
        elbow.bodies.tissue.set_shape(&start)?;
        let (channels, _) = reader.channels(&veins, &reading)?;
        elbow.bodies.tissue.set_channels(channels)?;
        let before = biomech::tissue::counters::snapshot();
        elbow.bring(angle, &curl, 0.01)?;
        let two_way = reader.read(
            &veins,
            &binding,
            &elbow.bodies,
            &elbow.activations,
            &pose(&elbow)?,
        )?;
        report(
            &format!(
                "flexors at {level:.2}, two way, the same step ({})",
                biomech::tissue::counters::snapshot().since(&before)
            ),
            &two_way,
            &settled,
        )?;
        let pushed: Vec<String> = two_way
            .walls
            .iter()
            .flatten()
            .zip(one_way.walls.iter().flatten())
            .zip(reading.stations.1.iter().flatten())
            .filter(|(_, p)| is_held(**p))
            .filter_map(|((a, b), _)| {
                Some(format!(
                    "{:+.2} %",
                    100.0 * (a.as_ref()?.room / b.as_ref()?.room - 1.0)
                ))
            })
            .collect();
        println!(
            "    the held stations' rooms, two way against one way: {}",
            pushed.join(", ")
        );
        elbow.bodies.tissue.set_channels(Vec::new())?;
    }
    Ok(())
}
