//! Fibres of a muscle belly whose shape is drawn from anatomy and whose
//! strength and fibres are those of a one-dimensional muscle.
//!
//! # The mismatch this law removes
//!
//! A body built from an atlas surface has the muscle's shape: its belly is
//! as long and as thick as the drawn muscle. Its fibre directions run from
//! origin to insertion ([`super::fibre_field`]), so a fibre of the body is
//! as long as the belly. A real muscle's fibres are shorter than its belly
//! and lie between sheets of tendon (aponeuroses) that run along it; a cut
//! across the belly passes through fibres and aponeurosis, and the two
//! together carry the muscle's whole force. Built with the specific tension
//! as its fibres' peak stress, such a body is wrong twice over:
//!
//! - its force at any cut is the specific tension times that cut's area,
//!   so the thinnest cut limits the whole muscle and the drawn shape, not
//!   the physiological cross-section, sets its strength;
//! - its fibres stretch by the belly's strain, while a real fibre, shorter
//!   than the belly, takes the whole of the belly's change of length.
//!
//! # The law
//!
//! The one-dimensional muscle supplies its peak isometric force `F₀`, its
//! optimal fibre length `l₀`, its pennation at optimal length `α₀`, and the
//! normalised fibre length `r` it has in the body's reference shape. The
//! body supplies two lengths of its own: the length of its belly along the
//! fibres, `L_b`, and the cross-section `A` of the station a material point
//! lies in (the area of the surface of constant potential through it,
//! [`super::fibre_field::Stations`]).
//!
//! A stretch `λ` of the belly's fibres changes the belly's length by
//! `(λ − 1) L_b`. That change is taken to be a change of the fibres' extent
//! along the muscle, as in the one-dimensional model, where the
//! muscle–tendon length less the tendon's is the fibres' extent `l cos α`
//! and the fibres keep their width `l₀ sin α₀` (Zajac 1989). In units of
//! the optimal fibre length:
//!
//! ```text
//! x̃(λ) = x̃ᵣ + κ (λ − 1),   κ = L_b / l₀,   x̃ᵣ = √(r² − w̃²),   w̃ = sin α₀
//! l̃(λ) = √(x̃² + w̃²),       cos α = x̃ / l̃
//! ```
//!
//! The one-dimensional muscle pulls along its path with
//! `F₀ h(l̃, ṽ) cos α`, `h = a f_act(l̃) f_v(ṽ) + f_pas(l̃)`. The nominal
//! fibre stress here is that force over the station's cross-section:
//!
//! ```text
//! P(λ) = (F₀ / A) h(l̃, ṽ) x̃ / l̃
//! ```
//!
//! and its energy per unit of reference volume, whose derivative it is
//! (`dl̃/dλ = κ x̃ / l̃`), is
//!
//! ```text
//! W(λ) = (F₀ / (A κ)) ∫ h dl̃
//! ```
//!
//! from the shape the stretch is measured from. Velocity is the backward
//! difference of the normalised fibre length, `ṽ = (l̃ − l̃ₙ) / (Δt v_max)`,
//! as in [`super::rate`].
//!
//! # What it gives
//!
//! Every fibre path of the body crosses every station once, so each
//! station carries the muscle's whole force; with the stress above each
//! does so as the one-dimensional muscle would, whatever its area. A belly
//! stretched evenly then pulls with `F₀ h cos α` at every station, and
//! stores `Σ A ds W = F₀ L_b / κ ∫ h dl̃ = F₀ l₀ ∫ h dl̃`: the
//! one-dimensional muscle's force and its fibres' energy, for any shape of
//! belly. This is checked on a prism and on a spindle in
//! `tests/tissue_belly.rs`.
//!
//! With `κ = r`, no pennation and every station of area `V / (r l₀)`, the
//! law is [`super::rate::RateMuscleFibre`] with peak stress `σ r` for a
//! specific tension `σ = F₀ l₀ / V`.
//!
//! # What it assumes
//!
//! - The fibres of the body lie across its stations. They do: the fibre
//!   direction is the gradient of the potential whose level surfaces the
//!   stations are.
//! - The fibres take all of the belly's change of length: the aponeuroses
//!   are stiff beside the fibres, as the one-dimensional model's
//!   constant-width pennation takes them to be.
//! - The aponeuroses are inside the belly's stations, sharing their force:
//!   their own stiffness and volume are not represented.
//!
//! The curves are used as they are at every length, as the static law of
//! [`super::fibre`] uses them: below 0.2 of optimal length the active
//! curve is nearly zero and the passive one slightly negative. A cut-off
//! there would put a step in the stress, and a search that meets a step
//! cannot balance its forces (a badly shaped cube beside an attachment can
//! reach such lengths). Should the fibres' extent along the muscle pass
//! through zero (a belly shortened by its whole fibre length), the fibre
//! length passes through its width and grows again, and the stress, which
//! carries `cos α`, changes sign smoothly.

