//! The tissue's rate-dependent stiffness (round P14), off unless named in
//! a list such as the measurements' `TISSUE_PATH` ([`crate::tissue_damping`]
//! reads the items):
//!
//! - `matrix=prony`: the muscle's ground substance as R14c's seven-term
//!   Prony series ([`MATRIX_SERIES`]; `docs/plans/accurate-arm-baseline/
//!   reports/r14c-rate-dependent-tissue.md` section 6.3), in place of the
//!   elastic μ = 5.23 kPa. That modulus (`eby2015`) is a shear-wave
//!   elastography value, which R14c places near 300 Hz; the series is
//!   anchored there (G′(300 Hz) = 5.29 kPa against 5.23) and relaxes to
//!   G∞ = 448 Pa, with `tan δ` 0.31–0.34 from 0.01 to 800 Hz. It scales
//!   with each brick's own modulus as built (the series is given per unit
//!   of [`MATRIX_REFERENCE_SHEAR`]). Since round P17 its branches are linear
//!   in the deviatoric Green strain, with an exact free energy
//!   ([`BranchStrain::Green`]); `matrix=prony-qlv` keeps round P14's
//!   branches ([`BranchStrain::Isochoric`]), whose stored energy fails at
//!   finite strain.
//! - `matrix-anisotropic`, `matrix-anisotropic:r` or
//!   `matrix-anisotropic:uniform`: the muscle's ground substance
//!   transversely isotropic about the fibres, with shear modulus `r` times
//!   the along-fibre one across the fibres
//!   ([`biomech::tissue::prony::MatrixShape`]). Without a value (round
//!   P17), each muscle takes the ratio its tissue definition states
//!   (`tissue-spec.toml`, labelled measured or derived there and in the
//!   register): brachialis 0.2696, measured (Gennisson et al. 2010, Table
//!   1, 1.58 ± 0.15 kPa across against 5.86 ± 0.20 kPa along, supersonic
//!   shear imaging, one volunteer, n = 1); both heads of biceps 0.6914,
//!   derived from the same volunteer's wave speeds (2.27 against 2.73 m/s, Table 2); every other
//!   muscle brachialis's, derived; [`TRANSVERSE_RATIO`] where a definition
//!   states none. `:r` gives every muscle `r`, `:uniform` every muscle
//!   [`TRANSVERSE_RATIO`] (round P14's `matrix-anisotropic`). The
//!   along-fibre modulus stays the body's own (`eby2015` measured along the
//!   fibres). With `matrix=prony` the series acts on the anisotropic law.
//! - `matrix-anisotropic:forearm` (round ST6, staged; R53a; **the default
//!   since soft-tissue round ST8**, `crate::tissue_defaults`, after the 2 kg
//!   curl with it met every check, `reports/soft-tissue-st8.md` section 4): as
//!   `matrix-anisotropic`, except that the forearm's muscles
//!   ([`FOREARM_FLEXORS`], [`FOREARM_EXTENSORS`]) take
//!   [`FOREARM_TRANSVERSE_RATIO`], 0.61, in place of the 0.2696 they
//!   otherwise carry over from brachialis. The flexors' value is derived
//!   from the flexor carpi radialis's own transverse shear-wave
//!   elastography (`yin2018swe`, read in abstract: an abstract-only input on
//!   the gap list); the extensors' is an analogue, carried from the flexor
//!   by judgement (`smith2023mre`, `romano2021`: no study puts the extensors
//!   below the flexors). Nothing here is fitted to the MULTIS indentation
//!   trials, so T-F3 at the forearm stays a check.
//! - `tendon=prony`: R14d's five-branch Prony series on the tendon fibres'
//!   stress (`r14d-tendon-viscoelasticity.md` section 9), the body's 1-D
//!   tendon curve taken as the relaxed response; on the origin and
//!   insertion tendons and, as an analogue with no data in the band, the
//!   internal tendons (aponeuroses) ([`TENDON_SERIES`]).
//! - `tendon-slow`: the same with two slow branches (100 s and 1000 s) for
//!   held postures ([`TENDON_SLOW_SERIES`]).
//!
//! No temperature correction: the two studies disagree in sign (`huang2009`
//! against `woo1987`), and the loss tangent's ±30 % range covers both
//! (R14d section 7).

