//! Non-rigid registration of a template surface to a subject's surface:
//! iterative closest points with a smoothness term whose weight falls in
//! steps, held to landmarks.
//!
//! # The method
//!
//! The unknowns are the template's vertex positions `X`. Each iteration
//! finds correspondences on the present surface and solves, by sparse
//! Cholesky, the linear least-squares problem
//!
//! ```text
//! E(X) =  Σ_i  f_i |x_i − c_i|²                         template to subject
//!       + w_b Σ_j b_j |Σ_k β_jk x_k − t_j|²             subject to template
//!       + α  |L (X − X₀)|²                               smoothness
//!       + w_l Σ_l |Σ_k γ_lk x_k − p_l|²                  landmarks
//! ```
//!
//! - `c_i` is the point of the subject's surface closest to template
//!   vertex `x_i`; `f_i` is 1, or 0 when that point is further than the
//!   rejection distance or its surface faces more than the largest angle
//!   away from the template's normal there.
//! - `t_j` is each vertex of the subject, and `Σ_k β_jk x_k` the closest
//!   point of the present template surface to it (its triangle's corners
//!   with their barycentric weights), with the same rejection. This
//!   direction pulls the template into the subject's tips and ridges
//!   (the styloids, the olecranon), which the closest points of the
//!   template alone leave short. `w_b` is the template's vertex count over
//!   the subject's, so the two directions weigh alike.
//! - `L` is the uniform (umbrella) Laplacian of the template's vertex
//!   graph, and `X₀` the template as it started: the term is the bending
//!   of the *displacement*, which is nearly zero for any affine map of the
//!   template (on a curved surface, `|L X₀|` is about `h² κ`), so the
//!   start's size and orientation are not penalised, only local
//!   distortion. `α` falls through the schedule, so the template first
//!   moves almost as a whole and then takes up finer detail (the
//!   stiffness schedule of Amberg, Romdhani and Vetter 2007,
//!   `amberg2007nicp`, named as the approach; their per-vertex affine
//!   unknowns are replaced here by displacement bending).
//! - Each landmark `p_l` on the subject is held by its template point
//!   `Σ_k γ_lk x_k`, with weight `w_l`.
//!
//! The template keeps its own triangles throughout, so the fitted surface
//! has the template's topology whatever the subject's: a genus-0 template
//! closes the small handles of the subject's surface.
//!
//! The normal equations are the same for the three coordinates, so one
//! factorisation solves all three.

use std::collections::BTreeMap;

use faer::linalg::solvers::SolveCore;
use faer::sparse::{SparseColMat, Triplet};
use faer::{Mat, Side};
use nalgebra::Vector3;

use biomech::geometry::bvh::{Bvh, BvhError};
use biomech::geometry::mesh::{MeshError, TriangleMesh};

/// Why a fit failed.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum FitError {
    #[error("the stiffness schedule is empty or holds a value that is not positive and finite")]
    Schedule,
    #[error("landmark {0} names a triangle the template does not have")]
    Landmark(usize),
    #[error("the normal equations could not be assembled or factorised (not positive definite)")]
    Solve,
    #[error(transparent)]
    Mesh(#[from] MeshError),
    #[error(transparent)]
    Bvh(#[from] BvhError),
}

/// A point of a surface given by a triangle and barycentric weights, so
/// that it moves with the triangle's corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurfaceLandmark {
    pub triangle: usize,
    pub barycentric: [f64; 3],
}

impl SurfaceLandmark {
    /// The point of the surface indexed by `tree` closest to `point`.
    pub fn closest(tree: &Bvh, point: &Vector3<f64>) -> Self {
        let found = tree.closest_point(point);
        Self {
            triangle: found.triangle,
            barycentric: found.barycentric,
        }
    }

    /// The landmark's place on a surface with the template's triangles and
    /// these vertex positions.
    pub fn position(&self, triangles: &[[u32; 3]], vertices: &[Vector3<f64>]) -> Vector3<f64> {
        let t = triangles[self.triangle];
        (0..3)
            .map(|k| vertices[t[k] as usize] * self.barycentric[k])
            .sum()
    }
}

