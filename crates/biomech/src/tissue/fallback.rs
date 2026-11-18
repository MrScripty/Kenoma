//! Round P11: ways of stepping where the exact stiffness `K` is not
//! positive definite, other than the positive stiffness `K₊` alone
//! (`docs/plans/accurate-arm-baseline/reports/p11-stiffness-fallback.md`).
//! Each is a toggle of [`FallbackOptions`], off by default; with all off the
//! search is the one before this round, bit for bit.
//!
//! The positive stiffness clamps each brick's negative eigenvalues to zero
//! (Teran et al. 2005). Where the bricks' negative curvature is balanced by
//! their neighbours' positive curvature, or is small beside it, the clamp
//! adds curvature the energy does not have, and a step of `K₊` is shorter
//! than Newton's along those directions. The ways here keep `K₊` as the
//! factor the step is solved with, but take the step of `K` itself:
//!
//! - [`FallbackOptions::newton_cg`]: conjugate gradients on `K`
//!   preconditioned by the factor of `K₊`, stopped at the first direction of
//!   negative curvature (truncated, or line-search, Newton–CG;
//!   `nocedal-wright-2006` algorithm 7.1). Its first iterate is the step of
//!   `K₊`, so it can only improve on it in the model `K`;
//! - [`FallbackOptions::trust`]: the same iteration kept within a radius in
//!   the norm of `K₊` (Steihaug 1983; Toint 1981; `nocedal-wright-2006`
//!   algorithm 7.2), going to the boundary along a direction of negative
//!   curvature when it meets one;
//! - [`FallbackOptions::negative_curvature`]: the step searched along the
//!   curve `x + α² d + α s`, `s` a direction of negative curvature of `K`
//!   found by the same iteration (Moré & Sorensen 1979);
//! - [`FallbackOptions::partial`]: only the bricks with strongly negative
//!   curvature clamped, the others kept exact, before `K₊` is tried;
//! - [`FallbackOptions::continuation`]: a shift that shrinks with the
//!   unbalanced force, `K + σ₀ (|r|/|r₀|) D`, at every iteration
//!   (Levenberg–Marquardt with the shift proportional to the residual,
//!   Yamashita & Fukushima 2001; with `D` the lumped mass, pseudo-transient
//!   continuation, Kelley & Keyes 1998).

use std::sync::atomic::{AtomicU64, Ordering};

use nalgebra::Vector3;

use super::counters::{self, Counter};
use super::newton::{ShiftMetric, MAX_HALVINGS, POTENTIAL_RESOLUTION, SUFFICIENT_DECREASE};
use super::solid::{Curvature, SolidError};
use super::sparse::{BlockMatrix, Held};
use super::system::System;

/// The round's ways of stepping where `K` is not positive definite; each is
/// off unless set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FallbackOptions {
    /// Diagnose, at each failure of `K`, which bricks and which of their
    /// parts are indefinite and how much curvature the positive stiffness
    /// adds along its step ([`super::indefinite`]); changes no result.
    pub why: bool,
    /// Truncated Newton–CG on `K`, preconditioned by `K₊`.
    pub newton_cg: bool,
    /// Steihaug–Toint: the Newton–CG step within a radius in the norm of
    /// `K₊`, the radius set by the line search (see [`TrustRadius`]).
    pub trust: bool,
    /// The curvilinear search along a direction of negative curvature.
    pub negative_curvature: bool,
    /// Clamp only the bricks with an eigenvalue below minus
    /// [`PARTIAL_LADDER`]'s fractions of their mean diagonal, before the
    /// positive stiffness.
    pub partial: bool,
    /// The shift that shrinks with the unbalanced force.
    pub continuation: Option<Continuation>,
    /// Step with `K + t (K₊ − K)`, a fraction `t` of the clamp, for the
    /// smallest `t` of a ladder that factorises (see [`blend_start`]).
    pub blend: bool,
}

impl FallbackOptions {
    /// Whether the step is improved by conjugate gradients on `K`.
    pub fn uses_cg(&self) -> bool {
        self.newton_cg || self.trust || self.negative_curvature
    }
}

