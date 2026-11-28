//! Principal components of aligned shapes, and the three measures of a
//! shape model's quality that justify how many modes are kept (Davies
//! 2002, `davies2002ssm`, as R22a section 3.3 names them):
//!
//! - **compactness**: the share of the variance the first `k` modes hold;
//! - **generalisation**: how well a model built without one subject
//!   reconstructs that subject from `k` modes (leave one out);
//! - **specificity**: how near a shape drawn at random from the `k`-mode
//!   model lies to the nearest real subject.
//!
//! With `N` subjects and many more coordinates than subjects, the
//! components come from the `N × N` matrix of inner products of the
//! centred shapes (the *Gram* matrix), whose eigenvectors give the modes
//! directly; at most `N − 1` modes have any variance.

use nalgebra::{DMatrix, Vector3};

use crate::procrustes::{self, align, rms_distance, ProcrustesError, Scaling, Shape};
use crate::rng::Rng;

/// Principal components of a set of aligned shapes.
#[derive(Clone, Debug)]
pub struct Pca {
    pub mean: Shape,
    /// Variance of each mode (the sum over all coordinates of the squared
    /// scores divided by `N − 1`), largest first.
    pub variances: Vec<f64>,
    /// Each mode as a unit vector over all coordinates, one displacement
    /// per point.
    pub modes: Vec<Shape>,
    /// Each shape's score on each mode: `scores[shape][mode]`.
    pub scores: Vec<Vec<f64>>,
}

impl Pca {
    /// Sum of all modes' variances.
    pub fn total_variance(&self) -> f64 {
        self.variances.iter().sum()
    }

    /// The mean plus the first `scores.len()` modes times their scores.
    pub fn reconstruct(&self, scores: &[f64]) -> Shape {
        let mut out = self.mean.clone();
        for (mode, &b) in self.modes.iter().zip(scores) {
            for (p, d) in out.iter_mut().zip(mode) {
                *p += d * b;
            }
        }
        out
    }

    /// The scores of `shape` (already in the model's frame) on the first
    /// `k` modes.
    pub fn project(&self, shape: &[Vector3<f64>], k: usize) -> Vec<f64> {
        self.modes
            .iter()
            .take(k)
            .map(|mode| {
                shape
                    .iter()
                    .zip(&self.mean)
                    .zip(mode)
                    .map(|((x, m), d)| (x - m).dot(d))
                    .sum()
            })
            .collect()
    }
}

/// Modes whose variance is below this share of the largest are dropped:
/// they are rounding, not shape.
const NULL_SHARE: f64 = 1e-12;

/// Principal components of `shapes` about their `mean`.
pub fn pca(shapes: &[Shape], mean: &[Vector3<f64>]) -> Pca {
    let n_shapes = shapes.len();
    let centred: Vec<Shape> = shapes
        .iter()
        .map(|s| s.iter().zip(mean).map(|(x, m)| x - m).collect())
        .collect();
    let gram = DMatrix::from_fn(n_shapes, n_shapes, |i, j| {
        centred[i]
            .iter()
            .zip(&centred[j])
            .map(|(a, b)| a.dot(b))
            .sum::<f64>()
    });
    let eigen = gram.symmetric_eigen();
    let mut order: Vec<usize> = (0..n_shapes).collect();
    order.sort_by(|&a, &b| eigen.eigenvalues[b].total_cmp(&eigen.eigenvalues[a]));
    let largest = order
        .first()
        .map_or(0.0, |&i| eigen.eigenvalues[i].max(0.0));
    let dof = (n_shapes.max(2) - 1) as f64;
    let (mut variances, mut modes) = (Vec::new(), Vec::new());
    let mut scores = vec![Vec::new(); n_shapes];
    for &i in &order {
        let lambda = eigen.eigenvalues[i];
        if lambda.is_nan() || lambda <= NULL_SHARE * largest || modes.len() + 1 >= n_shapes {
            continue;
        }
        let u = eigen.eigenvectors.column(i);
        let norm = lambda.sqrt();
        let mut mode = vec![Vector3::zeros(); mean.len()];
        for (k, c) in centred.iter().enumerate() {
            for (m, d) in mode.iter_mut().zip(c) {
                *m += d * (u[k] / norm);
            }
        }
        // A sign convention, so that the modes do not flip between runs
        // or between leave-one-out models: the largest-magnitude
        // coordinate of each mode is positive.
        let sign = mode
            .iter()
            .flat_map(|v| v.iter().copied())
            .fold(
                0.0f64,
                |best, x| if x.abs() > best.abs() { x } else { best },
            )
            .signum();
        let sign = if sign == 0.0 { 1.0 } else { sign };
        for m in &mut mode {
            *m *= sign;
        }
        for (k, row) in scores.iter_mut().enumerate() {
            row.push(sign * u[k] * norm);
        }
        variances.push(lambda / dof);
        modes.push(mode);
    }
    Pca {
        mean: mean.to_vec(),
        variances,
        modes,
        scores,
    }
}