use biomech::tissue::coupled::CoupledError;
use biomech::tissue::prony::{
    BranchStrain, FibreBranches, MatrixLaw, MatrixShape, PronySeries, PronyTerm,
};
use biomech::tissue::regions::Region;

use crate::tissue_arm::TissueArm;

/// The shear modulus R14c's series is fitted to, Pa: `eby2015`'s slack long
/// head of biceps at 90°, by shear-wave elastography (taken as the value
/// near 300 Hz, R14c section 2).
pub const MATRIX_REFERENCE_SHEAR: f64 = 5230.0;

/// R14c's equilibrium modulus G∞, Pa.
pub const MATRIX_EQUILIBRIUM: f64 = 448.0;

/// R14c's branches, `(τ in s, gᵢ in Pa)`: one per decade from 0.1 ms to
/// 100 s, fitted by non-negative least squares to `G′ = 5.23 kPa · (f/300
/// Hz)^0.20` and `tan δ = tan(0.1π) = 0.325` over 0.01–1000 Hz (R14c
/// section 6.3, computed there; the composite exponent α = 0.20, range
/// 0.13–0.27, is R14c's judgement over six methods).
pub const MATRIX_SERIES: [(f64, f64); 7] = [
    (1e-4, 4178.0),
    (1e-3, 2021.0),
    (1e-2, 1325.0),
    (0.1, 828.0),
    (1.0, 522.0),
    (10.0, 348.0),
    (100.0, 105.0),
];

/// Cross-fibre over along-fibre shear modulus of relaxed muscle: the
/// brachialis at rest, 1.58 / 5.86 kPa (`gennisson2010`, Table 1: one
/// volunteer, n = 1, sex not reported). The biceps' group velocities in the same study (2.27 against
/// 2.73 m/s, Table 2) would give 0.69: the ratio is uncertain by that much.
pub const TRANSVERSE_RATIO: f64 = 1.58 / 5.86;

/// R53a's staged cross-fibre ratio for the forearm's muscles (round ST6;
/// `matrix-anisotropic:forearm`). DERIVED from `yin2018swe` (abstract only:
/// 20 adults, 10 men and 10 women, 25 ± 5 years; relaxed flexor carpi
/// radialis, transverse scan, 2-D shear-wave elastography E 9.2 ± 1.6 kPa;
/// μ_T = E/3 = 3.07 kPa at the scanners' density 1000 kg/m³, 3.25 kPa at the
/// model's 1060): r μ_L G′(300 Hz)/G_ref = 3.25 kPa with μ_L 5.23 kPa gives
/// r = 0.614 (R53a section 3.2, `tools/research/r53a/r53a_mapping.py`).
/// The pooled mean of 10 men and 10 women weights the sexes equally; the
/// study gives no values by sex. For the extensors an ANALOGUE, JUDGED: no
/// measurement of their cross-fibre stiffness exists (R53a section 2.1);
/// `smith2023mre` (MRE, 11 M / 2 F) puts the extensors above the flexors and
/// `romano2021` (along-fibre SWE, 15 M / 12 F) ECR over FDP by 1.19, so the
/// flexor's value is carried at a factor 1.00 (central) to 1.19.
pub const FOREARM_TRANSVERSE_RATIO: f64 = 0.61;

/// The flexors' band on [`FOREARM_TRANSVERSE_RATIO`]: ±1 SD of
/// `yin2018swe`'s transverse value (derived, R53a section 3.4).
pub const FOREARM_FLEXOR_BAND: [f64; 2] = [0.51, 0.72];

/// The extensors' band: the flexors' ±1 SD times the extensor factor
/// 1.00–1.19 (derived from an analogue, judged; R53a section 3.4).
pub const FOREARM_EXTENSOR_BAND: [f64; 2] = [0.51, 0.86];

/// The forearm's flexor (anterior) compartment, by the arm definition's
/// names (heads included): R53a's flexors (FCR, PL, FDS, FDP, FCU, FPL and
/// pronator teres) and pronator quadratus, the compartment's deep muscle
/// (judged: the same compartment, unmeasured).
pub const FOREARM_FLEXORS: [&str; 11] = [
    "pronator_teres",
    "pronator_teres_ulnar",
    "flexor_carpi_radialis",
    "palmaris_longus",
    "flexor_carpi_ulnaris",
    "flexor_carpi_ulnaris_ulnar",
    "flexor_digitorum_superficialis",
    "flexor_digitorum_superficialis_radial",
    "flexor_digitorum_profundus",
    "flexor_pollicis_longus",
    "pronator_quadratus",
];

