//! The four dimensionless curves of the muscle–tendon model.

/// Coefficients of the three Gaussian-like terms of the active force–length
/// curve, `(b1, b2, b3, b4)` for each term (OpenSim 4.6
/// `DeGrooteFregly2016Muscle.h`, lines 950–961).
const ACTIVE: [[f64; 4]; 3] = [
    [
        0.8150671134243542,
        1.055033428970575,
        0.162384573599574,
        0.063303448465465,
    ],
    [
        0.433004984392647,
        0.716775413397760,
        -0.029947116970696,
        0.200356847296188,
    ],
    [0.1, 1.0, 0.353553390593274, 0.0],
];
/// Exponential shape factor of the published passive force–length curve
/// ([`PassiveForceLength::DE_GROOTE_2016`]).
const PASSIVE_SHAPE: f64 = 4.0;
/// Normalised fibre length at which the passive curve is zero.
const MIN_NORM_FIBER_LENGTH: f64 = 0.2;
/// Tendon curve constants `c1`, `c2`, `c3`.
const TENDON: [f64; 3] = [0.200, 1.0, 0.200];
/// Force–velocity constants `d1`…`d4`.
const VELOCITY: [f64; 4] = [-0.3211346127989808, -8.149, -0.374, 0.8825327733249912];

/// Active force–length multiplier and its slope at normalised fibre length `l`.
///
/// The multiplier is 1 at the optimal length (`l = 1`) and falls towards 0 on
/// both sides.
pub fn active_force_length(l: f64) -> (f64, f64) {
    let (mut value, mut slope) = (0.0, 0.0);
    for [b1, b2, b3, b4] in ACTIVE {
        let width = b3 + b4 * l;
        let u = (l - b2) / width;
        let term = b1 * (-0.5 * u * u).exp();
        // Where a term's width passes through zero the term and its slope
        // both tend to zero, but the slope's factors are 0 × ∞ there.
        if term == 0.0 || !term.is_finite() {
            continue;
        }
        let du = (width - (l - b2) * b4) / (width * width);
        value += term;
        slope -= term * u * du;
    }
    (value, slope)
}

/// Passive force–length multiplier and its slope at normalised fibre length
/// `l`, on the published curve's shape (4) with the fibre strain
/// `strain_at_one` at which the passive force equals the maximum isometric
/// force (0.6 for the published curve). See [`PassiveForceLength`] for a
/// curve of the same form with its own shape.
pub fn passive_force_length(l: f64, strain_at_one: f64) -> (f64, f64) {
    PassiveForceLength {
        shape: PASSIVE_SHAPE,
        strain_at_one,
    }
    .value(l)
}

/// A passive force–length curve of the published form
/// `f(l) = (exp(k (l − 1)/e0) − exp(k (0.2 − 1)/e0)) / (exp(k) − exp(k (0.2 − 1)/e0))`,
/// given by its shape `k` and its strain at peak force `e0`.
///
/// The curve is zero at normalised fibre length 0.2 and equals 1 at
/// `1 + e0`; its rate is `k/e0` per unit of normalised length. The
/// published constants ([`PassiveForceLength::DE_GROOTE_2016`], k 4, e0 0.6)
/// are the default and those of the stage-2 comparisons with OpenSim; a
/// model may carry its own, as the arm's line muscles do (passive round M1:
/// `persad2021`'s gracilis, k 9.86, e0 0.50, derived).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PassiveForceLength {
    /// The exponential shape factor `k`.
    pub shape: f64,
    /// The fibre strain `e0` at which the passive force equals the maximum
    /// isometric force.
    pub strain_at_one: f64,
}

impl Default for PassiveForceLength {
    fn default() -> Self {
        Self::DE_GROOTE_2016
    }
}

impl PassiveForceLength {
    /// OpenSim 4.6 `DeGrooteFregly2016Muscle`'s defaults.
    pub const DE_GROOTE_2016: Self = Self {
        shape: PASSIVE_SHAPE,
        strain_at_one: 0.6,
    };

    /// The rate `k/e0`, the offset that makes the curve zero at 0.2, and the
    /// denominator that makes it one at `1 + e0`.
    fn constants(&self) -> (f64, f64, f64) {
        let rate = self.shape / self.strain_at_one;
        let offset = (rate * (MIN_NORM_FIBER_LENGTH - 1.0)).exp();
        (rate, offset, self.shape.exp() - offset)
    }

    /// The multiplier and its slope at normalised fibre length `l`.
    pub fn value(&self, l: f64) -> (f64, f64) {
        let (rate, offset, denominator) = self.constants();
        let exponential = (rate * (l - 1.0)).exp();
        (
            (exponential - offset) / denominator,
            rate * exponential / denominator,
        )
    }

