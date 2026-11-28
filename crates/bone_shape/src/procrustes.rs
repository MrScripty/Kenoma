//! Procrustes alignment of point sets in correspondence.
//!
//! - [`align`]: the rotation, translation and (optionally) scale that best
//!   map one point set onto another in least squares. The rotation comes
//!   from the singular value decomposition of the cross-covariance, with
//!   the smallest singular direction turned over when the best orthogonal
//!   map would be a reflection (Umeyama 1991, `umeyama1991`).
//! - [`generalized`]: generalised Procrustes analysis (Gower 1975,
//!   `gower1975`): every shape aligned to the mean of all, the mean
//!   recomputed, until the mean stops changing. Two forms:
//!   - [`Scaling::Kept`] aligns by rotation and translation only, so the
//!     shapes keep their size (the *form*, which the model's default
//!     anatomy needs);
//!   - [`Scaling::Removed`] also scales every shape to unit centroid size
//!     first (the *shape* proper, size factored out).

use nalgebra::{Matrix3, Vector3};

/// Points of one shape, in correspondence with every other shape's.
pub type Shape = Vec<Vector3<f64>>;

/// Why shapes could not be aligned.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ProcrustesError {
    #[error("the two point sets have {0} and {1} points; they must correspond one to one")]
    Mismatch(usize, usize),
    #[error("at least {needed} shapes are needed, not {found}")]
    TooFew { needed: usize, found: usize },
    #[error("a shape has all its points at one place, so it has no size or orientation")]
    Degenerate,
}

/// `x -> scale * rotation * x + translation`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Similarity {
    pub rotation: Matrix3<f64>,
    pub scale: f64,
    pub translation: Vector3<f64>,
}

impl Similarity {
    pub fn identity() -> Self {
        Self {
            rotation: Matrix3::identity(),
            scale: 1.0,
            translation: Vector3::zeros(),
        }
    }

    pub fn apply(&self, x: &Vector3<f64>) -> Vector3<f64> {
        self.scale * (self.rotation * x) + self.translation
    }

    pub fn apply_all(&self, points: &[Vector3<f64>]) -> Shape {
        points.iter().map(|p| self.apply(p)).collect()
    }
}

/// Mean of the points.
pub fn centroid(points: &[Vector3<f64>]) -> Vector3<f64> {
    points.iter().sum::<Vector3<f64>>() / points.len().max(1) as f64
}

/// Root of the summed squared distances of the points from their centroid.
pub fn centroid_size(points: &[Vector3<f64>]) -> f64 {
    let c = centroid(points);
    points
        .iter()
        .map(|p| (p - c).norm_squared())
        .sum::<f64>()
        .sqrt()
}

/// The similarity (or, with `scale` false, the rigid motion) that maps
/// `from` onto `to` with the least sum of squared distances.
pub fn align(
    from: &[Vector3<f64>],
    to: &[Vector3<f64>],
    scale: bool,
) -> Result<Similarity, ProcrustesError> {
    if from.len() != to.len() {
        return Err(ProcrustesError::Mismatch(from.len(), to.len()));
    }
    let (cf, ct) = (centroid(from), centroid(to));
    let mut cov = Matrix3::zeros();
    let mut spread = 0.0;
    for (a, b) in from.iter().zip(to) {
        let (a, b) = (a - cf, b - ct);
        cov += b * a.transpose();
        spread += a.norm_squared();
    }
    if spread.is_nan() || spread <= 0.0 {
        return Err(ProcrustesError::Degenerate);
    }
    let svd = cov.svd(true, true);
    let (Some(u), Some(v_t)) = (svd.u, svd.v_t) else {
        return Err(ProcrustesError::Degenerate);
    };
    let mut d = Matrix3::identity();
    if (u * v_t).determinant() < 0.0 {
        d[(2, 2)] = -1.0;
    }
    let rotation = u * d * v_t;
    let s = if scale {
        (svd.singular_values[0] + svd.singular_values[1] + d[(2, 2)] * svd.singular_values[2])
            / spread
    } else {
        1.0
    };
    Ok(Similarity {
        rotation,
        scale: s,
        translation: ct - s * (rotation * cf),
    })
}

/// Whether generalised Procrustes keeps each shape's size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scaling {
    /// Rotation and translation only: the shapes keep their size.
    Kept,
    /// Every shape scaled to unit centroid size before it is rotated.
    Removed,
}

/// The result of generalised Procrustes analysis.
#[derive(Clone, Debug)]
pub struct Gpa {
    /// Each shape in the common frame.
    pub aligned: Vec<Shape>,
    /// The mean of the aligned shapes.
    pub mean: Shape,
    /// The map that took each input shape to its aligned form.
    pub transforms: Vec<Similarity>,
    /// Centroid size of each input shape.
    pub sizes: Vec<f64>,
    pub iterations: usize,
    /// Root-mean-square change of the mean's points in the last iteration.
    pub last_change: f64,
}

