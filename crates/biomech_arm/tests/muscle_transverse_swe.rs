//! T-M-transverse (soft-tissue round ST5; R49a section 5): the relaxed
//! muscle's shear modulus across its fibres in the solver's own law, for
//! biceps and brachialis, against shear-wave elastography (SWE) with the
//! transducer across the fibres in the MULTIS posture (supine, arm
//! straight, palm up), rate-matched.
//!
//! **What the model gives.** The ground substance is transversely isotropic
//! about the fibres ([`MatrixShape`]): shear in the plane normal to the
//! fibres has `r μ_L`, the SWE mode with the wave and its polarisation both
//! across the fibres (`ngo2022`, equation 11). Its rate is R14c's Prony
//! series (`matrix=prony`, [`matrix_series`], anchored at 300 Hz), so the
//! model's value at SWE's band is `r μ_L G′(f)/G_ref`, at f = 300 Hz (R14c's
//! reading of the band, 150–500 Hz, judged). The per-unit modulus `r` is
//! measured here from the law itself (a small simple shear of
//! [`matrix_response`]), not assumed.
//!
//! **What was measured** (wave speeds; μ = ρc² with the model's muscle
//! density, 1060 kg/m³: the scanners' convention is 1000, so their moduli
//! are ×1.06 here, derived):
//! - biceps, transverse, supine, arm fully extended, palms up:
//!   `vuorenmaa2022` (24 volunteers, 18 F and 6 M, pooled; sexes not
//!   reported apart), GE 1.49 / 1.58 m/s and Canon 2.29 / 2.33 m/s (two
//!   operators each); `gennisson2010` Table 2 (one volunteer, sex not
//!   reported), elbow at 165°, 2.48 m/s;
//! - brachialis, transverse, `gennisson2010` Table 2 (the same volunteer),
//!   elbow at 90 / 115 / 140 / 165°: 1.23 / 1.15 / 1.02 / 1.78 m/s
//!   (R49a's moduli 1.51 / 1.32 / 1.04 / 3.17 kPa at ρ 1000).
//!
//! The check is that the model's value lies inside the measured range for
//! each muscle. The two scanners disagree by a factor of 2.3 across the
//! fibres (the transverse wave is dispersive, R49a 1.1), so the range is
//! wide; no average across the cohorts can weight the sexes equally (none
//! reports them apart), so none is taken. `knight2021`'s vastus lateralis
//! (one woman; μ_T 1.93 ± 0.41 kPa, μ_T/μ_L 0.345 ± 0.111) is printed as an
//! analogue for the muscles that take brachialis's ratio.
//!
//! **Round ST6.** The check is made under the default per-muscle ratios
//! (`matrix-anisotropic`) and under the staged forearm ratio
//! (`matrix-anisotropic:forearm`, R53a), through the solver's own option
//! path ([`Viscoelasticity::matrix_law`]): biceps and brachialis are not
//! forearm muscles, so both must pass unchanged. The forearm's flexor carpi
//! radialis is printed against `yin2018swe`'s transverse scan (20 adults,
//! 10 M and 10 F; abstract only) and not tested: the staged 0.61 is derived
//! from that value, so it is no check of it. No cross-fibre measurement of
//! brachioradialis or of any forearm extensor exists (R53a section 2.1);
//! brachioradialis's model value is printed only.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod common;

use biomech::tissue::prony::{matrix_response, MatrixShape};
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::tissue_mass::MUSCLE_DENSITY;
use biomech_arm::tissue_viscoelastic::{matrix_series, Viscoelasticity, MATRIX_REFERENCE_SHEAR};
use common::TestResult;
use nalgebra::{Matrix3, Vector3};

/// The scanners' density, kg/m³.
const SCANNER_DENSITY: f64 = 1000.0;

/// SWE's band as R14c reads it, Hz: the value, and the bracket (judged).
const SWE_FREQUENCY: f64 = 300.0;
const SWE_BAND: [f64; 2] = [150.0, 500.0];

