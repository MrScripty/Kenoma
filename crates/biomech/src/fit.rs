//! Least-squares fits of simple shapes to measured points.
//!
//! A joint surface is described to the simulator by a smooth shape (a ball,
//! a profile turned about an axis) and not by the triangles of a scanned
//! bone. These functions find the shape that passes closest to a set of
//! points, where "closest" means that the sum of the squared misfits is as
//! small as it can be.
//!
//! Every fit here is a *linear* least-squares problem: the unknowns enter
//! each point's equation only multiplied by known numbers, so the best
//! values are found in one step, without iteration.
//!
//! - A straight line `y = m x + k` is linear in `m` and `k` as it stands.
//! - A circle of centre `(a, b)` and radius `R` is `(x − a)² + (y − b)² = R²`.
//!   Multiplied out, `x² + y² = 2a x + 2b y + (R² − a² − b²)`: linear in
//!   `a`, `b` and the bracket. A ball in space is the same with one more term.
//! - A polynomial `r = Σ cₖ uᵏ` is linear in its coefficients `cₖ`.
//!
//! For the circle and the ball the misfit that is made small is that of the
//! *squared* distance from the centre. For points near the surface this is
//! the misfit of the distance itself times twice the radius, so the two
//! agree closely when the scatter is small beside the radius.

use nalgebra::{DMatrix, DVector, Vector3};

#[derive(Clone, Copy, Debug, thiserror::Error, PartialEq, Eq)]
pub enum FitError {
    #[error("{found} points cannot fix {needed} unknowns")]
    TooFewPoints { needed: usize, found: usize },
    #[error("the points do not determine the shape (they lie in a line, or coincide)")]
    Degenerate,
}

/// The line `y = slope · x + intercept`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub slope: f64,
    pub intercept: f64,
}

/// A circle in the plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Circle {
    pub centre: [f64; 2],
    pub radius: f64,
}

impl Circle {
    /// Distance of `point` from the circle, positive outside it.
    pub fn misfit(&self, point: &[f64; 2]) -> f64 {
        (point[0] - self.centre[0]).hypot(point[1] - self.centre[1]) - self.radius
    }
}

/// A ball in space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sphere {
    pub centre: Vector3<f64>,
    pub radius: f64,
}

impl Sphere {
    /// Distance of `point` from the surface of the ball, positive outside it.
    pub fn misfit(&self, point: &Vector3<f64>) -> f64 {
        (point - self.centre).norm() - self.radius
    }
}

/// The unknowns `x` that make `matrix · x` closest to `values`.
fn least_squares(matrix: DMatrix<f64>, values: DVector<f64>) -> Result<DVector<f64>, FitError> {
    let (rows, columns) = matrix.shape();
    if rows < columns {
        return Err(FitError::TooFewPoints {
            needed: columns,
            found: rows,
        });
    }
    let svd = matrix.svd(true, true);
    // A singular value that is zero beside the largest means that some
    // combination of the unknowns is not fixed by the points at all.
    let largest = svd.singular_values.max();
    if !(largest.is_finite() && largest > 0.0) || svd.singular_values.min() <= 1e-12 * largest {
        return Err(FitError::Degenerate);
    }
    svd.solve(&values, 0.0).map_err(|_| FitError::Degenerate)
}

/// The straight line that best fits the points `[x, y]`: the sum of the
/// squared differences between each `y` and the line is least.
pub fn line(points: &[[f64; 2]]) -> Result<Line, FitError> {
    let matrix = DMatrix::from_fn(points.len(), 2, |row, column| {
        if column == 0 {
            points[row][0]
        } else {
            1.0
        }
    });
    let values = DVector::from_iterator(points.len(), points.iter().map(|point| point[1]));
    let found = least_squares(matrix, values)?;
    Ok(Line {
        slope: found[0],
        intercept: found[1],
    })
}

/// The circle that best fits the points `[x, y]`.
pub fn circle(points: &[[f64; 2]]) -> Result<Circle, FitError> {
    let matrix = DMatrix::from_fn(points.len(), 3, |row, column| match column {
        0 => 2.0 * points[row][0],
        1 => 2.0 * points[row][1],
        _ => 1.0,
    });
    let values = DVector::from_iterator(
        points.len(),
        points.iter().map(|p| p[0] * p[0] + p[1] * p[1]),
    );
    let found = least_squares(matrix, values)?;
    let (a, b) = (found[0], found[1]);
    let radius_squared = found[2] + a * a + b * b;
    if !(radius_squared.is_finite() && radius_squared > 0.0) {
        return Err(FitError::Degenerate);
    }
    Ok(Circle {
        centre: [a, b],
        radius: radius_squared.sqrt(),
    })
}

/// The circle with its centre on the x axis that best fits the points
/// `[x, y]`. With `x` the position along an axis and `y` the distance from
/// it, this is the outline of a ball centred on that axis.
///
/// Each point gives `x² + y² = 2c x + (R² − c²)`, a straight line in `x`
/// with slope `2c`.
pub fn circle_on_axis(points: &[[f64; 2]]) -> Result<Circle, FitError> {
    let squared: Vec<[f64; 2]> = points
        .iter()
        .map(|p| [p[0], p[0] * p[0] + p[1] * p[1]])
        .collect();
    let found = line(&squared)?;
    let centre = 0.5 * found.slope;
    let radius_squared = found.intercept + centre * centre;
    if !(radius_squared.is_finite() && radius_squared > 0.0) {
        return Err(FitError::Degenerate);
    }
    Ok(Circle {
        centre: [centre, 0.0],
        radius: radius_squared.sqrt(),
    })
}

/// The ball that best fits the points.
pub fn sphere(points: &[Vector3<f64>]) -> Result<Sphere, FitError> {
    let matrix = DMatrix::from_fn(points.len(), 4, |row, column| {
        if column < 3 {
            2.0 * points[row][column]
        } else {
            1.0
        }
    });
    let values = DVector::from_iterator(points.len(), points.iter().map(Vector3::norm_squared));
    let found = least_squares(matrix, values)?;
    let centre = Vector3::new(found[0], found[1], found[2]);
    let radius_squared = found[3] + centre.norm_squared();
    if !(radius_squared.is_finite() && radius_squared > 0.0) {
        return Err(FitError::Degenerate);
    }
    Ok(Sphere {
        centre,
        radius: radius_squared.sqrt(),
    })
}

/// Coefficients `c₀ … c_degree` of the polynomial `Σ cₖ xᵏ` that best fits
/// the points `[x, y]`.
pub fn polynomial(points: &[[f64; 2]], degree: usize) -> Result<Vec<f64>, FitError> {
    let matrix = DMatrix::from_fn(points.len(), degree + 1, |row, column| {
        points[row][0].powi(column as i32)
    });
    let values = DVector::from_iterator(points.len(), points.iter().map(|point| point[1]));
    Ok(least_squares(matrix, values)?.iter().copied().collect())
}

/// The value of the polynomial `Σ cₖ xᵏ` at `x`.
pub fn polynomial_value(coefficients: &[f64], x: f64) -> f64 {
    coefficients.iter().rev().fold(0.0, |sum, c| sum * x + c)
}

/// Root of the mean of the squares of `values`: the typical size of a
/// misfit. Zero for no values.
pub fn root_mean_square(values: &[f64]) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    (values.iter().map(|value| value * value).sum::<f64>() / values.len() as f64).sqrt()
}
