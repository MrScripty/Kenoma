//! Fibre laws for muscle and tendon tissue, built on the same curves as the
//! one-dimensional muscle–tendon model.
//!
//! In the one-dimensional model a muscle's fibre force is
//! `F₀ [a f_act(l̃) f_v + f_pas(l̃)]`. Spread over the muscle's physiological
//! cross-sectional area this is a nominal stress along the fibres,
//! `σ₀ [a f_act(l̃) f_v + f_pas(l̃)]`, with peak stress `σ₀ = F₀ / area` (the
//! muscle's specific tension). Using that stress as the fibre term of the
//! continuum law makes a uniform block of tissue pull exactly as the
//! one-dimensional model does, which is how the two are checked against each
//! other. The construction follows Blemker, Pinsky & Delp (2005),
//! *J. Biomech.* 38:657–665, with this project's force curves.
//!
//! # Energy
//!
//! The solver's line search compares energies while its residual comes from
//! stresses, so the energy returned here must have the stress as its
//! derivative to rounding, or the search stalls short of balance. The
//! passive fibre curve and the tendon curve have exact integrals
//! ([`passive_energy`], [`tendon_energy`]) and those are used. The active
//! force–length curve has none; it is integrated by the eight-point
//! Gauss–Legendre rule on panels no wider than 0.05 optimal lengths (the
//! constant `LENGTH_PANEL` below gives the reason), which is exact to
//! rounding for this curve. (An earlier version applied the rule
//! once to the whole stretch from the reference length. With the reference
//! at optimal length its derivative then differed from the stress by 5e-4
//! of the peak stress for fibres between 0.45 and 0.52 of optimal length
//! and by 1.6% below 0.45, where the curve's second term narrows, and
//! equilibrium searches stalled there.)

use super::material::{DeviceFibreLaw, FibreLaw, FibreResponse};
use crate::muscle::curves::{
    active_force_length, passive_energy, passive_force_length, tendon_energy, tendon_force,
};

/// Nodes and weights of the eight-point Gauss–Legendre rule on [−1, 1].
pub(super) const GAUSS: [(f64, f64); 8] = [
    (-0.960_289_856_497_536_3, 0.101_228_536_290_376_26),
    (-0.796_666_477_413_626_7, 0.222_381_034_453_374_48),
    (-0.525_532_409_916_329, 0.313_706_645_877_887_3),
    (-0.183_434_642_495_649_8, 0.362_683_783_378_362),
    (0.183_434_642_495_649_8, 0.362_683_783_378_362),
    (0.525_532_409_916_329, 0.313_706_645_877_887_3),
    (0.796_666_477_413_626_7, 0.222_381_034_453_374_48),
    (0.960_289_856_497_536_3, 0.101_228_536_290_376_26),
];

/// Widest stretch of normalised fibre length that one application of the
/// eight-point rule covers when the active force–length curve is
/// integrated. The curve's narrowest feature that carries any force is its
/// second term near 0.5 of optimal length, about 0.06 wide; on panels of
/// 0.05 the rule's error is below rounding, and the derivative of the
/// integral equals the curve to 1e-10 of its peak over normalised lengths
/// 0.25 to 1.8 (checked in this module's tests).
pub(super) const LENGTH_PANEL: f64 = 0.05;

/// The integral of `integrand` from `from` to `to` by the eight-point
/// Gauss–Legendre rule on `panels` equal panels.
pub(super) fn gauss_panels(
    from: f64,
    to: f64,
    panels: usize,
    integrand: impl Fn(f64) -> f64,
) -> f64 {
    let panels = panels.max(1);
    let half = 0.5 * (to - from) / panels as f64;
    let mut sum = 0.0;
    for panel in 0..panels {
        let centre = from + (2.0 * panel as f64 + 1.0) * half;
        sum += GAUSS
            .iter()
            .map(|(node, weight)| weight * integrand(centre + half * node))
            .sum::<f64>();
    }
    half * sum
}

/// Number of panels no wider than `width` that cover a stretch of `length`.
pub(super) fn panels_for(length: f64, width: f64) -> usize {
    ((length.abs() / width).ceil().max(1.0)) as usize
}

