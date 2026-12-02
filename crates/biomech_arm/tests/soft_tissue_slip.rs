//! T-F7 (R27a rank 4): slip through the fat under a shear of the skin,
//! against `yamada2024` (5 men in their early 20s, BMI 17–26; B-mode
//! ultrasound of the volar forearm over the cephalic vein, supine, arm on a
//! plate; a slide sheet pressed 10 mm, then ±7.5 mm of skin shear at
//! 5 mm/s, referenced to bone; CC BY-NC-ND, values cited as facts).
//!
//! Measured (Table 2, as fractions of the skin's displacement): the vein's
//! top, 1.5–2.2 mm deep in the four lean men (mean 1.95), moved 0.8–1.1;
//! its bottom, 4.4–5.5 mm deep, 0.1–0.3 in three of them. The vein runs in
//! the membranous layer (`abuhijleh2006`), which splits round it: the slip
//! lies across the vein's band, between the superficial and the deep fat.
//!
//! The model is ST4's (R47a 2.4; `soft_tissue_block`, plane strain along
//! the limb, the shear across it as in the short-axis image): skin
//! membrane; superficial fat bonded to it, sliding on the deep fat by S T1 (R14i's loose tissue, k_t 2 × 10⁶ Pa/m,
//! τ 300 Pa; the prior, not fitted to `choi2023` here); the deep fat bonded
//! to the muscle's fascia; muscle on a bonded bone. The section is MULTIS's
//! volar forearm at its central level (the medians of R25b's 95 in vivo
//! trials at LA_A: skin 1.26 mm, fat 5.31 mm, muscle 11.32 mm). The
//! sheet's width is not given; 30 mm is judged.
//!
//! The superficial share is 0.5 (derived, R48b: the membranous line read
//! in the MULTIS cines of 95 subjects lies at 0.49 of the fat where one line
//! shows, the sexes weighted equally; men 0.44, women 0.53), with 0.3–0.7
//! as its sensitivity range (derived) and 0.13 as a lower bracket at a
//! superficial vein (judged: derived from this same table, the vein's top
//! at 1.26 + 0.69 = 1.95 mm). The deep fat's stiffness equals the
//! superficial's, with 0.5× as a sensitivity (judged, R48b). The test is
//! gated on every share run.
//!
//! Like for like: each point's displacement over the skin's, at full shear,
//! from bone, at the vein's top as measured (1.95 mm, the four lean men's
//! mean; where it falls on the membranous layer, its superficial side,
//! which the vein's top wall moves with) and at 4.5 mm (the vein's bottom;
//! 5.0 mm printed).

#![allow(clippy::indexing_slicing, clippy::unwrap_used, clippy::expect_used)]

mod soft_tissue_block;

use biomech::tissue::interface::{InterfaceLaw, Tangential};
use biomech::tissue::prism::ARM_FAT_SHEAR_MODULUS;
use biomech::tissue::skin::{ARM_SKIN, SKIN_PRESTRETCH};
use biomech::tissue::solid::NewtonOptions;
use nalgebra::Vector3;
use soft_tissue_block::{Block, BlockSpec, MuscleLayer, MuscleModel, Section, SkinEdges};

const SKIN: f64 = 1.26e-3;
/// The superficial fat's share (R48b, derived).
const SUPERFICIAL_SHARE: f64 = 0.5;

/// The fat's layers and how they are held.
#[derive(Clone, Copy, Debug)]
struct Layers {
    /// The superficial share, or one layer.
    superficial: Option<f64>,
    membranous: InterfaceLaw,
    fat_on_muscle: InterfaceLaw,
    /// The deep fat's shear modulus over the superficial's.
    deep_scale: f64,
}

