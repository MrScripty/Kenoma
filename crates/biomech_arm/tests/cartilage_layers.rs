//! The elbow's cartilage as solid layers (issue I39, round 3): their shape
//! against the measured thickness, and the joint they make against the
//! cadaver contact measurements, beside the elastic foundation on the same
//! tests.
//!
//! Run with `--nocapture` to see the tables; the long tests are ignored and
//! their outputs are logged in `models/arm/ligament-solid-report.md`.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use std::error::Error;
use std::time::Instant;

use biomech::joint::statics::{StaticSettings, StaticsError};
use biomech::model::Tendon;
use biomech_arm::cartilage_layers::{CartilageLayersDefinition, CartilageOptions};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::ligament_solids::LigamentSolidOptions;
use biomech_arm::real_elbow::{
    BodyForce, CartilageModel, ElbowDefinition, ElbowError, ElbowOptions, ElbowState,
    LigamentModel, Loads, RealElbow, ATLAS_ELBOW_JSON,
};
use biomech_arm::ATLAS_ARM_JSON;
use common::TestResult;
use nalgebra::{DVector, Vector3};

const HELD: [&str; 6] = [
    "shoulder_flexion",
    "shoulder_abduction",
    "shoulder_rotation",
    "forearm_pronation",
    "wrist_flexion",
    "wrist_deviation",
];

/// The elbow without gravity, other joints held: line or body ligaments,
/// foundation or layers.
fn elbow(bodies: bool, layers: bool, cut: &[&str]) -> Result<RealElbow, Box<dyn Error>> {
    let mut arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let definition: ElbowDefinition = serde_json::from_str(ATLAS_ELBOW_JSON)?;
    arm.gravity = [0.0; 3];
    let options = ElbowOptions {
        cut: cut.iter().map(|name| name.to_string()).collect(),
        ligaments: if bodies {
            LigamentModel::atlas_solids(LigamentSolidOptions::default())?
        } else {
            LigamentModel::Lines
        },
        cartilage: if layers {
            CartilageModel::atlas_layers(CartilageOptions::default())?
        } else {
            CartilageModel::Foundation
        },
        ..ElbowOptions::default()
    };
    Ok(RealElbow::assemble(
        arm.holding(&HELD),
        definition,
        Tendon::Rigid,
        &options,
    )?)
}

fn label(layers: bool) -> &'static str {
    if layers {
        "layers    "
    } else {
        "foundation"
    }
}

fn statics() -> StaticSettings {
    StaticSettings {
        tolerance: 1e-8,
        max_iterations: 200,
    }
}

/// The balance along `free` from `start` under `loads`; `None` when there is none.
fn balance(
    elbow: &RealElbow,
    start: &DVector<f64>,
    free: &[usize],
    loads: &Loads,
) -> Result<Option<biomech::joint::statics::StaticSolution>, Box<dyn Error>> {
    match elbow.settle_observed(start, free, loads, statics(), &mut |_| {}) {
        Ok(found) => Ok(Some(found)),
        Err(ElbowError::Statics(StaticsError::NotConverged { .. } | StaticsError::Element(_))) => {
            Ok(None)
        }
        Err(error) => Err(error.into()),
    }
}

/// The unloaded rest pose at `angle`, reached in steps of at most 15°.
fn rest(elbow: &RealElbow, angle: f64) -> Result<DVector<f64>, Box<dyn Error>> {
    let c = elbow.coordinates;
    let mut q = DVector::zeros(elbow.arm.coordinates.len());
    let steps = (angle / 15.0).ceil().max(1.0) as usize;
    for step in 1..=steps {
        q[c.flexion] = (angle * step as f64 / steps as f64).to_radians();
        q = balance(elbow, &q, &c.free(), &Loads::default())?
            .ok_or("no rest pose")?
            .q;
    }
    Ok(q)
}

fn describe(state: &ElbowState) -> String {
    let pair = |name: &str, contact: Option<&biomech::joint::contact::ContactState>| {
        contact.map_or(format!("{name}: none"), |c| {
            format!(
                "{name} {:.1} N over {:.0} mm² (mean {:.2} MPa, peak {:.2} MPa)",
                c.force_on_surface.norm(),
                c.area * 1e6,
                if c.area > 0.0 {
                    c.force_on_surface.norm() / c.area * 1e-6
                } else {
                    0.0
                },
                c.peak_pressure * 1e-6
            )
        })
    };
    format!(
        "{}; {}",
        pair("humero-ulnar", Some(&state.humeroulnar)),
        pair("humero-radial", state.humeroradial.as_ref())
    )
}