/// Area under the active force–length curve from normalised fibre length
/// `from` to `to`: the work of fully active fibres held still at each
/// length, per unit of peak stress and of optimal length.
pub(super) fn active_work(from: f64, to: f64) -> f64 {
    gauss_panels(from, to, panels_for(to - from, LENGTH_PANEL), |length| {
        active_force_length(length).0
    })
}

/// Muscle fibres: active and passive stress along the fibre direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MuscleFibre {
    /// Peak active stress `σ₀` (maximum isometric force per unit
    /// physiological cross-sectional area), in pascals.
    pub peak_stress: f64,
    /// Normalised fibre length (fibre length ÷ optimal length) of the fibres
    /// in the tissue's reference shape.
    pub reference_norm_length: f64,
    /// Fibre strain at which passive stress equals the peak stress.
    pub passive_strain_at_peak: f64,
    /// Force–velocity multiplier applied to the active stress (1 when the
    /// tissue is held still).
    pub velocity_multiplier: f64,
}

impl MuscleFibre {
    fn stress(&self, stretch: f64, activation: f64) -> (f64, f64) {
        let l = stretch * self.reference_norm_length;
        let (active, active_slope) = active_force_length(l);
        let (passive, passive_slope) = passive_force_length(l, self.passive_strain_at_peak);
        let drive = activation * self.velocity_multiplier;
        (
            self.peak_stress * (drive * active + passive),
            self.peak_stress * (drive * active_slope + passive_slope) * self.reference_norm_length,
        )
    }
}

impl FibreLaw for MuscleFibre {
    fn response(&self, stretch: f64, activation: f64) -> FibreResponse {
        let (stress, stiffness) = self.stress(stretch, activation);
        // Work of the stress from the reference stretch; see the module
        // description. Lengths are normalised, so each integral over length
        // is divided by the reference length to make it one over stretch.
        let (reference, length) = (
            self.reference_norm_length,
            stretch * self.reference_norm_length,
        );
        let passive = passive_energy(length, self.passive_strain_at_peak)
            - passive_energy(reference, self.passive_strain_at_peak);
        let energy = self.peak_stress
            * (activation * self.velocity_multiplier * active_work(reference, length) + passive)
            / reference;
        FibreResponse {
            energy,
            stress,
            stiffness,
        }
    }
}

/// Tendon fibres: tensile stress above slack length, none below it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TendonFibre {
    /// Stress carried at the strain `strain_at_reference_stress`, in pascals:
    /// the muscle's maximum isometric force divided by the tendon's
    /// cross-sectional area.
    pub reference_stress: f64,
    /// Tendon strain at which the stress equals `reference_stress`.
    pub strain_at_reference_stress: f64,
    /// Tendon length in the tissue's reference shape divided by its slack length.
    pub reference_norm_length: f64,
}

impl FibreLaw for TendonFibre {
    fn response(&self, stretch: f64, _activation: f64) -> FibreResponse {
        let stress_at = |s: f64| {
            let l = s * self.reference_norm_length;
            if l <= 1.0 {
                (0.0, 0.0)
            } else {
                let (force, slope) = tendon_force(l, self.strain_at_reference_stress);
                (
                    self.reference_stress * force,
                    self.reference_stress * slope * self.reference_norm_length,
                )
            }
        };
        let (stress, stiffness) = stress_at(stretch);
        // The tendon carries nothing below slack length, so its energy is
        // the area under its curve between the parts of the reference
        // length and the current length that lie above slack.
        let above_slack =
            |length: f64| tendon_energy(length.max(1.0), self.strain_at_reference_stress);
        let energy = self.reference_stress
            * (above_slack(stretch * self.reference_norm_length)
                - above_slack(self.reference_norm_length))
            / self.reference_norm_length;
        FibreResponse {
            energy,
            stress,
            stiffness,
        }
    }

    fn device_law(&self) -> Option<DeviceFibreLaw> {
        Some(DeviceFibreLaw::Tendon([
            self.reference_stress,
            self.strain_at_reference_stress,
            self.reference_norm_length,
        ]))
    }
}