/// A template landmark and where it must lie on the subject.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandmarkPair {
    pub on_template: SurfaceLandmark,
    pub target: Vector3<f64>,
}

/// The fit's settings. Lengths are in the meshes' unit (millimetres here).
#[derive(Clone, Debug, PartialEq)]
pub struct Options {
    /// Smoothness weights `α`, used in this order (falling).
    pub stiffness: Vec<f64>,
    /// Most iterations at each weight.
    pub iterations: usize,
    /// A weight's iterations stop once no vertex moves further than this.
    pub tolerance: f64,
    /// `w_l`.
    pub landmark_weight: f64,
    /// Correspondences further apart than this are not used.
    pub reject_distance: f64,
    /// Correspondences whose surfaces' normals differ by more than this
    /// angle, in degrees, are not used.
    pub largest_normal_angle: f64,
}

/// What one stiffness level did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Level {
    pub stiffness: f64,
    pub iterations: usize,
    /// Template vertices with a used correspondence, in the last iteration.
    pub forward_used: usize,
    /// Subject vertices with a used correspondence, in the last iteration.
    pub backward_used: usize,
    /// Mean distance of the template's vertices from the subject's
    /// surface after the level.
    pub mean_distance: f64,
    /// Folded triangles after the level (see [`Fit::folded_triangles`]).
    pub folded_triangles: usize,
}

/// A fitted template.
#[derive(Clone, Debug)]
pub struct Fit {
    pub vertices: Vec<Vector3<f64>>,
    pub levels: Vec<Level>,
    /// Factorisations of the normal equations (one per iteration).
    pub factorisations: usize,
    /// Triangles whose normal turned by more than 90° from the starting
    /// template's: folds.
    pub folded_triangles: usize,
}

/// Fits `template` (already placed near the subject) to `subject`.
pub fn fit(
    template: &TriangleMesh,
    landmarks: &[LandmarkPair],
    subject: &TriangleMesh,
    options: &Options,
) -> Result<Fit, FitError> {
    if options.stiffness.is_empty()
        || options
            .stiffness
            .iter()
            .any(|a| !(a.is_finite() && *a > 0.0))
    {
        return Err(FitError::Schedule);
    }
    let triangles = template.triangles();
    if let Some(l) = landmarks
        .iter()
        .position(|l| l.on_template.triangle >= triangles.len())
    {
        return Err(FitError::Landmark(l));
    }
    let n = template.vertices().len();
    let start = template.vertices().to_vec();
    let bending = bending_matrix(n, triangles);
    // Lᵀ L X₀, for the right-hand side.
    let bent_start = multiply(&bending, &start, n);
    let subject_tree = Bvh::build(subject)?;
    let subject_normals = subject.vertex_normals();
    let subject_triangle_normals = triangle_normals(subject.triangles(), subject.vertices());
    let cos_limit = options.largest_normal_angle.to_radians().cos();
    let backward_weight = n as f64 / subject.vertices().len().max(1) as f64;

    let mut x = start.clone();
    let mut levels = Vec::new();
    let mut factorisations = 0;
    for &alpha in &options.stiffness {
        let mut used = (0, 0);
        let mut iterations = 0;
        while iterations < options.iterations {
            iterations += 1;
            let current = TriangleMesh::new(x.clone(), triangles.to_vec())?;
            let normals = current.vertex_normals();
            let mut system = System::new(n);
            // Template to subject.
            used.0 = 0;
            for (i, xi) in x.iter().enumerate() {
                let found = subject_tree.closest_point(xi);
                let facing = normals[i].dot(&subject_triangle_normals[found.triangle]);
                if found.distance <= options.reject_distance && facing >= cos_limit {
                    system.add_point(&[i as u32; 3], &[1.0, 0.0, 0.0], &found.point, 1.0);
                    used.0 += 1;
                }
            }
            // Subject to template.
            let tree = Bvh::build(&current)?;
            let present_normals = triangle_normals(triangles, &x);
            used.1 = 0;
            for (tj, nj) in subject.vertices().iter().zip(&subject_normals) {
                let found = tree.closest_point(tj);
                if found.distance > options.reject_distance
                    || present_normals[found.triangle].dot(nj) < cos_limit
                {
                    continue;
                }
                system.add_point(
                    &triangles[found.triangle],
                    &found.barycentric,
                    tj,
                    backward_weight,
                );
                used.1 += 1;
            }
            // Landmarks.
            for l in landmarks {
                system.add_point(
                    &triangles[l.on_template.triangle],
                    &l.on_template.barycentric,
                    &l.target,
                    options.landmark_weight,
                );
            }
            // Smoothness.
            for (&(r, c), &v) in &bending {
                system.add(r, c, alpha * v);
            }
            for (i, b) in bent_start.iter().enumerate() {
                system.add_rhs(i, &(b * alpha));
            }
            let next = system.solve()?;
            factorisations += 1;
            let moved = x
                .iter()
                .zip(&next)
                .map(|(a, b)| (a - b).norm())
                .fold(0.0, f64::max);
            x = next;
            if moved < options.tolerance {
                break;
            }
        }
        let mean_distance = x
            .iter()
            .map(|p| subject_tree.closest_point(p).distance)
            .sum::<f64>()
            / n.max(1) as f64;
        levels.push(Level {
            stiffness: alpha,
            iterations,
            forward_used: used.0,
            backward_used: used.1,
            mean_distance,
            folded_triangles: folded(triangles, &start, &x),
        });
    }
    Ok(Fit {
        folded_triangles: folded(triangles, &start, &x),
        vertices: x,
        levels,
        factorisations,
    })
}