/// Generalised Procrustes analysis of shapes in correspondence.
///
/// The mean starts as the average of the shapes as given (so it keeps
/// their common frame, for shapes already roughly aligned) and each
/// iteration aligns every shape to it and averages again; with
/// [`Scaling::Removed`] the mean is then put back to unit centroid size.
/// Iteration stops when the mean's points move by less than `tolerance`
/// root-mean-square, or after `most_iterations`.
pub fn generalized(
    shapes: &[Shape],
    scaling: Scaling,
    tolerance: f64,
    most_iterations: usize,
) -> Result<Gpa, ProcrustesError> {
    if shapes.len() < 2 {
        return Err(ProcrustesError::TooFew {
            needed: 2,
            found: shapes.len(),
        });
    }
    let n = shapes[0].len();
    if let Some(s) = shapes.iter().find(|s| s.len() != n) {
        return Err(ProcrustesError::Mismatch(n, s.len()));
    }
    let sizes: Vec<f64> = shapes.iter().map(|s| centroid_size(s)).collect();
    if sizes.iter().any(|&s| s.is_nan() || s <= 0.0) {
        return Err(ProcrustesError::Degenerate);
    }
    // Each shape first centred and (when size is removed) scaled, so that
    // the starting mean is an average of like-sized shapes.
    let prepared: Vec<(Shape, Similarity)> = shapes
        .iter()
        .zip(&sizes)
        .map(|(s, &size)| {
            let k = if scaling == Scaling::Removed {
                1.0 / size
            } else {
                1.0
            };
            let pre = Similarity {
                rotation: Matrix3::identity(),
                scale: k,
                translation: -k * centroid(s),
            };
            (pre.apply_all(s), pre)
        })
        .collect();
    let mut mean = average(prepared.iter().map(|(s, _)| s.as_slice()), n);
    normalise(&mut mean, scaling);
    let mut aligned: Vec<Shape> = prepared.iter().map(|(s, _)| s.clone()).collect();
    let mut steps: Vec<Similarity> = vec![Similarity::identity(); shapes.len()];
    let (mut iterations, mut last_change) = (0, f64::INFINITY);
    while iterations < most_iterations {
        iterations += 1;
        for ((shape, _), (out, step)) in prepared.iter().zip(aligned.iter_mut().zip(&mut steps)) {
            *step = align(shape, &mean, false)?;
            *out = step.apply_all(shape);
        }
        let mut next = average(aligned.iter().map(|s| s.as_slice()), n);
        normalise(&mut next, scaling);
        last_change = rms_distance(&next, &mean);
        mean = next;
        if last_change < tolerance {
            break;
        }
    }
    let transforms = prepared
        .iter()
        .zip(&steps)
        .map(|((_, pre), step)| compose(step, pre))
        .collect();
    Ok(Gpa {
        aligned,
        mean,
        transforms,
        sizes,
        iterations,
        last_change,
    })
}

/// `outer` after `inner`.
pub fn compose(outer: &Similarity, inner: &Similarity) -> Similarity {
    Similarity {
        rotation: outer.rotation * inner.rotation,
        scale: outer.scale * inner.scale,
        translation: outer.scale * (outer.rotation * inner.translation) + outer.translation,
    }
}

/// Root-mean-square distance between corresponding points.
pub fn rms_distance(a: &[Vector3<f64>], b: &[Vector3<f64>]) -> f64 {
    let sum: f64 = a.iter().zip(b).map(|(p, q)| (p - q).norm_squared()).sum();
    (sum / a.len().max(1) as f64).sqrt()
}

/// Mean of corresponding points of the shapes.
pub fn average<'a>(shapes: impl Iterator<Item = &'a [Vector3<f64>]>, n: usize) -> Shape {
    let mut sum = vec![Vector3::zeros(); n];
    let mut count = 0usize;
    for s in shapes {
        for (acc, p) in sum.iter_mut().zip(s) {
            *acc += p;
        }
        count += 1;
    }
    let k = 1.0 / count.max(1) as f64;
    sum.iter().map(|p| p * k).collect()
}

