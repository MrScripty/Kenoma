//! Round SOLVE2: the Levenberg–Marquardt shift's tries made with fewer
//! failed factorisations, choosing the same shift.
//!
//! With [`super::fallback::FallbackOptions::continuation`] each iteration
//! tries `K + σᵢ I` for the rungs `σ₀ < σ₁ < σ₂ < σ₃` (each four times the
//! last) and takes the first that factorises: the smallest rung at which
//! the shifted stiffness is positive definite on the free coordinates.
//! Round SOLVE1 measured that 57 % of these factorisations fail, and a
//! failed factorisation is wasted work.
//!
//! Positive definiteness is monotone in the shift: `K + σI` is positive
//! definite exactly when `σ > −λ_min(K)`. Any vector `x` gives an upper
//! bound on the lowest eigenvalue, its Rayleigh quotient
//! `ρ(x) = xᵀKx / xᵀx ≥ λ_min(K)` (`golub-van-loan-2013` section 8.1), so
//! every rung with `σᵢ ≤ −ρ(x)` (less a margin for rounding) cannot
//! factorise and need not be tried. The search makes `x` a good
//! approximation of the lowest mode cheaply, before any factorisation of
//! this iteration: it starts from the last iteration's `x` (the stiffness
//! changes little from one iteration to the next) and takes a few steps of
//! the locally optimal block preconditioned conjugate gradient method
//! (LOBPCG, `knyazev-2001`) with the last iteration's factor as the
//! preconditioner; each step is one product with `K` and one solve.
//!
//! The rungs below the bound are ruled out and the others tried in order,
//! as before: the rung taken is the plain search's, so the step is the
//! same, bit for bit; only failed factorisations are saved. An iteration
//! whose bound rules out every rung goes to the positive stiffness without
//! a factorisation, as the plain search does after four failed ones.
//!
//! A first form of this round, built and measured, predicted the rung from
//! the last iteration's bound and ruled out rungs below a factorised one by
//! Lanczos steps on its inverse; on the curl's first balance the rung taken
//! barely depends on the last iteration's (the force ratio that scales the
//! shift and the lowest eigenvalue both move), so it made more
//! factorisations than it saved (764 against 732) and was replaced by this
//! form (`docs/plans/accurate-arm-baseline/reports/
//! solve2-factorisations-and-iterations.md`, section 1).

use nalgebra::{DMatrix, SymmetricEigen, Vector3};

use super::counters::{self, Counter};
use super::sparse::Held;

/// LOBPCG steps at most in one iteration (SOLVE2's value).
const STEPS: usize = 4;

/// The steps stop once the bound moves by less than this fraction of
/// itself in one step: the rungs are a factor of four apart, so a bound
/// to within a percent decides nearly every rung it can.
const SETTLED: f64 = 1e-2;

/// Lane GPU8's measurement knobs: `KENOMA_SHIFT_STEPS` (at most this many
/// LOBPCG steps, [`STEPS`] unless given) and `KENOMA_SHIFT_SETTLE` (in
/// place of [`SETTLED`]; 0 never stops early). Neither changes the rung
/// taken, so neither changes a result: only how many rungs are ruled out
/// without a factorisation, and the products and solves spent on it.
fn steps_wanted() -> usize {
    static STEPS_WANTED: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *STEPS_WANTED.get_or_init(|| {
        std::env::var("KENOMA_SHIFT_STEPS")
            .ok()
            .and_then(|value| value.trim().parse().ok())
            .unwrap_or(STEPS)
    })
}

/// `KENOMA_SHIFT_AFTER_FAILURE`: at most this many more LOBPCG steps after
/// each rung that fails, before the next is tried ([`AFTER_FAILURE`]
/// unless given; 0 takes none).
fn after_failure_wanted() -> usize {
    static AFTER_WANTED: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *AFTER_WANTED.get_or_init(|| {
        std::env::var("KENOMA_SHIFT_AFTER_FAILURE")
            .ok()
            .and_then(|value| value.trim().parse().ok())
            .unwrap_or(AFTER_FAILURE)
    })
}

