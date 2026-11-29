//! Quantities derived from the model's curves, and Hill's hyperbola for comparison.

use super::curves::{force_velocity, tendon_force};

/// Mechanical power of a fully active fibre at optimal length moving at
/// normalised velocity `v` (negative when shortening), in units of maximum
/// isometric force × maximum shortening velocity.
///
/// Positive while the fibre shortens and does work on its load; negative while
/// it is being stretched and the load does work on it.
pub fn shortening_power(v: f64) -> f64 {
    -v * force_velocity(v).0
}

/// The point of greatest power on the model's force–velocity curve:
/// `(normalised velocity, force multiplier, normalised power)`.
///
/// Power `−v·f(v)` peaks where `f(v) + v·f′(v) = 0`; that expression is
/// negative at `v = −1` and positive at `v = 0`, so bisection finds the root.
pub fn peak_shortening_power() -> (f64, f64, f64) {
    let slope_of_power = |v: f64| {
        let (value, slope) = force_velocity(v);
        value + v * slope
    };
    let (mut low, mut high) = (-1.0, 0.0);
    for _ in 0..200 {
        let middle = 0.5 * (low + high);
        if slope_of_power(middle) < 0.0 {
            low = middle;
        } else {
            high = middle;
        }
        if high - low <= 1e-15 {
            break;
        }
    }
    let v = 0.5 * (low + high);
    (v, force_velocity(v).0, shortening_power(v))
}

/// Hill's force–velocity hyperbola (Hill 1938, equation 2) in the model's
/// normalisation: force as a fraction of the isometric force at normalised
/// velocity `v` (negative when shortening).
///
/// Hill wrote `(P + a)(v + b) = (P₀ + a) b`. Dividing forces by `P₀` and speeds
/// by the unloaded shortening speed `b P₀ / a` leaves one constant,
/// `curvature = a/P₀`. The value is 1 at rest and 0 at `v = −1`. For
/// lengthening the expression grows without bound as `v` approaches
/// `curvature`; Hill did not verify it there.
pub fn hill_force_velocity(v: f64, curvature: f64) -> f64 {
    curvature * (1.0 + v) / (curvature - v)
}

/// The load, as a fraction of the isometric force, at which Hill's hyperbola
/// delivers the greatest power: `P/a = √(1 + P₀/a) − 1` (Hill 1938, p. 189).
pub fn hill_peak_power_load(curvature: f64) -> f64 {
    curvature * ((1.0 + 1.0 / curvature).sqrt() - 1.0)
}

/// Elastic energy stored in a tendon stretched from slack length to normalised
/// length `l`, in units of maximum isometric force × tendon slack length.
///
/// This is the area under the tendon force curve between 1 and `l`, found
/// with Simpson's rule; the curve is a smooth exponential, and 2048 intervals
/// keep the error below 1e-12 up to 8 % strain. `strain_at_one` is the tendon
/// strain at which the force equals the maximum isometric force.
pub fn tendon_energy(l: f64, strain_at_one: f64) -> f64 {
    const INTERVALS: u32 = 2048;
    let step = (l - 1.0) / f64::from(INTERVALS);
    let force = |index: u32| tendon_force(1.0 + step * f64::from(index), strain_at_one).0;
    let mut sum = force(0) + force(INTERVALS);
    for index in 1..INTERVALS {
        sum += force(index) * if index % 2 == 1 { 4.0 } else { 2.0 };
    }
    sum * step / 3.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn power_peaks_where_a_coarse_scan_says_it_does() {
        let (v, multiplier, power) = peak_shortening_power();
        assert!((power + v * multiplier).abs() < 1e-15);
        let mut best = (0.0, 0.0);
        for step in 0..=100_000 {
            let candidate = -f64::from(step) / 100_000.0;
            if shortening_power(candidate) > best.1 {
                best = (candidate, shortening_power(candidate));
            }
        }
        assert!(
            (v - best.0).abs() < 2e-5,
            "peak at {v}, scan found {}",
            best.0
        );
        assert!((power - best.1).abs() < 1e-9);
        // Power is zero with no movement and with no load.
        assert_eq!(shortening_power(0.0), 0.0);
        assert!(shortening_power(-1.0).abs() < 1e-12);
    }

    #[test]
    fn hill_hyperbola_passes_through_the_points_hill_states() {
        // Isometric at rest, zero force at the unloaded speed.
        assert!((hill_force_velocity(0.0, 0.25) - 1.0).abs() < 1e-15);
        assert!(hill_force_velocity(-1.0, 0.25).abs() < 1e-15);
        // Hill 1938, p. 162: lengthening at b/6 should give P = 1.25 P0 when
        // a/P0 = 0.25. In normalised speed, b = curvature.
        assert!((hill_force_velocity(0.25 / 6.0, 0.25) - 1.25).abs() < 1e-12);
        // The same curve written as Hill's equation (2).
        for (v, k) in [(-0.7, 0.2), (-0.3, 0.25), (-0.05, 0.35)] {
            let p = hill_force_velocity(v, k);
            assert!(((p + k) * (-v + k) - (1.0 + k) * k).abs() < 1e-14);
        }
    }

    #[test]
    fn hill_peak_power_load_matches_hills_printed_table() {
        // Hill 1938, p. 189: optimum P/P0 for a/P0 = 0.15 … 0.35, printed to two decimals.
        let printed = [
            (0.15, 0.27),
            (0.20, 0.29),
            (0.25, 0.31),
            (0.30, 0.32),
            (0.35, 0.34),
        ];
        for (curvature, load) in printed {
            assert!(
                (hill_peak_power_load(curvature) - load).abs() < 0.006,
                "a/P0 = {curvature}: {} against {load}",
                hill_peak_power_load(curvature)
            );
            // And it is where the product of load and speed is greatest.
            let power = |p: f64| p * curvature * (1.0 - p) / (curvature + p);
            let best = hill_peak_power_load(curvature);
            assert!(power(best) > power(best - 1e-4) && power(best) > power(best + 1e-4));
        }
    }

    #[test]
    fn tendon_energy_equals_the_integral_of_the_exponential() {
        // With c1 = c3 = 0.2 and c2 = 1 the curve is 0.2 (e^{k(l−1)} − 1), whose
        // integral from 1 to l is 0.2 [(e^{k(l−1)} − 1)/k − (l − 1)].
        let strain_at_one = 0.049;
        let k = 6.0_f64.ln() / strain_at_one;
        for l in [1.0, 1.01, 1.03, 1.049, 1.08] {
            let exact = 0.2 * (((k * (l - 1.0)).exp() - 1.0) / k - (l - 1.0));
            assert!(
                (tendon_energy(l, strain_at_one) - exact).abs() < 1e-12,
                "at {l}"
            );
        }
        // A stiffer tendon stores less energy at the same force.
        let soft = tendon_energy(1.049, 0.049);
        let stiff = tendon_energy(1.02, 0.02);
        assert!(stiff < soft);
    }
}