/// Transverse shear-wave speeds, m/s, with their source and posture.
const BICEPS: [(&str, f64); 5] = [
    ("vuorenmaa2022 GE, operator 1", 1.49),
    ("vuorenmaa2022 GE, operator 2", 1.58),
    ("vuorenmaa2022 Canon, operator 1", 2.29),
    ("vuorenmaa2022 Canon, operator 2", 2.33),
    ("gennisson2010 Table 2, 165°", 2.48),
];
const BRACHIALIS: [(&str, f64); 4] = [
    ("gennisson2010 Table 2, 90°", 1.229),
    ("gennisson2010 Table 2, 115°", 1.149),
    ("gennisson2010 Table 2, 140°", 1.020),
    ("gennisson2010 Table 2, 165°", 1.780),
];

/// `yin2018swe` (abstract): the relaxed flexor carpi radialis, transverse
/// scan, 2-D SWE, Young's modulus 9.2 ± 1.6 kPa (E = 3ρc², ρ 1000 kg/m³;
/// 20 adults, 10 M and 10 F, pooled).
const FCR_TRANSVERSE_E: (f64, f64) = (9.2e3, 1.6e3);

/// The law's shear modulus per unit μ_L for a small simple shear in the
/// plane normal to the fibres (fibres along y, shear of x along z).
fn transverse_unit_modulus(ratio: f64) -> Result<f64, Box<dyn std::error::Error>> {
    let fibre = Vector3::y();
    let shape = MatrixShape {
        transverse_ratio: ratio,
    };
    let energy = |gamma: f64| -> Result<f64, Box<dyn std::error::Error>> {
        let mut f = Matrix3::identity();
        f[(0, 2)] = gamma;
        Ok(matrix_response(&f, shape, &fibre, 1.0, false)?.0)
    };
    // W = ½ μ γ² at small strain: μ = W″(0), by central differences.
    let h = 1e-4;
    Ok((energy(h)? - 2.0 * energy(0.0)? + energy(-h)?) / (h * h))
}

