//! Muscle fibres whose force depends on how fast they change length, and the
//! time step that gives "how fast" a meaning.
//!
//! The one-dimensional muscle model multiplies the active fibre force by a
//! force–velocity factor `f_v(ṽ)`, with `ṽ` the fibre velocity in optimal
//! lengths per second divided by the maximum shortening velocity
//! ([`crate::muscle::curves::force_velocity`]; De Groote et al. 2016). The
//! fibre stress of the tissue gains the same factor:
//!
//! ```text
//! σ = σ₀ [a f_act(l̃) f_v(ṽ) + f_pas(l̃)],   l̃ = r λ,   ṽ = r (λ − λₙ) / (Δt v_max)
//! ```
//!
//! with `λ` the fibre stretch of a material point now, `λₙ` its stretch when
//! the time step began, `Δt` the length of the step, `r` the normalised
//! fibre length of the reference shape and `v_max` the maximum shortening
//! velocity. The rate is a backward difference, so each step is implicit
//! (backward Euler): the shape at the end of the step is the one in which
//! the stresses evaluated at that shape balance.
//!
//! Within a step `λₙ` is a known number, so the stress is a function of `λ`
//! alone and is the derivative of a potential, the work of the stress from
//! `λₙ` to `λ`. The step is therefore still the minimisation of an energy,
//! the stiffness matrix is still symmetric, and the solver of the static
//! problem is used unchanged ([`step`]). The tangent contains the
//! derivative of the velocity term, `σ₀ a f_act f_v' r / (Δt v_max)`, which
//! is positive and grows as the step shrinks. That is what steadies active
//! fibres on the falling side of the force–length curve, where the static
//! tangent is negative ([`RateMuscleFibre::critical_time_step`]).
//!
//! The tissue's inertia is still neglected: the only rate in the equations
//! is the fibre stretch rate inside `f_v`. The state carried from one step
//! to the next is the previous shape (through
//! [`super::solid::Solid::fibre_history`]), nothing else.

use nalgebra::Vector3;

use super::fibre::{gauss_panels, panels_for, MuscleFibre, LENGTH_PANEL};
use super::material::{FibreLaw, FibreResponse};
use super::newton::minimise;
use super::solid::{FibreHistory, NewtonOptions, NewtonReport, Solid, SolidError};
use super::sparse::Held;
use super::system::System;
use crate::muscle::curves::{
    active_force_length, force_velocity, passive_energy, passive_force_length, ForceVelocity,
};

/// Below this normalised fibre velocity at the end of a step, the work of
/// the active stress is integrated over velocity; above it, over the
/// force–velocity multiplier. The force–velocity curve bends sharply within
/// about a tenth of the maximum velocity of rest, which an eight-point rule
/// over velocity resolves only for steps that stay well inside that range;
/// as a function of the multiplier the integrand has no such bend, but for
/// very slow steps the multiplier's range is lost in rounding.
const SLOW_STEP: f64 = 0.02;

/// Widest range of the force–velocity multiplier covered by one application
/// of the eight-point rule. The velocity grows exponentially with the
/// multiplier, so a wide range needs several panels; with this width the
/// work is integrated to better than a millionth of the peak stress even
/// for trial steps at ten times the maximum shortening velocity (checked in
/// this module's tests).
const MULTIPLIER_PANEL: f64 = 0.25;

/// Muscle fibres with the force–velocity factor of the one-dimensional model.
///
/// Held still ([`FibreLaw::response`]) they are the static fibres `fibre`.
/// Over a time step ([`FibreLaw::response_over_step`]) the active stress is
/// multiplied by the force–velocity factor of the fibre's own stretch rate,
/// and `fibre.velocity_multiplier` is not used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RateMuscleFibre {
    /// The static law: peak stress, reference length and passive curve.
    pub fibre: MuscleFibre,
    /// Maximum shortening velocity `v_max`, in optimal fibre lengths per
    /// second (10 in the one-dimensional model's defaults).
    pub max_shortening_velocity: f64,
}

impl RateMuscleFibre {
    /// Normalised fibre velocity `ṽ` (negative when shortening) of a fibre
    /// that went from `previous_stretch` to `stretch` in `time_step` seconds.
    pub fn norm_velocity(&self, stretch: f64, previous_stretch: f64, time_step: f64) -> f64 {
        self.fibre.reference_norm_length * (stretch - previous_stretch)
            / (time_step * self.max_shortening_velocity)
    }

