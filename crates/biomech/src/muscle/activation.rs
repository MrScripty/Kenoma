//! Activation dynamics: how quickly a muscle's active state follows its neural drive.

/// Rate of change of activation `a` (0–1) under excitation `e` (0–1), per second.
///
/// Activation rises with time constant `activation_time` and falls with
/// `deactivation_time`, both scaled by the current activation, and a tanh
/// blends the two branches with sharpness `smoothing` (De Groote et al. 2016,
/// equations 1–2). The published model uses `smoothing = 0.1`, which blends the
/// branches almost equally; OpenSim's documentation recommends 10, which
/// separates them cleanly.
pub fn activation_rate(
    a: f64,
    e: f64,
    activation_time: f64,
    deactivation_time: f64,
    smoothing: f64,
) -> f64 {
    let scale = 0.5 + 1.5 * a;
    let blend = 0.5 * (smoothing * (e - a)).tanh();
    ((blend + 0.5) / (activation_time * scale) + (0.5 - blend) * scale / deactivation_time)
        * (e - a)
}

/// Post-activation potentiation: a muscle that has just made a maximal
/// effort answers a brief stimulus with more force than a rested one, while
/// its force at full activation is unchanged (the evoked twitch grows; the
/// maximal force does not).
///
/// It is modelled as a gain on the active state that is capped at full
/// activation: the fibres produce force as if their activation were
/// `factor × a`, up to 1. Below `1 / factor` the active force of a fibre at a
/// given length and speed is exactly `factor` times the rested one.
///
/// The model does not track the history of contraction that potentiation
/// comes from, so nothing applies it by default ([`Potentiation::NONE`]);
/// a test of an evoked twitch measured just after a maximal effort applies
/// [`Potentiation::AFTER_MAXIMAL_EFFORT`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Potentiation {
    /// Ratio of the potentiated to the rested twitch force, at least 1.
    pub factor: f64,
}

impl Potentiation {
    /// No potentiation: the active state is the activation.
    pub const NONE: Self = Self { factor: 1.0 };

    /// After a maximal voluntary effort of the elbow flexors: single twitches
    /// evoked over the biceps belly grew from 22.1 to 34.9 N, 0.103 to 0.163
    /// of the maximal voluntary force, a factor of 1.58 (`kohn2018`, 11 young
    /// men, forearm supinated).
    pub const AFTER_MAXIMAL_EFFORT: Self = Self { factor: 1.58 };

    /// The active state the fibres produce force with at activation `a`
    /// (0–1).
    #[must_use]
    pub fn active_state(self, a: f64) -> f64 {
        (self.factor * a).min(1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn potentiation_scales_a_low_active_state_and_leaves_full_activation() {
        let after = Potentiation::AFTER_MAXIMAL_EFFORT;
        assert!((after.active_state(0.2) - 0.316).abs() < 1e-12);
        assert_eq!(after.active_state(1.0), 1.0);
        assert_eq!(after.active_state(0.7), 1.0);
        assert_eq!(Potentiation::NONE.active_state(0.37), 0.37);
    }

    #[test]
    fn activation_does_not_change_when_it_equals_excitation() {
        assert_eq!(activation_rate(0.4, 0.4, 0.015, 0.06, 0.1), 0.0);
    }

    #[test]
    fn sharp_blend_recovers_the_separate_rise_and_fall_rates() {
        // Rising: da/dt → (e − a)/(τ_act (0.5 + 1.5 a)); falling: (e − a)(0.5 + 1.5 a)/τ_deact.
        let rise = activation_rate(0.5, 1.0, 0.015, 0.06, 1e6);
        assert!((rise - 0.5 / (0.015 * 1.25)).abs() < 1e-9);
        let fall = activation_rate(0.5, 0.0, 0.015, 0.06, 1e6);
        assert!((fall + 0.5 * 1.25 / 0.06).abs() < 1e-9);
    }
}
