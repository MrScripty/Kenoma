//! A vein's tube law: its lumen area against its transmural pressure (the
//! blood pressure inside less the tissue pressure outside), through
//! distension and collapse (vessels round 3,
//! `docs/plans/accurate-arm-baseline/reports/vessels-round3.md` section 2;
//! its pressure axis made transmural in neurovascular round 3,
//! `reports/neurovascular-volume-3.md` section 2).
//!
//! **Distension** (`p ≥ 0`) is measured in the arm. Oue et al. 2017
//! (`oue2017`, full, CC BY 4.0) traced the brachial vein's cross-section by
//! B-mode ultrasound 5–6 cm above the elbow while an upper-arm cuff was let
//! down from 60 to 10 mmHg at 1 mmHg/s. Two resting groups: 8 men,
//! 21.4 ± 1.1 y, semi-recumbent (Fig. 2A, CON) and 13 adults, 3 M 10 F,
//! 21.5 ± 0.5 y, supine (Fig. 3A, Rest). Their curves, digitised by
//! `tools/research/vessels3/oue2017_tube_law.py` into
//! `reference/measurements/k_oue2017_brachial_vein_pressure_area.csv`, are
//! pooled by subjects and fitted ([`CuffFit`]) on the paper's own axis, the
//! **cuff pressure** `c`:
//!
//! ```text
//! A(c) = A₀ + ΔA tanh(c / p_c) + c_s c
//! ```
//!
//! (rms 0.031 mm² against a standard error of about 1 mm²): a compliant
//! rise that stiffens past about 25 mmHg, as the measured compliance falls
//! from 0.23 to 0.04 mm²/mmHg (the collagen of the wall taking the load).
//! Shapiro's power law, `p ∝ α^{n₁}`, does not follow it (rms 0.3–0.5 mm²).
//!
//! **The axis made transmural, like for like** (neurovascular round 3).
//! The paper's methods plot the area against the cuff pressure; they rely
//! on Halliwill et al. for its standing for the intravenous pressure, "but
//! we did not verify intravenous pressure directly in our study". The law's
//! argument is the transmural pressure. So each cuff pressure is converted:
//! - to the **intravenous** pressure by the measured relation of the same
//!   deflation protocol, `p_iv = 0.95 c − 0.3 mmHg` (`halliwill1999`,
//!   abstract: antecubital intravenous against collecting-cuff pressure,
//!   ±0.02 and ±0.7, r = 0.99);
//! - to the **transmural** pressure by taking off the tissue pressure about
//!   the vein, [`TISSUE_PRESSURE`]: 2.03 mmHg, measured in a collapsed
//!   forearm vein (`ryder1944`, full). The same value stands in the arm
//!   model outside its veins (`biomech_arm::veins::INTERSTITIAL`), so a vein
//!   in the arm at Oue's intravenous pressure has Oue's area: the tissue
//!   pressure cancels between the measurement and the model wherever the
//!   vein is open, and shifts only where the vein collapses (judgement: the
//!   forearm's subcutaneous value transferred to the brachial vein's sheath,
//!   in both Oue's subjects and the model's).
//!
//! **Collapse** (`p < 0`) is not measured in the arm (no human arm-vein tube
//! law exists; R18b 3.2, vessels round 3 and R40a). It is Shapiro's buckled
//! thin tube, the branch every venous tube law shares (`lotti2024` and
//! `toro2022`, full: exponent −3/2), continuous with the distension at
//! `p = 0`:
//!
//! ```text
//! A(p) = A(0) (1 − p / K_p)^{−2/3},   p < 0
//! ```
//!
//! `K_p` is derived from `thalhammer2007` (abstract): the outside pressure
//! that fully compresses a forearm vein equals the intravenous pressure
//! (bias −0.1 ± 3.5 cmH₂O against central venous pressure). Read as the
//! lumen reaching 10 % of its zero-pressure area (judgement: "fully
//! compressed" on ultrasound) within that one standard deviation, 2.57 mmHg:
//! `K_p = 2.57 / (0.1^{−3/2} − 1) = 0.084 mmHg` (derived). A vein offers
//! almost nothing against being squeezed shut once the pressure outside
//! exceeds the pressure inside, which is why it is a compressible channel
//! and not a solid (`ryder1944`, full: a collapsed arm vein transmits a cuff
//! "exactly" to its lumen).
//!
//! **Use for any arm vein.** The law is applied as a ratio to a vein's own
//! area at a reference pressure: `A(p) / A(p_ref)`, with `p_ref` the
//! transmural pressure of the resting antecubital venous pressure, supine,
//! at heart level, 11.3 mmHg (`shoemaker1999`, abstract), less the tissue
//! pressure: 9.27 mmHg, the condition in which the model's vein sizes are
//! measured. That the deep veins share the brachial vein's shape of law is a
//! judgement (the superficial veins' posture change agrees,
//! `cappelletti2022`; see the tests).
//!
//! Units are SI: pascals and square metres.