/// [`FallbackOptions::continuation`]: `K + σ D` with `σ = size · |r| / |r₀|`
/// (capped at `size`), `|r|` the largest unbalanced force and `r₀` the one
/// at the search's start; `D` the identity (`size` in N/m) or the lumped
/// mass (`size` in 1/s², `1/τ²`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Continuation {
    pub metric: ShiftMetric,
    pub size: f64,
}

/// Fractions of a brick's mean diagonal below whose negative a brick's
/// smallest eigenvalue must fall for [`FallbackOptions::partial`] to clamp
/// it, tried in turn; then every indefinite brick is clamped (the positive
/// stiffness).
pub const PARTIAL_LADDER: [f64; 2] = [0.1, 0.01];

/// The first fraction of the clamp [`FallbackOptions::blend`] tries in a
/// search, the factor it is raised by after each failed factorisation, and
/// the smallest it starts from.
pub const BLEND_FIRST: f64 = 1.0 / 16.0;
pub const BLEND_GROWTH: f64 = 4.0;
pub const BLEND_SMALLEST: f64 = 1.0 / 1024.0;

/// The fraction [`FallbackOptions::blend`] tries first: [`BLEND_FIRST`]
/// in a search's first fallback, then a quarter of the last that
/// factorised, not below [`BLEND_SMALLEST`].
pub fn blend_start(last: f64) -> f64 {
    if last > 0.0 {
        (last / BLEND_GROWTH).max(BLEND_SMALLEST)
    } else {
        BLEND_FIRST
    }
}

/// Overwrites `out` (of the system's pattern) with `(1 − t) K + t K₊`.
pub fn blend(exact: &BlockMatrix, positive: &BlockMatrix, t: f64, out: &mut BlockMatrix) {
    out.clear();
    for (row, column, block) in exact.blocks() {
        out.add(row, column, &(block * (1.0 - t)));
    }
    for (row, column, block) in positive.blocks() {
        out.add(row, column, &(block * t));
    }
}

/// Conjugate-gradient iterations on `K` at most, per step.
pub const CG_ITERATIONS: usize = 40;

/// Shifts [`FallbackOptions::continuation`] tries, raised fourfold each
/// time, before the positive stiffness (with the shift added). The first
/// is `σ` times a quarter of the raise that last factorised in the search
/// (at least `σ`).
pub const CONTINUATION_TRIES: usize = 4;

/// The radius of [`FallbackOptions::trust`], in the norm of `K₊`
/// (`‖z‖² = zᵀ K₊ z`, joules): unlimited at a search's start; after a step
/// the line search shortened to `s`, `s` times the step's norm; doubled
/// after a full step that reached it.
#[derive(Clone, Copy, Debug)]
pub struct TrustRadius(pub f64);

impl Default for TrustRadius {
    fn default() -> Self {
        Self(f64::INFINITY)
    }
}

impl TrustRadius {
    /// The radius after a step of `norm` that reached the boundary or not,
    /// of which the line search took the fraction `scale`.
    pub fn update(&mut self, norm: f64, boundary: bool, scale: f64) {
        if scale < 1.0 {
            self.0 = scale * norm;
        } else if boundary {
            self.0 *= 2.0;
        }
    }
}

/// A solve with a kept factor: `K₊⁻¹ v`, or `None` when it fails.
pub type Solve<'a> = dyn FnMut(&[Vector3<f64>]) -> Option<Vec<Vector3<f64>>> + 'a;

/// A shape a search accepted, and the fraction of the step taken.
pub type Accepted = (Vec<Vector3<f64>>, f64);

fn mask(vector: &mut [Vector3<f64>], held: &[Held]) {
    for (value, flags) in vector.iter_mut().zip(held) {
        for axis in 0..3 {
            if flags[axis] {
                value[axis] = 0.0;
            }
        }
    }
}

fn dot(a: &[Vector3<f64>], b: &[Vector3<f64>]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x.dot(y)).sum()
}