/// Straight fibres with a constant modulus that carry tension only:
/// nominal stress `E (λ − 1)` when stretched, nothing when shortened. It
/// has no toe region and no activation; it stands for the straightened
/// collagen of a fibre-reinforced sheet or tendon where only the ratio of
/// fibre to matrix stiffness matters.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinearFibre {
    /// Modulus of the fibres, in pascals.
    pub modulus: f64,
}

impl FibreLaw for LinearFibre {
    fn response(&self, stretch: f64, _activation: f64) -> FibreResponse {
        let strain = (stretch - 1.0).max(0.0);
        FibreResponse {
            energy: 0.5 * self.modulus * strain * strain,
            stress: self.modulus * strain,
            stiffness: if stretch > 1.0 { self.modulus } else { 0.0 },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn muscle() -> MuscleFibre {
        MuscleFibre {
            peak_stress: 3.0e5,
            reference_norm_length: 1.0,
            passive_strain_at_peak: 0.6,
            velocity_multiplier: 1.0,
        }
    }

    #[test]
    fn stress_is_the_derivative_of_the_integrated_energy() {
        let law = muscle();
        for stretch in [0.6, 0.85, 1.0, 1.2, 1.5] {
            let h = 1e-5;
            let numeric = (law.response(stretch + h, 0.7).energy
                - law.response(stretch - h, 0.7).energy)
                / (2.0 * h);
            let exact = law.response(stretch, 0.7);
            assert!(
                (numeric - exact.stress).abs() < 1e-5 * law.peak_stress,
                "at {stretch}"
            );
            let numeric_stiffness = (law.response(stretch + h, 0.7).stress
                - law.response(stretch - h, 0.7).stress)
                / (2.0 * h);
            assert!((numeric_stiffness - exact.stiffness).abs() < 1e-5 * law.peak_stress);
        }
    }

    /// Derivative of `f` at `x` by the five-point central difference, whose
    /// error is of order `h⁴`.
    fn slope(f: impl Fn(f64) -> f64, x: f64, h: f64) -> f64 {
        (f(x - 2.0 * h) - 8.0 * f(x - h) + 8.0 * f(x + h) - f(x + 2.0 * h)) / (12.0 * h)
    }

    #[test]
    fn energy_and_stress_agree_to_rounding_over_the_whole_length_range() {
        // The derivative of the energy (five-point difference, step 2e-4)
        // against the stress, at every normalised fibre length from 0.25 to
        // 1.8 in steps of 0.005, for passive, half and fully active fibres
        // and for reference shapes at 0.85 and 1.0 of optimal length: they
        // must agree within 1e-10 of the peak stress (2e-12 is reached; that
        // is the accuracy of the difference formula, the integration itself
        // being exact to rounding, below).
        for reference in [0.85, 1.0] {
            let law = MuscleFibre {
                reference_norm_length: reference,
                ..muscle()
            };
            for activation in [0.0, 0.5, 1.0] {
                let mut worst: f64 = 0.0;
                let mut length = 0.25;
                while length <= 1.8 {
                    let stretch = length / reference;
                    let numeric = slope(|s| law.response(s, activation).energy, stretch, 2e-4);
                    let exact = law.response(stretch, activation).stress;
                    worst = worst.max((numeric - exact).abs() / law.peak_stress);
                    length += 0.005;
                }
                assert!(
                    worst < 1e-10,
                    "reference {reference}, activation {activation}: mismatch {worst} of the peak stress"
                );
            }
        }
        // Halving the panels changes the area under the active curve by less
        // than 1e-14 anywhere in the range: the rule has converged.
        for (from, to) in [
            (1.0, 0.25),
            (1.0, 0.45),
            (0.85, 0.52),
            (1.0, 1.8),
            (0.6, 0.3),
        ] {
            let coarse = active_work(from, to);
            let fine = gauss_panels(from, to, 2 * panels_for(to - from, LENGTH_PANEL), |l| {
                active_force_length(l).0
            });
            assert!(
                (coarse - fine).abs() < 1e-14,
                "from {from} to {to}: {coarse} against {fine}"
            );
        }
    }

    #[test]
    fn one_application_of_the_rule_was_not_enough_for_short_fibres() {
        // The cause of a stall reported for fibres shorter than about 0.52
        // of optimal length. The energy used to be one eight-point rule
        // over the whole stretch from the reference length. Its exact
        // derivative with respect to the upper limit,
        //   ½ Σ wᵢ σ(sᵢ) + ¼ (λ − 1) Σ wᵢ (1 + xᵢ) σ'(sᵢ),
        // is compared here with the stress σ(λ) it should equal. For fully
        // active fibres with the reference at optimal length the two differ
        // by more than 1% of the peak stress somewhere between 0.3 and 0.6
        // of optimal length, and by less than 1e-6 between 0.8 and 1.2,
        // where the old tests looked.
        let law = muscle();
        let mismatch = |stretch: f64| {
            let (centre, half) = (0.5 * (stretch + 1.0), 0.5 * (stretch - 1.0));
            let mut derivative = 0.0;
            for (node, weight) in GAUSS {
                let at = law.response(centre + half * node, 1.0);
                derivative += weight * (0.5 * at.stress + 0.5 * half * (1.0 + node) * at.stiffness);
            }
            (derivative - law.response(stretch, 1.0).stress).abs() / law.peak_stress
        };
        let worst_between = |from: f64, to: f64| {
            (0..=100)
                .map(|step| mismatch(from + (to - from) * f64::from(step) / 100.0))
                .fold(0.0, f64::max)
        };
        let short = worst_between(0.3, 0.6);
        let middle = worst_between(0.8, 1.2);
        assert!(short > 1e-2, "mismatch for short fibres {short}");
        assert!(middle < 1e-6, "mismatch near optimal length {middle}");
    }

    #[test]
    fn fully_active_fibres_at_optimal_length_carry_the_peak_stress() {
        let response = muscle().response(1.0, 1.0);
        // Active multiplier 1 plus the small passive stress at optimal length.
        let passive = passive_force_length(1.0, 0.6).0;
        assert!((response.stress / 3.0e5 - (1.0 + passive)).abs() < 1e-12);
        assert_eq!(response.energy, 0.0);
    }

    #[test]
    fn tendon_is_slack_below_its_slack_length_and_stiffens_above() {
        let tendon = TendonFibre {
            reference_stress: 3.0e7,
            strain_at_reference_stress: 0.049,
            reference_norm_length: 1.0,
        };
        assert_eq!(tendon.response(0.98, 0.0).stress, 0.0);
        let at_reference = tendon.response(1.049, 0.0);
        assert!((at_reference.stress / 3.0e7 - 1.0).abs() < 1e-12);
        assert!(tendon.response(1.03, 0.0).stiffness < at_reference.stiffness);
        let h = 1e-6;
        let numeric = (tendon.response(1.03 + h, 0.0).energy
            - tendon.response(1.03 - h, 0.0).energy)
            / (2.0 * h);
        assert!((numeric - tendon.response(1.03, 0.0).stress).abs() < 1e-6 * 3.0e7);
    }

    #[test]
    fn tendon_energy_and_stress_agree_on_both_sides_of_slack() {
        // The tendon's energy is an exact integral: its derivative
        // (five-point difference) equals the stress within 1e-9 of the
        // reference stress from 3% below slack length to 8% above, for
        // reference shapes below, at and above slack; and it is exactly
        // zero wherever the tendon has been slack throughout.
        for reference in [0.98, 1.0, 1.02] {
            let tendon = TendonFibre {
                reference_stress: 3.0e7,
                strain_at_reference_stress: 0.049,
                reference_norm_length: reference,
            };
            let mut length = 0.97;
            while length <= 1.08 {
                // Not across the kink at slack length itself.
                if (length - 1.0_f64).abs() > 1e-3 {
                    let stretch = length / reference;
                    let numeric = slope(|s| tendon.response(s, 0.0).energy, stretch, 1e-4);
                    let exact = tendon.response(stretch, 0.0).stress;
                    assert!(
                        (numeric - exact).abs() < 1e-9 * 3.0e7,
                        "reference {reference}, length {length}: {numeric} against {exact}"
                    );
                }
                length += 0.002;
            }
        }
        let slack = TendonFibre {
            reference_stress: 3.0e7,
            strain_at_reference_stress: 0.049,
            reference_norm_length: 0.98,
        };
        assert_eq!(slack.response(1.01, 0.0).energy, 0.0);
    }
}