use super::hydrostatic::MMHG;

/// One square millimetre in square metres.
const MM2: f64 = 1e-6;

/// The fit of `oue2017`'s pooled curve on its own axis, the cuff pressure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CuffFit {
    /// `A₀`: the fitted area at zero cuff pressure, m².
    pub area_at_zero: f64,
    /// `ΔA`: the compliant rise, m².
    pub span: f64,
    /// `p_c`: the cuff pressure over which the rise is taken up, Pa.
    pub scale: f64,
    /// `c_s`: the compliance left once the wall has stiffened, m²/Pa.
    pub stiff_compliance: f64,
}

impl CuffFit {
    /// The pooled curve's fit (the CSV's last row).
    pub fn oue2017_pooled() -> Self {
        Self {
            area_at_zero: 3.6092 * MM2,
            span: 4.5331 * MM2,
            scale: 21.552 * MMHG,
            stiff_compliance: 0.00677 * MM2 / MMHG,
        }
    }

    /// The area (m²) at cuff pressure `c` (Pa).
    pub fn area(&self, c: f64) -> f64 {
        self.area_at_zero + self.span * (c / self.scale).tanh() + self.stiff_compliance * c
    }

    /// `dA/dc` (m²/Pa).
    pub fn compliance(&self, c: f64) -> f64 {
        let t = (c / self.scale).tanh();
        self.span * (1.0 - t * t) / self.scale + self.stiff_compliance
    }

    /// `G(c) = ∫₀ᶜ A(s) ds` (m²·Pa), in closed form (`ln cosh` taken
    /// without overflow).
    pub fn integral(&self, c: f64) -> f64 {
        let x = (c / self.scale).abs();
        let log_cosh = x + (-2.0 * x).exp().ln_1p() - std::f64::consts::LN_2;
        self.area_at_zero * c
            + self.span * self.scale * log_cosh
            + 0.5 * self.stiff_compliance * c * c
    }
}

/// The tube law (see the module description).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VenousTubeLaw {
    /// The distension's fit, on the cuff-pressure axis.
    pub fit: CuffFit,
    /// `dp_iv/dc`: the intravenous pressure's rise per unit of cuff pressure
    /// (`halliwill1999`).
    pub intravenous_per_cuff: f64,
    /// The intravenous pressure at zero cuff pressure, Pa (`halliwill1999`).
    pub intravenous_at_zero_cuff: f64,
    /// The tissue pressure about the measured vein, Pa ([`TISSUE_PRESSURE`]).
    pub outside_in_fit: f64,
    /// `K_p`: the collapse branch's stiffness, Pa.
    pub collapse_stiffness: f64,
    /// `p_ref`: the transmural pressure at which a vein has its own measured
    /// (reference) area, Pa.
    pub reference_pressure: f64,
}

