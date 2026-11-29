//! One muscle–tendon unit: fibres at a pennation angle in series with a tendon.
//!
//! Geometry follows the constant-width pennation model: the fibres keep a
//! fixed perpendicular width `w = l₀ sin α₀`, so the fibre length is
//! `l_M = √((l_MT − l_T)² + w²)` and `cos α = (l_MT − l_T)/l_M`.

use super::curves::{
    active_force_length, tendon_force, tendon_length, ForceVelocity, PassiveForceLength,
};

/// Largest normalised tendon force searched when solving for equilibrium.
const MAX_NORM_TENDON_FORCE: f64 = 5.0;

/// Parameters of one muscle–tendon unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MuscleParameters {
    /// Maximum isometric fibre force, in newtons.
    pub max_isometric_force: f64,
    /// Fibre length at which active force peaks, in metres.
    pub optimal_fiber_length: f64,
    /// Tendon length at which it starts to carry force, in metres.
    pub tendon_slack_length: f64,
    /// Pennation angle when the fibres are at optimal length, in radians.
    pub pennation_at_optimal: f64,
    /// Maximum shortening velocity, in optimal fibre lengths per second.
    pub max_contraction_velocity: f64,
    /// The fibres' passive force–length curve: its shape and the fibre
    /// strain at which passive force equals the maximum isometric force.
    pub passive_force_length: PassiveForceLength,
    /// Tendon strain at which tendon force equals the maximum isometric force.
    pub tendon_strain_at_one_norm_force: f64,
    /// The force–velocity curve.
    pub force_velocity: ForceVelocity,
}

impl MuscleParameters {
    /// Parameters with the model's default shape constants: maximum shortening
    /// velocity 10 optimal lengths per second, the published passive curve
    /// (shape 4, strain 0.6 at one normalised force), tendon strain 0.049 at
    /// one normalised force, and the published force–velocity curve (OpenSim
    /// 4.6 defaults).
    pub fn new(
        max_isometric_force: f64,
        optimal_fiber_length: f64,
        tendon_slack_length: f64,
        pennation_at_optimal: f64,
    ) -> Self {
        Self {
            max_isometric_force,
            optimal_fiber_length,
            tendon_slack_length,
            pennation_at_optimal,
            max_contraction_velocity: 10.0,
            passive_force_length: PassiveForceLength::DE_GROOTE_2016,
            tendon_strain_at_one_norm_force: 0.049,
            force_velocity: ForceVelocity::DE_GROOTE_2016,
        }
    }

    fn fiber_width(&self) -> f64 {
        self.optimal_fiber_length * self.pennation_at_optimal.sin()
    }

    fn check(&self) -> Result<(), MuscleError> {
        let positive = [
            self.max_isometric_force,
            self.optimal_fiber_length,
            self.tendon_slack_length,
            self.max_contraction_velocity,
            self.passive_force_length.shape,
            self.passive_force_length.strain_at_one,
            self.tendon_strain_at_one_norm_force,
        ];
        let angle_ok = (0.0..std::f64::consts::FRAC_PI_2).contains(&self.pennation_at_optimal);
        if positive
            .iter()
            .all(|value| value.is_finite() && *value > 0.0)
            && angle_ok
        {
            Ok(())
        } else {
            Err(MuscleError::InvalidParameters)
        }
    }
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum MuscleError {
    #[error(
        "muscle parameters must be finite and positive, with pennation between 0 and 90 degrees"
    )]
    InvalidParameters,
    #[error("activation and length inputs must be finite, with activation between 0 and 1")]
    InvalidInput,
    #[error(
        "the muscle–tendon length {length} m is too short for the tendon ({tendon} m) to fit beside the fibres"
    )]
    TooShort { length: f64, tendon: f64 },
    #[error(
        "no equilibrium exists with a tendon force below five times the maximum isometric force"
    )]
    NoEquilibrium,
}