fn axpy(y: &mut [Vector3<f64>], alpha: f64, x: &[Vector3<f64>]) {
    for (y, x) in y.iter_mut().zip(x) {
        *y += x * alpha;
    }
}

/// What [`steihaug`] found.
#[derive(Clone, Debug)]
pub struct CgStep {
    /// The step.
    pub step: Vec<Vector3<f64>>,
    /// A direction of negative curvature of `K` met, with `pᵀ K p` (J); the
    /// direction is not yet oriented downhill.
    pub negative: Option<(Vec<Vector3<f64>>, f64)>,
    /// Iterations taken, each one product with `K` and one solve with the
    /// factor of `K₊`.
    pub iterations: usize,
    /// Whether the step ended on the radius.
    pub boundary: bool,
    /// The step's norm in `K₊`, `√(zᵀ K₊ z)`.
    pub norm: f64,
}

/// Preconditioned conjugate gradients on `K z = b`, `b` the downhill force,
/// preconditioned by `K₊` through `solve` (`K₊⁻¹ v`), starting from
/// `first = K₊⁻¹ b`, the positive stiffness's own step. Stopped when the
/// preconditioned residual has fallen to `tolerance` of its first size,
/// after `max_iterations`, at the radius (if one is given), or at a
/// direction of negative curvature: there the iterate so far is returned,
/// or, with a radius, the iterate carried along that direction to the
/// boundary (Steihaug). A first direction of negative curvature returns
/// `first` itself (or, with a radius, `first` cut to it). Every iterate is
/// a descent direction of the potential whose Hessian is `K`. `None` when
/// a solve fails.
#[allow(clippy::too_many_arguments)]
pub fn steihaug(
    stiffness: &BlockMatrix,
    downhill: &[Vector3<f64>],
    held: &[Held],
    first: &[Vector3<f64>],
    solve: &mut Solve<'_>,
    tolerance: f64,
    max_iterations: usize,
    radius: Option<f64>,
) -> Option<CgStep> {
    let count = downhill.len();
    let mut r = downhill.to_vec();
    mask(&mut r, held);
    let mut y = first.to_vec();
    mask(&mut y, held);
    let mut p = y.clone();
    let mut ry = dot(&r, &y);
    let start = ry;
    let mut z = vec![Vector3::zeros(); count];
    // ‖z‖², zᵀ K₊ p and ‖p‖² in the norm of K₊, by their recurrences
    // (Conn, Gould & Toint 2000, §7.5.1).
    let (mut zz, mut zp, mut pp) = (0.0, 0.0, ry);
    let mut found = CgStep {
        step: Vec::new(),
        negative: None,
        iterations: 0,
        boundary: false,
        norm: 0.0,
    };
    if start.is_nan() || start <= 0.0 {
        found.step = z;
        return Some(found);
    }
    // The step from z along p to the radius: the positive root of
    // ‖z + τ p‖² = Δ².
    let to_boundary = |zz: f64, zp: f64, pp: f64, delta: f64| -> f64 {
        let disc = (zp * zp + pp * (delta * delta - zz)).max(0.0);
        (-zp + disc.sqrt()) / pp
    };
    for iteration in 0..max_iterations {
        let mut kp = stiffness.multiply(&p);
        mask(&mut kp, held);
        let curvature = dot(&p, &kp);
        found.iterations = iteration + 1;
        if curvature.is_nan() || curvature <= 0.0 {
            found.negative = Some((p.clone(), curvature));
            match radius {
                Some(delta) if delta.is_finite() => {
                    let tau = to_boundary(zz, zp, pp, delta);
                    axpy(&mut z, tau, &p);
                    zz = delta * delta;
                    found.boundary = true;
                }
                _ if iteration == 0 => {
                    z = p;
                    zz = pp;
                }
                _ => {}
            }
            found.step = z;
            found.norm = zz.max(0.0).sqrt();
            return Some(found);
        }
        let alpha = ry / curvature;
        let zz_next = zz + 2.0 * alpha * zp + alpha * alpha * pp;
        if let Some(delta) = radius.filter(|delta| delta.is_finite()) {
            if zz_next >= delta * delta {
                let tau = to_boundary(zz, zp, pp, delta);
                axpy(&mut z, tau, &p);
                found.step = z;
                found.norm = delta;
                found.boundary = true;
                return Some(found);
            }
        }
        axpy(&mut z, alpha, &p);
        zz = zz_next;
        axpy(&mut r, -alpha, &kp);
        y = solve(&r)?;
        mask(&mut y, held);
        let ry_next = dot(&r, &y);
        if ry_next <= tolerance * tolerance * start {
            break;
        }
        let beta = ry_next / ry;
        ry = ry_next;
        zp = beta * (zp + alpha * pp);
        pp = ry + beta * beta * pp;
        for node in 0..count {
            p[node] = y[node] + p[node] * beta;
        }
    }
    found.step = z;
    found.norm = zz.max(0.0).sqrt();
    Some(found)
}