fn spec(layers: Layers, half_width: f64, fat_shear: f64) -> BlockSpec {
    BlockSpec {
        muscle: 11.32e-3,
        fat: 5.31e-3,
        skin: SKIN,
        superficial_share: layers.superficial,
        // ST4's wedges at R25b's linear fit at the forearm's front (kept
        // for this test of the fat's slip, which the muscle barely enters).
        muscle_layers: MuscleLayer::whole(3.68e3),
        muscle_model: MuscleModel::Wedges,
        fat_shear,
        deep_fat_shear: fat_shear * layers.deep_scale,
        skin_law: ARM_SKIN,
        fibre_angle: 39.4_f64.to_radians(),
        prestretch: SKIN_PRESTRETCH,
        fat_on_muscle: layers.fat_on_muscle,
        membranous: layers.membranous,
        half_width,
        half_length: half_width,
        fine: 1.0e-3,
        along: 1.0e-3,
        fat_per_metre: 1000.0,
        muscle_top_cell: 1.0e-3,
        muscle_growth: 1.0,
        across_extent: (4.0, 8.0),
        along_extent: 4.0,
        section: Section::PlaneStrain,
        skin_edges: SkinEdges::Held,
        crossed: true,
        edge_radius: 0.0,
        profile: None,
        free_across: None,
        limb: None,
        muscle_readout: None,
    }
}

fn options() -> NewtonOptions {
    NewtonOptions {
        force_tolerance: 1e-9,
        max_iterations: 120,
        linear_tolerance: 1e-10,
        max_linear_iterations: 20_000,
    }
}

/// Moves the sheet from (`push`, `slide`) toward `to` in steps that are
/// halved, from the last balance, whenever one fails; returns where it got.
fn travel(block: &mut Block, from: (f64, f64), to: (f64, f64), steps: usize) -> (f64, f64) {
    let mut at = from;
    let mut share = 1.0 / steps as f64;
    let mut done = 0.0;
    while done < 1.0 - 1e-12 && share > 1.0 / (64.0 * steps as f64) {
        let next = (done + share).min(1.0);
        let place = (
            from.0 + (to.0 - from.0) * next,
            from.1 + (to.1 - from.1) * next,
        );
        let saved = (block.x.clone(), block.interfaces.clone());
        block.spread(place.0 - at.0);
        match block.load(place.0, Some(Vector3::new(place.1, 0.0, 0.0)), &options()) {
            Ok(_) => {
                done = next;
                at = place;
            }
            Err(_) => {
                (block.x, block.interfaces) = saved;
                share *= 0.5;
            }
        }
    }
    at
}

/// The vein's top as measured: the mean depth in the four lean men of
/// `yamada2024` Table 2 (2.1, 2.2, 1.5, 2.0 mm).
const VEIN_TOP: f64 = 1.95e-3;

/// The slips over the skin's after the sheet is pressed `push` and slid
/// `slide`: at the vein's top ([`VEIN_TOP`]; the superficial side where it
/// falls on the membranous layer), at 2.0 mm, at 4.5 mm and at 5.0 mm;
/// and the push and slide reached.
fn fractions(spec: &BlockSpec, push: f64, slide: f64) -> Result<([f64; 4], f64, f64), String> {
    let mut block = Block::build(spec)?;
    let pressed = travel(&mut block, (0.0, 0.0), (push, 0.0), 20);
    let (push, slide) = travel(&mut block, pressed, (pressed.0, slide), 20);
    if slide <= 0.0 {
        return Err(format!("no slide after a push of {:.2} mm", push * 1e3));
    }
    let at = |depth: f64| {
        block
            .slip_at_depth(depth)
            .ok_or(format!("no point at {depth}"))
    };
    Ok((
        [
            at(VEIN_TOP)? / slide,
            at(2.0e-3)? / slide,
            at(4.5e-3)? / slide,
            at(5.0e-3)? / slide,
        ],
        push,
        slide,
    ))
}

fn print_case(name: &str, result: &Result<([f64; 4], f64, f64), String>) {
    match result {
        Ok((f, p, q)) => println!(
            "  {name}: vein top (1.95 mm) {:.3}, 2.0 mm {:.3}, 4.5 mm {:.3}, 5.0 mm {:.3} \
             (pressed {:.2}, slid {:.2} mm)",
            f[0],
            f[1],
            f[2],
            f[3],
            p * 1e3,
            q * 1e3
        ),
        Err(e) => println!("  {name}: no balance ({e})"),
    }
}

