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

/// Weights for averaging subjects so that each sex counts equally (the
/// owner's rule of 2026-11-29): a subject of a sex with `n` subjects weighs
/// `1 / (s n)`, where `s` is the number of sexes present, so the weights sum
/// to one. Subjects whose sex is not reported form a group of their own.
pub fn sex_balanced_weights<S: AsRef<str>>(sexes: &[S]) -> Vec<f64> {
    let mut counts: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for s in sexes {
        *counts.entry(s.as_ref()).or_default() += 1;
    }
    let groups = counts.len().max(1) as f64;
    sexes
        .iter()
        .map(|s| 1.0 / (groups * counts.get(s.as_ref()).copied().unwrap_or(1) as f64))
        .collect()
}

/// Weighted mean of corresponding points (the weights need not sum to one).
pub fn weighted_average(shapes: &[Shape], weights: &[f64]) -> Result<Shape, ProcrustesError> {
    if shapes.len() != weights.len() {
        return Err(ProcrustesError::Mismatch(shapes.len(), weights.len()));
    }
    let total: f64 = weights.iter().sum();
    if total.is_nan() || total <= 0.0 || weights.iter().any(|w| w.is_nan() || *w < 0.0) {
        return Err(ProcrustesError::Degenerate);
    }
    let n = shapes.first().map_or(0, Vec::len);
    let mut sum = vec![Vector3::zeros(); n];
    for (s, w) in shapes.iter().zip(weights) {
        if s.len() != n {
            return Err(ProcrustesError::Mismatch(n, s.len()));
        }
        for (acc, p) in sum.iter_mut().zip(s) {
            *acc += p * (w / total);
        }
    }
    Ok(sum)
}

/// Generalised Procrustes analysis with size kept and the mean weighted:
/// every shape is aligned rigidly to the weighted mean of all and the mean
/// recomputed, until it stops changing. With equal weights it gives
/// [`generalized`]'s [`Scaling::Kept`] mean, up to rounding.
pub fn generalized_weighted(
    shapes: &[Shape],
    weights: &[f64],
    tolerance: f64,
    most_iterations: usize,
) -> Result<Gpa, ProcrustesError> {
    if shapes.len() < 2 {
        return Err(ProcrustesError::TooFew {
            needed: 2,
            found: shapes.len(),
        });
    }
    let sizes: Vec<f64> = shapes.iter().map(|s| centroid_size(s)).collect();
    if sizes.iter().any(|&s| s.is_nan() || s <= 0.0) {
        return Err(ProcrustesError::Degenerate);
    }
    let prepared: Vec<(Shape, Similarity)> = shapes
        .iter()
        .map(|s| {
            let pre = Similarity {
                rotation: Matrix3::identity(),
                scale: 1.0,
                translation: -centroid(s),
            };
            (pre.apply_all(s), pre)
        })
        .collect();
    let mut aligned: Vec<Shape> = prepared.iter().map(|(s, _)| s.clone()).collect();
    let mut mean = weighted_average(&aligned, weights)?;
    normalise(&mut mean, Scaling::Kept);
    let mut steps: Vec<Similarity> = vec![Similarity::identity(); shapes.len()];
    let (mut iterations, mut last_change) = (0, f64::INFINITY);
    while iterations < most_iterations {
        iterations += 1;
        for ((shape, _), (out, step)) in prepared.iter().zip(aligned.iter_mut().zip(&mut steps)) {
            *step = align(shape, &mean, false)?;
            *out = step.apply_all(shape);
        }
        let mut next = weighted_average(&aligned, weights)?;
        normalise(&mut next, Scaling::Kept);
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

/// The similarity that best maps the points of `from` within `radius` of
/// `centre` onto their partners in `to` (own-mesh stage 3): how a
/// correspondence carries a point that lies inside a bone, such as the
/// centre of a fitted sphere, together with the local change of size (the
/// sphere's radius scales by it). `None` when fewer than four points lie
/// within `radius`.
pub fn local_similarity(
    from: &[Vector3<f64>],
    to: &[Vector3<f64>],
    centre: &Vector3<f64>,
    radius: f64,
) -> Result<Option<Similarity>, ProcrustesError> {
    if from.len() != to.len() {
        return Err(ProcrustesError::Mismatch(from.len(), to.len()));
    }
    let (near_from, near_to): (Vec<_>, Vec<_>) = from
        .iter()
        .zip(to)
        .filter(|(p, _)| (*p - centre).norm() < radius)
        .map(|(p, q)| (*p, *q))
        .unzip();
    if near_from.len() < 4 {
        return Ok(None);
    }
    align(&near_from, &near_to, true).map(Some)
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
    fn sex_balanced_weights_count_each_sex_equally() {
        let sexes = ["F", "M", "M", "F", "F", "M", "F", "M", "M"];
        let w = sex_balanced_weights(&sexes);
        let female: f64 = w
            .iter()
            .zip(sexes)
            .filter(|(_, s)| *s == "F")
            .map(|(w, _)| w)
            .sum();
        assert!((female - 0.5).abs() < 1e-12);
        assert!((w.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        assert!((w[0] - 0.125).abs() < 1e-12 && (w[1] - 0.1).abs() < 1e-12);
        // One sex only: plain equal weights.
        let one = sex_balanced_weights(&["M", "M"]);
        assert!((one[0] - 0.5).abs() < 1e-12);
    }

    #[test]
    fn weighted_procrustes_mean_follows_the_weights() -> Result<(), ProcrustesError> {
        // Two sizes of one shape, turned and moved: the size-kept weighted
        // mean has the weighted mean size, and equal weights give the
        // unweighted analysis's mean.
        let base = cloud(60);
        let small = Similarity {
            rotation: rotation([0.2, 1.0, 0.0], 0.7),
            scale: 1.0,
            translation: Vector3::new(3.0, 0.0, -2.0),
        }
        .apply_all(&base);
        let large = Similarity {
            rotation: rotation([1.0, 0.0, 0.3], -1.1),
            scale: 1.5,
            translation: Vector3::new(-5.0, 4.0, 0.0),
        }
        .apply_all(&base);
        let shapes = vec![small, large.clone(), large];
        let weighted = generalized_weighted(&shapes, &[0.5, 0.25, 0.25], 1e-12, 200)?;
        let expected = 1.25 * centroid_size(&base);
        assert!((centroid_size(&weighted.mean) - expected).abs() < 1e-9);
        let equal = generalized_weighted(&shapes, &[1.0, 1.0, 1.0], 1e-12, 200)?;
        let plain = generalized(&shapes, Scaling::Kept, 1e-12, 200)?;
        assert!(rms_distance(&equal.mean, &plain.mean) < 1e-9);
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