/// The forcing term of the Newton–CG step: the fraction of its first size
/// the preconditioned residual must fall to, `min(½, √(|r|/1 N))`, `|r|`
/// the largest unbalanced force (`nocedal-wright-2006` §7.1's choice, which
/// gives superlinear convergence).
pub fn forcing(largest: f64) -> f64 {
    largest.sqrt().min(0.5)
}

/// A direction of negative curvature `s` (with `sᵀ K s = curvature < 0`),
/// oriented downhill against `downhill` (`gᵀ s ≤ 0`) and scaled to the
/// size of `step` in the norm of `K₊` (`step_norm`, with
/// `s_positive = sᵀ K₊ s`); with the scaled `sᵀ K s`.
pub fn oriented(
    direction: &[Vector3<f64>],
    curvature: f64,
    downhill: &[Vector3<f64>],
    step_norm: f64,
    s_positive: f64,
) -> Option<(Vec<Vector3<f64>>, f64)> {
    if s_positive.is_nan()
        || s_positive <= 0.0
        || step_norm.is_nan()
        || step_norm <= 0.0
        || curvature >= 0.0
    {
        return None;
    }
    let sign = if dot(downhill, direction) >= 0.0 {
        1.0
    } else {
        -1.0
    };
    let scale = sign * step_norm / s_positive.sqrt();
    let s: Vec<Vector3<f64>> = direction.iter().map(|v| v * scale).collect();
    Some((s, curvature * scale * scale))
}

/// The work of this round's ways, counted as [`super::counters`] counts the
/// search's: one relaxed atomic addition each, changing no result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Work {
    /// Steps improved by conjugate gradients, and their iterations.
    CgSteps,
    CgIterations,
    /// Directions of negative curvature met, steps that ended on the trust
    /// radius, and steps taken along the curve.
    NegativeFound,
    BoundaryStops,
    CurvedSteps,
    /// Partial clampings tried and those that factorised.
    PartialTries,
    PartialSteps,
    /// Blended stiffnesses tried and those that factorised.
    BlendTries,
    BlendSteps,
}

pub const WORKS: usize = 9;

static WORK: [AtomicU64; WORKS] = [const { AtomicU64::new(0) }; WORKS];

pub(crate) fn count(work: Work) {
    add(work, 1);
}

fn add(work: Work, amount: u64) {
    WORK[work as usize].fetch_add(amount, Ordering::Relaxed);
}

/// The counts of [`Work`] so far, in its order.
pub fn work() -> [u64; WORKS] {
    std::array::from_fn(|index| WORK[index].load(Ordering::Relaxed))
}

/// The counts of [`work`] as text, since `earlier`.
pub fn describe_work(now: &[u64; WORKS], earlier: &[u64; WORKS]) -> String {
    let d = |index: usize| now[index] - earlier[index];
    format!(
        "fallback work: CG steps {} ({} iterations), negative curvature met {}, on the radius {}, \
         curved steps {}, partial clampings {} (factorised {}), blends {} (factorised {})",
        d(0),
        d(1),
        d(2),
        d(3),
        d(4),
        d(5),
        d(6),
        d(7),
        d(8)
    )
}

