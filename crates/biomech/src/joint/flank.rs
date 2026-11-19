//! An angle-dependent flank that continues a solid of revolution beyond one
//! end of its profile (joint round 8).
//!
//! A real trochlea is not a solid of revolution on its lateral side: past
//! the crest of its lateral ridge the bone climbs behind (the lateral wall of
//! the olecranon fossa) and falls in front and below (the
//! capitulotrochlear sulcus). A [`Flank`] adds to the profile's radius
//!
//! ```text
//! q(s, θ) = Σⱼ Σₖ cⱼₖ x^(j+3) bₖ(θ),   x = side (s − start) / length,
//! b = [1, cos θ, sin θ, cos 2θ, sin 2θ, …]
//! ```
//!
//! for `x > 0` and nothing for `x ≤ 0`, so the surface is unchanged inside
//! the profile's range and joins it with continuous radius, slope and
//! curvature (the lowest power is 3). Beyond `x = 1`, the fitted length, the
//! flank runs on linearly in `x` (continuous to the first derivative). `θ`
//! is the angle about the axis from `zero_direction`, by the right-hand rule.

use nalgebra::Vector3;

/// The flank's terms. See the module documentation.
#[derive(Clone, Debug, PartialEq)]
pub struct Flank {
    /// Unit vector square to the axis from which `θ` is measured.
    pub zero_direction: Vector3<f64>,
    /// Position along the axis where the flank begins.
    pub start: f64,
    /// `+1` when the flank lies towards larger positions along the axis,
    /// `−1` towards smaller.
    pub side: f64,
    /// The length over which the terms were fitted, in the units of `s`.
    pub length: f64,
    /// `coefficients[j][k]` multiplies `x^(j+3) bₖ(θ)`; every row has the
    /// same odd length `2M + 1` (Fourier order `M`).
    pub coefficients: Vec<Vec<f64>>,
    /// The turns about the axis (radians, from the reference pose) through
    /// which a mate built on the flank must clear it: a mate's point is then
    /// laid on the flank where it stands furthest out over those turns
    /// ([`super::contact::Revolution::mate_at`]). Absent, a mate fits the
    /// flank in the reference pose only.
    pub mate_turns: Option<[f64; 2]>,
}

/// The flank's radius and its derivatives at one place.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlankValue {
    pub q: f64,
    pub q_s: f64,
    pub q_ss: f64,
    pub q_theta: f64,
    pub q_theta_theta: f64,
    pub q_s_theta: f64,
}

impl Flank {
    /// The angle `θ` of `radial` (a vector square to the axis) about
    /// `axis`.
    pub fn angle(&self, axis: &Vector3<f64>, radial: &Vector3<f64>) -> f64 {
        let side = axis.cross(&self.zero_direction);
        radial.dot(&side).atan2(radial.dot(&self.zero_direction))
    }

    /// The flank's radius and derivatives at position `s` and angle `theta`.
    pub fn at(&self, s: f64, theta: f64) -> FlankValue {
        let x = self.side * (s - self.start) / self.length;
        if x <= 0.0 {
            return FlankValue::default();
        }
        let dx_ds = self.side / self.length;
        let order = self.coefficients.first().map_or(0, Vec::len);
        let (mut value, mut slope, mut bend) =
            (vec![0.0; order], vec![0.0; order], vec![0.0; order]);
        // Each angular term's polynomial in x, evaluated at min(x, 1).
        let at = x.min(1.0);
        for (j, row) in self.coefficients.iter().enumerate() {
            let power = (j + 3) as i32;
            let (p, dp, ddp) = (
                at.powi(power),
                f64::from(power) * at.powi(power - 1),
                f64::from(power * (power - 1)) * at.powi(power - 2),
            );
            for (k, c) in row.iter().enumerate() {
                value[k] += c * p;
                slope[k] += c * dp;
                bend[k] += c * ddp;
            }
        }
        if x > 1.0 {
            // Straight on in x from the fitted end.
            for k in 0..order {
                value[k] += slope[k] * (x - 1.0);
                bend[k] = 0.0;
            }
        }
        let mut found = FlankValue::default();
        for k in 0..order {
            // b_k(θ) and its first two derivatives.
            let (b, db, ddb) = if k == 0 {
                (1.0, 0.0, 0.0)
            } else {
                let m = k.div_ceil(2) as f64;
                let (sin, cos) = (m * theta).sin_cos();
                if k % 2 == 1 {
                    (cos, -m * sin, -m * m * cos)
                } else {
                    (sin, m * cos, -m * m * sin)
                }
            };
            found.q += value[k] * b;
            found.q_theta += value[k] * db;
            found.q_theta_theta += value[k] * ddb;
            found.q_s += slope[k] * dx_ds * b;
            found.q_s_theta += slope[k] * dx_ds * db;
            found.q_ss += bend[k] * dx_ds * dx_ds * b;
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flank() -> Flank {
        Flank {
            zero_direction: Vector3::x(),
            start: 0.002,
            side: 1.0,
            length: 0.006,
            mate_turns: None,
            coefficients: vec![
                vec![0.001, -0.0004, 0.0007, 0.0002, -0.0001],
                vec![-0.0005, 0.0003, -0.0002, 0.0001, 0.0003],
                vec![0.0002, 0.0001, 0.0001, -0.0002, 0.0001],
            ],
        }
    }

    #[test]
    fn the_flank_starts_flat_and_its_derivatives_match_finite_differences() {
        let f = flank();
        // Nothing at or before the start, and C² there.
        assert_eq!(f.at(0.001, 0.3), FlankValue::default());
        let just = f.at(0.002 + 1e-9, 0.3);
        assert!(just.q.abs() < 1e-20 && just.q_s.abs() < 1e-12 && just.q_ss.abs() < 1e-4);
        let (h, ht) = (1e-7, 1e-6);
        for s in [0.004, 0.0065, 0.0079, 0.0081, 0.011] {
            for theta in [-2.5, -0.4, 0.9, 3.0] {
                let v = f.at(s, theta);
                let (a, b) = (f.at(s + h, theta), f.at(s - h, theta));
                assert!(((a.q - b.q) / (2.0 * h) - v.q_s).abs() < 1e-8);
                if (s - 0.008).abs() > 1e-6 {
                    assert!(((a.q_s - b.q_s) / (2.0 * h) - v.q_ss).abs() < 1e-5);
                }
                assert!(((a.q_theta - b.q_theta) / (2.0 * h) - v.q_s_theta).abs() < 1e-8);
                let (c, d) = (f.at(s, theta + ht), f.at(s, theta - ht));
                assert!(((c.q - d.q) / (2.0 * ht) - v.q_theta).abs() < 1e-10);
                assert!(((c.q_theta - d.q_theta) / (2.0 * ht) - v.q_theta_theta).abs() < 1e-9);
            }
        }
    }
}