    /// The longest time step for which the fibre stress still rises with
    /// stretch, for fibres at `stretch` moving at normalised velocity
    /// `norm_velocity` with the given activation; `None` when it rises for
    /// any step.
    ///
    /// The tangent of the stress over a step is
    /// `σ₀ r [a f_act' f_v + f_pas' + a f_act f_v' / (Δt v_max)]`. The first
    /// two terms are the static tangent. Where that is negative (active
    /// fibres longer than optimal, on the falling side of the force–length
    /// curve) the tangent is positive only for
    ///
    /// ```text
    /// Δt < a f_act f_v' / (v_max · −(a f_act' f_v + f_pas'))
    /// ```
    ///
    /// Below this step the fibre energy of the step is convex and a uniform
    /// block stays uniform; above it the step can localise, as the static
    /// problem does. The limit is inversely proportional to `v_max`, grows
    /// with the active force and shrinks as the static tangent grows more
    /// negative. This is the limit of the fibres alone; the stresses already
    /// in the tissue and the ground substance shift the limit of a whole
    /// body either way: for the block in `tests/tissue_rate.rs`, 6% shorter
    /// at full activation and 18% longer at half activation, where the
    /// fibres' static tangent is only slightly negative. The reciprocal of
    /// the limit is the rate at which a non-uniformity grows in continuous
    /// time: rate dependence slows the falling-side instability to that
    /// rate; it does not remove it.
    pub fn critical_time_step(
        &self,
        stretch: f64,
        norm_velocity: f64,
        activation: f64,
    ) -> Option<f64> {
        let length = stretch * self.fibre.reference_norm_length;
        let (active, active_slope) = active_force_length(length);
        let (_, passive_slope) = passive_force_length(length, self.fibre.passive_strain_at_peak);
        let (multiplier, multiplier_slope) = force_velocity(norm_velocity);
        let static_tangent = activation * active_slope * multiplier + passive_slope;
        (static_tangent < 0.0).then(|| {
            activation * active * multiplier_slope
                / (self.max_shortening_velocity * -static_tangent)
        })
    }

    /// `∫ f_act(r s) f_v(ṽ(s)) ds` from `previous_stretch` to `stretch`: the
    /// work of the active stress over the step, per unit peak stress and
    /// activation.
    fn active_work(&self, stretch: f64, previous_stretch: f64, time_step: f64) -> f64 {
        let r = self.fibre.reference_norm_length;
        active_work_over_step(
            &ForceVelocity::DE_GROOTE_2016,
            r * stretch,
            r * previous_stretch,
            time_step * self.max_shortening_velocity,
        ) / r
    }
}

/// `∫ f_act(l) f_v((l − lₙ) / (Δt v_max)) dl` from `previous_length` (`lₙ`)
/// to `length`, both normalised fibre lengths: the work of fully active
/// fibres over a time step in which they go from `lₙ` to `l`, per unit of
/// peak force and of optimal length, on the force–velocity curve `curve`.
/// `reach` is `Δt v_max`, the normalised length the fibres would cover in
/// the step at their maximum shortening velocity.
pub(super) fn active_work_over_step(
    curve: &ForceVelocity,
    length: f64,
    previous_length: f64,
    reach: f64,
) -> f64 {
    let force_velocity = |v: f64| curve.value(v);
    let force_velocity_inverse = |multiplier: f64| curve.inverse(multiplier);
    // Normalised velocity at the end of the step.
    let end = (length - previous_length) / reach;
    let active_at = |velocity: f64| active_force_length(previous_length + reach * velocity).0;
    // No panel may span more than `LENGTH_PANEL` of fibre length, or the
    // active force–length curve is not resolved (a long time step covers a
    // long stretch at almost no velocity).
    if end.abs() <= SLOW_STEP {
        // Over velocity, from rest to the end of the step.
        let panels = panels_for(end * reach, LENGTH_PANEL);
        reach
            * gauss_panels(0.0, end, panels, |velocity| {
                active_at(velocity) * force_velocity(velocity).0
            })
    } else {
        // Over the multiplier m = f_v(ṽ): dṽ = dm / f_v'(ṽ), in panels no
        // wider than `MULTIPLIER_PANEL`. Velocity, and with it fibre length,
        // grows exponentially with the multiplier, so each panel is divided
        // again by twice the number its own stretch of fibre length would
        // need if it were evenly spread.
        let (from, to) = (force_velocity(0.0).0, force_velocity(end).0);
        let coarse = panels_for(to - from, MULTIPLIER_PANEL);
        let width = (to - from) / coarse as f64;
        let mut work = 0.0;
        for panel in 0..coarse {
            let (low, high) = (
                from + width * panel as f64,
                from + width * (panel + 1) as f64,
            );
            let stretch_of_length =
                (force_velocity_inverse(high) - force_velocity_inverse(low)) * reach;
            let fine = panels_for(2.0 * stretch_of_length, LENGTH_PANEL);
            work += gauss_panels(low, high, fine, |multiplier| {
                let velocity = force_velocity_inverse(multiplier);
                active_at(velocity) * multiplier / force_velocity(velocity).1
            });
        }
        reach * work
    }
}