/// A step improved by [`improve`].
pub struct Improved {
    pub step: Vec<Vector3<f64>>,
    /// A direction of negative curvature and its `sᵀ K s`, for
    /// [`curvilinear_search`] ([`FallbackOptions::negative_curvature`]).
    pub curve: Option<(Vec<Vector3<f64>>, f64)>,
    /// The step's norm in `K₊` and whether it ended on the trust radius.
    pub norm: f64,
    pub boundary: bool,
}

/// The step of the positive stiffness `positive`, `step`, improved as
/// `options` asks by conjugate gradients on the exact stiffness `exact`,
/// preconditioned by the factor of `positive` (`solve`); `largest` is the
/// largest unbalanced force. The improved step is kept only if it points
/// downhill; otherwise `step` is. `None` when a solve fails.
#[allow(clippy::too_many_arguments)]
pub fn improve(
    exact: &BlockMatrix,
    positive: &BlockMatrix,
    downhill: &[Vector3<f64>],
    held: &[Held],
    step: &[Vector3<f64>],
    largest: f64,
    options: &FallbackOptions,
    radius: TrustRadius,
    solve: &mut Solve<'_>,
) -> Option<Improved> {
    let radius = options.trust.then_some(radius.0);
    let found = steihaug(
        exact,
        downhill,
        held,
        step,
        solve,
        forcing(largest),
        CG_ITERATIONS,
        radius,
    )?;
    count(Work::CgSteps);
    add(Work::CgIterations, found.iterations as u64);
    if found.negative.is_some() {
        count(Work::NegativeFound);
    }
    let along_positive = |v: &[Vector3<f64>]| -> f64 {
        let mut product = positive.multiply(v);
        mask(&mut product, held);
        dot(v, &product)
    };
    let use_cg = options.newton_cg || options.trust;
    let (chosen, norm, boundary) = if use_cg && dot(downhill, &found.step) > 0.0 {
        (found.step, found.norm, found.boundary)
    } else {
        (step.to_vec(), along_positive(step).max(0.0).sqrt(), false)
    };
    if boundary {
        count(Work::BoundaryStops);
    }
    let curve = match (&found.negative, options.negative_curvature) {
        (Some((direction, curvature)), true) => oriented(
            direction,
            *curvature,
            downhill,
            norm,
            along_positive(direction),
        ),
        _ => None,
    };
    Some(Improved {
        step: chosen,
        curve,
        norm,
        boundary,
    })
}