// ---------------------------------------------------------------------------
// Shape.

#[test]
fn the_layers_have_the_measured_thickness_and_face_each_other() -> TestResult {
    let definition = CartilageLayersDefinition::atlas()?;
    // Miyamura et al. 2019 (Appendix 3, Tables II and IV; Results): the
    // ranges of the zone medians each layer was built from, in mm.
    for (name, low, high) in [
        ("cartilage_trochlea", 0.79, 1.08),
        ("cartilage_capitellum", 0.67, 1.23),
        ("cartilage_notch", 0.78, 1.04),
        ("cartilage_dish", 0.75, 1.15),
    ] {
        let layer = definition.layer(name).ok_or("missing layer")?;
        let (thin, thick) = layer
            .thickness
            .iter()
            .fold((f64::INFINITY, 0.0_f64), |(a, b), t| (a.min(*t), b.max(*t)));
        println!(
            "{name}: {} × {} × {} bricks, thickness {:.2} to {:.2} mm, articular face {:.0} mm²",
            layer.divisions[0],
            layer.divisions[1],
            layer.divisions[2],
            thin * 1e3,
            thick * 1e3,
            layer.face_areas.iter().sum::<f64>() * 1e6
        );
        assert!(
            thin * 1e3 >= low - 1e-6 && thick * 1e3 <= high + 1e-6,
            "{name}"
        );
        assert!(layer.divisions[2] >= 2, "{name}");
        // The thickness is the distance from each face node to the deep
        // face along the layer's grid.
        let per_level = layer.face_rows * layer.face_columns;
        let through = layer.divisions[2];
        let measured: Vec<f64> = (0..per_level)
            .map(|n| {
                let (a, b) = (layer.nodes[n], layer.nodes[n + through * per_level]);
                (Vector3::from(a) - Vector3::from(b)).norm()
            })
            .collect();
        let largest = measured.iter().copied().fold(0.0, f64::max);
        assert!(
            (largest - thick).abs() < 0.05e-3,
            "{name}: {largest} against {thick}"
        );
    }
    // The material: Kahmann et al.'s E 6 MPa and ν 0.4.
    let layer = definition.layer("cartilage_notch").ok_or("no notch")?;
    let shear = 2.0 * layer.matrix.c1;
    let bulk = layer.matrix.bulk_modulus;
    let e = 9.0 * bulk * shear / (3.0 * bulk + shear);
    let nu = (3.0 * bulk - 2.0 * shear) / (2.0 * (3.0 * bulk + shear));
    assert!((e - 6e6).abs() < 1.0 && (nu - 0.4).abs() < 1e-9, "{e} {nu}");
    Ok(())
}

#[test]
fn the_elbow_keeps_its_foundation_unless_layers_are_asked_for() -> TestResult {
    let foundation = elbow(false, false, &[])?;
    assert!(foundation.cartilage_layers.is_none());
    let layered = elbow(false, true, &[])?;
    let layers = layered.cartilage_layers.as_ref().ok_or("no layers")?;
    assert_eq!(layers.bodies().len(), 4);
    // In the atlas pose the layers are as built: unloaded, the faces apart
    // by the elbow's clearance.
    let q = layered.arm.reference_pose();
    let state = layered.state(&q)?;
    let definition = layered.definition.clone();
    for (contact, clearance) in [
        (Some(state.humeroulnar), definition.humeroulnar.clearance),
        (state.humeroradial, definition.humeroradial.clearance),
    ] {
        let contact = contact.ok_or("no contact")?;
        println!(
            "atlas pose: smallest gap {:.3} mm (clearance {:.3} mm), force {:.2e} N",
            contact.smallest_gap * 1e3,
            clearance * 1e3,
            contact.force_on_surface.norm()
        );
        assert!(contact.force_on_surface.norm() < 1e-9);
        assert!((contact.smallest_gap - clearance).abs() < 0.02e-3);
    }
    // The clearance of the foundation cannot be replaced with the layers.
    let mut arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    arm.gravity = [0.0; 3];
    let refused = RealElbow::assemble(
        arm,
        definition,
        Tendon::Rigid,
        &ElbowOptions {
            clearance: Some(0.0),
            cartilage: CartilageModel::atlas_layers(CartilageOptions::default())?,
            ..ElbowOptions::default()
        },
    );
    assert!(matches!(refused, Err(ElbowError::LayersKeepClearance)));
    Ok(())
}