use super::fibre::active_work;
use super::material::{DeviceFibreLaw, FibreLaw, FibreResponse};
use super::rate::active_work_over_step;
use crate::muscle::curves::{active_force_length, ForceVelocity, PassiveForceLength};

/// What a belly's fibres are made consistent with: the one-dimensional
/// muscle, and the belly's length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BellyArchitecture {
    /// Peak isometric force `F₀` of the one-dimensional muscle, in newtons.
    pub peak_force: f64,
    /// Optimal fibre length `l₀`, in metres.
    pub optimal_fibre_length: f64,
    /// Pennation at optimal length `α₀`, in radians.
    pub pennation_at_optimal: f64,
    /// Normalised fibre length `r` in the body's reference shape.
    pub reference_norm_length: f64,
    /// Length of the belly along its fibres in the reference shape, `L_b`,
    /// in metres.
    pub belly_length: f64,
    /// The fibres' passive force–length curve: the one-dimensional
    /// muscle's own, so that a uniform belly's passive pull is the line
    /// muscle's.
    pub passive: PassiveForceLength,
    /// Maximum shortening velocity, in optimal fibre lengths per second.
    pub max_shortening_velocity: f64,
    /// The one-dimensional muscle's force–velocity curve.
    pub force_velocity: ForceVelocity,
}

/// Why a belly's fibres cannot be made.
#[derive(Clone, Copy, Debug, thiserror::Error, PartialEq)]
pub enum BellyError {
    #[error("the peak force, the lengths and the shortening velocity must be positive")]
    NotPositive,
    #[error("the pennation must lie in [0, 90°)")]
    Pennation,
    #[error(
        "the fibres' reference length ({reference} optimal lengths) is not above their width \
         ({width})"
    )]
    NarrowerThanWide { reference: f64, width: f64 },
    #[error("a station of the belly must have a positive cross-section")]
    NoArea,
}

impl BellyArchitecture {
    /// Optimal fibre lengths of fibre extent gained per unit of fibre
    /// stretch of the body: `κ = L_b / l₀`.
    pub fn length_gain(&self) -> f64 {
        self.belly_length / self.optimal_fibre_length
    }

    /// The fibre law of a station of cross-section `area` (square metres).
    pub fn fibre(&self, area: f64) -> Result<BellyFibre, BellyError> {
        let positive = [
            self.peak_force,
            self.optimal_fibre_length,
            self.reference_norm_length,
            self.belly_length,
            self.max_shortening_velocity,
        ];
        if !self.passive.is_valid()
            || positive
                .iter()
                .any(|value| !(value.is_finite() && *value > 0.0))
        {
            return Err(BellyError::NotPositive);
        }
        if !(0.0..std::f64::consts::FRAC_PI_2).contains(&self.pennation_at_optimal) {
            return Err(BellyError::Pennation);
        }
        if !(area.is_finite() && area > 0.0) {
            return Err(BellyError::NoArea);
        }
        let width = self.pennation_at_optimal.sin();
        if self.reference_norm_length <= width {
            return Err(BellyError::NarrowerThanWide {
                reference: self.reference_norm_length,
                width,
            });
        }
        Ok(BellyFibre {
            peak_stress: self.peak_force / area,
            reference_extent: (self.reference_norm_length.powi(2) - width * width).sqrt(),
            length_gain: self.length_gain(),
            width,
            passive: self.passive,
            max_shortening_velocity: self.max_shortening_velocity,
            force_velocity: self.force_velocity,
        })
    }
}

