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
use biomech::tissue::prism::ARM_FAT_SHEAR_MODULUS_R25B;
use biomech::tissue::skin::{ARM_SKIN, SKIN_PRESTRETCH};
use biomech::tissue::solid::NewtonOptions;
use soft_tissue_strip::{Strip, StripSpec};

const SKIN: f64 = 1.26e-3;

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

/// The fractions of the skin's slide at 2 mm and 4.5 mm deep after the
/// sheet is pressed `push` and slid `slide`.
fn fractions(spec: &StripSpec, push: f64, slide: f64) -> Result<(f64, f64), String> {
    let mut strip = Strip::build(spec)?;
    let built = strip.x.clone();
    let steps = 20;
    for k in 1..=steps {
        strip.load(
            push * k as f64 / steps as f64,
            Some(0.0),
            spec.half_width,
            &options(),
        )?;
    }
    for k in 1..=steps {
        strip.load(
            push,
            Some(slide * k as f64 / steps as f64),
            spec.half_width,
            &options(),
        )?;
    }
    let shallow = strip
        .slip_at_depth(&built, 2.0e-3, SKIN)
        .ok_or("no point at 2 mm")?;
    let deep = strip
        .slip_at_depth(&built, 4.5e-3, SKIN)
        .ok_or("no point at 4.5 mm")?;
    Ok((shallow / slide, deep / slide))
}

#[test]
fn the_fat_slips_as_yamada2024_measured() {
    let law = InterfaceLaw::Sliding(Tangential::loose_tissue());
    let (shallow, deep) =
        fractions(&spec(law, 15e-3, ARM_FAT_SHEAR_MODULUS_R25B), 10e-3, 7.5e-3).unwrap();
    println!(
        "T-F7: at 2 mm {shallow:.3} (measured 0.8–1.1), at 4.5 mm {deep:.3} (measured 0.1–0.3)"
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
        match fractions(
            &spec(bracket, half, ARM_FAT_SHEAR_MODULUS_R25B),
            10e-3,
            7.5e-3,
        ) {
            Ok((s, d)) => println!("  {name}: at 2 mm {s:.3}, at 4.5 mm {d:.3}"),
            Err(e) => println!("  {name}: no balance ({e})"),
        }
    }
    assert!((0.8..=1.1).contains(&shallow), "at 2 mm {shallow}");
    assert!((0.1..=0.3).contains(&deep), "at 4.5 mm {deep}");
}