// ---------------------------------------------------------------------------
// Against measurement.

/// A balanced pose and what the joint is doing in it.
type Loaded = (DVector<f64>, ElbowState);

/// An axial load on the forearm in pose `rest`: `force` newtons along the
/// forearm's long axis towards the elbow, at a point on it 200 mm distal of
/// the joint, the turns held (as in a testing machine) and the slides free.
fn axially_loaded(
    model: &RealElbow,
    rest: &DVector<f64>,
    force: f64,
) -> Result<Option<Loaded>, Box<dyn Error>> {
    axially_loaded_along(model, rest, force, &model.coordinates.slides)
}

/// [`axially_loaded`] with the coordinates `free` free instead of the slides.
fn axially_loaded_along(
    model: &RealElbow,
    rest: &DVector<f64>,
    force: f64,
    free: &[usize],
) -> Result<Option<Loaded>, Box<dyn Error>> {
    let definition = &model.definition;
    let axis = Vector3::from(definition.joints[5].axis).normalize();
    let centre = Vector3::from(definition.humeroulnar.axis_point);
    let loads = Loads {
        body_forces: vec![BodyForce {
            body: definition.ulna.clone(),
            at: centre - axis * 0.2,
            force: axis * force,
            follows: true,
        }],
        ..Loads::default()
    };
    Ok(match balance(model, rest, free, &loads)? {
        Some(found) => {
            let state = model.state(&found.q)?;
            Some((found.q, state))
        }
        None => None,
    })
}

/// The radial head's share of an axial load: the humero-radial force along
/// the load's line over the sum of both joints'.
fn radial_share(
    model: &RealElbow,
    q: &DVector<f64>,
    state: &ElbowState,
) -> Result<f64, Box<dyn Error>> {
    let kinematics = model.arm.model.skeleton().kinematics(q)?;
    let ulna = model
        .arm
        .body(&model.definition.ulna)
        .ok_or("no ulna")?
        .link;
    let axis =
        kinematics.rotation(ulna)? * Vector3::from(model.definition.joints[5].axis).normalize();
    let radial = state
        .humeroradial
        .map_or(0.0, |c| c.force_on_surface.dot(&axis));
    let ulnar = state.humeroulnar.force_on_surface.dot(&axis);
    Ok(radial / (radial + ulnar))
}