/// The fibres of one station of a belly; see the module description. Made
/// by [`BellyArchitecture::fibre`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BellyFibre {
    /// `F₀ / A`, in pascals.
    peak_stress: f64,
    /// `x̃ᵣ`: the fibres' normalised extent along the muscle in the
    /// reference shape.
    reference_extent: f64,
    /// `κ`.
    length_gain: f64,
    /// `w̃ = sin α₀`.
    width: f64,
    passive: PassiveForceLength,
    max_shortening_velocity: f64,
    force_velocity: ForceVelocity,
}

/// Normalised fibre length and its first two derivatives with respect to
/// the body's fibre stretch.
struct Geometry {
    length: f64,
    slope: f64,
    curvature: f64,
    /// `cos α = x̃ / l̃`.
    cosine: f64,
}

impl BellyFibre {
    /// `F₀ / A`, in pascals.
    pub fn peak_stress(&self) -> f64 {
        self.peak_stress
    }

    /// `κ`: optimal fibre lengths of fibre extent per unit of stretch.
    pub fn length_gain(&self) -> f64 {
        self.length_gain
    }

    /// Normalised fibre length at fibre stretch `stretch` of the body.
    pub fn norm_length(&self, stretch: f64) -> f64 {
        self.geometry(stretch).length
    }

    fn geometry(&self, stretch: f64) -> Geometry {
        let extent = self.reference_extent + self.length_gain * (stretch - 1.0);
        let length = (extent * extent + self.width * self.width).sqrt();
        let cosine = extent / length;
        Geometry {
            length,
            slope: self.length_gain * cosine,
            curvature: self.length_gain * self.length_gain * self.width * self.width
                / length.powi(3),
            cosine,
        }
    }

    /// The response from fibre stretch `stretch` given the force factor
    /// `h(l̃)`, its slope `dh/dl̃`, and the work `∫ h dl̃` from the shape the
    /// stretch is measured from.
    fn respond(&self, at: &Geometry, (h, slope, work): (f64, f64, f64)) -> FibreResponse {
        FibreResponse {
            energy: self.peak_stress * work / self.length_gain,
            stress: self.peak_stress * h * at.cosine,
            stiffness: self.peak_stress * (slope * at.slope * at.slope + h * at.curvature)
                / self.length_gain,
        }
    }
}

impl FibreLaw for BellyFibre {
    fn response(&self, stretch: f64, activation: f64) -> FibreResponse {
        let at = self.geometry(stretch);
        let reference = self.geometry(1.0).length;
        let length = at.length;
        let curve = self.passive;
        let (active, active_slope) = active_force_length(length);
        let (passive, passive_slope) = curve.value(length);
        let work = activation * active_work(reference, length) + curve.energy(length)
            - curve.energy(reference);
        self.respond(
            &at,
            (
                activation * active + passive,
                activation * active_slope + passive_slope,
                work,
            ),
        )
    }

    fn response_over_step(
        &self,
        stretch: f64,
        activation: f64,
        previous_stretch: f64,
        time_step: f64,
    ) -> FibreResponse {
        let at = self.geometry(stretch);
        let length = at.length;
        let previous = self.geometry(previous_stretch).length;
        let reach = time_step * self.max_shortening_velocity;
        let curve = self.passive;
        let (active, active_slope) = active_force_length(length);
        let (passive, passive_slope) = curve.value(length);
        let (multiplier, multiplier_slope) = self.force_velocity.value((length - previous) / reach);
        let work = activation
            * active_work_over_step(&self.force_velocity, length, previous, reach)
            + curve.energy(length)
            - curve.energy(previous);
        self.respond(
            &at,
            (
                activation * active * multiplier + passive,
                activation * (active_slope * multiplier + active * multiplier_slope / reach)
                    + passive_slope,
                work,
            ),
        )
    }