/// State and forces of a muscle–tendon unit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MuscleState {
    /// Fibre length, in metres.
    pub fiber_length: f64,
    /// Fibre length divided by optimal fibre length.
    pub norm_fiber_length: f64,
    /// Fibre lengthening velocity, in metres per second (negative when shortening).
    pub fiber_velocity: f64,
    /// Pennation angle, in radians.
    pub pennation_angle: f64,
    /// Tendon length, in metres.
    pub tendon_length: f64,
    /// Tendon strain relative to slack length.
    pub tendon_strain: f64,
    /// Force along the tendon, in newtons: what the unit applies to the bones.
    pub tendon_force: f64,
    /// Active fibre force along the fibre, in newtons.
    pub active_fiber_force: f64,
    /// Passive fibre force along the fibre, in newtons.
    pub passive_fiber_force: f64,
}

/// Fibre geometry for a given tendon length.
struct Geometry {
    fiber_length: f64,
    cos_pennation: f64,
}

impl MuscleParameters {
    fn geometry(&self, mt_length: f64, tendon: f64) -> Result<Geometry, MuscleError> {
        let along_tendon = mt_length - tendon;
        if along_tendon.is_nan() || along_tendon <= 0.0 {
            return Err(MuscleError::TooShort {
                length: mt_length,
                tendon,
            });
        }
        let fiber_length = along_tendon.hypot(self.fiber_width());
        Ok(Geometry {
            fiber_length,
            cos_pennation: along_tendon / fiber_length,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn state(
        &self,
        geometry: &Geometry,
        tendon: f64,
        activation: f64,
        fiber_velocity: f64,
        tendon_force: Option<f64>,
    ) -> MuscleState {
        let norm_length = geometry.fiber_length / self.optimal_fiber_length;
        let norm_velocity =
            fiber_velocity / (self.max_contraction_velocity * self.optimal_fiber_length);
        let active = self.max_isometric_force
            * activation
            * active_force_length(norm_length).0
            * self.force_velocity.value(norm_velocity).0;
        let passive = self.max_isometric_force * self.passive_force_length.value(norm_length).0;
        MuscleState {
            fiber_length: geometry.fiber_length,
            norm_fiber_length: norm_length,
            fiber_velocity,
            pennation_angle: geometry.cos_pennation.acos(),
            tendon_length: tendon,
            tendon_strain: tendon / self.tendon_slack_length - 1.0,
            tendon_force: tendon_force.unwrap_or((active + passive) * geometry.cos_pennation),
            active_fiber_force: active,
            passive_fiber_force: passive,
        }
    }

    fn check_inputs(&self, values: &[f64], activation: f64) -> Result<(), MuscleError> {
        self.check()?;
        if values.iter().all(|v| v.is_finite()) && (0.0..=1.0).contains(&activation) {
            Ok(())
        } else {
            Err(MuscleError::InvalidInput)
        }
    }

    /// Forces with a tendon that does not stretch: the tendon stays at slack
    /// length and the fibres take up all of the length change.
    pub fn rigid_tendon(
        &self,
        mt_length: f64,
        mt_velocity: f64,
        activation: f64,
    ) -> Result<MuscleState, MuscleError> {
        self.check_inputs(&[mt_length, mt_velocity], activation)?;
        let geometry = self.geometry(mt_length, self.tendon_slack_length)?;
        let fiber_velocity = mt_velocity * geometry.cos_pennation;
        Ok(self.state(
            &geometry,
            self.tendon_slack_length,
            activation,
            fiber_velocity,
            None,
        ))
    }

    /// Forces with the tendon held at `tendon_length`: the fibres take up all
    /// of the length change, as with [`MuscleParameters::rigid_tendon`],
    /// which is this with the tendon at slack length.
    pub fn held_tendon(
        &self,
        mt_length: f64,
        mt_velocity: f64,
        tendon_length: f64,
        activation: f64,
    ) -> Result<MuscleState, MuscleError> {
        self.check_inputs(&[mt_length, mt_velocity, tendon_length], activation)?;
        let geometry = self.geometry(mt_length, tendon_length)?;
        let fiber_velocity = mt_velocity * geometry.cos_pennation;
        Ok(self.state(&geometry, tendon_length, activation, fiber_velocity, None))
    }

    /// The length of the tendon when it carries `norm_tendon_force`
    /// (normalised by the maximum isometric force), in metres.
    pub fn tendon_length_at(&self, norm_tendon_force: f64) -> f64 {
        self.tendon_slack_length
            * tendon_length(norm_tendon_force, self.tendon_strain_at_one_norm_force)
    }

    /// Fibre force along the tendon minus tendon force, both normalised, when
    /// the tendon carries `norm_tendon_force` and its length is not changing.
    fn equilibrium_residual(
        &self,
        mt_length: f64,
        mt_velocity: f64,
        activation: f64,
        norm_tendon_force: f64,
    ) -> Result<f64, MuscleError> {
        let tendon = self.tendon_slack_length
            * tendon_length(norm_tendon_force, self.tendon_strain_at_one_norm_force);
        let geometry = self.geometry(mt_length, tendon)?;
        let state = self.state(
            &geometry,
            tendon,
            activation,
            mt_velocity * geometry.cos_pennation,
            None,
        );
        Ok(norm_tendon_force - state.tendon_force / self.max_isometric_force)
    }

    /// The state in which fibre and tendon forces balance with the tendon
    /// length steady, found by bisection on the tendon force.
    pub fn equilibrium(
        &self,
        mt_length: f64,
        mt_velocity: f64,
        activation: f64,
    ) -> Result<MuscleState, MuscleError> {
        self.check_inputs(&[mt_length, mt_velocity], activation)?;
        // A longer tendon leaves less room for the fibres. The largest tendon
        // force that still fits bounds the search from above.
        let mut high = MAX_NORM_TENDON_FORCE;
        let longest = (mt_length / self.tendon_slack_length).min(tendon_length(
            MAX_NORM_TENDON_FORCE,
            self.tendon_strain_at_one_norm_force,
        ));
        if longest * self.tendon_slack_length >= mt_length {
            // Shorten the bracket so the fibre keeps a small positive length.
            let limit = (mt_length / self.tendon_slack_length) * (1.0 - 1e-9);
            high = tendon_force(limit, self.tendon_strain_at_one_norm_force)
                .0
                .min(high);
        }
        let mut low = 0.0;
        let at_low = match self.equilibrium_residual(mt_length, mt_velocity, activation, low) {
            Ok(value) => value,
            // Even a slack tendon does not fit: the unit is slack.
            Err(MuscleError::TooShort { .. }) => {
                return Err(MuscleError::TooShort {
                    length: mt_length,
                    tendon: self.tendon_slack_length,
                })
            }
            Err(error) => return Err(error),
        };
        if at_low >= 0.0 {
            // The fibres cannot pull at this length; the tendon is slack.
            let geometry = self.geometry(mt_length, self.tendon_slack_length)?;
            return Ok(self.state(
                &geometry,
                self.tendon_slack_length,
                activation,
                0.0,
                Some(0.0),
            ));
        }
        if self.equilibrium_residual(mt_length, mt_velocity, activation, high)? < 0.0 {
            return Err(MuscleError::NoEquilibrium);
        }
        for _ in 0..200 {
            let middle = 0.5 * (low + high);
            if self.equilibrium_residual(mt_length, mt_velocity, activation, middle)? < 0.0 {
                low = middle;
            } else {
                high = middle;
            }
            if high - low <= 1e-14 {
                break;
            }
        }
        let force = 0.5 * (low + high);
        let tendon =
            self.tendon_slack_length * tendon_length(force, self.tendon_strain_at_one_norm_force);
        let geometry = self.geometry(mt_length, tendon)?;
        Ok(self.state(
            &geometry,
            tendon,
            activation,
            mt_velocity * geometry.cos_pennation,
            Some(force * self.max_isometric_force),
        ))
    }

    /// Rate of change of the normalised tendon force, per second, for a
    /// stretchy tendon carrying `norm_tendon_force`, together with the state.
    ///
    /// The fibre velocity is whatever makes the fibre force along the tendon
    /// equal the tendon force (the model has no mass between fibre and
    /// tendon); what is left of the unit's lengthening stretches the tendon.
    /// Activation must be above zero: with no active force the fibre velocity
    /// is undefined in this formulation.
    pub fn tendon_force_rate(
        &self,
        mt_length: f64,
        mt_velocity: f64,
        activation: f64,
        norm_tendon_force: f64,
    ) -> Result<(f64, MuscleState), MuscleError> {
        self.check_inputs(&[mt_length, mt_velocity, norm_tendon_force], activation)?;
        if activation <= 0.0 {
            return Err(MuscleError::InvalidInput);
        }
        let norm_tendon = tendon_length(norm_tendon_force, self.tendon_strain_at_one_norm_force);
        let tendon = self.tendon_slack_length * norm_tendon;
        let geometry = self.geometry(mt_length, tendon)?;
        let norm_length = geometry.fiber_length / self.optimal_fiber_length;
        let passive = self.passive_force_length.value(norm_length).0;
        let multiplier = (norm_tendon_force / geometry.cos_pennation - passive)
            / (activation * active_force_length(norm_length).0);
        let fiber_velocity = self.force_velocity.inverse(multiplier)
            * self.max_contraction_velocity
            * self.optimal_fiber_length;
        let tendon_velocity = mt_velocity - fiber_velocity / geometry.cos_pennation;
        let stiffness = tendon_force(norm_tendon, self.tendon_strain_at_one_norm_force).1;
        let rate = tendon_velocity / self.tendon_slack_length * stiffness;
        let state = self.state(
            &geometry,
            tendon,
            activation,
            fiber_velocity,
            Some(norm_tendon_force * self.max_isometric_force),
        );
        Ok((rate, state))
    }
}

impl MuscleParameters {
    /// The fibres when the tendon is held at `tendon_length` and nothing is
    /// moving: the fibre length and pennation that tendon length leaves room
    /// for, and the fibre forces there.
    ///
    /// `tendon_force` in the result is the fibre force along the tendon. It
    /// equals the force the tendon itself carries at that length only at
    /// equilibrium, which is what [`MuscleParameters::equilibrium`] searches for.
    pub fn fibers_at_tendon_length(
        &self,
        mt_length: f64,
        tendon_length: f64,
        activation: f64,
    ) -> Result<MuscleState, MuscleError> {
        self.check_inputs(&[mt_length, tendon_length], activation)?;
        let geometry = self.geometry(mt_length, tendon_length)?;
        Ok(self.state(&geometry, tendon_length, activation, 0.0, None))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tendon_held_at_its_balanced_length_gives_the_balanced_force() -> Result<(), MuscleError> {
        let muscle = MuscleParameters::new(800.0, 0.1, 0.2, 0.15);
        let (length, activation) = (0.305, 0.6);
        // Held at slack length, the tendon is the rigid one.
        assert_eq!(
            muscle.held_tendon(length, -0.05, 0.2, activation)?,
            muscle.rigid_tendon(length, -0.05, activation)?
        );
        // Held at the length the balanced force stretches it to, it gives
        // that force.
        let balanced = muscle.equilibrium(length, 0.0, activation)?;
        let tendon = muscle.tendon_length_at(balanced.tendon_force / 800.0);
        assert!((tendon - balanced.tendon_length).abs() < 1e-12);
        let held = muscle.held_tendon(length, 0.0, tendon, activation)?;
        assert!((held.tendon_force - balanced.tendon_force).abs() < 1e-8);
        Ok(())
    }

    #[test]
    fn fibre_and_tendon_forces_agree_only_at_the_equilibrium_tendon_length(
    ) -> Result<(), MuscleError> {
        let muscle = MuscleParameters::new(800.0, 0.1, 0.2, 0.15);
        let (length, activation) = (0.305, 0.6);
        let balanced = muscle.equilibrium(length, 0.0, activation)?;
        let tendon_pull = |tendon: f64| {
            800.0 * tendon_force(tendon / 0.2, muscle.tendon_strain_at_one_norm_force).0
        };
        let at_balance =
            muscle.fibers_at_tendon_length(length, balanced.tendon_length, activation)?;
        assert!((at_balance.tendon_force - balanced.tendon_force).abs() < 1e-8);
        assert!((at_balance.fiber_length - balanced.fiber_length).abs() < 1e-12);
        // A shorter tendon carries less force than the fibres offer, a longer one more.
        let shorter = balanced.tendon_length - 0.002;
        let longer = balanced.tendon_length + 0.002;
        assert!(
            muscle
                .fibers_at_tendon_length(length, shorter, activation)?
                .tendon_force
                > tendon_pull(shorter)
        );
        assert!(
            muscle
                .fibers_at_tendon_length(length, longer, activation)?
                .tendon_force
                < tendon_pull(longer)
        );
        // A tendon as long as the whole unit leaves no room for fibres.
        assert!(matches!(
            muscle.fibers_at_tendon_length(length, length, activation),
            Err(MuscleError::TooShort { .. })
        ));
        Ok(())
    }
}