#[test]
#[ignore = "long: run with --ignored --nocapture; the outputs are logged in models/arm/ligament-solid-report.md"]
fn axial_load_against_kahmann_and_asik() -> TestResult {
    // kahmann2023 (read in full): eight extended cadaveric elbows loaded
    // axially to 1000 N: peak pressure 10.1 ± 3.3 MPa (Tekscan), radial
    // column share 57.2 ± 18.2 %; below about 400 N contact incomplete.
    // asik2022 (read in full): 100 N axial, forearm supinated, annular
    // ligament and capsule cut: radiocapitellar share 55, 69, 63, 44, 38 %
    // at 0, 30, 60, 90, 120°. Ligaments as lines, forearm supinated.
    let only = std::env::var("AXIAL_ONLY").ok();
    for layers in [false, true] {
        if only.as_deref().is_some_and(|w| (w == "layers") != layers) {
            continue;
        }
        let model = elbow(std::env::var("BODIES").is_ok_and(|v| v == "1"), layers, &[])?;
        let started = Instant::now();
        // LOADS=100,250,500,1000 picks the loads at 0° and ANGLES=0,30,60,
        // 90,120 the angles run; BODIES=1 holds the elbow by the bodies.
        let forces: Vec<f64> = [100.0, 250.0, 500.0, 1000.0]
            .into_iter()
            .filter(|f| common::wanted("LOADS", &format!("{f:.0}")))
            .collect();
        let at_rest = if common::wanted("ANGLES", "0") && !forces.is_empty() {
            rest(&model, 0.0)?
        } else {
            DVector::zeros(0)
        };
        for force in forces.iter().copied().filter(|_| !at_rest.is_empty()) {
            match axially_loaded(&model, &at_rest, force)? {
                Some((q, state)) => println!(
                    "{} 0°, {force:.0} N axial: radial share {:.1} % (kahmann2023 at 1000 N: 57.2 SD 18.2 %; asik2022 at 100 N: 55 %); {} (kahmann2023 peak at 1000 N: 10.1 SD 3.3 MPa) [{:.0} s]",
                    label(layers),
                    100.0 * radial_share(&model, &q, &state)?,
                    describe(&state),
                    started.elapsed().as_secs_f64()
                ),
                None => println!("{} 0°, {force:.0} N axial: no balance", label(layers)),
            }
        }
        for (angle, share) in [(30.0, 69.0), (60.0, 63.0), (90.0, 44.0), (120.0, 38.0)] {
            if !common::wanted("ANGLES", &format!("{angle:.0}")) {
                continue;
            }
            let Ok(at_rest) = rest(&model, angle) else {
                println!("{} {angle:.0}°: no rest pose", label(layers));
                continue;
            };
            match axially_loaded(&model, &at_rest, 100.0)? {
                Some((q, state)) => println!(
                    "{} {angle:.0}°, 100 N axial: radial share {:.1} % (asik2022 {share:.0} %); {} [{:.0} s]",
                    label(layers),
                    100.0 * radial_share(&model, &q, &state)?,
                    describe(&state),
                    started.elapsed().as_secs_f64()
                ),
                None => println!("{} {angle:.0}°, 100 N axial: no balance", label(layers)),
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "diagnostic (round 4): run with --ignored --nocapture; the outputs are logged in models/arm/ligament-solid-report.md"]
fn diagnose_the_radial_share_against_the_fit() -> TestResult {
    // The radial head's share of an axial load with the foundation and the
    // lines, for the elbow's own clearances (0.26 mm at the notch, 0.41 mm
    // at the dish) and for others put into the definition, with the gaps at
    // rest and the axial displacement at which each joint first touches.
    // FIT_CLEARANCES=0.26,0.2 (mm) runs one clearance at both pairs for
    // each value in place of the variants below; FIT_CARTILAGE=6,0.4 (MPa,
    // 1) replaces the foundation's Young's modulus and Poisson's ratio (the
    // modelling round M-B calibration of the single clearance).
    let built: ElbowDefinition = serde_json::from_str(ATLAS_ELBOW_JSON)?;
    let (u, r) = (built.humeroulnar.clearance, built.humeroradial.clearance);
    let mut variants: Vec<(String, f64, f64)> = vec![
        ("as built".into(), u, r),
        ("dish at the notch's clearance".into(), u, u),
        ("notch at the dish's clearance".into(), r, r),
        ("dish exact, notch as built".into(), u, 0.0),
        ("both exact mates".into(), 0.0, 0.0),
    ];
    if let Ok(list) = std::env::var("FIT_CLEARANCES") {
        variants = list
            .split(',')
            .map(|v| -> Result<(String, f64, f64), Box<dyn Error>> {
                let gap = v.trim().parse::<f64>()? * 1e-3;
                Ok((format!("both {v} mm"), gap, gap))
            })
            .collect::<Result<_, _>>()?;
    }
    let material: Option<(f64, f64)> = match std::env::var("FIT_CARTILAGE") {
        Ok(text) => {
            let values: Vec<f64> = text
                .split(',')
                .map(|v| v.trim().parse::<f64>())
                .collect::<Result<_, _>>()?;
            match values[..] {
                [e, nu] => Some((e * 1e6, nu)),
                _ => return Err("FIT_CARTILAGE wants E (MPa) and Poisson's ratio".into()),
            }
        }
        Err(_) => None,
    };
    for (name, ulnar, radial) in variants {
        let mut arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
        let mut definition = built.clone();
        arm.gravity = [0.0; 3];
        definition.humeroulnar.clearance = ulnar;
        definition.humeroradial.clearance = radial;
        if let Some((e, nu)) = material {
            for cartilage in [
                &mut definition.humeroulnar.cartilage,
                &mut definition.humeroradial.cartilage,
            ] {
                cartilage.youngs_modulus = e;
                cartilage.poisson_ratio = nu;
            }
        }
        let model = RealElbow::assemble(
            arm.holding(&HELD),
            definition.clone(),
            Tendon::Rigid,
            &ElbowOptions::default(),
        )?;
        let Ok(at_rest) = rest(&model, 0.0) else {
            println!("{name}: no rest pose at 0°");
            continue;
        };
        let state = model.state(&at_rest)?;
        let shares: Vec<String> = [100.0, 250.0, 500.0, 1000.0]
            .into_iter()
            .map(|force| -> Result<String, Box<dyn Error>> {
                Ok(match axially_loaded(&model, &at_rest, force)? {
                    Some((q, state)) => format!(
                        "{force:.0} N {:.1} % (peak {:.2} / {:.2} MPa)",
                        100.0 * radial_share(&model, &q, &state)?,
                        state.humeroulnar.peak_pressure * 1e-6,
                        state.humeroradial.map_or(0.0, |c| c.peak_pressure * 1e-6)
                    ),
                    None => format!("{force:.0} N no balance"),
                })
            })
            .collect::<Result<_, _>>()?;
        println!(
            "{name}: clearances {:.3} / {:.3} mm; at rest at 0° gaps {:.3} / {:.3} mm; radial share at 0°: {}",
            definition.humeroulnar.clearance * 1e3,
            definition.humeroradial.clearance * 1e3,
            state.humeroulnar.smallest_gap * 1e3,
            state.humeroradial.map_or(f64::NAN, |c| c.smallest_gap * 1e3),
            shares.join(", ")
        );
        let mut flexed = Vec::new();
        for angle in [30.0, 60.0, 90.0, 120.0] {
            let Ok(at) = rest(&model, angle) else {
                flexed.push(format!("{angle:.0}° no rest pose"));
                continue;
            };
            let unloaded = model.state(&at)?;
            flexed.push(match axially_loaded(&model, &at, 100.0)? {
                Some((q, state)) => format!(
                    "{angle:.0}° {:.1} % (gaps at rest {:.3} / {:.3} mm)",
                    100.0 * radial_share(&model, &q, &state)?,
                    unloaded.humeroulnar.smallest_gap * 1e3,
                    unloaded
                        .humeroradial
                        .map_or(f64::NAN, |c| c.smallest_gap * 1e3)
                ),
                None => format!("{angle:.0}° no balance"),
            });
            let c = model.coordinates;
            let mut free = c.slides.to_vec();
            free.push(c.valgus);
            if let Some((q, state)) = axially_loaded_along(&model, &at, 100.0, &free)? {
                flexed.push(format!(
                    "valgus free {:.1} % ({:+.2}°)",
                    100.0 * radial_share(&model, &q, &state)?,
                    (q[c.valgus] - at[c.valgus]).to_degrees()
                ));
            }
            let loads = Loads {
                coordinate_forces: vec![(c.valgus, 2.0)],
                ..Loads::default()
            };
            if let Some(found) = balance(&model, &at, &c.free(), &loads)? {
                flexed.push(format!(
                    "valgus under 2 N·m {:.2}°",
                    (found.q[c.valgus] - at[c.valgus]).to_degrees()
                ));
            }
        }
        println!(
            "{name}: 100 N in flexion (asik2022 69 / 63 / 44 / 38 %; liu2022mcl valgus 4.76 / 3.70 / 2.52 / 1.17°): {}",
            flexed.join(", ")
        );
    }
    Ok(())
}

#[test]
#[ignore = "long: run with --ignored --nocapture; BODIES=1 holds the elbow by the ligament bodies; the outputs are logged in models/arm/ligament-solid-report.md"]
fn valgus_contact_patch_against_roth() -> TestResult {
    // roth2021 (read in full): at 90°, 5° of valgus held, intact,
    // ulnohumeral contact 68 SD 38 mm², mean 0.75 SD 0.41 MPa, peak 1.59 SD
    // 1.11 MPa; also the torque, as in the ligament tests.
    let bodies = std::env::var("BODIES").is_ok_and(|v| v == "1");
    let only = std::env::var("ROTH_ONLY").ok();
    for layers in [false, true] {
        if only.as_deref().is_some_and(|w| (w == "layers") != layers) {
            continue;
        }
        let model = elbow(bodies, layers, &[])?;
        let c = model.coordinates;
        let started = Instant::now();
        let at_rest = rest(&model, 90.0)?;
        println!(
            "{} ({}) 90°, rest: {} [{:.0} s]",
            label(layers),
            if bodies { "bodies" } else { "lines" },
            describe(&model.state(&at_rest)?),
            started.elapsed().as_secs_f64()
        );
        let free: Vec<usize> = c.free().into_iter().filter(|i| *i != c.valgus).collect();
        let mut q = at_rest.clone();
        let mut moments = Vec::new();
        for turn in [1.0, 2.0, 3.0, 4.0, 5.0] {
            q[c.valgus] = at_rest[c.valgus] + f64::to_radians(turn);
            let found = balance(&model, &q, &free, &Loads::default())?.ok_or("no balance")?;
            q = found.q.clone();
            moments.push(-found.net_force[c.valgus]);
        }
        println!(
            "{} ({}) 90°, valgus held 1..5°: {} N·m (roth2021 at 5°: 6.23 SD 1.30, 7.11 SD 3.15); at 5°: {} (roth2021 ulnohumeral 68 SD 38 mm², mean 0.75 SD 0.41, peak 1.59 SD 1.11 MPa) [{:.0} s]",
            label(layers),
            if bodies { "bodies" } else { "lines" },
            moments.iter().map(|m| format!("{m:.2}")).collect::<Vec<_>>().join(", "),
            describe(&model.state(&q)?),
            started.elapsed().as_secs_f64()
        );
        let loads = Loads {
            coordinate_forces: vec![(c.valgus, 2.0)],
            ..Loads::default()
        };
        match balance(&model, &at_rest, &c.free(), &loads)? {
            Some(found) => println!(
                "{} ({}) 90°, 2 N·m valgus: {:.2}° (liu2022mcl 2.52 SD 0.80°) [{:.0} s]",
                label(layers),
                if bodies { "bodies" } else { "lines" },
                (found.q[c.valgus] - at_rest[c.valgus]).to_degrees(),
                started.elapsed().as_secs_f64()
            ),
            None => println!("{}: no balance under 2 N·m", label(layers)),
        }
    }
    Ok(())
}

#[test]
#[ignore = "measurement of cost (round 4): run with --ignored --nocapture; PROBES=full balances every difference of the statics search in full"]
fn trace_an_axial_balance_with_the_layers() -> TestResult {
    // The rest pose at 0° and 100 N along the forearm, the lines holding
    // the joint: every step of the statics search, its time, and how the
    // tissue element ended.
    let mut arm: ArmDefinition = serde_json::from_str(ATLAS_ARM_JSON)?;
    let definition: ElbowDefinition = serde_json::from_str(ATLAS_ELBOW_JSON)?;
    arm.gravity = [0.0; 3];
    let mut options = CartilageOptions::default();
    options.settings.linearised_probes = std::env::var("PROBES").map_or(true, |v| v != "full");
    let model = RealElbow::assemble(
        arm.holding(&HELD),
        definition,
        Tendon::Rigid,
        &ElbowOptions {
            cartilage: CartilageModel::atlas_layers(options)?,
            ..ElbowOptions::default()
        },
    )?;
    let c = model.coordinates;
    let started = Instant::now();
    let mut observe = |it: &biomech::joint::statics::StaticIterate| {
        println!(
            "iteration {} imbalance {:.2e} J, added {:.1e}, rejected {} [{:.0} s]",
            it.iteration,
            it.imbalance,
            it.added_stiffness,
            it.rejected_trials,
            started.elapsed().as_secs_f64()
        );
    };
    let at_rest = model
        .settle_observed(
            &DVector::zeros(model.arm.coordinates.len()),
            &c.free(),
            &Loads::default(),
            statics(),
            &mut observe,
        )
        .map_err(|e| format!("rest: {e}"))?;
    println!("rest at 0° in {:.0} s", started.elapsed().as_secs_f64());
    let axis = Vector3::from(model.definition.joints[5].axis).normalize();
    let centre = Vector3::from(model.definition.humeroulnar.axis_point);
    let loads = Loads {
        body_forces: vec![BodyForce {
            body: model.definition.ulna.clone(),
            at: centre - axis * 0.2,
            force: axis * 100.0,
            follows: true,
        }],
        ..Loads::default()
    };
    match model.settle_observed(&at_rest.q, &c.slides, &loads, statics(), &mut observe) {
        Ok(found) => {
            let state = model.state(&found.q)?;
            println!(
                "100 N: {} in {:.0} s",
                describe(&state),
                started.elapsed().as_secs_f64()
            );
        }
        Err(error) => println!("100 N: {error}"),
    }
    Ok(())
}

#[test]
#[ignore = "measurement of cost: run with --ignored --nocapture"]
fn measure_one_balance_with_the_layers() -> TestResult {
    for layers in [false, true] {
        let started = Instant::now();
        let model = elbow(false, layers, &[])?;
        println!(
            "{} assembled in {:.1} s",
            label(layers),
            started.elapsed().as_secs_f64()
        );
        let started = Instant::now();
        let at_rest = rest(&model, 30.0)?;
        println!(
            "{} rest at 30° (two balances) in {:.1} s",
            label(layers),
            started.elapsed().as_secs_f64()
        );
        if let Some(state) = model.cartilage_state(&at_rest)? {
            println!(
                "layers: {} steps, {} iterations, residual {:.1e} N",
                state.steps, state.solve.iterations, state.solve.residual
            );
        }
    }
    Ok(())
}