/// The forearm's extensor (posterior) compartment: R53a's extensors (ECRL,
/// ECRB, ED, EDM, ECU, anconeus and supinator) with the deep extensors of the
/// thumb and index and brachioradialis, the compartment's radial group with
/// ECRL and ECRB (judged: the same compartment, unmeasured across its
/// fibres).
pub const FOREARM_EXTENSORS: [&str; 13] = [
    "brachioradialis",
    "extensor_carpi_radialis_longus",
    "extensor_carpi_radialis_brevis",
    "extensor_carpi_ulnaris",
    "extensor_carpi_ulnaris_ulnar",
    "extensor_digitorum",
    "extensor_digiti_minimi",
    "extensor_indicis",
    "extensor_pollicis_longus",
    "extensor_pollicis_brevis",
    "abductor_pollicis_longus",
    "supinator",
    "anconeus",
];

/// The staged forearm ratio ([`FOREARM_TRANSVERSE_RATIO`]) for a forearm
/// muscle named `name`, or `None` for any other muscle.
pub fn staged_forearm_ratio(name: &str) -> Option<f64> {
    (FOREARM_FLEXORS.contains(&name) || FOREARM_EXTENSORS.contains(&name))
        .then_some(FOREARM_TRANSVERSE_RATIO)
}

/// R14d's tendon branches in the relaxed-curve form, `(τ in s, γᵢ)`: τ one
/// per decade from 1 ms to 10 s. R14d's table (weights 0.0733, 0.0655,
/// 0.0605, 0.0610, 0.0275 of the instantaneous modulus for tan δ 0.05,
/// scaled by 0.9) gives tan δ 0.0415 at 0.1 Hz, below its own test's 0.042;
/// these are the same five time constants refitted here (least squares on
/// tan δ = 0.045 at 21 frequencies over 0.1–32 Hz; `tmp/fit2.py` in the
/// round's worktree): tan δ 0.0437–0.0469 over 0.1–30 Hz, 0.012 at 1 kHz,
/// E′(13.4 Hz)/E′(1 Hz) = 1.078 (R14d's Kramers–Kronig test: 1.077).
pub const TENDON_SERIES: [(f64, f64); 5] = [
    (1e-3, 0.09769),
    (1e-2, 0.08062),
    (0.1, 0.07664),
    (1.0, 0.07503),
    (10.0, 0.04888),
];

/// The tendon branches with two slow ones for held postures, `(τ, γᵢ)`,
/// fitted together (least squares, here) to tan δ = 0.045 over 0.1–32 Hz
/// and 46 % of the peak stress relaxed 900 s and 47.5 % 1800 s after a
/// ramp of 0.4 s (R14d's test T4; human patellar tendon 46 ± 9 % in 15 min, `johnson1994`,
/// abstract; supraspinatus 37–53 % by 30 min, `huang2009`, full; R14d
/// section 9.1). The relaxed curve is then scaled so that the storage
/// modulus at 1 Hz is that of [`TENDON_SERIES`]: the band's response is
/// unchanged and the body's curve is no longer the long-time one.
pub const TENDON_SLOW_SERIES: [(f64, f64); 7] = [
    (1e-3, 0.16778),
    (1e-2, 0.13852),
    (0.1, 0.13164),
    (1.0, 0.1292),
    (10.0, 0.01396),
    (100.0, 0.66722),
    (1000.0, 0.12046),
];

/// The cross-fibre ratio of the anisotropic matrix (`matrix-anisotropic`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TransverseRatio {
    /// Every muscle the same ratio.
    Uniform(f64),
    /// Each muscle the ratio its tissue definition states
    /// (`crate::tissue_arm::BodyInfo::matrix_transverse_ratio`), or
    /// [`TRANSVERSE_RATIO`] where it states none.
    PerMuscle,
    /// As [`Self::PerMuscle`], the forearm's muscles taking R53a's staged
    /// [`FOREARM_TRANSVERSE_RATIO`] (`matrix-anisotropic:forearm`, round
    /// ST6).
    PerMuscleForearmStaged,
}