/// The superficial shares run (`ST4_SHARES`, comma-separated): R48b's 0.5
/// and its range 0.3–0.7 (derived), and 0.13, the lower bracket at a vein
/// (judged).
fn shares() -> Vec<f64> {
    std::env::var("ST4_SHARES")
        .unwrap_or_else(|_| "0.13,0.3,0.5,0.7".into())
        .split(',')
        .filter_map(|v| v.trim().parse().ok())
        .collect()
}

#[test]
#[ignore = "a measurement: several minutes per share, more with its brackets (soft-tissue round ST4)"]
fn measure_the_fat_slip_against_yamada2024() {
    let st1 = InterfaceLaw::Sliding(Tangential::loose_tissue());
    let design = |share: f64| Layers {
        superficial: Some(share),
        membranous: st1,
        fat_on_muscle: InterfaceLaw::Bonded,
        deep_scale: 1.0,
    };
    // The cases, each on its own thread: the shares and the deep fat at half
    // the superficial's stiffness (all gated), then (`ST4_BRACKETS`) the
    // alternatives at the derived share (printed).
    let mut cases: Vec<(String, Layers, f64, bool)> = shares()
        .into_iter()
        .map(|share| (format!("share {share:.2}"), design(share), 15e-3, true))
        .collect();
    cases.push((
        format!("share {SUPERFICIAL_SHARE:.2}, the deep fat 0.5x as stiff"),
        Layers {
            deep_scale: 0.5,
            ..design(SUPERFICIAL_SHARE)
        },
        15e-3,
        true,
    ));
    if std::env::var("ST4_BRACKETS").is_ok() {
        let base = design(SUPERFICIAL_SHARE);
        cases.extend([
            (
                "one layer sliding on the fascia by S T1 (ST3)".to_string(),
                Layers {
                    superficial: None,
                    membranous: st1,
                    fat_on_muscle: st1,
                    deep_scale: 1.0,
                },
                15e-3,
                false,
            ),
            (
                "two layers (0.5), the deep fat also sliding on the fascia by S T1".to_string(),
                Layers {
                    fat_on_muscle: st1,
                    ..base
                },
                15e-3,
                false,
            ),
            (
                "two layers (0.5), the membranous layer free".to_string(),
                Layers {
                    membranous: InterfaceLaw::Sliding(Tangential::Free),
                    ..base
                },
                15e-3,
                false,
            ),
            (
                "two layers (0.5), sheet 20 mm".to_string(),
                base,
                10e-3,
                false,
            ),
            (
                "two layers (0.5), sheet 50 mm".to_string(),
                base,
                25e-3,
                false,
            ),
        ]);
    }
    let results: Vec<_> = std::thread::scope(|scope| {
        let handles: Vec<_> = cases
            .iter()
            .map(|(name, layers, half, _)| {
                scope.spawn(move || {
                    (
                        name.clone(),
                        fractions(&spec(*layers, *half, ARM_FAT_SHEAR_MODULUS), 10e-3, 7.5e-3),
                    )
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    println!(
        "T-F7, two fat layers (ST4's design) across the superficial share's judged bracket (R48b):"
    );
    let mut outside = Vec::new();
    for ((name, result), (_, _, _, asserted)) in results.iter().zip(&cases) {
        print_case(name, result);
        if !asserted {
            continue;
        }
        match result {
            Ok((f, _, _)) => {
                if !(0.8..=1.1).contains(&f[0]) {
                    outside.push(format!("{name}: the vein's top {:.3} (0.8–1.1)", f[0]));
                }
                if !(0.1..=0.3).contains(&f[2]) {
                    outside.push(format!("{name}: at 4.5 mm {:.3} (0.1–0.3)", f[2]));
                }
            }
            Err(e) => outside.push(format!("{name}: no balance ({e})")),
        }
    }
    assert!(
        outside.is_empty(),
        "T-F7 outside the measured range: {outside:?}"
    );
}