impl VenousTubeLaw {
    /// The law of the module description: `oue2017`'s brachial vein, both
    /// resting groups pooled by subjects (n = 21), its axis converted by
    /// `halliwill1999` and [`TISSUE_PRESSURE`], with the collapse branch of
    /// `thalhammer2007` and the reference pressure of `shoemaker1999` less
    /// the tissue pressure.
    pub fn oue2017_brachial() -> Self {
        Self {
            fit: CuffFit::oue2017_pooled(),
            intravenous_per_cuff: HALLIWILL_SLOPE,
            intravenous_at_zero_cuff: HALLIWILL_OFFSET_MMHG * MMHG,
            outside_in_fit: TISSUE_PRESSURE,
            collapse_stiffness: Self::thalhammer_collapse_stiffness(),
            reference_pressure: REFERENCE_VENOUS_PRESSURE_MMHG * MMHG - TISSUE_PRESSURE,
        }
    }

    /// `K_p` such that the lumen reaches 10 % of its zero-pressure area
    /// 2.57 mmHg (3.5 cmH₂O) below zero transmural pressure (derived from
    /// `thalhammer2007`, abstract).
    pub fn thalhammer_collapse_stiffness() -> f64 {
        let one_sd = 3.5 * CMH2O;
        one_sd / (0.1f64.powf(-1.5) - 1.0)
    }

    /// The cuff pressure (Pa) of `oue2017`'s axis at which its vein had
    /// transmural pressure `p` (Pa).
    pub fn cuff_at(&self, p: f64) -> f64 {
        (p + self.outside_in_fit - self.intravenous_at_zero_cuff) / self.intravenous_per_cuff
    }

    /// The transmural pressure (Pa) of `oue2017`'s vein at cuff pressure
    /// `c` (Pa): the inverse of [`Self::cuff_at`].
    pub fn transmural_at_cuff(&self, c: f64) -> f64 {
        self.intravenous_per_cuff * c + self.intravenous_at_zero_cuff - self.outside_in_fit
    }

    /// The pooled brachial vein's lumen area (m²) at transmural pressure
    /// `p` (Pa).
    pub fn area(&self, p: f64) -> f64 {
        if p >= 0.0 {
            self.fit.area(self.cuff_at(p))
        } else {
            self.area(0.0) * (1.0 - p / self.collapse_stiffness).powf(-2.0 / 3.0)
        }
    }

    /// `dA/dp` (m²/Pa) at transmural pressure `p`; at `p = 0` the
    /// distension side's.
    pub fn compliance(&self, p: f64) -> f64 {
        if p >= 0.0 {
            self.fit.compliance(self.cuff_at(p)) / self.intravenous_per_cuff
        } else {
            let s = 1.0 - p / self.collapse_stiffness;
            self.area(0.0) * (2.0 / 3.0) * s.powf(-5.0 / 3.0) / self.collapse_stiffness
        }
    }

    /// `F(p) = ∫₀ᵖ A(s) ds` (m²·Pa), in closed form on both branches.
    pub fn area_integral(&self, p: f64) -> f64 {
        if p >= 0.0 {
            let c0 = self.cuff_at(0.0);
            (self.fit.integral(self.cuff_at(p)) - self.fit.integral(c0)) * self.intravenous_per_cuff
        } else {
            let k = self.collapse_stiffness;
            -3.0 * k * self.area(0.0) * ((1.0 - p / k).cbrt() - 1.0)
        }
    }

    /// A vein's area as a share of its reference area, `A(p) / A(p_ref)`.
    pub fn area_ratio(&self, p: f64) -> f64 {
        self.area(p) / self.area(self.reference_pressure)
    }