    fn device_law(&self) -> Option<DeviceFibreLaw> {
        let [d1, d2, d3, d4] = self.force_velocity.constants;
        Some(DeviceFibreLaw::Belly([
            self.peak_stress,
            self.reference_extent,
            self.length_gain,
            self.width,
            self.passive.shape,
            self.passive.strain_at_one,
            self.max_shortening_velocity,
            d1,
            d2,
            d3,
            d4,
        ]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tissue::fibre::MuscleFibre;
    use crate::tissue::rate::RateMuscleFibre;

    fn architecture() -> BellyArchitecture {
        BellyArchitecture {
            peak_force: 400.0,
            optimal_fibre_length: 0.1,
            pennation_at_optimal: 0.2,
            reference_norm_length: 1.1,
            belly_length: 0.22,
            passive: PassiveForceLength::DE_GROOTE_2016,
            max_shortening_velocity: 10.0,
            force_velocity: ForceVelocity::DE_GROOTE_2016,
        }
    }

    /// Derivative of `f` at `x` by the five-point central difference.
    fn slope(f: impl Fn(f64) -> f64, x: f64, h: f64) -> f64 {
        (f(x - 2.0 * h) - 8.0 * f(x - h) + 8.0 * f(x + h) - f(x + 2.0 * h)) / (12.0 * h)
    }

    #[test]
    fn stress_is_the_derivative_of_the_energy_and_stiffness_of_the_stress() -> Result<(), BellyError>
    {
        // On the published passive curve and on the arm's (`persad2021`,
        // shape 9.86, strain 0.50; tissue round 21).
        derivatives_agree(PassiveForceLength::DE_GROOTE_2016)?;
        derivatives_agree(PassiveForceLength {
            shape: 9.86,
            strain_at_one: 0.50,
        })
    }

    fn derivatives_agree(curve: PassiveForceLength) -> Result<(), BellyError> {
        // Held still and over steps from a millisecond to effectively
        // infinite, both ways, for fibres from 0.25 to 1.6 of optimal length:
        // within 1e-7 of the peak stress, and 1e-6 of the stiffness scale.
        let law = BellyArchitecture {
            passive: curve,
            ..architecture()
        }
        .fibre(1.0e-3)?;
        let peak = law.peak_stress();
        let stretch_of = |length: f64| {
            let extent = (length * length - law.width * law.width).sqrt();
            1.0 + (extent - law.reference_extent) / law.length_gain
        };
        for length in [0.25, 0.5, 0.8, 1.0, 1.2, 1.6] {
            let stretch = stretch_of(length);
            let at = |s: f64| law.response(s, 0.7);
            let numeric = slope(|s| at(s).energy, stretch, 1e-5);
            assert!(
                (numeric - at(stretch).stress).abs() < 1e-7 * peak,
                "at {length}"
            );
            let numeric = slope(|s| at(s).stress, stretch, 1e-5);
            assert!(
                (numeric - at(stretch).stiffness).abs()
                    < 1e-6 * at(stretch).stiffness.abs().max(peak),
                "at {length}"
            );
            for time_step in [1e-3, 1e-2, 1e7] {
                for change in [-0.02, -1e-4, 3e-5, 0.01] {
                    let previous = stretch - change;
                    let over = |s: f64| law.response_over_step(s, 0.7, previous, time_step);
                    let numeric = slope(|s| over(s).energy, stretch, 1e-6);
                    assert!(
                        (numeric - over(stretch).stress).abs() < 1e-6 * peak,
                        "at {length}, Δt {time_step}, change {change}"
                    );
                    let numeric = slope(|s| over(s).stress, stretch, 1e-6);
                    assert!(
                        (numeric - over(stretch).stiffness).abs()
                            < 1e-5 * over(stretch).stiffness.abs().max(peak),
                        "at {length}, Δt {time_step}, change {change}"
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn a_station_carries_the_one_dimensional_muscles_force_along_the_path() -> Result<(), BellyError>
    {
        // Area times stress is F₀ (a f_act + f_pas) cos α at every
        // normalised length, with cos α from the constant fibre width and
        // f_pas the line muscle's own passive curve: to 1e-12 of the peak
        // force, for two areas and for the published curve and the arm's
        // (`persad2021`, shape 9.86, strain 0.50; passive round M1).
        let arm_curve = PassiveForceLength {
            shape: 9.86,
            strain_at_one: 0.50,
        };
        for curve in [PassiveForceLength::DE_GROOTE_2016, arm_curve] {
            let architecture = BellyArchitecture {
                passive: curve,
                ..architecture()
            };
            let width = architecture.pennation_at_optimal.sin();
            for area in [4.0e-4, 1.3e-3] {
                let law = architecture.fibre(area)?;
                for stretch in [0.8, 0.95, 1.0, 1.1, 1.3] {
                    let length = law.norm_length(stretch);
                    let cosine = (length * length - width * width).sqrt() / length;
                    let expected = architecture.peak_force
                        * (0.6 * active_force_length(length).0 + curve.value(length).0)
                        * cosine;
                    let found = area * law.response(stretch, 0.6).stress;
                    assert!((found - expected).abs() < 1e-12 * architecture.peak_force);
                }
            }
        }
        let architecture = architecture();
        // The reference shape is at the reference length; a stretch adds κ
        // optimal lengths of extent per unit.
        let law = architecture.fibre(1.0e-3)?;
        assert!((law.norm_length(1.0) - 1.1).abs() < 1e-12);
        assert!((law.length_gain() - 2.2).abs() < 1e-12);
        Ok(())
    }

    #[test]
    fn without_pennation_and_with_the_belly_as_long_as_the_fibres_it_is_the_rate_law(
    ) -> Result<(), BellyError> {
        // κ = r, α₀ = 0, and an area of V / (r l₀): the law of
        // `RateMuscleFibre` with peak stress σ r, held still and over a step.
        let (r, optimal, volume, sigma) = (1.14, 0.116, 9.5e-5, 5.08e5);
        let architecture = BellyArchitecture {
            peak_force: sigma * volume / optimal,
            optimal_fibre_length: optimal,
            pennation_at_optimal: 0.0,
            reference_norm_length: r,
            belly_length: r * optimal,
            passive: PassiveForceLength::DE_GROOTE_2016,
            max_shortening_velocity: 10.0,
            force_velocity: ForceVelocity::DE_GROOTE_2016,
        };
        let law = architecture.fibre(volume / (r * optimal))?;
        let rate = RateMuscleFibre {
            fibre: MuscleFibre {
                peak_stress: sigma * r,
                reference_norm_length: r,
                passive_strain_at_peak: 0.6,
                velocity_multiplier: 1.0,
            },
            max_shortening_velocity: 10.0,
        };
        for stretch in [0.7, 0.9, 1.0, 1.05, 1.2] {
            let (a, b) = (law.response(stretch, 0.8), rate.response(stretch, 0.8));
            for (x, y) in [
                (a.energy, b.energy),
                (a.stress, b.stress),
                (a.stiffness, b.stiffness),
            ] {
                assert!(
                    (x - y).abs() < 1e-9 * sigma,
                    "at {stretch}: {x} against {y}"
                );
            }
            let (a, b) = (
                law.response_over_step(stretch, 0.8, stretch + 0.004, 0.005),
                rate.response_over_step(stretch, 0.8, stretch + 0.004, 0.005),
            );
            for (x, y) in [
                (a.energy, b.energy),
                (a.stress, b.stress),
                (a.stiffness, b.stiffness),
            ] {
                assert!(
                    (x - y).abs() < 1e-9 * sigma,
                    "at {stretch}: {x} against {y}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn architectures_that_cannot_be_built_are_typed_errors() {
        let good = architecture();
        assert_eq!(good.fibre(0.0), Err(BellyError::NoArea));
        let bad = BellyArchitecture {
            belly_length: 0.0,
            ..good
        };
        assert_eq!(bad.fibre(1e-3), Err(BellyError::NotPositive));
        let bad = BellyArchitecture {
            pennation_at_optimal: 2.0,
            ..good
        };
        assert_eq!(bad.fibre(1e-3), Err(BellyError::Pennation));
        let bad = BellyArchitecture {
            reference_norm_length: 0.1,
            ..good
        };
        assert!(matches!(
            bad.fibre(1e-3),
            Err(BellyError::NarrowerThanWide { .. })
        ));
    }
}