#[test]
fn the_models_cross_fibre_shear_lies_in_the_measured_swe_range() -> TestResult {
    let tissue = TissueDefinition::atlas()?;
    let constants = &tissue.constants;
    let along = constants.muscle_shear_modulus.value;
    let series = matrix_series();
    // The series is per unit of its reference modulus (R14c's 5.23 kPa,
    // the arm's μ_L): G′(f)/G_ref.
    assert!(
        (along - MATRIX_REFERENCE_SHEAR).abs() < 1e-9,
        "μ_L is the series' reference"
    );
    let scale = |f: f64| series.storage(f);
    let to_model = MUSCLE_DENSITY / SCANNER_DENSITY;
    println!(
        "μ_L {along:.0} Pa; G′(f)/G_ref: {:.3} at {} Hz, {:.3}–{:.3} over {}–{} Hz; measured moduli ×{to_model:.2} (density {MUSCLE_DENSITY} over {SCANNER_DENSITY})",
        scale(SWE_FREQUENCY),
        SWE_FREQUENCY,
        scale(SWE_BAND[0]),
        scale(SWE_BAND[1]),
        SWE_BAND[0],
        SWE_BAND[1]
    );
    let mut outside = Vec::new();
    for item in ["matrix-anisotropic", "matrix-anisotropic:forearm"] {
        let mut options = Viscoelasticity::default();
        assert_eq!(options.read(item), Ok(true), "{item}");
        println!("== {item}");
        for (muscles, measured) in [
            (&["biceps_long", "biceps_short"][..], &BICEPS[..]),
            (&["brachialis"][..], &BRACHIALIS[..]),
        ] {
            let moduli: Vec<f64> = measured
                .iter()
                .map(|(_, c)| MUSCLE_DENSITY * c * c)
                .collect();
            for ((source, c), mu) in measured.iter().zip(&moduli) {
                println!("  measured {source}: {c:.3} m/s, {:.2} kPa", mu * 1e-3);
            }
            let low = moduli.iter().copied().fold(f64::INFINITY, f64::min);
            let high = moduli.iter().copied().fold(0.0, f64::max);
            for name in muscles {
                let muscle = tissue
                    .muscles
                    .iter()
                    .find(|m| m.name == *name)
                    .ok_or(format!("no tissue body {name}"))?;
                let own = muscle
                    .transverse_ratio(constants)
                    .ok_or(format!("{name} states no cross-fibre ratio"))?;
                // The ratio the solver gives the body under this option.
                let ratio = options
                    .matrix_law(name, Some(own))
                    .ok_or("no matrix law")?
                    .shape
                    .transverse_ratio;
                assert_eq!(ratio, own, "{item} changes {name}'s ratio");
                let unit = transverse_unit_modulus(ratio)?;
                let model = |f: f64| along * unit * series.storage(f);
                let (centre, band) = (model(SWE_FREQUENCY), SWE_BAND.map(model));
                println!(
                "{name}: r {ratio:.4} (the law's transverse modulus per unit μ_L {unit:.4}); model μ_T {:.2} kPa at {SWE_FREQUENCY} Hz ({:.2}–{:.2} over the band) against {:.2}–{:.2} kPa measured",
                centre * 1e-3,
                band[0] * 1e-3,
                band[1] * 1e-3,
                low * 1e-3,
                high * 1e-3
            );
                assert!(
                    (unit - ratio).abs() < 1e-4,
                    "{name}: the law's transverse modulus {unit} is not r = {ratio}"
                );
                if !(low..=high).contains(&centre) {
                    outside.push(format!(
                        "{item}: {name} {:.2} kPa against {:.2}–{:.2}",
                        centre * 1e-3,
                        low * 1e-3,
                        high * 1e-3
                    ));
                }
            }
        }
        // The forearm (round ST6): printed, not tested.
        for name in ["flexor_carpi_radialis", "brachioradialis"] {
            let own = tissue
                .muscles
                .iter()
                .find(|m| m.name == name)
                .and_then(|m| m.transverse_ratio(constants))
                .or(constants.matrix_transverse_ratio.as_ref().map(|c| c.value));
            let ratio = options
                .matrix_law(name, own)
                .ok_or("no matrix law")?
                .shape
                .transverse_ratio;
            let model = along * transverse_unit_modulus(ratio)? * series.storage(SWE_FREQUENCY);
            let measured = if name == "flexor_carpi_radialis" {
                let (e, sd) = FCR_TRANSVERSE_E;
                format!(
                "yin2018swe transverse {:.2} ± {:.2} kPa (E/3 ×{to_model:.2}; abstract only; the staged ratio's own basis, not a check)",
                e / 3.0 * to_model * 1e-3,
                sd / 3.0 * to_model * 1e-3
            )
            } else {
                "no cross-fibre measurement".to_string()
            };
            println!(
            "  {name}: r {ratio:.4}; model μ_T {:.2} kPa at {SWE_FREQUENCY} Hz; measured: {measured}",
            model * 1e-3
        );
        }
    }
    // knight2021's vastus lateralis (one woman), the analogue for the
    // muscles that take brachialis's ratio: printed, not tested.
    let generic = constants
        .matrix_transverse_ratio
        .as_ref()
        .map_or(0.2696, |c| c.value);
    println!(
        "analogue: knight2021 vastus lateralis μ_T 1.93 ± 0.41 kPa (×{to_model:.2}: {:.2}), μ_T/μ_L 0.345 ± 0.111 (one woman, 100–400 Hz); model with r {generic:.4}: {:.2} kPa at {SWE_FREQUENCY} Hz",
        1.93 * to_model,
        along * generic * series.storage(SWE_FREQUENCY) * 1e-3
    );
    assert!(
        outside.is_empty(),
        "outside the measured range: {outside:?}"
    );
    Ok(())
}