    /// The transmural pressure (Pa) at which a vein has `ratio` times its
    /// reference area: the inverse of [`Self::area_ratio`]. A channel
    /// squeezed to that share of its area pushes back on the tissue with the
    /// venous pressure less this. `None` for a ratio that is not positive.
    pub fn transmural_pressure(&self, ratio: f64) -> Option<f64> {
        if !(ratio > 0.0 && ratio.is_finite()) {
            return None;
        }
        let target = ratio * self.area(self.reference_pressure);
        // The area rises monotonically: bracket, then bisect.
        let (mut lo, mut hi) = (-self.collapse_stiffness, self.reference_pressure);
        while self.area(lo) > target {
            lo *= 2.0;
        }
        while self.area(hi) < target {
            hi = 2.0 * hi + MMHG;
        }
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if self.area(mid) < target {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        Some(0.5 * (lo + hi))
    }
}

/// One centimetre of water in pascals.
pub const CMH2O: f64 = 98.0665;

/// The resting antecubital venous pressure, supine, arm at heart level,
/// mmHg: 11.3 ± 1.9, n = 6 (`shoemaker1999`, abstract; the spread is
/// probably SE). An abstract-only input, on the gap list.
pub const REFERENCE_VENOUS_PRESSURE_MMHG: f64 = 11.3;

/// `halliwill1999` (abstract): antecubital intravenous pressure against the
/// collecting cuff's pressure during the deflation protocol `oue2017` used,
/// `p_iv = (−0.3 ± 0.7) + (0.95 ± 0.02) c` mmHg, r = 0.99 (subjects not in
/// the abstract; closed full text, a library request).
pub const HALLIWILL_SLOPE: f64 = 0.95;
pub const HALLIWILL_OFFSET_MMHG: f64 = -0.3;

/// The tissue pressure about an arm vein, Pa: 27.60 ± 3.98 (SE) mmH₂O,
/// 2.03 mmHg (SD 1.76 mmHg, derived), by the collapsed-vein method on the
/// dorsum of the forearm, 36 readings in "normal individuals", supine with
/// the forearm above the atrium, direct needle manometry (`ryder1944`, full,
/// Table I; sex and age not given; R40a's count of the readings). Burch and
/// Sodeman's injection method gave 23.60 ± 3.14 mmH₂O (1.74 mmHg, 10
/// readings, volar forearm, sitting) in the same table, not significantly
/// different. It replaces `wiig1983`'s 0 mmHg by wick (abstract only), and
/// is a transfer from the forearm's subcutaneous tissue to the deep veins'
/// sheaths (judgement).
pub const TISSUE_PRESSURE: f64 = 2.760 * CMH2O;

#[cfg(test)]
mod tests {
    use super::*;

    /// The committed digitisation of `oue2017` (Fig. 2A CON and Fig. 3A
    /// Rest, pooled by subjects).
    const OUE2017_CSV: &str = include_str!(
        "../../../../reference/measurements/k_oue2017_brachial_vein_pressure_area.csv"
    );

    /// (cuff pressure mmHg, area mm²) of one group of the CSV.
    fn group(name: &str) -> Vec<(f64, f64)> {
        OUE2017_CSV
            .lines()
            .filter(|line| line.contains(&format!(",{name},")))
            .filter_map(|line| {
                let fields: Vec<&str> = line.split(',').collect();
                let p = fields[0]
                    .trim_start_matches("brachial vein CSA at cuff pressure ")
                    .trim_end_matches(" mmHg")
                    .parse()
                    .ok()?;
                Some((p, fields[2].parse().ok()?))
            })
            .collect()
    }

    /// The fit follows the pooled measured curve on its own axis, the cuff
    /// pressure (the calibration, not a validation): rms under 0.035 mm²,
    /// every point within 0.1 mm². The law, at each point's transmural
    /// pressure, is the fit there.
    #[test]
    fn the_law_follows_the_pooled_brachial_vein_curve() {
        let law = VenousTubeLaw::oue2017_brachial();
        let points = group("pooled by subjects");
        assert_eq!(points.len(), 13);
        for &(c, _) in &points {
            let p = law.transmural_at_cuff(c * MMHG);
            assert!((law.area(p) - law.fit.area(c * MMHG)).abs() < 1e-15);
            assert!((law.cuff_at(p) / MMHG - c).abs() < 1e-9);
        }
        let errors: Vec<f64> = points
            .iter()
            .map(|&(c, a)| law.fit.area(c * MMHG) / MM2 - a)
            .collect();
        let rms = (errors.iter().map(|e| e * e).sum::<f64>() / errors.len() as f64).sqrt();
        assert!(rms < 0.035, "{rms}");
        assert!(errors.iter().all(|e| e.abs() < 0.1), "{errors:?}");
    }