    /// Area under the curve from its zero (normalised length 0.2) to `l`:
    /// the passive elastic energy of the fibres divided by maximum isometric
    /// force × optimal fibre length.
    pub fn energy(&self, l: f64) -> f64 {
        let (rate, offset, denominator) = self.constants();
        (((rate * (l - 1.0)).exp() - offset) / rate - offset * (l - MIN_NORM_FIBER_LENGTH))
            / denominator
    }

    /// Whether both constants are finite and positive.
    pub fn is_valid(&self) -> bool {
        [self.shape, self.strain_at_one]
            .iter()
            .all(|value| value.is_finite() && *value > 0.0)
    }
}

/// Force–velocity multiplier and its slope at normalised fibre velocity `v`
/// (negative when shortening), on the published curve
/// ([`ForceVelocity::DE_GROOTE_2016`]). The multiplier is 0 at `v = −1`, 1 at
/// rest and about 1.79 at `v = +1`.
pub fn force_velocity(v: f64) -> (f64, f64) {
    ForceVelocity::DE_GROOTE_2016.value(v)
}

/// The normalised fibre velocity at which the published force–velocity
/// multiplier equals `multiplier`.
pub fn force_velocity_inverse(multiplier: f64) -> f64 {
    ForceVelocity::DE_GROOTE_2016.inverse(multiplier)
}

/// A force–velocity curve of the published form,
/// `f(v) = d1 asinh(d2 v + d3) + d4`, given by its four constants.
///
/// The published constants ([`ForceVelocity::DE_GROOTE_2016`]) are those of
/// the muscle model that the stage-2 tests compare with OpenSim, and the
/// default. A model may carry other constants of the same form as its own
/// parameters, for example a curve refitted to a measured Hill curvature
/// ([`ForceVelocity::fitted_to_hill`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ForceVelocity {
    /// `d1`…`d4`.
    pub constants: [f64; 4],
}

impl Default for ForceVelocity {
    fn default() -> Self {
        Self::DE_GROOTE_2016
    }
}

/// Why a force–velocity curve cannot be fitted.
#[derive(Clone, Copy, Debug, thiserror::Error, PartialEq)]
pub enum ForceVelocityError {
    #[error("the Hill curvature must be positive and finite")]
    Curvature,
    #[error("the multiplier at v = +1 must lie between 1 and 2")]
    Lengthening,
    #[error("no curve of the published form takes the stated value at v = +1")]
    NoCurve,
}

impl ForceVelocity {
    /// OpenSim 4.6 `DeGrooteFregly2016Muscle`.
    pub const DE_GROOTE_2016: Self = Self {
        constants: VELOCITY,
    };

    /// The multiplier and its slope at normalised fibre velocity `v`.
    pub fn value(&self, v: f64) -> (f64, f64) {
        let [d1, d2, d3, d4] = self.constants;
        let w = d2 * v + d3;
        (d1 * w.asinh() + d4, d1 * d2 / (w * w + 1.0).sqrt())
    }

    /// The normalised fibre velocity at which the multiplier equals `multiplier`.
    pub fn inverse(&self, multiplier: f64) -> f64 {
        let [d1, d2, d3, d4] = self.constants;
        (((multiplier - d4) / d1).sinh() - d3) / d2
    }

