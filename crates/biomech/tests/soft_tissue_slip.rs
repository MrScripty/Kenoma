//! T-F7 (R27a rank 4): slip through the fat under a shear of the skin,
//! against `yamada2024` (5 men in their early 20s, BMI 17–26; B-mode
//! ultrasound of the volar forearm over the cephalic vein, supine, arm on a
//! plate; a slide sheet pressed 10 mm, then ±7.5 mm of skin shear at
//! 5 mm/s, referenced to bone; CC BY-NC-ND, values cited as facts).
//!
//! Measured (Table 2, as fractions of the skin's displacement): the vein's
//! top, about 2 mm deep, moved 0.8–1.1 in four subjects; its bottom, about
//! 4–5 mm deep, 0.1–0.3 in three (BMI 17–22). The authors' bonded
//! neo-Hookean model reproduced the top but not the slip below the vein.
//!
//! The model is the solver's: skin membrane, fat wedges with S T1 on their
//! inner face (R14i's loose tissue, k_t 2 × 10⁶ Pa/m, τ 300 Pa; the prior,
//! not fitted to `choi2023` here), muscle wedges on a bonded bone. The
//! section is MULTIS's volar forearm at its central level (the medians of
//! R25b's 95 in vivo trials at LA_A: skin 1.26 mm, fat 5.31 mm, muscle
//! 11.32 mm), plane strain along the limb (the shear runs across it, in the
//! short-axis image). The sheet's width is not given; 30 mm is judged.
//! Like for like: the point's displacement over the skin's, at full shear,
//! from bone.

#![allow(clippy::indexing_slicing, clippy::unwrap_used, clippy::expect_used)]

mod soft_tissue_strip;

use biomech::tissue::interface::{InterfaceLaw, Tangential};
use biomech::tissue::prism::ARM_FAT_SHEAR_MODULUS;
use biomech::tissue::skin::{ARM_SKIN, SKIN_PRESTRETCH};
use biomech::tissue::solid::NewtonOptions;
use soft_tissue_strip::{Strip, StripSpec};

const SKIN: f64 = 1.26e-3;

/// The fat's shear modulus (ST3's default, as the arm's sleeve).
const FAT_SHEAR: f64 = ARM_FAT_SHEAR_MODULUS;

fn spec(fat_on_muscle: InterfaceLaw, half_width: f64, fat_shear: f64) -> StripSpec {
    StripSpec {
        muscle: 11.32e-3,
        fat: 5.31e-3,
        skin: SKIN,
        muscle_shear: 3.68e3,
        fat_shear,
        skin_law: ARM_SKIN,
        fibre_angle: 39.4_f64.to_radians(),
        prestretch: SKIN_PRESTRETCH,
        fat_on_muscle,
        half_width,
        fine: 1.0e-3,
        muscle_per_metre: 1000.0,
        fat_per_metre: 1000.0,
        full_width: true,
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
fn travel(
    strip: &mut Strip,
    half_width: f64,
    from: (f64, f64),
    to: (f64, f64),
    steps: usize,
) -> (f64, f64) {
    let mut at = from;
    let mut share = 1.0 / steps as f64;
    let mut done = 0.0;
    while done < 1.0 - 1e-12 && share > 1.0 / (64.0 * steps as f64) {
        let next = (done + share).min(1.0);
        let place = (
            from.0 + (to.0 - from.0) * next,
            from.1 + (to.1 - from.1) * next,
        );
        let saved = (strip.x.clone(), strip.interface.clone());
        match strip.load(place.0, Some(place.1), half_width, &options()) {
            Ok(_) => {
                done = next;
                at = place;
            }
            Err(_) => {
                (strip.x, strip.interface) = saved;
                share *= 0.5;
            }
        }
    }
    at
}

/// The fractions of the skin's slide at 2 mm and 4.5 mm deep after the
/// sheet is pressed `push` and slid `slide`, and the push and slide reached
/// (a wedge turned inside out stops the travel where it was).
fn fractions(spec: &StripSpec, push: f64, slide: f64) -> Result<(f64, f64, f64, f64), String> {
    let mut strip = Strip::build(spec)?;
    let built = strip.x.clone();
    let pressed = travel(&mut strip, spec.half_width, (0.0, 0.0), (push, 0.0), 20);
    let (push, slide) = travel(&mut strip, spec.half_width, pressed, (pressed.0, slide), 20);
    if slide <= 0.0 {
        return Err(format!("no slide after a push of {:.2} mm", push * 1e3));
    }
    let shallow = strip
        .slip_at_depth(&built, 2.0e-3, SKIN)
        .ok_or("no point at 2 mm")?;
    let deep = strip
        .slip_at_depth(&built, 4.5e-3, SKIN)
        .ok_or("no point at 4.5 mm")?;
    Ok((shallow / slide, deep / slide, push, slide))
}

#[test]
#[ignore = "a measurement: about 6 minutes, 35 with its brackets (T-F7 fails: soft-tissue round ST2/ST3, section 4)"]
fn measure_the_fat_slip_against_yamada2024() {
    let law = InterfaceLaw::Sliding(Tangential::loose_tissue());
    let (shallow, deep, push, slide) =
        fractions(&spec(law, 15e-3, FAT_SHEAR), 10e-3, 7.5e-3).unwrap();
    println!(
        "T-F7: at 2 mm {shallow:.3} (measured 0.8–1.1), at 4.5 mm {deep:.3} (measured 0.1–0.3); \
         the sheet pressed {:.2} mm and slid {:.2} mm (asked 10 and 7.5)",
        push * 1e3,
        slide * 1e3
    );
    // Brackets, printed: the deep face bonded and free, and the sheet's width.
    for (name, bracket, half) in [
        ("bonded deep face", InterfaceLaw::Bonded, 15e-3),
        (
            "free deep face",
            InterfaceLaw::Sliding(Tangential::Free),
            15e-3,
        ),
        ("sheet 20 mm", law, 10e-3),
        ("sheet 50 mm", law, 25e-3),
    ] {
        match fractions(&spec(bracket, half, FAT_SHEAR), 10e-3, 7.5e-3) {
            Ok((s, d, p, q)) => println!(
                "  {name}: at 2 mm {s:.3}, at 4.5 mm {d:.3} (pressed {:.2}, slid {:.2} mm)",
                p * 1e3,
                q * 1e3
            ),
            Err(e) => println!("  {name}: no balance ({e})"),
        }
    }
    assert!((0.8..=1.1).contains(&shallow), "at 2 mm {shallow}");
    assert!((0.1..=0.3).contains(&deep), "at 4.5 mm {deep}");
}