/// More LOBPCG steps after a failed rung (lane GPU8; 0: SOLVE2's search).
const AFTER_FAILURE: usize = 0;

fn settle_wanted() -> f64 {
    static SETTLE_WANTED: std::sync::OnceLock<f64> = std::sync::OnceLock::new();
    *SETTLE_WANTED.get_or_init(|| {
        std::env::var("KENOMA_SHIFT_SETTLE")
            .ok()
            .and_then(|value| value.trim().parse().ok())
            .unwrap_or(SETTLED)
    })
}

/// A rung is ruled out only when the bound puts it below positive
/// definiteness by this fraction of the rung's shift ...
const RELATIVE_MARGIN: f64 = 1e-3;

/// ... plus this fraction of the stiffness's largest diagonal entry: well
/// above the rounding a Cholesky factorisation's decision is subject to
/// (about `n u ‖K‖` for `n` unknowns, `u` the unit roundoff:
/// 25,000 × 1.1 × 10⁻¹⁶ ≈ 3 × 10⁻¹²), so that a rung ruled out is one the
/// factorisation would also have rejected.
const ABSOLUTE_MARGIN: f64 = 1e-10;

/// A vector on every node.
type Nodes = Vec<Vector3<f64>>;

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

/// The approximate lowest mode of the stiffness, kept from one iteration
/// (and one search) to the next as the next estimate's start.
#[derive(Clone, Debug, Default)]
pub(super) struct LowestMode {
    vector: Vec<Vector3<f64>>,
}

/// The rung a ladder search took, its step and its factor.
pub(super) struct Found<F> {
    pub rung: usize,
    pub step: Vec<Vector3<f64>>,
    pub factor: F,
}

/// Searches the rungs `sizes` (increasing shifts, N/m) for the smallest
/// whose shifted stiffness factorises: [`Found`] with that rung, or `None`
/// when none does, as trying them in order would find. `multiply(x)` is
/// the stiffness times `x`; `preconditioner` a factor of a matrix near the
/// stiffness, shifted to be positive definite (the last iteration's), if
/// there is one; `largest_diagonal()` the stiffness's largest diagonal
/// entry (asked for only when a rung may be ruled out); `attempt(size)`
/// factorises the stiffness shifted by `size`, `None` when it is not
/// positive definite.
#[allow(clippy::too_many_arguments)]
pub(super) fn search<F: Solves, P: Solves>(
    sizes: &[f64],
    mode: &mut LowestMode,
    held: &[Held],
    rhs: &[Vector3<f64>],
    mut multiply: impl FnMut(&[Vector3<f64>]) -> Vec<Vector3<f64>>,
    preconditioner: Option<&P>,
    mut largest_diagonal: impl FnMut() -> f64,
    mut attempt: impl FnMut(f64) -> Option<F>,
) -> Option<Found<F>> {
    // Lane GPU8's diagnostic trace (`KENOMA_SHIFT_TRACE`): the mode before
    // this search's steps, for the trace's own longer estimates.
    let traced = trace::wanted().then(|| mode.clone());
    let (bound, steps) = lowest_bound(
        mode,
        held,
        &mut multiply,
        preconditioner,
        steps_wanted(),
        settle_wanted(),
    );
    let mut diagonal = None;
    // The rungs a bound rules out, from the first.
    let mut ruled_by = |bound: Option<f64>| match bound {
        Some(bound) if bound < 0.0 => {
            let diagonal = *diagonal.get_or_insert_with(&mut largest_diagonal);
            sizes
                .iter()
                .take_while(|&&size| {
                    size + bound <= -(RELATIVE_MARGIN * size + ABSOLUTE_MARGIN * diagonal)
                })
                .count()
        }
        _ => 0,
    };
    let first = ruled_by(bound);
    counters::add(Counter::ShiftsRuledOut, first as u64);
    let mut found = None;
    let mut failed = 0;
    let mut rung = first;
    while let Some(&size) = sizes.get(rung) {
        counters::count(Counter::ShiftedAttempts);
        let tried = attempt(size).and_then(|factor| {
            let step = factor.solve(rhs)?;
            Some((factor, step))
        });
        match tried {
            Some((factor, step)) => {
                counters::count(Counter::ShiftedSteps);
                found = Some(Found { rung, step, factor });
                break;
            }
            None => {
                counters::count(Counter::ShiftedFailures);
                failed += 1;
            }
        }
        // Lane GPU8 (`KENOMA_SHIFT_AFTER_FAILURE`): a rung failed although
        // the bound allowed it, so the bound is poor here; more steps from
        // the mode kept may rule out the next rungs too.
        let more = after_failure_wanted();
        rung += 1;
        if more > 0 && rung < sizes.len() {
            let (again, _) = lowest_bound(
                mode,
                held,
                &mut multiply,
                preconditioner,
                more,
                settle_wanted(),
            );
            let now = ruled_by(again);
            if now > rung {
                counters::add(Counter::ShiftsRuledOut, (now - rung) as u64);
                rung = now;
            }
        }
    }
    if let Some(mut start) = traced {
        // Longer estimates, from the same start and from the fixed
        // pseudo-random one, for the trace only.
        let (longer, _) = lowest_bound(
            &mut start,
            held,
            &mut multiply,
            preconditioner,
            TRACE_STEPS,
            0.0,
        );
        let mut fresh = LowestMode::default();
        let (random, _) = lowest_bound(
            &mut fresh,
            held,
            &mut multiply,
            preconditioner,
            TRACE_STEPS,
            0.0,
        );
        let show = |value: Option<f64>| value.map_or("none".to_owned(), |v| format!("{v:.6e}"));
        trace::line(&format!(
            "ladder first_rung {:.6e} bound {} steps {steps} diagonal {} ruled {first} \
             failed {failed} rung {} longer {} random {}",
            sizes.first().copied().unwrap_or(0.0),
            show(bound),
            show(diagonal),
            found
                .as_ref()
                .map_or("none".to_owned(), |found: &Found<F>| found.rung.to_string()),
            show(longer),
            show(random),
        ));
    }
    found
}

