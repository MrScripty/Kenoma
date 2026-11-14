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

#[cfg(test)]
mod tests {
    use super::*;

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