fn normalise(mean: &mut Shape, scaling: Scaling) {
    let c = centroid(mean);
    let size = centroid_size(mean);
    let k = if scaling == Scaling::Removed && size > 0.0 {
        1.0 / size
    } else {
        1.0
    };
    for p in mean.iter_mut() {
        *p = (*p - c) * k;
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use nalgebra::{Rotation3, Unit};

    /// A fixed irregular point cloud (no symmetry, so its orientation is
    /// defined).
    pub(crate) fn cloud(n: usize) -> Shape {
        (0..n)
            .map(|i| {
                let t = i as f64;
                Vector3::new(
                    40.0 * (0.37 * t).sin() + 3.0 * t.sqrt(),
                    25.0 * (0.11 * t + 1.0).cos(),
                    10.0 * (0.53 * t).sin() * (0.07 * t).cos() + 0.2 * t,
                )
            })
            .collect()
    }

    pub(crate) fn rotation(axis: [f64; 3], angle: f64) -> Matrix3<f64> {
        let axis = Unit::new_normalize(Vector3::new(axis[0], axis[1], axis[2]));
        *Rotation3::from_axis_angle(&axis, angle).matrix()
    }

    #[test]
    fn align_recovers_a_known_similarity_exactly() -> Result<(), ProcrustesError> {
        let a = cloud(50);
        let truth = Similarity {
            rotation: rotation([0.3, -1.0, 0.4], 2.2),
            scale: 1.37,
            translation: Vector3::new(5.0, -20.0, 3.0),
        };
        let b = truth.apply_all(&a);
        let found = align(&a, &b, true)?;
        assert!((found.rotation - truth.rotation).norm() < 1e-12);
        assert!((found.scale - truth.scale).abs() < 1e-12);
        assert!((found.translation - truth.translation).norm() < 1e-9);
        let rigid = align(&a, &truth.apply_all(&a), false)?;
        assert!((rigid.scale - 1.0).abs() < 1e-15);
        Ok(())
    }

    #[test]
    fn align_never_returns_a_reflection() -> Result<(), ProcrustesError> {
        let a = cloud(30);
        let mirrored: Shape = a.iter().map(|p| Vector3::new(-p.x, p.y, p.z)).collect();
        let found = align(&a, &mirrored, true)?;
        assert!((found.rotation.determinant() - 1.0).abs() < 1e-12);
        Ok(())
    }

    #[test]
    fn generalized_procrustes_undoes_known_motions_and_sizes() -> Result<(), ProcrustesError> {
        let base = cloud(80);
        let motions = [
            ([1.0, 0.0, 0.0], 0.4, 1.0, [0.0, 0.0, 0.0]),
            ([0.0, 1.0, 0.2], -0.9, 1.3, [10.0, 2.0, -4.0]),
            ([0.5, 0.5, 1.0], 1.7, 0.8, [-3.0, 7.0, 1.0]),
            ([1.0, -1.0, 0.0], 3.0, 1.1, [0.0, -9.0, 5.0]),
        ];
        let shapes: Vec<Shape> = motions
            .iter()
            .map(|&(axis, angle, scale, t)| {
                Similarity {
                    rotation: rotation(axis, angle),
                    scale,
                    translation: Vector3::new(t[0], t[1], t[2]),
                }
                .apply_all(&base)
            })
            .collect();
        // Size removed: every aligned shape is the same unit-size shape.
        let shape = generalized(&shapes, Scaling::Removed, 1e-12, 100)?;
        for s in &shape.aligned {
            assert!(rms_distance(s, &shape.mean) < 1e-9);
        }
        assert!((centroid_size(&shape.mean) - 1.0).abs() < 1e-12);
        let unit_base: Shape = {
            let c = centroid(&base);
            let k = 1.0 / centroid_size(&base);
            base.iter().map(|p| (p - c) * k).collect()
        };
        let back = align(&shape.mean, &unit_base, false)?;
        assert!(rms_distance(&back.apply_all(&shape.mean), &unit_base) < 1e-9);
        // Size kept: the sizes differ, so the aligned shapes do not
        // coincide, but each is the base scaled about its centroid, and
        // the mean's size is the mean of the sizes.
        let form = generalized(&shapes, Scaling::Kept, 1e-12, 100)?;
        let expected = motions.iter().map(|m| m.2).sum::<f64>() / 4.0 * centroid_size(&base);
        assert!((centroid_size(&form.mean) - expected).abs() < 1e-9);
        for (s, m) in form.aligned.iter().zip(&motions) {
            let scaled = align(&form.aligned[0], s, true)?;
            assert!((scaled.scale - m.2 / motions[0].2).abs() < 1e-9);
            assert!((scaled.rotation - Matrix3::identity()).norm() < 1e-9);
            assert!(scaled.translation.norm() < 1e-9);
        }
        Ok(())
    }

    #[test]
    fn generalized_procrustes_mean_of_noisy_copies_is_near_the_truth() -> Result<(), ProcrustesError>
    {
        let base = cloud(200);
        let shapes: Vec<Shape> = (0..9)
            .map(|k| {
                let noisy: Shape = base
                    .iter()
                    .enumerate()
                    .map(|(i, p)| {
                        let e = 0.05 * ((i * 7 + k * 13) as f64).sin();
                        p + Vector3::new(e, -e, 0.5 * e)
                    })
                    .collect();
                Similarity {
                    rotation: rotation([k as f64, 1.0, 2.0], 0.3 * k as f64),
                    scale: 1.0,
                    translation: Vector3::new(k as f64, 0.0, 0.0),
                }
                .apply_all(&noisy)
            })
            .collect();
        let form = generalized(&shapes, Scaling::Kept, 1e-10, 200)?;
        let back = align(&form.mean, &base, false)?;
        assert!(rms_distance(&back.apply_all(&form.mean), &base) < 0.05);
        Ok(())
    }
}