/// LOBPCG steps of the trace's longer estimates.
const TRACE_STEPS: usize = 40;

/// Lane GPU8's trace of each ladder search, written to the file
/// `KENOMA_SHIFT_TRACE` names. A diagnostic: its longer estimates add
/// products and solves (counted with the bound's), so a traced run's counts
/// are not the plain run's, though its path is.
mod trace {
    use std::io::Write;
    use std::sync::{Mutex, OnceLock};

    fn file() -> &'static Option<Mutex<std::fs::File>> {
        static FILE: OnceLock<Option<Mutex<std::fs::File>>> = OnceLock::new();
        FILE.get_or_init(|| {
            let path = std::env::var_os("KENOMA_SHIFT_TRACE")?;
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .ok()
                .map(Mutex::new)
        })
    }

    pub(super) fn wanted() -> bool {
        file().is_some()
    }

    pub(super) fn line(text: &str) {
        if let Some(file) = file() {
            if let Ok(mut file) = file.lock() {
                let _ = writeln!(file, "{text}");
            }
        }
    }
}

/// Sum of products over every coordinate (the held ones are zero).
fn dot(a: &[Vector3<f64>], b: &[Vector3<f64>]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a.dot(b)).sum()
}

/// Zeroes the held coordinates of `vector`.
fn mask(vector: &mut [Vector3<f64>], held: &[Held]) {
    for (value, flags) in vector.iter_mut().zip(held) {
        for axis in 0..3 {
            if flags[axis] {
                value[axis] = 0.0;
            }
        }
    }
}

/// `vector` scaled to unit length; `None` when it is zero or not finite.
fn normalised(mut vector: Vec<Vector3<f64>>) -> Option<Vec<Vector3<f64>>> {
    let norm = dot(&vector, &vector).sqrt();
    if !(norm.is_finite() && norm > 0.0) {
        return None;
    }
    for value in &mut vector {
        *value /= norm;
    }
    Some(vector)
}

/// `Σ weights[i] · vectors[i]`.
fn combine(weights: &[f64], vectors: &[&[Vector3<f64>]], length: usize) -> Vec<Vector3<f64>> {
    (0..length)
        .map(|n| {
            let mut value = Vector3::zeros();
            for (weight, vector) in weights.iter().zip(vectors) {
                if *weight != 0.0 {
                    value += vector[n] * *weight;
                }
            }
            value
        })
        .collect()
}