/// Triangles whose normal turned by more than 90° between `before` and
/// `after`.
pub fn folded(triangles: &[[u32; 3]], before: &[Vector3<f64>], after: &[Vector3<f64>]) -> usize {
    triangle_normals(triangles, before)
        .iter()
        .zip(&triangle_normals(triangles, after))
        .filter(|(a, b)| a.dot(b) < 0.0)
        .count()
}

/// `Lᵀ L` for the uniform Laplacian of the vertex graph of `triangles`,
/// lower triangle only, keyed (row, column).
pub fn bending_matrix(n: usize, triangles: &[[u32; 3]]) -> BTreeMap<(usize, usize), f64> {
    let mut out = BTreeMap::new();
    for (i, around) in neighbours(n, triangles).iter().enumerate() {
        if around.is_empty() {
            continue;
        }
        let w = -1.0 / around.len() as f64;
        let row: Vec<(usize, f64)> = std::iter::once((i, 1.0))
            .chain(around.iter().map(|&j| (j, w)))
            .collect();
        for &(a, va) in &row {
            for &(b, vb) in &row {
                if a >= b {
                    *out.entry((a, b)).or_insert(0.0) += va * vb;
                }
            }
        }
    }
    out
}

/// `Lᵀ L x`, with `Lᵀ L` given by its lower triangle.
fn multiply(
    lower: &BTreeMap<(usize, usize), f64>,
    x: &[Vector3<f64>],
    n: usize,
) -> Vec<Vector3<f64>> {
    let mut out = vec![Vector3::zeros(); n];
    for (&(r, c), &v) in lower {
        out[r] += x[c] * v;
        if r != c {
            out[c] += x[r] * v;
        }
    }
    out
}

/// The sorted neighbours of every vertex.
pub fn neighbours(n: usize, triangles: &[[u32; 3]]) -> Vec<Vec<usize>> {
    let mut out = vec![Vec::new(); n];
    for t in triangles {
        for k in 0..3 {
            let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize);
            out[a].push(b);
            out[b].push(a);
        }
    }
    for v in &mut out {
        v.sort_unstable();
        v.dedup();
    }
    out
}

/// Unit normal of each triangle (zero for a triangle of no area).
pub fn triangle_normals(triangles: &[[u32; 3]], vertices: &[Vector3<f64>]) -> Vec<Vector3<f64>> {
    triangles
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|i| vertices[i as usize]);
            (b - a)
                .cross(&(c - a))
                .try_normalize(0.0)
                .unwrap_or_else(Vector3::zeros)
        })
        .collect()
}

