//! Clamped cubic B-splines on the interval 0 to 1.
//!
//! A B-spline curve is a weighted sum of control values, `c(t) = Σ Nᵢ(t) Pᵢ`.
//! The weights `Nᵢ` are the Cox–de Boor basis functions of degree 3 on a
//! knot vector that repeats 0 and 1 four times each ("clamped", so the
//! curve starts at its first control value and ends at its last) with the
//! knots between them evenly spaced. Each weight is never negative, the
//! weights sum to 1 everywhere on the interval, and each is nonzero over at
//! most four knot spans: so a change to one control value moves only a
//! local stretch of the curve, and the curve stays within the range of its
//! control values.

use nalgebra::{DMatrix, DVector};

use super::ShapeError;

/// The degree of the splines here.
const DEGREE: usize = 3;

/// The basis of a clamped cubic B-spline with a given number of control
/// values.
#[derive(Clone, Debug, PartialEq)]
pub struct ClampedCubic {
    knots: Vec<f64>,
    controls: usize,
}

impl ClampedCubic {
    /// The basis with `controls` control values (at least 4).
    pub fn new(controls: usize) -> Result<Self, ShapeError> {
        if controls <= DEGREE {
            return Err(ShapeError::TooFewControls(controls));
        }
        let spans = controls - DEGREE;
        let mut knots = vec![0.0; DEGREE + 1];
        knots.extend((1..spans).map(|i| i as f64 / spans as f64));
        knots.extend([1.0; DEGREE + 1]);
        Ok(Self { knots, controls })
    }

    /// The number of control values.
    pub fn controls(&self) -> usize {
        self.controls
    }

    /// The value of every basis function at `t` (clamped to 0 … 1), by the
    /// Cox–de Boor recursion.
    pub fn basis(&self, t: f64) -> Vec<f64> {
        let t = t.clamp(0.0, 1.0);
        let n = self.controls;
        let knots = &self.knots;
        // The span holding t; t = 1 belongs to the last span.
        let span = if t >= 1.0 {
            n - 1
        } else {
            (DEGREE..n).rev().find(|&i| knots[i] <= t).unwrap_or(DEGREE)
        };
        // Degree 0: one function equal to 1 on the span.
        let mut values = vec![0.0; n + DEGREE];
        values[span] = 1.0;
        for degree in 1..=DEGREE {
            let mut next = vec![0.0; n + DEGREE];
            for i in 0..(n + DEGREE - degree) {
                let left_width = knots[i + degree] - knots[i];
                let right_width = knots[i + degree + 1] - knots[i + 1];
                let left = if left_width > 0.0 {
                    (t - knots[i]) / left_width * values[i]
                } else {
                    0.0
                };
                let right = if right_width > 0.0 {
                    (knots[i + degree + 1] - t) / right_width * values[i + 1]
                } else {
                    0.0
                };
                next[i] = left + right;
            }
            values = next;
        }
        values.truncate(n);
        values
    }

    /// The curve with control values `control` at `t`.
    pub fn evaluate(&self, control: &[f64], t: f64) -> f64 {
        self.basis(t)
            .iter()
            .zip(control)
            .map(|(weight, value)| weight * value)
            .sum()
    }

    /// The control values whose curve passes closest, in the least-squares
    /// sense, to `values` at the parameters `at`.
    pub fn fit(&self, at: &[f64], values: &[f64]) -> Result<Vec<f64>, ShapeError> {
        if at.len() != values.len() || at.len() < self.controls {
            return Err(ShapeError::TooFewSamples {
                samples: at.len().min(values.len()),
                controls: self.controls,
            });
        }
        if values.iter().chain(at).any(|v| !v.is_finite()) {
            return Err(ShapeError::NotFinite("a sample of the spline fit"));
        }
        let mut design = DMatrix::zeros(at.len(), self.controls);
        for (row, &t) in at.iter().enumerate() {
            for (column, weight) in self.basis(t).into_iter().enumerate() {
                design[(row, column)] = weight;
            }
        }
        let rhs = DVector::from_column_slice(values);
        let solution = design
            .svd(true, true)
            .solve(&rhs, 1e-12)
            .map_err(|message| ShapeError::Geometry(message.to_string()))?;
        Ok(solution.iter().copied().collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_basis_is_a_partition_of_unity_and_never_negative() -> Result<(), ShapeError> {
        for controls in 4..12 {
            let spline = ClampedCubic::new(controls)?;
            for step in 0..=200 {
                let basis = spline.basis(step as f64 / 200.0);
                let sum: f64 = basis.iter().sum();
                assert!((sum - 1.0).abs() < 1e-12);
                assert!(basis.iter().all(|w| *w >= 0.0));
            }
        }
        Ok(())
    }

    #[test]
    fn a_cubic_is_reproduced_exactly() -> Result<(), ShapeError> {
        let spline = ClampedCubic::new(6)?;
        let at: Vec<f64> = (0..30).map(|i| (i as f64 + 0.5) / 30.0).collect();
        let cubic = |t: f64| 1.0 - 2.0 * t + 0.5 * t * t * t;
        let values: Vec<f64> = at.iter().map(|t| cubic(*t)).collect();
        let control = spline.fit(&at, &values)?;
        for step in 0..=20 {
            let t = step as f64 / 20.0;
            assert!((spline.evaluate(&control, t) - cubic(t)).abs() < 1e-10);
        }
        Ok(())
    }
}