/// An upper bound on the lowest eigenvalue of the stiffness on the free
/// coordinates, N/m: the Rayleigh quotient of the last of a few LOBPCG
/// steps from `mode`'s vector (or a fixed pseudo-random one): the lowest
/// quotient met, each from its vector and that vector's product (one
/// product with the stiffness and one solve a step). `mode` keeps the
/// vector. `None` when no quotient can be formed. At most `most_steps`
/// steps, fewer once a step moves the quotient by under `settle` of
/// itself; with the steps taken.
fn lowest_bound<P: Solves>(
    mode: &mut LowestMode,
    held: &[Held],
    multiply: &mut impl FnMut(&[Vector3<f64>]) -> Nodes,
    preconditioner: Option<&P>,
    most_steps: usize,
    settle: f64,
) -> (Option<f64>, usize) {
    let mut taken = 0;
    let bound = lowest_bound_steps(
        mode,
        held,
        multiply,
        preconditioner,
        most_steps,
        settle,
        &mut taken,
    );
    (bound, taken)
}

/// [`lowest_bound`]'s work, counting its steps in `taken`.
fn lowest_bound_steps<P: Solves>(
    mode: &mut LowestMode,
    held: &[Held],
    multiply: &mut impl FnMut(&[Vector3<f64>]) -> Nodes,
    preconditioner: Option<&P>,
    most_steps: usize,
    settle: f64,
    taken: &mut usize,
) -> Option<f64> {
    let length = held.len();
    let mut start = if mode.vector.len() == length {
        mode.vector.clone()
    } else {
        Vec::new()
    };
    mask(&mut start, held);
    let mut x = match normalised(start) {
        Some(x) => x,
        None => {
            // A fixed pseudo-random start, so that runs repeat.
            let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
            let mut next = move || {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                (state >> 11) as f64 / (1u64 << 53) as f64 - 0.5
            };
            let mut vector: Vec<Vector3<f64>> = (0..length)
                .map(|_| Vector3::new(next(), next(), next()))
                .collect();
            mask(&mut vector, held);
            normalised(vector)?
        }
    };
    let mut product = |x: &[Vector3<f64>]| {
        counters::count(Counter::CertificateProducts);
        let mut kx = multiply(x);
        mask(&mut kx, held);
        kx
    };
    let mut kx = product(&x);
    let mut rho = dot(&x, &kx);
    if !rho.is_finite() {
        return None;
    }
    let mut best = (rho, x.clone());
    // The last step's direction and its product with the stiffness.
    let mut previous: Option<(Nodes, Nodes)> = None;
    for _ in 0..most_steps {
        *taken += 1;
        let mut residual: Vec<Vector3<f64>> = kx.iter().zip(&x).map(|(k, x)| k - x * rho).collect();
        mask(&mut residual, held);
        let mut w = match preconditioner {
            Some(factor) => {
                counters::count(Counter::CertificateSolves);
                match factor.solve(&residual) {
                    Some(w) => w,
                    None => break,
                }
            }
            None => residual,
        };
        mask(&mut w, held);
        // The basis [x, w, p], orthonormal, with its products: `w`'s made
        // once it is orthogonalised (the step's one product), `p`'s carried
        // linearly from the last step's.
        let mut basis = vec![(x.clone(), kx.clone())];
        let mut candidates = vec![(w, None)];
        if let Some((p, kp)) = previous.take() {
            candidates.push((p, Some(kp)));
        }
        for (mut candidate, mut carried) in candidates {
            for _ in 0..2 {
                for (vector, product) in &basis {
                    let c = dot(&candidate, vector);
                    for (value, v) in candidate.iter_mut().zip(vector) {
                        *value -= v * c;
                    }
                    if let Some(carried) = carried.as_mut() {
                        for (value, k) in carried.iter_mut().zip(product) {
                            *value -= k * c;
                        }
                    }
                }
            }
            let norm = dot(&candidate, &candidate).sqrt();
            // A direction already in the basis (to rounding) is left out.
            if !(norm.is_finite() && norm > 1e-8) {
                continue;
            }
            for value in &mut candidate {
                *value /= norm;
            }
            let k = match carried {
                Some(mut carried) => {
                    for value in &mut carried {
                        *value /= norm;
                    }
                    mask(&mut carried, held);
                    carried
                }
                None => product(&candidate),
            };
            basis.push((candidate, k));
        }
        if basis.len() < 2 {
            break;
        }
        // Rayleigh–Ritz on the basis: the lowest eigenpair of its
        // projection.
        let size = basis.len();
        let projected = DMatrix::from_fn(size, size, |i, j| {
            0.5 * (dot(&basis[i].0, &basis[j].1) + dot(&basis[j].0, &basis[i].1))
        });
        let eigen = SymmetricEigen::new(projected);
        let lowest = (0..size)
            .min_by(|&a, &b| eigen.eigenvalues[a].total_cmp(&eigen.eigenvalues[b]))
            .unwrap_or(0);
        let y: Vec<f64> = eigen.eigenvectors.column(lowest).iter().copied().collect();
        let vectors: Vec<&[Vector3<f64>]> = basis.iter().map(|(v, _)| &v[..]).collect();
        let products: Vec<&[Vector3<f64>]> = basis.iter().map(|(_, k)| &k[..]).collect();
        let mut tail = y.clone();
        tail[0] = 0.0;
        let direction = combine(&tail, &vectors, length);
        let direction_k = combine(&tail, &products, length);
        let next = combine(&y, &vectors, length);
        let next_k = combine(&y, &products, length);
        let scale = dot(&next, &next).sqrt();
        if !(scale.is_finite() && scale > 0.0) {
            break;
        }
        x = next.into_iter().map(|v| v / scale).collect();
        kx = next_k.into_iter().map(|v| v / scale).collect();
        // The quotient of the new vector from its product carried linearly:
        // it differs from a fresh product's by rounding of order
        // `u ‖K‖`, far inside the margin a rung is ruled out by.
        let quotient = dot(&x, &kx);
        if !quotient.is_finite() {
            break;
        }
        let change = (quotient - rho).abs();
        rho = quotient;
        if rho < best.0 {
            best = (rho, x.clone());
        }
        previous = Some((direction, direction_k));
        if change <= settle * rho.abs() {
            break;
        }
    }
    mode.vector = best.1;
    Some(best.0)
}