/// The normal equations of one iteration: one matrix for the three
/// coordinates (no term mixes them), lower triangle only, and three
/// right-hand sides.
struct System {
    n: usize,
    lower: BTreeMap<(usize, usize), f64>,
    rhs: Vec<Vector3<f64>>,
}

impl System {
    fn new(n: usize) -> Self {
        Self {
            n,
            lower: BTreeMap::new(),
            rhs: vec![Vector3::zeros(); n],
        }
    }

    fn add(&mut self, r: usize, c: usize, v: f64) {
        if v != 0.0 {
            *self.lower.entry((r.max(c), r.min(c))).or_insert(0.0) += v;
        }
    }

    fn add_rhs(&mut self, i: usize, v: &Vector3<f64>) {
        self.rhs[i] += v;
    }

    /// Adds `w |Σ_k β_k x_{corner k} − target|²`.
    fn add_point(&mut self, corners: &[u32; 3], beta: &[f64; 3], target: &Vector3<f64>, w: f64) {
        for a in 0..3 {
            let ia = corners[a] as usize;
            for b in 0..3 {
                let ib = corners[b] as usize;
                // Each unordered pair of distinct vertices once (the lower
                // triangle holds one copy); a vertex with itself always.
                if ia >= ib {
                    self.add(ia, ib, w * beta[a] * beta[b]);
                }
            }
            self.rhs[ia] += target * (w * beta[a]);
        }
    }

    fn solve(self) -> Result<Vec<Vector3<f64>>, FitError> {
        let triplets: Vec<Triplet<usize, usize, f64>> = self
            .lower
            .iter()
            .map(|(&(r, c), &v)| Triplet::new(r, c, v))
            .collect();
        let matrix = SparseColMat::<usize, f64>::try_new_from_triplets(self.n, self.n, &triplets)
            .map_err(|_| FitError::Solve)?;
        let factor = matrix
            .sp_cholesky(Side::Lower)
            .map_err(|_| FitError::Solve)?;
        let mut rhs = Mat::<f64>::from_fn(self.n, 3, |i, c| self.rhs[i][c]);
        factor.solve_in_place_with_conj(faer::Conj::No, rhs.as_mut());
        let out: Vec<Vector3<f64>> = (0..self.n)
            .map(|i| Vector3::new(rhs[(i, 0)], rhs[(i, 1)], rhs[(i, 2)]))
            .collect();
        if out.iter().any(|p| !p.iter().all(|v| v.is_finite())) {
            return Err(FitError::Solve);
        }
        Ok(out)
    }
}

/// Taubin's smoothing without shrinkage (Taubin 1995, `taubin1995`):
/// `iterations` pairs of a uniform-Laplacian step forward (`λ`) and one
/// back (`μ`, slightly larger), which damp creases a few edges wide while
/// leaving the overall shape and size nearly unchanged.
pub fn taubin_smooth(mesh: &TriangleMesh, iterations: usize) -> Result<TriangleMesh, FitError> {
    const LAMBDA: f64 = 0.5;
    const MU: f64 = -0.53;
    let n = mesh.vertices().len();
    let around = neighbours(n, mesh.triangles());
    let mut x = mesh.vertices().to_vec();
    for _ in 0..iterations {
        for factor in [LAMBDA, MU] {
            let next: Vec<Vector3<f64>> = (0..n)
                .map(|i| {
                    if around[i].is_empty() {
                        return x[i];
                    }
                    let mean = around[i].iter().map(|&j| x[j]).sum::<Vector3<f64>>()
                        / around[i].len() as f64;
                    x[i] + (mean - x[i]) * factor
                })
                .collect();
            x = next;
        }
    }
    Ok(TriangleMesh::new(x, mesh.triangles().to_vec())?)
}

/// Distance from each point to the surface indexed by `tree`.
pub fn distances(points: &[Vector3<f64>], tree: &Bvh) -> Vec<f64> {
    points
        .iter()
        .map(|p| tree.closest_point(p).distance)
        .collect()
}