/// Generalised Procrustes then principal components.
pub fn model(
    shapes: &[Shape],
    scaling: Scaling,
) -> Result<(procrustes::Gpa, Pca), ProcrustesError> {
    let gpa = procrustes::generalized(shapes, scaling, GPA_TOLERANCE, GPA_ITERATIONS)?;
    let p = pca(&gpa.aligned, &gpa.mean);
    Ok((gpa, p))
}

/// Root-mean-square change of the mean, in the shapes' unit, at which
/// generalised Procrustes stops (1e-9 of a millimetre for bones in mm; for
/// unit-size shapes a far smaller share still).
pub const GPA_TOLERANCE: f64 = 1e-9;
/// Most iterations of generalised Procrustes.
pub const GPA_ITERATIONS: usize = 200;

/// Reconstruction error of one held-out shape with `k` modes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reconstruction {
    /// Mean distance between corresponding points, in the input unit.
    pub mean: f64,
    /// Root-mean-square distance, in the input unit.
    pub rms: f64,
}

/// Leave-one-out generalisation: for every shape, a model built from the
/// others (Procrustes and components, with the same `scaling`); the
/// held-out shape aligned to that model's mean (scaled to unit size first
/// when size is removed), projected on the first `k` modes for every `k`
/// from 0 to the largest the smaller model has, and the distance of the
/// reconstruction from the shape, put back in the input unit.
///
/// `result[shape][k]`.
pub fn leave_one_out(
    shapes: &[Shape],
    scaling: Scaling,
) -> Result<Vec<Vec<Reconstruction>>, ProcrustesError> {
    let mut out = Vec::with_capacity(shapes.len());
    for held in 0..shapes.len() {
        let rest: Vec<Shape> = shapes
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != held)
            .map(|(_, s)| s.clone())
            .collect();
        let (_, m) = model(&rest, scaling)?;
        let shape = &shapes[held];
        let size = procrustes::centroid_size(shape);
        let unit = if scaling == Scaling::Removed {
            1.0 / size
        } else {
            1.0
        };
        let c = procrustes::centroid(shape);
        let prepared: Shape = shape.iter().map(|p| (p - c) * unit).collect();
        let motion = align(&prepared, &m.mean, false)?;
        let x = motion.apply_all(&prepared);
        let mut row = Vec::with_capacity(m.modes.len() + 1);
        for k in 0..=m.modes.len() {
            let r = m.reconstruct(&m.project(&x, k));
            let d: Vec<f64> = x
                .iter()
                .zip(&r)
                .map(|(a, b)| (a - b).norm() / unit)
                .collect();
            row.push(Reconstruction {
                mean: d.iter().sum::<f64>() / d.len().max(1) as f64,
                rms: rms_distance(&x, &r) / unit,
            });
        }
        out.push(row);
    }
    Ok(out)
}

