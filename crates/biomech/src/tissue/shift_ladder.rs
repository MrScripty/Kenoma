//! Round SOLVE2: the Levenberg–Marquardt shift's tries made with fewer
//! failed factorisations, choosing the same shift.
//!
//! With [`super::fallback::FallbackOptions::continuation`] each iteration
//! tries `K + σᵢ I` for the rungs `σ₀ < σ₁ < … < σ₃` (each four times the
//! last) and takes the first that factorises: the smallest rung at which
//! the shifted stiffness is positive definite on the free coordinates.
//! Round SOLVE1 measured that 57 % of these factorisations fail, and a
//! failed factorisation is wasted work.
//!
//! Positive definiteness is monotone in the shift: `K + σI` is positive
//! definite exactly when `σ > −λ_min(K)`. So the rung the search takes is
//! fixed by `λ_min(K)`, and a search that knows a bound on `λ_min(K)` can
//! skip the rungs that must fail without factorising them:
//!
//! - a rung that fails rules out every rung below it;
//! - a factor of `A = K + σⱼ I` gives an upper bound on `λ_min(K)`
//!   cheaply: the largest Ritz value `θ` of a few Lanczos steps on `A⁻¹`
//!   (each one solve with the factor) is at most `λ_max(A⁻¹) = 1/λ_min(A)`
//!   (the Ritz values of a symmetric matrix lie inside its spectrum,
//!   `golub-van-loan-2013` section 10.1), so `λ_min(K) ≤ 1/θ − σⱼ`, and
//!   every rung `σᵢ ≤ σⱼ − 1/θ` (less a margin for rounding) is certainly
//!   not positive definite.
//!
//! The search starts at the rung the last iteration's bound predicts,
//! moves up past rungs that fail, and down from one that factorises until
//! the rung below it has failed or is ruled out by the bound. It takes the
//! same rung the plain search takes, so the step is the same, bit for bit;
//! only the order of the tries and their number change. When the bound
//! cannot rule a rung out, that rung is factorised, as before.

use nalgebra::{DMatrix, SymmetricEigen, Vector3};

use super::counters::{self, Counter};
use super::sparse::Held;

/// Lanczos steps at most when a rung below is to be ruled out.
const CERTIFY_STEPS: usize = 12;

/// Lanczos steps at most when only the estimate for the next iteration is
/// wanted (the rung below has failed already, or there is none).
const ESTIMATE_STEPS: usize = 2;

/// The Lanczos estimate is taken as settled when its largest Ritz value
/// changes by less than this fraction in one step.
const SETTLED: f64 = 1e-3;

/// A rung is ruled out only when the bound puts it below positive
/// definiteness by this fraction of the rung's shift ...
const RELATIVE_MARGIN: f64 = 1e-3;

/// ... plus this fraction of the stiffness's largest diagonal entry: well
/// above the rounding a Cholesky factorisation's decision is subject to
/// (about `n u ‖K‖` for `n` unknowns, `u` the unit roundoff:
/// 25,000 × 1.1 × 10⁻¹⁶ ≈ 3 × 10⁻¹²), so that a rung ruled out is one
/// the factorisation would also have rejected.
const ABSOLUTE_MARGIN: f64 = 1e-10;

/// A factorised matrix that solves.
pub(super) trait Solves {
    /// `A⁻¹ b` on the free coordinates, zero on the held; `None` when the
    /// solution is not finite.
    fn solve(&self, rhs: &[Vector3<f64>]) -> Option<Vec<Vector3<f64>>>;
}

#[cfg(not(target_arch = "wasm32"))]
impl Solves for super::direct::Factor {
    fn solve(&self, rhs: &[Vector3<f64>]) -> Option<Vec<Vector3<f64>>> {
        super::direct::Factor::solve(self, rhs)
    }
}

/// What the searches have learnt of the stiffness's lowest eigenvalue,
/// kept from one iteration to the next.
#[derive(Clone, Debug, Default)]
pub(super) struct LowestMode {
    /// The last Lanczos estimate's Ritz vector: the next estimate's start.
    vector: Vec<Vector3<f64>>,
    /// An upper bound on the lowest eigenvalue, N/m, of the stiffness of
    /// the iteration it was found in: the next iteration's prediction.
    bound: Option<f64>,
}