    /// The curve of the published form that is 0 at `v = −1`, 1 at rest and
    /// `lengthening_at_one` at `v = +1`, with `d2` chosen so that over the
    /// shortening side it comes closest, in the least-squares sense on 101
    /// evenly spaced velocities from −1 to 0, to Hill's hyperbola of
    /// curvature `a/F₀` ([`super::derived::hill_force_velocity`]).
    ///
    /// For each `d2` the three conditions fix `d1`, `d3` and `d4` (`d3` by
    /// bisection in [−5, 5], over which the multiplier at `v = +1` rises
    /// with `d3`); `ln(−d2)` is found by golden-section search in
    /// [ln 2, ln 200].
    pub fn fitted_to_hill(
        curvature: f64,
        lengthening_at_one: f64,
    ) -> Result<Self, ForceVelocityError> {
        if !(curvature.is_finite() && curvature > 0.0) {
            return Err(ForceVelocityError::Curvature);
        }
        if !(lengthening_at_one > 1.0 && lengthening_at_one < 2.0) {
            return Err(ForceVelocityError::Lengthening);
        }
        // With d2 and d3 given, f(−1) = 0 and f(0) = 1 fix d1 and d4.
        let curve = |d2: f64, d3: f64| {
            let d1 = 1.0 / (d3.asinh() - (d3 - d2).asinh());
            Self {
                constants: [d1, d2, d3, 1.0 - d1 * d3.asinh()],
            }
        };
        let at_one = |d2: f64, d3: f64| curve(d2, d3).value(1.0).0 - lengthening_at_one;
        let with_d2 = |d2: f64| -> Option<Self> {
            let (mut low, mut high) = (-5.0, 5.0);
            let mut at_low = at_one(d2, low);
            if at_low * at_one(d2, high) > 0.0 {
                return None;
            }
            for _ in 0..200 {
                let middle = 0.5 * (low + high);
                let at_middle = at_one(d2, middle);
                if at_low * at_middle <= 0.0 {
                    high = middle;
                } else {
                    (low, at_low) = (middle, at_middle);
                }
            }
            Some(curve(d2, 0.5 * (low + high)))
        };
        let misfit = |log_d2: f64| -> f64 {
            with_d2(-log_d2.exp()).map_or(f64::INFINITY, |fitted| {
                (0..=100)
                    .map(|step| {
                        let v = -f64::from(step) / 100.0;
                        let hill = curvature * (1.0 + v) / (curvature - v);
                        (fitted.value(v).0 - hill).powi(2)
                    })
                    .sum()
            })
        };
        let golden = (5.0_f64.sqrt() - 1.0) / 2.0;
        let (mut low, mut high) = (2.0_f64.ln(), 200.0_f64.ln());
        let (mut left, mut right) = (high - golden * (high - low), low + golden * (high - low));
        let (mut at_left, mut at_right) = (misfit(left), misfit(right));
        for _ in 0..100 {
            if at_left < at_right {
                (high, right, at_right) = (right, left, at_left);
                left = high - golden * (high - low);
                at_left = misfit(left);
            } else {
                (low, left, at_left) = (left, right, at_right);
                right = low + golden * (high - low);
                at_right = misfit(right);
            }
        }
        with_d2(-(0.5 * (low + high)).exp()).ok_or(ForceVelocityError::NoCurve)
    }
}

fn tendon_stiffness(strain_at_one: f64) -> f64 {
    let [c1, c2, c3] = TENDON;
    ((1.0 + c3) / c1).ln() / (1.0 + strain_at_one - c2)
}

/// Normalised tendon force and its slope at normalised tendon length `l`.
/// `strain_at_one` is the tendon strain at which the force equals the maximum
/// isometric force (0.049 by default). The force is zero at slack length.
pub fn tendon_force(l: f64, strain_at_one: f64) -> (f64, f64) {
    let [c1, c2, c3] = TENDON;
    let k = tendon_stiffness(strain_at_one);
    let exponential = c1 * (k * (l - c2)).exp();
    (exponential - c3, k * exponential)
}

/// The normalised tendon length at which the normalised tendon force equals `force`.
pub fn tendon_length(force: f64, strain_at_one: f64) -> f64 {
    let [c1, c2, c3] = TENDON;
    ((force + c3) / c1).ln() / tendon_stiffness(strain_at_one) + c2
}

/// Area under the passive force–length curve of [`passive_force_length`]
/// from its zero (normalised length 0.2) to `l`: the passive elastic energy
/// of the fibres divided by maximum isometric force × optimal fibre length.
pub fn passive_energy(l: f64, strain_at_one: f64) -> f64 {
    PassiveForceLength {
        shape: PASSIVE_SHAPE,
        strain_at_one,
    }
    .energy(l)
}