impl FibreLaw for RateMuscleFibre {
    fn response(&self, stretch: f64, activation: f64) -> FibreResponse {
        self.fibre.response(stretch, activation)
    }

    fn response_over_step(
        &self,
        stretch: f64,
        activation: f64,
        previous_stretch: f64,
        time_step: f64,
    ) -> FibreResponse {
        let fibre = &self.fibre;
        let r = fibre.reference_norm_length;
        let length = stretch * r;
        let velocity = self.norm_velocity(stretch, previous_stretch, time_step);
        let (active, active_slope) = active_force_length(length);
        let (passive, passive_slope) = passive_force_length(length, fibre.passive_strain_at_peak);
        let (multiplier, multiplier_slope) = force_velocity(velocity);
        let passive_work = (passive_energy(length, fibre.passive_strain_at_peak)
            - passive_energy(previous_stretch * r, fibre.passive_strain_at_peak))
            / r;
        FibreResponse {
            energy: fibre.peak_stress
                * (activation * self.active_work(stretch, previous_stretch, time_step)
                    + passive_work),
            stress: fibre.peak_stress * (activation * active * multiplier + passive),
            stiffness: fibre.peak_stress
                * r
                * (activation
                    * (active_slope * multiplier
                        + active * multiplier_slope / (time_step * self.max_shortening_velocity))
                    + passive_slope),
        }
    }
}