#[cfg(test)]
mod tests {
    use nalgebra::DVector;

    use super::*;

    /// A dense symmetric matrix solved on its free coordinates, for the
    /// tests.
    struct Dense(DMatrix<f64>, Vec<Held>);

    impl Dense {
        fn free(&self, length: usize) -> Vec<usize> {
            (0..length * 3).filter(|&i| !self.1[i / 3][i % 3]).collect()
        }

        fn multiply(&self, x: &[Vector3<f64>]) -> Vec<Vector3<f64>> {
            let v = DVector::from_iterator(x.len() * 3, x.iter().flat_map(|v| [v.x, v.y, v.z]));
            let y = &self.0 * v;
            (0..x.len())
                .map(|n| Vector3::new(y[3 * n], y[3 * n + 1], y[3 * n + 2]))
                .collect()
        }
    }

    impl Solves for Dense {
        fn solve(&self, rhs: &[Vector3<f64>]) -> Option<Vec<Vector3<f64>>> {
            let free = self.free(rhs.len());
            let reduced =
                DMatrix::from_fn(free.len(), free.len(), |i, j| self.0[(free[i], free[j])]);
            let b = DVector::from_fn(free.len(), |i, _| rhs[free[i] / 3][free[i] % 3]);
            let x = reduced.cholesky()?.solve(&b);
            let mut out = vec![Vector3::zeros(); rhs.len()];
            for (i, &coordinate) in free.iter().enumerate() {
                out[coordinate / 3][coordinate % 3] = x[i];
            }
            Some(out)
        }
    }