/// Specificity of the `k`-mode model: the mean, over `samples` shapes
/// drawn with independent normal scores of each mode's variance, of the
/// root-mean-square distance to the nearest of the aligned `training`
/// shapes. A fixed `seed` makes it repeatable.
pub fn specificity(model: &Pca, training: &[Shape], k: usize, samples: usize, seed: u64) -> f64 {
    let mut rng = Rng::new(seed);
    let mut total = 0.0;
    for _ in 0..samples {
        let b: Vec<f64> = model
            .variances
            .iter()
            .take(k)
            .map(|v| v.sqrt() * rng.normal())
            .collect();
        let s = model.reconstruct(&b);
        total += training
            .iter()
            .map(|t| rms_distance(&s, t))
            .fold(f64::INFINITY, f64::min);
    }
    total / samples.max(1) as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::procrustes::tests::{cloud, rotation};
    use crate::procrustes::Similarity;

    /// Two fixed deformation fields that are not rigid motions.
    fn fields(base: &[Vector3<f64>]) -> (Shape, Shape) {
        let a = base
            .iter()
            .map(|p| Vector3::new(0.0, 0.002 * p.x * p.x, 0.0))
            .collect();
        let b = base
            .iter()
            .map(|p| Vector3::new(0.01 * p.y * p.z / 10.0, 0.0, (0.1 * p.x).sin()))
            .collect();
        (a, b)
    }

    fn deformed(base: &[Vector3<f64>], a: &Shape, b: &Shape, sa: f64, sb: f64) -> Shape {
        base.iter()
            .zip(a.iter().zip(b))
            .map(|(p, (da, db))| p + da * sa + db * sb)
            .collect()
    }

    #[test]
    fn two_known_modes_hold_all_the_variance_and_their_scores() {
        let base = cloud(120);
        let (a, b) = fields(&base);
        let coefficients = [
            (-2.0, 0.5),
            (-1.0, -1.0),
            (0.0, 1.5),
            (1.0, -0.5),
            (2.0, -0.5),
        ];
        let shapes: Vec<Shape> = coefficients
            .iter()
            .map(|&(sa, sb)| deformed(&base, &a, &b, sa, sb))
            .collect();
        let mean = procrustes::average(shapes.iter().map(|s| s.as_slice()), base.len());
        let p = pca(&shapes, &mean);
        assert_eq!(p.modes.len(), 2);
        // Every shape is reconstructed exactly by its two scores.
        for (s, sc) in shapes.iter().zip(&p.scores) {
            assert!(rms_distance(&p.reconstruct(sc), s) < 1e-9);
        }
        // The modes are orthonormal and span the two fields.
        let dot = |u: &Shape, v: &Shape| u.iter().zip(v).map(|(x, y)| x.dot(y)).sum::<f64>();
        assert!((dot(&p.modes[0], &p.modes[0]) - 1.0).abs() < 1e-12);
        assert!(dot(&p.modes[0], &p.modes[1]).abs() < 1e-12);
        for f in [&a, &b] {
            let norm = dot(f, f).sqrt();
            let along: f64 = p.modes.iter().map(|m| (dot(m, f) / norm).powi(2)).sum();
            assert!((along - 1.0).abs() < 1e-9);
        }
        // The variances add up to the total spread about the mean.
        let total: f64 = shapes
            .iter()
            .map(|s| dot(s, s) - 2.0 * dot(s, &mean) + dot(&mean, &mean))
            .sum();
        assert!((p.total_variance() - total / 4.0).abs() < 1e-6 * total);
    }

    #[test]
    fn leave_one_out_is_exact_once_the_known_modes_are_kept() -> Result<(), ProcrustesError> {
        // The base holds every point with all eight sign changes of its
        // coordinates, and each field's x component is odd in x and even in
        // y and z (and so on), so every deformed shape keeps those three
        // mirror symmetries. Its centroid is then the origin and its
        // cross-covariance with any other such shape is diagonal, so the
        // best rigid alignment of two of them is exactly the identity, and
        // the aligned shapes are exactly a two-parameter linear family.
        let seed = cloud(40);
        let base: Shape = seed
            .iter()
            .flat_map(|p| {
                (0..8).map(move |k| {
                    let s = |bit: usize| if k & bit == 0 { 1.0 } else { -1.0 };
                    Vector3::new(s(1) * (p.x + 1.0), s(2) * (p.y + 1.0), s(4) * (p.z + 1.0))
                })
            })
            .collect();
        let a: Shape = base
            .iter()
            .map(|p| Vector3::new(2e-5 * p.x * p.y * p.y, 0.0, 0.0))
            .collect();
        let b: Shape = base
            .iter()
            .map(|p| Vector3::new(0.0, 5e-5 * p.y * p.z * p.z, 3e-6 * p.z * p.x * p.x))
            .collect();
        // (Small fields: a deformation that turns a coordinate's sign over
        // makes a half-turn the best alignment.)
        let coefficients = [
            (-2.0, 0.5),
            (-1.0, -1.0),
            (0.0, 1.5),
            (1.0, -0.5),
            (2.0, -0.7),
            (0.5, 0.9),
        ];
        let shapes: Vec<Shape> = coefficients
            .iter()
            .enumerate()
            .map(|(k, &(sa, sb))| {
                Similarity {
                    // Small turns: a symmetric shape turned far can be
                    // aligned to a half-turned copy of itself.
                    rotation: rotation([1.0, k as f64, 0.5], 0.04 * k as f64),
                    scale: 1.0,
                    translation: Vector3::new(3.0 * k as f64, 0.0, -1.0),
                }
                .apply_all(&deformed(&base, &a, &b, sa, sb))
            })
            .collect();
        let loo = leave_one_out(&shapes, Scaling::Kept)?;
        for row in &loo {
            // The mean alone leaves the held-out deformation; one mode
            // leaves part of it; two recover it to rounding.
            assert!(row[0].rms > 0.01, "{row:?}");
            assert!(row[1].rms > 1e-3, "{row:?}");
            assert!(row[2].rms < 1e-9, "{row:?}");
        }
        Ok(())
    }

    #[test]
    fn specificity_falls_to_zero_with_no_modes_only_for_a_training_mean() {
        let base = cloud(40);
        let shapes = vec![base.clone(), base.clone()];
        let p = pca(&shapes, &base);
        assert!(p.modes.is_empty());
        assert!(specificity(&p, &shapes, 0, 10, 7) < 1e-12);
    }
}