/// Mean, 95th percentile (nearest rank), largest and root-mean-square of
/// a set of distances.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize)]
pub struct Spread {
    pub mean: f64,
    pub p95: f64,
    pub max: f64,
    pub rms: f64,
}

impl Spread {
    pub fn of(values: &[f64]) -> Self {
        let mut sorted = values.to_vec();
        sorted.sort_by(f64::total_cmp);
        let n = sorted.len().max(1) as f64;
        Self {
            mean: sorted.iter().sum::<f64>() / n,
            p95: biomech::geometry::remesh::percentile(&sorted, 0.95),
            max: sorted.last().copied().unwrap_or(f64::NAN),
            rms: (sorted.iter().map(|d| d * d).sum::<f64>() / n).sqrt(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A unit-radius-`r` sphere: an icosahedron split `levels` times, its
    /// vertices pushed onto the sphere, then mapped by `shape`.
    pub(crate) fn sphere(
        levels: usize,
        shape: impl Fn(Vector3<f64>) -> Vector3<f64>,
    ) -> Result<TriangleMesh, MeshError> {
        let t = (1.0 + 5f64.sqrt()) / 2.0;
        let mut v: Vec<Vector3<f64>> = [
            [-1.0, t, 0.0],
            [1.0, t, 0.0],
            [-1.0, -t, 0.0],
            [1.0, -t, 0.0],
            [0.0, -1.0, t],
            [0.0, 1.0, t],
            [0.0, -1.0, -t],
            [0.0, 1.0, -t],
            [t, 0.0, -1.0],
            [t, 0.0, 1.0],
            [-t, 0.0, -1.0],
            [-t, 0.0, 1.0],
        ]
        .iter()
        .map(|p| Vector3::new(p[0], p[1], p[2]).normalize())
        .collect();
        let mut f: Vec<[u32; 3]> = vec![
            [0, 11, 5],
            [0, 5, 1],
            [0, 1, 7],
            [0, 7, 10],
            [0, 10, 11],
            [1, 5, 9],
            [5, 11, 4],
            [11, 10, 2],
            [10, 7, 6],
            [7, 1, 8],
            [3, 9, 4],
            [3, 4, 2],
            [3, 2, 6],
            [3, 6, 8],
            [3, 8, 9],
            [4, 9, 5],
            [2, 4, 11],
            [6, 2, 10],
            [8, 6, 7],
            [9, 8, 1],
        ];
        for _ in 0..levels {
            let mut mid: BTreeMap<(u32, u32), u32> = BTreeMap::new();
            let mut next = Vec::new();
            let mut middle = |a: u32, b: u32, v: &mut Vec<Vector3<f64>>| {
                let key = (a.min(b), a.max(b));
                *mid.entry(key).or_insert_with(|| {
                    v.push(((v[a as usize] + v[b as usize]) / 2.0).normalize());
                    (v.len() - 1) as u32
                })
            };
            for [a, b, c] in f {
                let ab = middle(a, b, &mut v);
                let bc = middle(b, c, &mut v);
                let ca = middle(c, a, &mut v);
                next.extend([[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
            }
            f = next;
        }
        TriangleMesh::new(v.into_iter().map(shape).collect(), f)
    }

    fn options() -> Options {
        Options {
            stiffness: vec![100.0, 10.0, 1.0],
            iterations: 30,
            tolerance: 1e-4,
            landmark_weight: 1.0,
            reject_distance: 10.0,
            largest_normal_angle: 60.0,
        }
    }

    #[test]
    fn a_template_fitted_to_itself_does_not_move() -> Result<(), FitError> {
        let s = sphere(3, |p| Vector3::new(30.0 * p.x, 10.0 * p.y, 8.0 * p.z))?;
        let f = fit(&s, &[], &s, &options())?;
        let moved = f
            .vertices
            .iter()
            .zip(s.vertices())
            .map(|(a, b)| (a - b).norm())
            .fold(0.0, f64::max);
        assert!(moved < 1e-9, "{moved}");
        assert_eq!(f.folded_triangles, 0);
        Ok(())
    }

    #[test]
    fn a_sphere_fits_an_ellipsoid_and_keeps_its_triangles() -> Result<(), FitError> {
        // Template: a sphere of radius 10 (1280 triangles, edges about
        // 1.9). Subject: an ellipsoid 14 × 10 × 8, finer, with a bump.
        let template = sphere(3, |p| p * 10.0)?;
        let subject = sphere(4, |p| {
            let bump = 2.0 * (-((p - Vector3::new(0.0, 0.0, 1.0)).norm_squared()) / 0.05).exp();
            Vector3::new(14.0 * p.x, 10.0 * p.y, (8.0 + bump) * p.z)
        })?;
        let f = fit(&template, &[], &subject, &options())?;
        let tree = Bvh::build(&subject)?;
        let to_subject = Spread::of(&distances(&f.vertices, &tree));
        let fitted = TriangleMesh::new(f.vertices.clone(), template.triangles().to_vec())?;
        let back = Spread::of(&distances(subject.vertices(), &Bvh::build(&fitted)?));
        // The template's own sag (edge 1.9 on radius 8 to 14: about 0.05)
        // bounds how close it can come; the bump's top is the hardest part.
        assert!(to_subject.mean < 0.05, "{to_subject:?}");
        assert!(back.mean < 0.08 && back.max < 0.6, "{back:?}");
        assert_eq!(f.folded_triangles, 0);
        assert_eq!(fitted.triangles(), template.triangles());
        Ok(())
    }

    #[test]
    fn landmarks_carry_correspondence_along_a_symmetric_surface() -> Result<(), FitError> {
        // On a sphere every rotation fits equally well; only the landmarks
        // say which template point goes where. Turn the subject by 20°
        // about z and hold three template points to their turned places.
        let template = sphere(3, |p| p * 10.0)?;
        let turn = nalgebra::Rotation3::from_axis_angle(&Vector3::z_axis(), 20f64.to_radians());
        let subject = sphere(3, |p| turn * (p * 10.0))?;
        let tree = Bvh::build(&template)?;
        let picks = [
            Vector3::new(10.0, 0.0, 0.0),
            Vector3::new(-6.0, 0.0, 8.0),
            Vector3::new(0.0, -10.0, 0.0),
        ];
        let pairs: Vec<LandmarkPair> = picks
            .iter()
            .map(|p| {
                let on = SurfaceLandmark::closest(&tree, p);
                LandmarkPair {
                    on_template: on,
                    target: turn * on.position(template.triangles(), template.vertices()),
                }
            })
            .collect();
        let mut o = options();
        o.landmark_weight = 50.0;
        let f = fit(&template, &pairs, &subject, &o)?;
        // Each held point reaches its place (a 20° turn moved it 3.5)...
        for p in &pairs {
            let at = p.on_template.position(template.triangles(), &f.vertices);
            assert!((at - p.target).norm() < 0.2, "{}", (at - p.target).norm());
        }
        // ...the surface stays on the subject...
        let tree_s = Bvh::build(&subject)?;
        assert!(Spread::of(&distances(&f.vertices, &tree_s)).max < 0.1);
        // ...and the template's vertices round each held point slide with
        // it: those within 3 of it end nearer their turned places than
        // their own (closest points alone would leave them where they were).
        for p in &pairs {
            let centre = p
                .on_template
                .position(template.triangles(), template.vertices());
            for (x, v) in f.vertices.iter().zip(template.vertices()) {
                if (v - centre).norm() < 3.0 {
                    let (now, before) = ((x - turn * v).norm(), (v - turn * v).norm());
                    assert!(now < 0.5 * before, "{now} {before}");
                }
            }
        }
        assert_eq!(f.folded_triangles, 0);
        Ok(())
    }

    #[test]
    fn spread_reports_mean_percentile_and_largest() {
        let s = Spread::of(&(1..=100).map(f64::from).collect::<Vec<_>>());
        assert_eq!(s.mean, 50.5);
        assert_eq!(s.p95, 95.0);
        assert_eq!(s.max, 100.0);
    }
}