/// Which rate-dependent laws are named.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Viscoelasticity {
    /// `matrix=prony` or `matrix=prony-qlv`.
    pub matrix_prony: bool,
    /// The matrix branches' form: Green (`matrix=prony`, round P17) or
    /// isochoric (`matrix=prony-qlv`, round P14).
    pub branches: BranchStrain,
    /// `matrix-anisotropic[:r|:uniform|:forearm]`: the cross-fibre ratio.
    pub transverse_ratio: Option<TransverseRatio>,
    /// `tendon=prony`.
    pub tendon_prony: bool,
    /// `tendon-slow`.
    pub tendon_slow: bool,
}

impl Viscoelasticity {
    /// Reads one item; `Ok(false)` when it is not one of these.
    pub fn read(&mut self, item: &str) -> Result<bool, String> {
        match item.split_once('=') {
            Some(("matrix", "prony")) => {
                self.matrix_prony = true;
                self.branches = BranchStrain::Green;
            }
            Some(("matrix", "prony-qlv")) => {
                self.matrix_prony = true;
                self.branches = BranchStrain::Isochoric;
            }
            Some(("tendon", "prony")) => self.tendon_prony = true,
            Some(("matrix", other)) | Some(("tendon", other)) => {
                return Err(format!("{item}: not a known law ({other})"))
            }
            None if item == "tendon-slow" => {
                self.tendon_prony = true;
                self.tendon_slow = true;
            }
            None if item == "matrix-anisotropic" => {
                self.transverse_ratio = Some(TransverseRatio::PerMuscle)
            }
            None => match item.split_once(':') {
                Some(("matrix-anisotropic", "uniform")) => {
                    self.transverse_ratio = Some(TransverseRatio::Uniform(TRANSVERSE_RATIO))
                }
                Some(("matrix-anisotropic", "forearm")) => {
                    self.transverse_ratio = Some(TransverseRatio::PerMuscleForearmStaged)
                }
                Some(("matrix-anisotropic", value)) => {
                    let ratio: f64 = value
                        .parse()
                        .map_err(|_| format!("{item}: the ratio is not a number"))?;
                    if !(ratio > 0.0 && ratio <= 1.0) {
                        return Err(format!("{item}: the ratio must be in (0, 1]"));
                    }
                    self.transverse_ratio = Some(TransverseRatio::Uniform(ratio));
                }
                _ => return Ok(false),
            },
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Whether anything is named.
    pub fn any(&self) -> bool {
        self.matrix_prony || self.transverse_ratio.is_some() || self.tendon_prony
    }

    /// The matrix law named, if any, for the muscle `name` whose definition
    /// states the cross-fibre ratio `own` ([`TransverseRatio::PerMuscle`]).
    pub fn matrix_law(&self, name: &str, own: Option<f64>) -> Option<MatrixLaw> {
        if !(self.matrix_prony || self.transverse_ratio.is_some()) {
            return None;
        }
        let series = if self.matrix_prony {
            matrix_series()
        } else {
            PronySeries {
                equilibrium: 1.0,
                terms: Vec::new(),
            }
        };
        Some(MatrixLaw {
            series,
            shape: MatrixShape {
                transverse_ratio: match self.transverse_ratio {
                    None => 1.0,
                    Some(TransverseRatio::Uniform(ratio)) => ratio,
                    Some(TransverseRatio::PerMuscle) => own.unwrap_or(TRANSVERSE_RATIO),
                    Some(TransverseRatio::PerMuscleForearmStaged) => staged_forearm_ratio(name)
                        .or(own)
                        .unwrap_or(TRANSVERSE_RATIO),
                },
            },
            branches: self.branches,
        })
    }

    /// The tendon branches named, if any.
    pub fn tendon_law(&self) -> Option<FibreBranches> {
        if !self.tendon_prony {
            return None;
        }
        Some(if self.tendon_slow {
            tendon_slow_branches()
        } else {
            FibreBranches {
                series: series_of(0.0, &TENDON_SERIES),
                relaxed: 1.0,
            }
        })
    }
}

fn series_of(equilibrium: f64, terms: &[(f64, f64)]) -> PronySeries {
    PronySeries {
        equilibrium,
        terms: terms
            .iter()
            .map(|&(time, modulus)| PronyTerm { time, modulus })
            .collect(),
    }
}

/// R14c's series per unit of [`MATRIX_REFERENCE_SHEAR`].
pub fn matrix_series() -> PronySeries {
    let per_unit: Vec<(f64, f64)> = MATRIX_SERIES
        .iter()
        .map(|&(time, modulus)| (time, modulus / MATRIX_REFERENCE_SHEAR))
        .collect();
    series_of(MATRIX_EQUILIBRIUM / MATRIX_REFERENCE_SHEAR, &per_unit)
}

/// [`TENDON_SLOW_SERIES`] with its relaxed share ([`TENDON_SLOW_SERIES`]).
pub fn tendon_slow_branches() -> FibreBranches {
    let fast = series_of(1.0, &TENDON_SERIES);
    let slow = series_of(1.0, &TENDON_SLOW_SERIES);
    FibreBranches {
        relaxed: fast.storage(1.0) / slow.storage(1.0),
        series: PronySeries {
            equilibrium: 0.0,
            ..slow
        },
    }
}

/// Gives the bodies of `bodies` the laws `options` names, by region: the
/// matrix law on the muscle bricks, the tendon branches on the tendon
/// bricks (origin, insertion and internal).
pub fn give_viscoelasticity(
    bodies: &mut TissueArm,
    options: &Viscoelasticity,
) -> Result<(), CoupledError> {
    if !options.any() {
        return Ok(());
    }
    let tendon = options.tendon_law();
    for index in 0..bodies.bodies.len() {
        let body = &bodies.bodies[index];
        let matrix = options.matrix_law(&body.name, body.matrix_transverse_ratio);
        let regions = &bodies.bodies[index].regions;
        let muscle: Vec<bool> = regions.iter().map(|r| *r == Region::Muscle).collect();
        let tendinous: Vec<bool> = regions.iter().map(|r| *r != Region::Muscle).collect();
        let matrix = matrix
            .filter(|_| muscle.iter().any(|&m| m))
            .map(|law| (law, muscle.as_slice()));
        let fibre = tendon
            .clone()
            .filter(|_| tendinous.iter().any(|&t| t))
            .map(|law| (law, tendinous.as_slice()));
        if matrix.is_none() && fibre.is_none() {
            continue;
        }
        bodies.tissue.set_viscoelastic(index, matrix, fibre)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_series_match_the_research_spectra() {
        let matrix = matrix_series();
        // R14c 6.3: G′ 651 / 1043 / 1649 / 2803 / 3638 / 5292 Pa at 0.01 /
        // 0.1 / 1 / 13.4 / 50 / 300 Hz; tan δ 0.31–0.34 to 800 Hz.
        for (f, expected) in [
            (0.01, 651.0),
            (0.1, 1043.0),
            (1.0, 1649.0),
            (13.4, 2803.0),
            (50.0, 3638.0),
            (300.0, 5292.0),
        ] {
            let g = matrix.storage(f) * MATRIX_REFERENCE_SHEAR;
            assert!((g / expected - 1.0).abs() < 2e-3, "{f} Hz: {g} Pa");
        }
        for f in [0.01, 0.1, 1.0, 13.4, 50.0, 300.0, 800.0] {
            let tan = matrix.loss(f) / matrix.storage(f);
            assert!((0.30..=0.345).contains(&tan), "{f} Hz: tan δ {tan}");
        }
        let tendon = series_of(1.0, &TENDON_SERIES);
        for f in [0.1, 0.3, 1.0, 3.0, 13.4, 30.0] {
            let tan = tendon.loss(f) / tendon.storage(f);
            assert!((0.042..=0.048).contains(&tan), "{f} Hz: tan δ {tan}");
        }
        let ratio = tendon.storage(13.4) / tendon.storage(1.0);
        assert!((ratio - 1.077).abs() < 0.01, "{ratio}");
        let slow = tendon_slow_branches();
        let scaled = PronySeries {
            equilibrium: slow.relaxed,
            terms: slow
                .series
                .terms
                .iter()
                .map(|t| PronyTerm {
                    time: t.time,
                    modulus: t.modulus * slow.relaxed,
                })
                .collect(),
        };
        assert!((scaled.storage(1.0) / tendon.storage(1.0) - 1.0).abs() < 1e-12);
        // After a ramp of 0.4 s (linear stress), 47.5 % relaxed by 1800 s.
        let rise = 0.4;
        let held = |t: f64| {
            scaled.equilibrium
                + scaled
                    .terms
                    .iter()
                    .map(|b| {
                        b.modulus * b.time / rise
                            * (1.0 - (-rise / b.time).exp())
                            * (-t / b.time).exp()
                    })
                    .sum::<f64>()
        };
        let relaxed = 1.0 - held(1800.0) / held(0.0);
        assert!((relaxed - 0.475).abs() < 2e-3, "{relaxed}");
    }

    #[test]
    fn the_items_are_read() {
        let mut v = Viscoelasticity::default();
        assert_eq!(v.read("matrix=prony"), Ok(true));
        assert_eq!(v.read("matrix-anisotropic:0.5"), Ok(true));
        assert_eq!(v.read("tendon-slow"), Ok(true));
        assert_eq!(v.read("gravity"), Ok(false));
        assert!(v.read("matrix=voigt").is_err());
        assert!(v.read("matrix-anisotropic:2").is_err());
        assert!(v.matrix_prony && v.tendon_prony && v.tendon_slow);
        assert_eq!(v.transverse_ratio, Some(TransverseRatio::Uniform(0.5)));
        assert_eq!(v.branches, BranchStrain::Green);
        let mut w = Viscoelasticity::default();
        assert_eq!(w.read("matrix=prony-qlv"), Ok(true));
        assert_eq!(w.read("matrix-anisotropic"), Ok(true));
        assert_eq!(w.branches, BranchStrain::Isochoric);
        assert_eq!(w.transverse_ratio, Some(TransverseRatio::PerMuscle));
        let ratio = |v: &Viscoelasticity, name: &str, own: Option<f64>| {
            v.matrix_law(name, own).map(|l| l.shape.transverse_ratio)
        };
        assert_eq!(ratio(&w, "biceps_long", Some(0.6914)), Some(0.6914));
        assert_eq!(ratio(&w, "brachioradialis", None), Some(TRANSVERSE_RATIO));
        assert_eq!(w.read("matrix-anisotropic:uniform"), Ok(true));
        assert_eq!(
            ratio(&w, "biceps_long", Some(0.6914)),
            Some(TRANSVERSE_RATIO)
        );
    }

    /// Round ST6: `matrix-anisotropic:forearm` gives the forearm's muscles
    /// R53a's staged ratio and leaves every other muscle its own.
    #[test]
    fn the_staged_forearm_ratio_reaches_the_forearm_only() {
        let mut v = Viscoelasticity::default();
        assert_eq!(v.read("matrix-anisotropic:forearm"), Ok(true));
        assert_eq!(
            v.transverse_ratio,
            Some(TransverseRatio::PerMuscleForearmStaged)
        );
        let ratio = |name: &str, own: Option<f64>| {
            v.matrix_law(name, own).map(|l| l.shape.transverse_ratio)
        };
        for name in FOREARM_FLEXORS.iter().chain(&FOREARM_EXTENSORS) {
            assert_eq!(ratio(name, None), Some(FOREARM_TRANSVERSE_RATIO), "{name}");
            assert_eq!(ratio(name, Some(0.2696)), Some(FOREARM_TRANSVERSE_RATIO));
        }
        assert_eq!(ratio("biceps_long", Some(0.6914)), Some(0.6914));
        assert_eq!(ratio("brachialis", Some(0.2696)), Some(0.2696));
        assert_eq!(ratio("triceps_long", None), Some(TRANSVERSE_RATIO));
        // Off by default: the per-muscle ratios are unchanged.
        let mut w = Viscoelasticity::default();
        assert_eq!(w.read("matrix-anisotropic"), Ok(true));
        assert_eq!(
            w.matrix_law("flexor_carpi_radialis", None)
                .map(|l| l.shape.transverse_ratio),
            Some(TRANSVERSE_RATIO)
        );
        // The value lies in both bands, and no name is in both lists.
        for band in [FOREARM_FLEXOR_BAND, FOREARM_EXTENSOR_BAND] {
            assert!((band[0]..=band[1]).contains(&FOREARM_TRANSVERSE_RATIO));
        }
        assert!(FOREARM_FLEXORS
            .iter()
            .all(|n| !FOREARM_EXTENSORS.contains(n)));
    }
}