    /// A symmetric matrix of `nodes` nodes with lowest eigenvalue `lowest`,
    /// the others spread up to 1,000 above it; `turn` varies its modes.
    fn matrix(nodes: usize, lowest: f64, turn: u64) -> DMatrix<f64> {
        let n = 3 * nodes;
        let mut state: u64 = 7 + turn;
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
    fn plain(k: &Dense, sizes: &[f64], length: usize) -> Option<usize> {
        let free = k.free(length);
        sizes.iter().position(|&size| {
            DMatrix::from_fn(free.len(), free.len(), |i, j| {
                k.0[(free[i], free[j])] + if i == j { size } else { 0.0 }
            })
            .cholesky()
            .is_some()
        })
    }

    #[test]
    fn the_ladder_takes_the_rung_the_plain_search_takes_with_fewer_failures() {
        let nodes = 8;
        let mut held = vec![[false; 3]; nodes];
        held[3] = [true, false, true];
        let rhs: Vec<Vector3<f64>> = (0..nodes)
            .map(|n| Vector3::new(1.0, n as f64, -0.5))
            .collect();
        let mut mode = LowestMode::default();
        let (mut plain_attempts, mut ladder_attempts) = (0, 0);
        let mut last: Option<Dense> = None;
        // A lowest eigenvalue drifting over the iterations, and a base shift
        // shrinking, as in a search; the modes change a little each time.
        for (iteration, lowest) in [-3.0, -3.5, -4.0, -6.0, -20.0, -90.0, -2.0, 5.0, -3.1, -0.9]
            .into_iter()
            .enumerate()
        {
            let k = Dense(matrix(nodes, lowest, (iteration / 3) as u64), held.clone());
            let base = 4.0 / (1.0 + iteration as f64);
            let sizes: Vec<f64> = (0..4).map(|i| base * 4f64.powi(i)).collect();
            let expected = plain(&k, &sizes, nodes);
            plain_attempts += expected.map_or(sizes.len(), |rung| rung + 1);
            let found = search(
                &sizes,
                &mut mode,
                &held,
                &rhs,
                |x| k.multiply(x),
                last.as_ref(),
                || 1000.0,
                |size| {
                    ladder_attempts += 1;
                    let shifted = Dense(
                        &k.0 + DMatrix::identity(3 * nodes, 3 * nodes) * size,
                        held.clone(),
                    );
                    shifted.solve(&rhs).map(|_| shifted)
                },
            );
            assert_eq!(found.as_ref().map(|found| found.rung), expected, "{lowest}");
            if let Some(found) = found {
                let Some(step) = found.factor.solve(&rhs) else {
                    panic!("the shifted matrix solves");
                };
                assert_eq!(step, found.step);
                last = Some(found.factor);
            }
        }
        assert!(
            ladder_attempts < plain_attempts,
            "{ladder_attempts} {plain_attempts}"
        );
    }

    #[test]
    fn the_bound_is_never_below_the_lowest_eigenvalue_and_comes_close() {
        let nodes = 6;
        let mut held = vec![[false; 3]; nodes];
        held[2] = [true, false, true];
        let k = Dense(matrix(nodes, -7.0, 0), held.clone());
        let free = k.free(nodes);
        let reduced = DMatrix::from_fn(free.len(), free.len(), |i, j| k.0[(free[i], free[j])]);
        let lowest = reduced.symmetric_eigenvalues().min();
        let shifted = Dense(&k.0 + DMatrix::identity(18, 18) * 20.0, held.clone());
        let mut mode = LowestMode::default();
        let mut bounds = Vec::new();
        for _ in 0..6 {
            let Some(bound) = lowest_bound(
                &mut mode,
                &held,
                &mut |x: &[Vector3<f64>]| k.multiply(x),
                Some(&shifted),
                STEPS,
                SETTLED,
            )
            .0
            else {
                panic!("the bound is found");
            };
            assert!(bound >= lowest - 1e-9, "{bound} {lowest}");
            bounds.push(bound);
        }
        let last = bounds.last().copied().unwrap_or(f64::INFINITY);
        assert!(
            (last - lowest).abs() < 1e-3 * lowest.abs(),
            "{bounds:?} {lowest}"
        );
    }
}