    /// The law is continuous at zero, rises everywhere, and its inverse
    /// returns the pressure.
    #[test]
    fn the_law_is_continuous_monotone_and_invertible() {
        let law = VenousTubeLaw::oue2017_brachial();
        let below = law.area(-1e-9);
        assert!((below / law.area(0.0) - 1.0).abs() < 1e-9);
        let mut last = 0.0;
        for k in -400..=800 {
            let p = f64::from(k) * 0.25 * MMHG;
            let a = law.area(p);
            assert!(a > last, "not rising at {p} Pa");
            assert!(law.compliance(p) > 0.0);
            let h = 1e-3;
            let numeric = (law.area(p + h) - law.area(p - h)) / (2.0 * h);
            if p.abs() > 1.0 {
                assert!(
                    (numeric - law.compliance(p)).abs() <= 1e-6 * law.compliance(p).abs() + 1e-16
                );
            }
            last = a;
            if p.abs() > 1.0 {
                let numeric = (law.area_integral(p + h) - law.area_integral(p - h)) / (2.0 * h);
                assert!((numeric - a).abs() <= 1e-6 * a, "∫A at {p} Pa");
            }
            let back = law
                .transmural_pressure(law.area_ratio(p))
                .unwrap_or(f64::NAN);
            assert!((back - p).abs() < 1e-6 * MMHG, "{back} against {p}");
        }
        assert!(law.transmural_pressure(0.0).is_none());
        assert!((law.area_ratio(law.reference_pressure) - 1.0).abs() < 1e-12);
        assert_eq!(law.area_integral(0.0), 0.0);
    }

    /// The axis's conversion (neurovascular round 3): zero transmural
    /// pressure is a cuff pressure of (2.03 + 0.3) / 0.95 = 2.45 mmHg; the
    /// reference transmural pressure, 11.3 − 2.03 = 9.27 mmHg, a cuff
    /// pressure of 12.21 mmHg. Both lie below the lowest measured point
    /// (10 mmHg cuff) or just above it: the law's resting state is a short
    /// extrapolation of the fit, its zero a longer one.
    #[test]
    fn the_axis_is_the_transmural_pressure_of_the_measured_cuff_pressure() {
        let law = VenousTubeLaw::oue2017_brachial();
        assert!((TISSUE_PRESSURE / MMHG - 2.030).abs() < 0.001);
        assert!((law.cuff_at(0.0) / MMHG - 2.453).abs() < 0.001);
        assert!((law.reference_pressure / MMHG - 9.270).abs() < 0.001);
        assert!((law.cuff_at(law.reference_pressure) / MMHG - 12.211).abs() < 0.001);
        // A vein at the reference intravenous pressure with the tissue
        // pressure round it has the fit's area at the cuff pressure that
        // gives that intravenous pressure: the tissue pressure cancels.
        let intravenous = REFERENCE_VENOUS_PRESSURE_MMHG * MMHG;
        let cuff = (intravenous - law.intravenous_at_zero_cuff) / law.intravenous_per_cuff;
        assert!((law.area(intravenous - TISSUE_PRESSURE) - law.fit.area(cuff)).abs() < 1e-15);
    }

    /// Collapse: by construction (the derivation of `K_p`), the lumen is at
    /// 10 % of its zero-pressure area 3.5 cmH₂O below zero transmural
    /// pressure, the one-SD agreement of `thalhammer2007`'s compression
    /// pressure with the venous pressure; and under 5 % at 10 mmHg.
    #[test]
    fn a_vein_squeezed_beyond_its_own_pressure_collapses() {
        let law = VenousTubeLaw::oue2017_brachial();
        let at = |p: f64| law.area(p) / law.area(0.0);
        assert!((at(-3.5 * CMH2O) - 0.1).abs() < 1e-9);
        assert!(at(-10.0 * MMHG) < 0.05);
        assert!((law.collapse_stiffness / MMHG - 0.0841).abs() < 0.001);
    }