/// The rung a ladder search took, its step and its factor; `None` when no
/// rung factorised.
pub(super) struct Found<F> {
    pub rung: usize,
    pub step: Vec<Vector3<f64>>,
    pub factor: F,
}

/// Searches the rungs `sizes` (increasing shifts, N/m) for the smallest
/// whose shifted stiffness factorises: [`Found`] with that rung, or `None`
/// when none does, as trying them in order would find. `attempt(size)`
/// factorises the stiffness shifted by `size`, `None` when it is not
/// positive definite; `largest_diagonal()` is the stiffness's largest
/// diagonal entry (asked for only when a rung is to be ruled out).
pub(super) fn search<F: Solves>(
    sizes: &[f64],
    mode: &mut LowestMode,
    held: &[Held],
    rhs: &[Vector3<f64>],
    mut largest_diagonal: impl FnMut() -> f64,
    mut attempt: impl FnMut(f64) -> Option<F>,
) -> Option<Found<F>> {
    let count = sizes.len();
    if count == 0 {
        return None;
    }
    // `low`: the highest rung known to fail (none: `None`); `high`: the
    // lowest known to factorise (`count`: none known).
    let mut low: Option<usize> = None;
    let mut high = count;
    let mut found: Option<Found<F>> = None;
    // The bound on this iteration's lowest eigenvalue.
    let mut bound = f64::INFINITY;
    let mut diagonal: Option<f64> = None;
    let mut next = match mode.bound {
        Some(predicted) => sizes
            .iter()
            .position(|&size| size + predicted > 0.0)
            .unwrap_or(count - 1),
        None => 0,
    };
    let above = |low: Option<usize>| low.map_or(0, |low| low + 1);
    while above(low) < high {
        let rung = next.clamp(above(low), high - 1);
        counters::count(Counter::ShiftedAttempts);
        let tried = attempt(sizes[rung]).and_then(|factor| {
            let step = factor.solve(rhs)?;
            Some((factor, step))
        });
        let Some((factor, step)) = tried else {
            counters::count(Counter::ShiftedFailures);
            low = Some(rung);
            // A failed rung: the lowest eigenvalue is at most minus its
            // shift.
            bound = bound.min(-sizes[rung]);
            next = rung + 1;
            continue;
        };
        high = rung;
        // The rung below that is still in doubt, if any, and the Ritz value
        // that rules it out.
        let doubt = (above(low) < rung).then(|| rung - 1);
        let needed = doubt.and_then(|below| {
            let diagonal = *diagonal.get_or_insert_with(&mut largest_diagonal);
            let margin = RELATIVE_MARGIN * sizes[below] + ABSOLUTE_MARGIN * diagonal;
            let gap = sizes[rung] - sizes[below] - margin;
            (gap > 0.0).then(|| 1.0 / gap)
        });
        let steps = if doubt.is_some() {
            CERTIFY_STEPS
        } else {
            ESTIMATE_STEPS
        };
        if let Some((theta, vector)) = lanczos(&factor, held, &mode.vector, steps, needed) {
            mode.vector = vector;
            if theta > 0.0 {
                bound = bound.min(1.0 / theta - sizes[rung]);
            }
            if let (Some(needed), Some(below)) = (needed, doubt) {
                if theta >= needed {
                    // Every rung below is ruled out.
                    counters::add(
                        Counter::ShiftsRuledOut,
                        (below + 1 - above(low)) as u64,
                    );
                    low = Some(below);
                }
            }
        }
        found = Some(Found { rung, step, factor });
        next = rung.saturating_sub(1);
    }
    mode.bound = bound.is_finite().then_some(bound);
    match found {
        Some(found) if found.rung == high => {
            counters::count(Counter::ShiftedSteps);
            Some(found)
        }
        _ => None,
    }
}

/// Free coordinates' sum of products.
fn dot(a: &[Vector3<f64>], b: &[Vector3<f64>]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a.dot(b)).sum()
}

