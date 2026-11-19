//! Cartilage whose thickness varies over a joint (joint round 8).
//!
//! The elastic foundation of [`super::contact`] takes one combined thickness
//! `h` for a pair. Measured cartilage is not uniform: on the elbow the
//! trochlea is thicker below than behind, the ridge beside the capitellum
//! is the thickest region, and the notch's bare area has almost none
//! (`miyamura2019`). With [`Layers`] the combined thickness at a patch point
//! is the patch's own layer there plus the analytic surface's layer where
//! the point lies over it:
//!
//! ```text
//! h(x) = t_patch(i) + t_surface(x)
//! ```
//!
//! The surface's layer is a field fixed to the surface's link, so `h` of a
//! patch point changes as the joint moves. The stored energy is
//! `A u(d, h)`; the force on the point is then `A (p ∇gap − ∂u/∂h ∇h)`,
//! minus the gradient of the energy, so contact stays conservative.

use nalgebra::Vector3;

/// A layer's thickness over a grid of positions along an axis and angles
/// about it, interpolated between knots by smoothstep weights (continuous
/// to the first derivative, flat at the knots) and held at the end values
/// beyond the first and last knots.
#[derive(Clone, Debug, PartialEq)]
pub struct LayerField {
    /// A point on the axis, in the frame of the link the field is fixed to.
    pub point: Vector3<f64>,
    /// Unit vector along the axis.
    pub axis: Vector3<f64>,
    /// Unit vector square to the axis from which angles are measured, by
    /// the right-hand rule about the axis.
    pub zero_direction: Vector3<f64>,
    /// Knots along the axis, increasing, in metres.
    pub along: Vec<f64>,
    /// Knots in angle, increasing and spanning less than a turn, in
    /// radians. An angle is taken into `[angles[0], angles[0] + 2π)` before
    /// it is looked up.
    pub angles: Vec<f64>,
    /// Thickness at each knot, in metres: `values[i * angles.len() + j]`.
    pub values: Vec<f64>,
}

/// Where `value` falls between `knots`: the interval and the smoothstep
/// weight of its upper knot, with that weight's derivative.
fn locate(knots: &[f64], value: f64) -> (usize, f64, f64) {
    if knots.len() < 2 || value <= knots[0] {
        return (0, 0.0, 0.0);
    }
    let last = knots.len() - 1;
    if value >= knots[last] {
        return (last - 1, 1.0, 0.0);
    }
    let i = knots.partition_point(|k| *k <= value) - 1;
    let width = knots[i + 1] - knots[i];
    let t = (value - knots[i]) / width;
    (i, t * t * (3.0 - 2.0 * t), 6.0 * t * (1.0 - t) / width)
}

impl LayerField {
    /// One thickness everywhere.
    pub fn uniform(thickness: f64) -> Self {
        Self {
            point: Vector3::zeros(),
            axis: Vector3::z(),
            zero_direction: Vector3::x(),
            along: vec![0.0],
            angles: vec![0.0],
            values: vec![thickness],
        }
    }

    /// The thickness at `x` (in the field's frame) and its gradient.
    pub fn at(&self, x: &Vector3<f64>) -> (f64, Vector3<f64>) {
        let offset = x - self.point;
        let s = offset.dot(&self.axis);
        let radial = offset - self.axis * s;
        let rho = radial.norm();
        let side = self.axis.cross(&self.zero_direction);
        let first = self.angles[0];
        let theta = first
            + (radial.dot(&side).atan2(radial.dot(&self.zero_direction)) - first)
                .rem_euclid(std::f64::consts::TAU);
        let columns = self.angles.len();
        let value = |i: usize, j: usize| {
            self.values[i.min(self.along.len() - 1) * columns + j.min(columns - 1)]
        };
        let (i, wi, dwi) = locate(&self.along, s);
        let (j, wj, dwj) = locate(&self.angles, theta);
        let (a, b, c, d) = (
            value(i, j),
            value(i, j + 1),
            value(i + 1, j),
            value(i + 1, j + 1),
        );
        let low = a + (b - a) * wj;
        let high = c + (d - c) * wj;
        let thickness = low + (high - low) * wi;
        let d_s = (high - low) * dwi;
        let d_theta = ((b - a) + ((d - c) - (b - a)) * wi) * dwj;
        let mut gradient = self.axis * d_s;
        if rho > 0.0 {
            let around = self.axis.cross(&(radial / rho));
            gradient += around * (d_theta / rho);
        }
        (thickness, gradient)
    }
}

/// The two layers of a contact pair when their thickness varies.
#[derive(Clone, Debug, PartialEq)]
pub struct Layers {
    /// The patch's own layer at each patch point, in the order of the
    /// pair's points, in metres.
    pub patch: Vec<f64>,
    /// The analytic surface's layer, fixed to the surface's link.
    pub surface: LayerField,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn field() -> LayerField {
        LayerField {
            point: Vector3::new(0.001, -0.002, 0.0),
            axis: Vector3::new(0.1, 0.2, 1.0).normalize(),
            zero_direction: {
                let axis = Vector3::new(0.1, 0.2, 1.0).normalize();
                let x = Vector3::x();
                (x - axis * x.dot(&axis)).normalize()
            },
            along: vec![-0.004, 0.0, 0.005],
            angles: vec![-3.0, -1.0, 0.5, 2.5],
            values: vec![
                0.9e-3, 1.1e-3, 0.8e-3, 0.85e-3, //
                1.3e-3, 1.4e-3, 1.0e-3, 1.2e-3, //
                1.0e-3, 1.2e-3, 0.7e-3, 0.95e-3,
            ],
        }
    }

    #[test]
    fn the_field_meets_its_knots_and_its_gradient_is_its_derivative() {
        let f = field();
        let side = f.axis.cross(&f.zero_direction);
        let at = |s: f64, theta: f64, rho: f64| {
            f.point + f.axis * s + (f.zero_direction * theta.cos() + side * theta.sin()) * rho
        };
        assert!((f.at(&at(0.0, 0.5, 0.01)).0 - 1.0e-3).abs() < 1e-15);
        assert!((f.at(&at(0.005, -1.0, 0.01)).0 - 1.2e-3).abs() < 1e-15);
        // Held beyond the ends.
        assert!((f.at(&at(0.009, -1.0, 0.01)).0 - 1.2e-3).abs() < 1e-15);
        let h = 1e-8;
        for (s, theta) in [
            (-0.002, -2.0),
            (0.0013, 0.1),
            (0.003, 1.7),
            (0.004, 2.9),
            (0.007, -3.1),
        ] {
            let x = at(s, theta, 0.011);
            let (_, gradient) = f.at(&x);
            for k in 0..3 {
                let mut step = Vector3::zeros();
                step[k] = h;
                let numeric = (f.at(&(x + step)).0 - f.at(&(x - step)).0) / (2.0 * h);
                assert!(
                    (numeric - gradient[k]).abs() < 1e-7,
                    "{s} {theta}: {numeric} {}",
                    gradient[k]
                );
            }
        }
        assert_eq!(
            LayerField::uniform(1.5e-3)
                .at(&Vector3::new(0.3, 0.1, 0.2))
                .0,
            1.5e-3
        );
    }
}