/// Advances one solid through the time step that `history` describes: moves
/// the free coordinates of `x` to the shape in which the forces at the end
/// of the step balance, fibre stretch rates being taken from the shape the
/// step began with.
///
/// On entry `x` is the first guess (usually the previous shape) with the
/// held coordinates already at their values for the end of the step;
/// `loads` and `activations` are those at the end of the step. Build the
/// history with [`Solid::fibre_history`] from the shape at the start of the
/// step. The forces at the end of the step, held nodes included, are the
/// gradient of [`Solid::assemble_over_step`] with the same history.
pub fn step(
    solid: &Solid,
    history: &FibreHistory,
    x: &mut [Vector3<f64>],
    held: &[Held],
    loads: &[Vector3<f64>],
    activations: &[f64],
    options: &NewtonOptions,
) -> Result<NewtonReport, SolidError> {
    let mut system = System::new();
    system.add_body(solid, activations, Some(history));
    minimise(&system, x, held, loads, options)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn law() -> RateMuscleFibre {
        RateMuscleFibre {
            fibre: MuscleFibre {
                peak_stress: 3.0e5,
                reference_norm_length: 0.9,
                passive_strain_at_peak: 0.6,
                velocity_multiplier: 1.0,
            },
            max_shortening_velocity: 10.0,
        }
    }

    #[test]
    fn step_stress_is_the_derivative_of_the_step_energy_and_stiffness_of_the_stress() {
        // Central differences against the closed forms, for slow and fast
        // steps both ways, time steps from a millisecond to effectively
        // infinite, and fibres from 0.36 to 1.3 of optimal length (the
        // reference is at 0.9): within 1e-6 of the peak stress (energy →
        // stress) and 1e-5 of the stiffness scale.
        let law = law();
        let peak = law.fibre.peak_stress;
        for time_step in [1e-3, 1e-2, 0.3, 1e7] {
            for previous in [0.4, 0.55, 0.8, 1.1, 1.4] {
                for change in [-0.12, -0.02, -1e-4, 3e-5, 0.01, 0.08] {
                    let stretch: f64 = previous + change;
                    let h = 1e-6;
                    let at = |s: f64| law.response_over_step(s, 0.7, previous, time_step);
                    let exact = at(stretch);
                    let numeric = (at(stretch + h).energy - at(stretch - h).energy) / (2.0 * h);
                    assert!(
                        (numeric - exact.stress).abs() < 1e-6 * peak,
                        "Δt {time_step}, from {previous} by {change}: energy slope {numeric}, stress {}",
                        exact.stress
                    );
                    let numeric = (at(stretch + h).stress - at(stretch - h).stress) / (2.0 * h);
                    assert!(
                        (numeric - exact.stiffness).abs() < 1e-5 * exact.stiffness.abs().max(peak),
                        "Δt {time_step}, from {previous} by {change}: stress slope {numeric}, stiffness {}",
                        exact.stiffness
                    );
                }
            }
        }
        // No stretch change, no work.
        assert_eq!(law.response_over_step(1.2, 0.7, 1.2, 0.01).energy, 0.0);
    }

    #[test]
    fn very_long_steps_recover_the_static_law() {
        // As Δt → ∞ the rate vanishes and f_v → 1: stress and stiffness
        // approach those of the fibres held still, within 1e-9 of the peak
        // stress at Δt = 10⁹ s, and energy differences approach the static
        // ones.
        let law = law();
        let peak = law.fibre.peak_stress;
        for (previous, stretch) in [(0.8, 0.95), (1.2, 1.1), (1.4, 1.45)] {
            let stepped = law.response_over_step(stretch, 0.6, previous, 1e9);
            let held_still = law.response(stretch, 0.6);
            assert!((stepped.stress - held_still.stress).abs() < 1e-9 * peak);
            assert!((stepped.stiffness - held_still.stiffness).abs() < 1e-9 * peak);
            let static_work = held_still.energy - law.response(previous, 0.6).energy;
            assert!((stepped.energy - static_work).abs() < 1e-7 * peak);
        }
    }

    #[test]
    fn the_stress_is_that_of_the_one_dimensional_model() {
        // σ / σ₀ = a f_act(l̃) f_v(ṽ) + f_pas(l̃), with ṽ the backward
        // difference of l̃ over v_max: exact identity (1e-12).
        let law = law();
        let (stretch, previous, time_step, activation) = (1.05, 1.08, 0.004, 0.8);
        let velocity = law.norm_velocity(stretch, previous, time_step);
        assert!((velocity - 0.9 * (-0.03) / (0.004 * 10.0)).abs() < 1e-12);
        let expected =
            activation * active_force_length(0.9 * stretch).0 * force_velocity(velocity).0
                + passive_force_length(0.9 * stretch, 0.6).0;
        let found = law.response_over_step(stretch, activation, previous, time_step);
        assert!((found.stress / law.fibre.peak_stress - expected).abs() < 1e-12);
    }

    #[test]
    fn the_critical_step_is_where_the_tangent_changes_sign() {
        let law = law();
        // Rising side: no limit.
        assert_eq!(law.critical_time_step(0.9, 0.0, 1.0), None);
        // Falling side (normalised length 1.3), fully active, at rest: the
        // tangent is positive just below the critical step and negative
        // just above it.
        let stretch = 1.3 / 0.9;
        let Some(limit) = law.critical_time_step(stretch, 0.0, 1.0) else {
            panic!("no limit on the falling side");
        };
        assert!(limit > 0.05 && limit < 1.0, "limit {limit} s");
        let tangent = |time_step: f64| {
            law.response_over_step(stretch, 1.0, stretch, time_step)
                .stiffness
        };
        assert!(tangent(0.99 * limit) > 0.0 && tangent(1.01 * limit) < 0.0);
        // Inversely proportional to the maximum shortening velocity.
        let faster = RateMuscleFibre {
            max_shortening_velocity: 20.0,
            ..law
        };
        let Some(halved) = faster.critical_time_step(stretch, 0.0, 1.0) else {
            panic!("no limit on the falling side");
        };
        assert!((halved / limit - 0.5).abs() < 1e-12);
    }
}