/// Area under the tendon curve from slack length to `l`: the tendon's elastic
/// energy divided by maximum isometric force × tendon slack length.
pub fn tendon_energy(l: f64, strain_at_one: f64) -> f64 {
    let [c1, c2, c3] = TENDON;
    let k = tendon_stiffness(strain_at_one);
    c1 / k * ((k * (l - c2)).exp() - (k * (1.0 - c2)).exp()) - c3 * (l - 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn active_force_length_is_finite_where_a_term_has_zero_width() {
        // The third term's width b3 + b4 l is zero at this length.
        let (value, slope) = active_force_length(0.149_468_896_994_696_2);
        assert!(value.is_finite() && slope.is_finite());
        let (near, near_slope) = active_force_length(0.1495);
        assert!((value - near).abs() < 1e-4 && (slope - near_slope).abs() < 1e-2);
    }

    fn slope_matches(f: impl Fn(f64) -> (f64, f64), x: f64) {
        let h = 1e-6;
        let numeric = (f(x + h).0 - f(x - h).0) / (2.0 * h);
        assert!(
            (numeric - f(x).1).abs() < 1e-7 * numeric.abs().max(1.0),
            "at {x}"
        );
    }

    #[test]
    fn curves_pass_through_their_defining_points() {
        assert!((active_force_length(1.0).0 - 1.0).abs() < 1e-12);
        assert!(passive_force_length(0.2, 0.6).0.abs() < 1e-15);
        assert!((passive_force_length(1.6, 0.6).0 - 1.0).abs() < 1e-12);
        assert!(force_velocity(-1.0).0.abs() < 1e-12);
        assert!((force_velocity(0.0).0 - 1.0).abs() < 1e-12);
        assert!(tendon_force(1.0, 0.049).0.abs() < 1e-15);
        assert!((tendon_force(1.049, 0.049).0 - 1.0).abs() < 1e-12);
    }

    #[test]
    fn slopes_are_the_derivatives_of_the_curves() {
        for x in [0.45, 0.8, 1.0, 1.3, 1.7] {
            slope_matches(active_force_length, x);
            slope_matches(|l| passive_force_length(l, 0.6), x);
        }
        for v in [-0.9, -0.3, 0.0, 0.4, 0.95] {
            slope_matches(force_velocity, v);
        }
        for l in [0.995, 1.0, 1.02, 1.05] {
            slope_matches(|x| tendon_force(x, 0.049), l);
        }
    }

    #[test]
    fn energies_are_the_integrals_of_the_force_curves() {
        let h = 1e-6;
        for l in [0.6, 1.0, 1.3, 1.55] {
            let slope = (passive_energy(l + h, 0.6) - passive_energy(l - h, 0.6)) / (2.0 * h);
            assert!((slope - passive_force_length(l, 0.6).0).abs() < 1e-8);
        }
        for l in [1.0, 1.02, 1.045] {
            let slope = (tendon_energy(l + h, 0.049) - tendon_energy(l - h, 0.049)) / (2.0 * h);
            assert!((slope - tendon_force(l, 0.049).0).abs() < 1e-8);
        }
        assert_eq!(passive_energy(0.2, 0.6), 0.0);
        assert_eq!(tendon_energy(1.0, 0.049), 0.0);
    }

    #[test]
    fn inverses_undo_the_curves() {
        for v in [-1.0, -0.4, 0.0, 0.7] {
            assert!((force_velocity_inverse(force_velocity(v).0) - v).abs() < 1e-12);
        }
        for l in [0.99, 1.0, 1.03, 1.06] {
            assert!((tendon_length(tendon_force(l, 0.049).0, 0.049) - l).abs() < 1e-12);
        }
    }

    #[test]
    fn a_curve_fitted_to_hill_keeps_the_defining_points_and_follows_the_hyperbola(
    ) -> Result<(), ForceVelocityError> {
        let lengthening = force_velocity(1.0).0;
        for curvature in [0.22, 0.25] {
            let fitted = ForceVelocity::fitted_to_hill(curvature, lengthening)?;
            assert!(fitted.value(-1.0).0.abs() < 1e-12);
            assert!((fitted.value(0.0).0 - 1.0).abs() < 1e-12);
            assert!((fitted.value(1.0).0 - lengthening).abs() < 1e-9);
            for step in 0..=10 {
                let v = -f64::from(step) / 10.0;
                let hill = curvature * (1.0 + v) / (curvature - v);
                assert!(
                    (fitted.value(v).0 - hill).abs() < 0.03,
                    "{curvature} at {v}"
                );
            }
            for v in [-0.9, -0.3, 0.0, 0.4, 0.95] {
                slope_matches(|x| fitted.value(x), v);
                assert!((fitted.inverse(fitted.value(v).0) - v).abs() < 1e-10);
            }
        }
        // The published curve gives more force while shortening.
        let measured = ForceVelocity::fitted_to_hill(0.22, lengthening)?;
        assert!(measured.value(-0.3).0 < force_velocity(-0.3).0 - 0.09);
        assert!(ForceVelocity::fitted_to_hill(0.0, lengthening).is_err());
        assert!(ForceVelocity::fitted_to_hill(0.22, 2.5).is_err());
        Ok(())
    }

    #[test]
    fn force_falls_with_shortening_speed_and_rises_with_stretch() {
        // The force–velocity and both elastic curves increase monotonically.
        let mut last = (f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for step in 0..=200 {
            let s = f64::from(step) / 200.0;
            let now = (
                force_velocity(-1.0 + 2.0 * s).0,
                passive_force_length(0.2 + 1.6 * s, 0.6).0,
                tendon_force(0.99 + 0.08 * s, 0.049).0,
            );
            assert!(now.0 > last.0 && now.1 > last.1 && now.2 > last.2);
            last = now;
        }
    }
}
