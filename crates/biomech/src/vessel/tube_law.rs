//! A vein's tube law: its lumen area against its transmural pressure (the
//! blood pressure inside less the tissue pressure outside), through
//! distension and collapse (vessels round 3,
//! `docs/plans/accurate-arm-baseline/reports/vessels-round3.md` section 2).
//!
//! **Distension** (`p ≥ 0`) is measured in the arm. Oue et al. 2017
//! (`oue2017`, full, CC BY 4.0) traced the brachial vein's cross-section by
//! B-mode ultrasound 5–6 cm above the elbow while an upper-arm cuff was let
//! down from 60 to 10 mmHg at 1 mmHg/s, the cuff pressure standing for the
//! venous pressure (`halliwill1999`, abstract: intravenous = 0.95 × cuff −
//! 0.3 mmHg, r = 0.99). Two resting groups: 8 men, 21.4 ± 1.1 y,
//! semi-recumbent (Fig. 2A, CON) and 13 adults, 3 M 10 F, 21.5 ± 0.5 y,
//! supine (Fig. 3A, Rest). Their curves, digitised by
//! `tools/research/vessels3/oue2017_tube_law.py` into
//! `reference/measurements/k_oue2017_brachial_vein_pressure_area.csv`, are
//! pooled by subjects and fitted with
//!
//! ```text
//! A(p) = A₀ + ΔA tanh(p / p_c) + c_s p,   p ≥ 0
//! ```
//!
//! (rms 0.031 mm² against a standard error of about 1 mm²): a compliant
//! rise that stiffens past about 25 mmHg, as the measured compliance falls
//! from 0.23 to 0.04 mm²/mmHg (the collagen of the wall taking the load).
//! Shapiro's power law, `p ∝ α^{n₁}`, does not follow it (rms 0.3–0.5 mm²).
//!
//! **Collapse** (`p < 0`) is not measured in the arm (no human arm-vein tube
//! law exists; R18b 3.2 and this round's search). It is Shapiro's buckled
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
//! and not a solid.
//!
//! **Use for any arm vein.** The law is applied as a ratio to a vein's own
//! area at a reference pressure: `A(p) / A(p_ref)`, with `p_ref` the resting
//! antecubital venous pressure, supine, at heart level, 11.3 mmHg
//! (`shoemaker1999`, abstract), the condition in which the model's vein
//! sizes are measured. That the deep veins share the brachial vein's shape
//! of law is a judgement (the superficial veins' posture change agrees,
//! `cappelletti2022`; see the tests).
//!
//! Units are SI: pascals and square metres.

use super::hydrostatic::MMHG;

/// One square millimetre in square metres.
const MM2: f64 = 1e-6;

/// The tube law (see the module description).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VenousTubeLaw {
    /// `A₀`: the fitted area at zero transmural pressure, m².
    pub area_at_zero: f64,
    /// `ΔA`: the compliant rise, m².
    pub span: f64,
    /// `p_c`: the pressure over which the rise is taken up, Pa.
    pub scale: f64,
    /// `c_s`: the compliance left once the wall has stiffened, m²/Pa.
    pub stiff_compliance: f64,
    /// `K_p`: the collapse branch's stiffness, Pa.
    pub collapse_stiffness: f64,
    /// `p_ref`: the transmural pressure at which a vein has its own measured
    /// (reference) area, Pa.
    pub reference_pressure: f64,
}

impl VenousTubeLaw {
    /// The law of the module description: `oue2017`'s brachial vein, both
    /// resting groups pooled by subjects (n = 21), with the collapse branch
    /// of `thalhammer2007` and the reference pressure of `shoemaker1999`.
    pub fn oue2017_brachial() -> Self {
        Self {
            area_at_zero: 3.6092 * MM2,
            span: 4.5331 * MM2,
            scale: 21.552 * MMHG,
            stiff_compliance: 0.00677 * MM2 / MMHG,
            collapse_stiffness: Self::thalhammer_collapse_stiffness(),
            reference_pressure: REFERENCE_VENOUS_PRESSURE_MMHG * MMHG,
        }
    }

    /// `K_p` such that the lumen reaches 10 % of its zero-pressure area
    /// 2.57 mmHg (3.5 cmH₂O) below zero transmural pressure (derived from
    /// `thalhammer2007`, abstract).
    pub fn thalhammer_collapse_stiffness() -> f64 {
        let one_sd = 3.5 * CMH2O;
        one_sd / (0.1f64.powf(-1.5) - 1.0)
    }

    /// The pooled brachial vein's lumen area (m²) at transmural pressure
    /// `p` (Pa).
    pub fn area(&self, p: f64) -> f64 {
        if p >= 0.0 {
            self.area_at_zero + self.span * (p / self.scale).tanh() + self.stiff_compliance * p
        } else {
            self.area_at_zero * (1.0 - p / self.collapse_stiffness).powf(-2.0 / 3.0)
        }
    }

    /// `dA/dp` (m²/Pa) at transmural pressure `p`; at `p = 0` the
    /// distension side's.
    pub fn compliance(&self, p: f64) -> f64 {
        if p >= 0.0 {
            let t = (p / self.scale).tanh();
            self.span * (1.0 - t * t) / self.scale + self.stiff_compliance
        } else {
            let s = 1.0 - p / self.collapse_stiffness;
            self.area_at_zero * (2.0 / 3.0) * s.powf(-5.0 / 3.0) / self.collapse_stiffness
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

    /// The fit follows the pooled measured curve (the calibration, not a
    /// validation): rms under 0.035 mm², every point within 0.1 mm².
    #[test]
    fn the_law_follows_the_pooled_brachial_vein_curve() {
        let law = VenousTubeLaw::oue2017_brachial();
        let points = group("pooled by subjects");
        assert_eq!(points.len(), 13);
        let errors: Vec<f64> = points
            .iter()
            .map(|&(p, a)| law.area(p * MMHG) / MM2 - a)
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
            let back = law
                .transmural_pressure(law.area_ratio(p))
                .unwrap_or(f64::NAN);
            assert!((back - p).abs() < 1e-6 * MMHG, "{back} against {p}");
        }
        assert!(law.transmural_pressure(0.0).is_none());
        assert!((law.area_ratio(law.reference_pressure) - 1.0).abs() < 1e-12);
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
    /// resting supine venous pressure (11.3 mmHg) has the lumen measured for
    /// the brachial vein at the same site: 2.7 ± 0.75 mm (59 cadaver sides,
    /// 5 cm above the epicondylar line, circumference / π, `shima1992`) and
    /// the model's subject-weighted 2.82 ± 0.80 mm (with `decastrosantos2019`).
    /// It holds as well at the upright resting pressure, 4.55 mmHg
    /// (`shoemaker1999`, abstract).
    #[test]
    fn the_resting_living_vein_has_the_measured_lumen() {
        let law = VenousTubeLaw::oue2017_brachial();
        let diameter = |p: f64| 2.0 * (law.area(p * MMHG) / MM2 / std::f64::consts::PI).sqrt();
        for p in [REFERENCE_VENOUS_PRESSURE_MMHG, 4.55] {
            let d = diameter(p);
            assert!((2.7 - 0.75..=2.7 + 0.75).contains(&d), "{d} mm at {p} mmHg");
            assert!(
                (2.82 - 0.80..=2.82 + 0.80).contains(&d),
                "{d} mm at {p} mmHg"
            );
        }
        assert!((diameter(REFERENCE_VENOUS_PRESSURE_MMHG) - 2.73).abs() < 0.01);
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
}