/// The search along the curve `x + α² d + α s` (Moré & Sorensen 1979), `d`
/// a descent step with slope `slope` (`gᵀ d < 0`) and `s` a direction of
/// negative curvature with `gᵀ s ≤ 0` and `sᵀ K s = curvature < 0`: `α`
/// halved from 1 until the potential falls by at least
/// [`SUFFICIENT_DECREASE`] of `α² (gᵀ d + ½ sᵀ K s)`. The accepted shape and
/// `α²`; `None` when no `α` is accepted before the decrease asked for falls
/// below what the potential resolves (the ordinary line search along `d`
/// then decides).
#[allow(clippy::too_many_arguments)]
pub fn curvilinear_search(
    system: &System<'_>,
    x: &[Vector3<f64>],
    step: &[Vector3<f64>],
    direction: &[Vector3<f64>],
    slope: f64,
    curvature: f64,
    energy: f64,
    potential: &dyn Fn(f64, &[Vector3<f64>]) -> f64,
) -> Result<Option<Accepted>, SolidError> {
    let start = potential(energy, x);
    let size = start.abs().max(energy.abs());
    let noise = 8.0 * f64::EPSILON * size;
    let resolution = POTENTIAL_RESOLUTION * size;
    let model = slope + 0.5 * curvature;
    let mut alpha: f64 = 1.0;
    for _ in 0..MAX_HALVINGS {
        let square = alpha * alpha;
        let required = SUFFICIENT_DECREASE * square * model;
        if required.abs() < resolution {
            return Ok(None);
        }
        let trial: Vec<Vector3<f64>> = x
            .iter()
            .zip(step)
            .zip(direction)
            .map(|((p, d), s)| p + d * square + s * alpha)
            .collect();
        counters::count(Counter::LineSearchTrials);
        counters::count(Counter::ForceEvaluations);
        match system.evaluate(&trial, None, Curvature::Exact) {
            Ok(candidate) => {
                if potential(candidate.energy, &trial) <= start + required + noise {
                    count(Work::CurvedSteps);
                    return Ok(Some((trial, square)));
                }
            }
            Err(SolidError::Deformation { .. }) => {}
            Err(error) => return Err(error),
        }
        alpha *= 0.5;
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A diagonal matrix with the given entries on one node each (x only;
    /// y and z held).
    fn diagonal(values: &[f64]) -> (BlockMatrix, Vec<Held>) {
        let groups: Vec<[usize; 1]> = (0..values.len()).map(|node| [node]).collect();
        let mut matrix = BlockMatrix::for_elements(values.len(), &groups);
        for (node, value) in values.iter().enumerate() {
            let mut block = nalgebra::Matrix3::identity();
            block[(0, 0)] = *value;
            matrix.add(node, node, &block);
        }
        (matrix, vec![[false, true, true]; values.len()])
    }

    fn along_x(values: &[f64]) -> Vec<Vector3<f64>> {
        values.iter().map(|v| Vector3::new(*v, 0.0, 0.0)).collect()
    }

    #[test]
    fn newton_cg_preconditioned_by_the_positive_part_reaches_the_newton_step(
    ) -> Result<(), &'static str> {
        // K = diag(2, 0.5, 3), positive definite; K₊ = diag(2, 2, 3) (a
        // clamp that overstates the second entry's curvature).
        let (exact, held) = diagonal(&[2.0, 0.5, 3.0]);
        let positive = [2.0, 2.0, 3.0];
        let b = along_x(&[1.0, 1.0, 1.0]);
        let mut solve = |r: &[Vector3<f64>]| {
            Some(
                r.iter()
                    .zip(&positive)
                    .map(|(v, k)| v / *k)
                    .collect::<Vec<_>>(),
            )
        };
        let first = solve(&b).unwrap_or_default();
        let found = steihaug(&exact, &b, &held, &first, &mut solve, 1e-12, 10, None);
        let found = found.ok_or("a solve failed")?;
        assert!(found.negative.is_none());
        let expected = [0.5, 2.0, 1.0 / 3.0];
        for (got, want) in found.step.iter().zip(expected) {
            assert!((got.x - want).abs() < 1e-12, "{} against {want}", got.x);
        }
        Ok(())
    }

    #[test]
    fn negative_curvature_stops_the_iteration_with_a_descent_step() -> Result<(), &'static str> {
        // K = diag(2, −1, 3): indefinite; K₊ = diag(2, 1, 3).
        let (exact, held) = diagonal(&[2.0, -1.0, 3.0]);
        let positive = [2.0, 1.0, 3.0];
        let b = along_x(&[1.0, 1.0, 1.0]);
        let mut solve = |r: &[Vector3<f64>]| {
            Some(
                r.iter()
                    .zip(&positive)
                    .map(|(v, k)| v / *k)
                    .collect::<Vec<_>>(),
            )
        };
        let first = solve(&b).unwrap_or_default();
        let found = steihaug(&exact, &b, &held, &first, &mut solve, 1e-12, 10, None);
        let found = found.ok_or("a solve failed")?;
        assert!(found.negative.is_some());
        assert!(dot(&found.step, &b) > 0.0, "a descent direction");
        // With a radius the step ends on it.
        let found = steihaug(&exact, &b, &held, &first, &mut solve, 1e-12, 10, Some(0.5));
        let found = found.ok_or("a solve failed")?;
        assert!(found.boundary);
        let norm: f64 = found
            .step
            .iter()
            .zip(&positive)
            .map(|(v, k)| v.x * v.x * k)
            .sum::<f64>()
            .sqrt();
        assert!((norm - 0.5).abs() < 1e-12, "{norm}");
        Ok(())
    }
}
