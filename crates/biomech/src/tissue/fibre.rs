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

use super::material::{FibreLaw, FibreResponse};
use crate::muscle::curves::{active_force_length, passive_force_length, tendon_force};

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
        // The curves have no closed-form integral, so the energy is the
        // stress integrated numerically from the reference stretch.
        let (centre, half) = (0.5 * (stretch + 1.0), 0.5 * (stretch - 1.0));
        let energy = GAUSS
            .iter()
            .map(|(node, weight)| weight * self.stress(centre + half * node, activation).0)
            .sum::<f64>()
            * half;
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
        let (centre, half) = (0.5 * (stretch + 1.0), 0.5 * (stretch - 1.0));
        let energy = GAUSS
            .iter()
            .map(|(node, weight)| weight * stress_at(centre + half * node).0)
            .sum::<f64>()
            * half;
        FibreResponse {
            energy,
            stress,
            stiffness,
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
}