/// The largest Ritz value of at most `steps` Lanczos steps on `factor`'s
/// inverse, started from `start` (or a fixed pseudo-random vector), with
/// its Ritz vector. Stops early once the Ritz value reaches `needed`, or
/// settles. `None` when a solve fails.
fn lanczos<F: Solves>(
    factor: &F,
    held: &[Held],
    start: &[Vector3<f64>],
    steps: usize,
    needed: Option<f64>,
) -> Option<(f64, Vec<Vector3<f64>>)> {
    let mask = |vector: &mut [Vector3<f64>]| {
        for (value, flags) in vector.iter_mut().zip(held) {
            for axis in 0..3 {
                if flags[axis] {
                    value[axis] = 0.0;
                }
            }
        }
    };
    let mut first: Vec<Vector3<f64>> = if start.len() == held.len() {
        start.to_vec()
    } else {
        Vec::new()
    };
    mask(&mut first);
    if dot(&first, &first) <= 0.0 {
        // A fixed pseudo-random start, so that runs repeat.
        let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        };
        first = (0..held.len())
            .map(|_| Vector3::new(next(), next(), next()))
            .collect();
        mask(&mut first);
    }
    let norm = dot(&first, &first).sqrt();
    if norm <= 0.0 {
        return None;
    }
    for value in &mut first {
        *value /= norm;
    }
    let mut basis = vec![first];
    let (mut alphas, mut betas) = (Vec::new(), Vec::new());
    let mut previous = 0.0_f64;
    for step in 0..steps.max(1) {
        counters::count(Counter::CertificateSolves);
        let mut w = factor.solve(&basis[step])?;
        let alpha = dot(&w, &basis[step]);
        alphas.push(alpha);
        // Full reorthogonalisation, twice ("twice is enough").
        for _ in 0..2 {
            for vector in &basis {
                let c = dot(&w, vector);
                for (w, v) in w.iter_mut().zip(vector) {
                    *w -= c * v;
                }
            }
        }
        let size = alphas.len();
        let tridiagonal = DMatrix::from_fn(size, size, |i, j| {
            if i == j {
                alphas[i]
            } else if i + 1 == j {
                betas[i]
            } else if j + 1 == i {
                betas[j]
            } else {
                0.0
            }
        });
        let eigen = SymmetricEigen::new(tridiagonal);
        let (top, theta) = eigen
            .eigenvalues
            .iter()
            .copied()
            .enumerate()
            .fold((0, f64::NEG_INFINITY), |best, (i, value)| {
                if value > best.1 {
                    (i, value)
                } else {
                    best
                }
            });
        let beta = dot(&w, &w).sqrt();
        let reached = needed.is_some_and(|needed| theta >= needed);
        let settled = step > 0 && (theta - previous).abs() <= SETTLED * theta.abs();
        let exhausted = !(beta > 1e-12 * theta.abs()) || step + 1 >= steps.max(1);
        if reached || settled || exhausted {
            let mut ritz = vec![Vector3::zeros(); held.len()];
            for (k, vector) in basis.iter().enumerate() {
                let weight = eigen.eigenvectors[(k, top)];
                for (r, v) in ritz.iter_mut().zip(vector) {
                    *r += weight * v;
                }
            }
            return theta.is_finite().then_some((theta, ritz));
        }
        previous = theta;
        betas.push(beta);
        basis.push(w.into_iter().map(|w| w / beta).collect());
    }
    None
}

#[cfg(test)]
mod tests {
    use nalgebra::{DMatrix, DVector};

    use super::*;

    /// A dense symmetric matrix solved on its free coordinates, for the
    /// tests.
    struct Dense(DMatrix<f64>, Vec<Held>);

    impl Solves for Dense {
        fn solve(&self, rhs: &[Vector3<f64>]) -> Option<Vec<Vector3<f64>>> {
            let free: Vec<usize> = (0..rhs.len() * 3)
                .filter(|&i| !self.1[i / 3][i % 3])
                .collect();
            let reduced = DMatrix::from_fn(free.len(), free.len(), |i, j| self.0[(free[i], free[j])]);
            let b = DVector::from_fn(free.len(), |i, _| rhs[free[i] / 3][free[i] % 3]);
            let x = reduced.cholesky()?.solve(&b);
            let mut out = vec![Vector3::zeros(); rhs.len()];
            for (i, &coordinate) in free.iter().enumerate() {
                out[coordinate / 3][coordinate % 3] = x[i];
            }
            Some(out)
        }
    }