    /// Validation, independent of the fit: the pooled living vein at the
    /// resting supine venous pressure (11.3 mmHg, the tissue pressure round
    /// it) has the lumen measured for the brachial vein at the same site:
    /// 2.7 ± 0.75 mm (59 cadaver sides, 5 cm above the epicondylar line,
    /// circumference / π, `shima1992`) and the model's subject-weighted
    /// 2.82 ± 0.80 mm (with `decastrosantos2019`). It holds as well at the
    /// upright resting pressure, 4.55 mmHg (`shoemaker1999`, abstract).
    #[test]
    fn the_resting_living_vein_has_the_measured_lumen() {
        let law = VenousTubeLaw::oue2017_brachial();
        let diameter = |venous: f64| {
            let p = venous * MMHG - TISSUE_PRESSURE;
            2.0 * (law.area(p) / MM2 / std::f64::consts::PI).sqrt()
        };
        for p in [REFERENCE_VENOUS_PRESSURE_MMHG, 4.55] {
            let d = diameter(p);
            assert!((2.7 - 0.75..=2.7 + 0.75).contains(&d), "{d} mm at {p} mmHg");
            assert!(
                (2.82 - 0.80..=2.82 + 0.80).contains(&d),
                "{d} mm at {p} mmHg"
            );
        }
        // The model's own value, pinned (re-pinned in neurovascular round 3
        // from 2.73 mm, the cuff pressure taken as the transmural pressure).
        assert!((diameter(REFERENCE_VENOUS_PRESSURE_MMHG) - 2.77).abs() < 0.01);
    }

    /// Validation by transfer to the superficial veins (`cappelletti2022`,
    /// full, 30 adults, 13 M 17 F, 39 ± 9 y): supine, the arm moved from the
    /// table to hanging off it adds 23 ± 2 mmHg of blood column above the
    /// elbow; the basilic vein's area rose 27.2 % and the cephalic's 41.8 %.
    /// The deep vein's law, from the resting supine pressure, gives a rise
    /// between the two.
    #[test]
    fn hanging_the_arm_distends_a_vein_as_the_arm_veins_measured() {
        let law = VenousTubeLaw::oue2017_brachial();
        let rise = law.area_ratio(law.reference_pressure + 23.0 * MMHG) - 1.0;
        assert!((0.272..=0.418).contains(&rise), "{rise}");
    }

    /// Like for like with `cappelletti2022`'s probe (R40a B.4, neurovascular
    /// round 3): the paper computed its column `ρ g l` to the elbow (ρ 1060
    /// kg/m³, l the shoulder-to-elbow length, 30 ± 2 cm) but imaged "above
    /// the elbow" at a distance it does not state. Over a probe 0–6 cm above
    /// the elbow (judgement: the range of the arm's deep-vein studies,
    /// `oue2017`'s 5–6 cm and `shima1992`'s 5 cm), the column at the probe is
    /// 18.7–23.4 mmHg (derived), and the law's rise over the whole of that
    /// range lies between the basilic's 27.2 % and the cephalic's 41.8 %.
    #[test]
    fn the_law_at_cappelletti_s_probe_lies_between_the_arm_veins_measured() {
        let law = VenousTubeLaw::oue2017_brachial();
        let column = |above_elbow: f64| 1060.0 * 9.80665 * (0.30 - above_elbow);
        for d in [0.0, 0.02, 0.04, 0.06] {
            let rise = law.area_ratio(law.reference_pressure + column(d)) - 1.0;
            assert!((0.272..=0.418).contains(&rise), "{d} m above: {rise}");
        }
    }
}