    /// A symmetric matrix of `nodes` nodes with eigenvalues `lowest`, then
    /// spread up to 1,000.
    fn matrix(nodes: usize, lowest: f64) -> DMatrix<f64> {
        let n = 3 * nodes;
        let mut state: u64 = 7;
        let mut next = move || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            (state >> 11) as f64 / (1u64 << 53) as f64 - 0.5
        };
        let q = DMatrix::from_fn(n, n, |_, _| next()).qr().q();
        let values = DVector::from_fn(n, |i, _| {
            if i == 0 {
                lowest
            } else {
                lowest.abs() + 1.0 + 1000.0 * i as f64 / n as f64
            }
        });
        &q * DMatrix::from_diagonal(&values) * q.transpose()
    }

    /// The plain search: each rung in order until one factorises.
    fn plain(k: &DMatrix<f64>, sizes: &[f64]) -> Option<usize> {
        sizes.iter().position(|&size| {
            (k + DMatrix::identity(k.nrows(), k.ncols()) * size)
                .cholesky()
                .is_some()
        })
    }

    #[test]
    fn the_ladder_takes_the_rung_the_plain_search_takes_with_fewer_failures() {
        let nodes = 8;
        let held = vec![[false; 3]; nodes];
        let rhs: Vec<Vector3<f64>> = (0..nodes)
            .map(|n| Vector3::new(1.0, n as f64, -0.5))
            .collect();
        let mut mode = LowestMode::default();
        let mut plain_attempts = 0;
        let mut ladder_attempts = 0;
        // A lowest eigenvalue drifting down and up over the iterations, and
        // a base shift shrinking, as in a search.
        for (iteration, lowest) in [-3.0, -3.5, -4.0, -6.0, -20.0, -90.0, -2.0, 5.0, -3.1]
            .into_iter()
            .enumerate()
        {
            let k = matrix(nodes, lowest);
            let base = 4.0 / (1.0 + iteration as f64);
            let sizes: Vec<f64> = (0..4).map(|i| base * 4f64.powi(i)).collect();
            let expected = plain(&k, &sizes);
            plain_attempts += expected.map_or(sizes.len(), |rung| rung + 1);
            let found = search(&sizes, &mut mode, &held, &rhs, || 1000.0, |size| {
                ladder_attempts += 1;
                let shifted = &k + DMatrix::identity(3 * nodes, 3 * nodes) * size;
                shifted.clone().cholesky().map(|_| Dense(shifted, held.clone()))
            });
            assert_eq!(found.as_ref().map(|found| found.rung), expected, "{lowest}");
            if let Some(found) = found {
                let shifted = &k + DMatrix::identity(3 * nodes, 3 * nodes) * sizes[found.rung];
                let Some(step) = Dense(shifted, held.clone()).solve(&rhs) else {
                    panic!("the shifted matrix solves");
                };
                assert_eq!(step, found.step);
            }
        }
        assert!(ladder_attempts < plain_attempts, "{ladder_attempts} {plain_attempts}");
    }

    #[test]
    fn a_ritz_value_bounds_the_largest_eigenvalue_of_the_inverse() {
        let nodes = 6;
        let held = {
            let mut held = vec![[false; 3]; nodes];
            held[2] = [true, false, true];
            held
        };
        let k = matrix(nodes, 2.0);
        let Some((theta, _)) = lanczos(&Dense(k.clone(), held.clone()), &held, &[], 30, None) else {
            panic!("the estimate is made");
        };
        // On the free coordinates the largest eigenvalue of the inverse is
        // at most that of the whole matrix's.
        assert!(theta <= 1.0 / 2.0 * (1.0 + 1e-9), "{theta}");
        assert!(theta > 0.0);
    }
}
