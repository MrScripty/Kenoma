//! The linear programmes of the hand's strength tests (hand H2 onwards):
//! the most a set of bounded forces can hold.
//!
//! Hand round H2v: solved by `microlp` (a bounded-variable dual simplex
//! with presolve, scaling, an LU-factorised basis and Harris's ratio test,
//! which checks its own answer against the problem as written), in place
//! of the small dense big-M tableau that H2u found breaking joint balances
//! by up to 0.04 N·m. Every answer is checked here again before it is
//! returned ([`check`]), and a failed check panics, so that no test can
//! pass on a broken balance:
//! - the bounds, within [`BALANCE_FLOOR`] (absolute, ten times the
//!   solver's own feasibility tolerance);
//! - each row's balance, within [`BALANCE_TOLERANCE`] of the row's largest
//!   term, plus [`BALANCE_FLOOR`];
//! - optimality, by a dual certificate: the solver's dual values `y` give
//!   an upper bound on the objective over every feasible point (weak
//!   duality), and the bound must exceed the answer by at most
//!   [`OPTIMALITY_TOLERANCE`] of it (a reduced cost within
//!   [`DUAL_TOLERANCE`] of its terms counts as zero);
//! - an "infeasible" report, by the least violation of the balances
//!   (itself a checked LP), which must be clearly above the balance
//!   tolerance.
//!
//! [`summary`] prints what the checks found in a test binary.

#![allow(clippy::indexing_slicing)] // small dense matrices, indices in range

use std::error::Error;
use std::sync::atomic::{AtomicU64, Ordering};

use biomech::muscle::curves::active_force_length;
use biomech_arm::Arm;
use microlp::{ComparisonOp, OptimizationDirection, Problem, SolveOptions};
use nalgebra::{DMatrix, DVector};

/// The largest imbalance accepted in a row, as a fraction of the row's
/// largest term (its largest `|a_ij x_j|`, or its right-hand side), on top
/// of [`BALANCE_FLOOR`].
///
/// Justified (hand round H2v): the rows are joint moments (N·m) and the
/// dynamometer's reading (N), with terms of 10⁻³ to 10² in those units. A
/// double-precision sum of a few dozen such terms carries a rounding error
/// near 10⁻¹⁵ of its largest term, and the solver holds each row to
/// [`SOLVER_FEASIBILITY`]. Over the 21,297 answers of every hand test
/// (H2v's survey) the largest imbalance was 9.2e-11 N·m. The tolerance is
/// far below anything a test reads: on the largest joint moment in a grip
/// (a few N·m) it is a few nN·m, which on the shortest moment arm (about
/// 1 mm) is a few µN of force, against the 0.1 N to which a grip is
/// printed. H2u's broken balances were 0.04 N·m, ten million times more.
pub const BALANCE_TOLERANCE: f64 = 1e-9;

/// The absolute part of the balance and bound tolerances, in the rows' own
/// units (N·m or N; for a bound, N): ten times [`SOLVER_FEASIBILITY`], so
/// that an answer the solver holds to its own tolerance, plus the rounding
/// of summing the row again here, always passes, and nothing near the
/// 0.04 N·m H2u found does.
pub const BALANCE_FLOOR: f64 = 1e-9;

/// The solver's own feasibility tolerance (`microlp::Tolerances::
/// feasibility`, absolute, in the rows' units): the smallest it accepts.
const SOLVER_FEASIBILITY: f64 = 1e-10;

/// The largest gap accepted between the objective of an answer and the
/// upper bound its dual values prove, as a fraction of the objective (or
/// of 1, if larger): a grip of 300 N may be at most 3 µN below the true
/// largest one. Over the 21,297 answers of H2v's survey the largest gap was
/// 4.9e-10 of the objective (twenty times below).
pub const OPTIMALITY_TOLERANCE: f64 = 1e-8;

/// A reduced cost (`cost_j − Σ_i rows_ij y_i`) within this fraction of
/// its largest term is taken as zero in the certificate: the rounding of
/// its sum, and of the solver's dual values, which it holds to its own
/// dual tolerance of 1e-10 in scaled units.
pub const DUAL_TOLERANCE: f64 = 1e-9;

/// Counts and worst cases of the checks in this test binary ([`summary`]).
static SOLVED: AtomicU64 = AtomicU64::new(0);
static INFEASIBLE: AtomicU64 = AtomicU64::new(0);
static ITERATIONS: AtomicU64 = AtomicU64::new(0);
static WORST_BALANCE: AtomicU64 = AtomicU64::new(0);
static WORST_GAP: AtomicU64 = AtomicU64::new(0);
static WORST_DUAL: AtomicU64 = AtomicU64::new(0);
static LARGEST_IMBALANCE: AtomicU64 = AtomicU64::new(0);

/// Raise a stored non-negative `f64` to `value` if larger (non-negative
/// doubles order as their bits do).
fn raise(store: &AtomicU64, value: f64) {
    store.fetch_max(value.max(0.0).to_bits(), Ordering::Relaxed);
}

/// What the checks found in this test binary so far: the LPs solved, those
/// proved infeasible, the simplex iterations, the largest imbalance among
/// the answers' rows and the largest share of its allowance a row's
/// imbalance takes, the worst optimality gap (as a fraction of the
/// objective), and the largest reduced cost counted as rounding.
pub fn summary() -> String {
    format!(
        "LP checks: {} answers checked (balances, bounds, dual certificate), {} proved infeasible, {} simplex iterations; the largest imbalance {:.1e} (N·m or N), {:.1e} of its allowance at most; worst optimality gap {:.1e} of the objective, largest reduced cost taken as rounding {:.1e} of its terms (tolerances {BALANCE_TOLERANCE:.0e}, {OPTIMALITY_TOLERANCE:.0e}, {DUAL_TOLERANCE:.0e})",
        SOLVED.load(Ordering::Relaxed),
        INFEASIBLE.load(Ordering::Relaxed),
        ITERATIONS.load(Ordering::Relaxed),
        f64::from_bits(LARGEST_IMBALANCE.load(Ordering::Relaxed)),
        f64::from_bits(WORST_BALANCE.load(Ordering::Relaxed)),
        f64::from_bits(WORST_GAP.load(Ordering::Relaxed)),
        f64::from_bits(WORST_DUAL.load(Ordering::Relaxed)),
    )
}

/// The largest `t` with `rows · f = t · goal`, `0 ≤ f ≤ upper`. Returns `t`
/// and `f`, checked ([`optimum`]).
pub fn largest(rows: &DMatrix<f64>, goal: &DVector<f64>, upper: &[f64]) -> Option<(f64, Vec<f64>)> {
    largest_with(rows, goal, &DVector::zeros(rows.nrows()), upper)
}

/// The largest `t ≥ 0` with `rows · f + offset = t · goal`, `0 ≤ f ≤ upper`
/// (hand H2h: `offset` a fixed load the forces must hold as well, such as a
/// joint's passive moment in its pose). `None` when no `t` is feasible
/// (proved) or `goal` is zero.
pub fn largest_with(
    rows: &DMatrix<f64>,
    goal: &DVector<f64>,
    offset: &DVector<f64>,
    upper: &[f64],
) -> Option<(f64, Vec<f64>)> {
    if goal.amax() == 0.0 {
        return None;
    }
    let (m, n) = (rows.nrows(), rows.ncols());
    // Variables f (n) and t: rows f − t goal = −offset.
    let mut augmented = DMatrix::<f64>::zeros(m, n + 1);
    augmented.view_mut((0, 0), (m, n)).copy_from(rows);
    augmented.set_column(n, &(-goal));
    let bounds: Vec<Option<f64>> = upper.iter().map(|&u| Some(u)).chain([None]).collect();
    let mut cost = DVector::<f64>::zeros(n + 1);
    cost[n] = 1.0;
    let x = optimum(&augmented, &(-offset), &cost, &bounds)?;
    Some((x[n], x[..n].to_vec()))
}

/// The `x` that maximises `cost · x` with `rows · x = rhs` and
/// `0 ≤ x ≤ upper` (no upper bound where `upper` is `None`). `None` when no
/// `x` is feasible (proved by the least violation of the rows). The answer
/// is checked ([`check`]); a failed check, or a solver failure, panics.
///
/// # Panics
///
/// When the solver fails, reports an unbounded objective, reports
/// infeasibility that the least violation does not confirm, or returns an
/// answer that fails [`check`].
pub fn optimum(
    rows: &DMatrix<f64>,
    rhs: &DVector<f64>,
    cost: &DVector<f64>,
    upper: &[Option<f64>],
) -> Option<Vec<f64>> {
    match solve(rows, rhs, cost, upper) {
        Solved::Optimal { x, duals } => {
            let checked = check(rows, rhs, cost, upper, &x, &duals);
            dump(rows, rhs, cost, upper, Some(&x), checked.is_err());
            if let Err(failure) = checked {
                panic!("the LP's answer fails its check: {failure}");
            }
            SOLVED.fetch_add(1, Ordering::Relaxed);
            Some(x)
        }
        Solved::Infeasible => {
            let (least, scale) = least_violation(rows, rhs, upper);
            log(&format!("infeasible {least:.3e} {scale:.3e}"));
            dump(rows, rhs, cost, upper, None, false);
            assert!(
                least > BALANCE_TOLERANCE * scale + BALANCE_FLOOR * rows.nrows() as f64,
                "the solver reports an infeasible LP whose rows can be met to {least:.3e} (scale {scale:.3e})"
            );
            INFEASIBLE.fetch_add(1, Ordering::Relaxed);
            None
        }
    }
}

/// What the solver returned for an LP.
enum Solved {
    /// An optimum and the rows' dual values.
    Optimal { x: Vec<f64>, duals: Vec<f64> },
    /// No feasible point (not yet confirmed).
    Infeasible,
}

/// The LP solved by `microlp` (maximising `cost · x`, `rows · x = rhs`,
/// `0 ≤ x ≤ upper`), its feasibility tolerance at [`SOLVER_FEASIBILITY`].
///
/// # Panics
///
/// When the solver fails, or reports an unbounded objective.
fn solve(
    rows: &DMatrix<f64>,
    rhs: &DVector<f64>,
    cost: &DVector<f64>,
    upper: &[Option<f64>],
) -> Solved {
    let (m, k) = (rows.nrows(), rows.ncols());
    let mut problem = Problem::new(OptimizationDirection::Maximize);
    let vars: Vec<_> = (0..k)
        .map(|j| problem.add_var(cost[j], (0.0, upper[j].unwrap_or(f64::INFINITY))))
        .collect();
    for i in 0..m {
        let terms: Vec<_> = (0..k)
            .filter(|&j| rows[(i, j)] != 0.0)
            .map(|j| (vars[j], rows[(i, j)]))
            .collect();
        problem.add_constraint(&terms, ComparisonOp::Eq, rhs[i]);
    }
    let mut options = SolveOptions::default();
    options.tolerances.feasibility = SOLVER_FEASIBILITY;
    let outcome = match problem.solve_with(options) {
        Ok(outcome) => outcome,
        Err(microlp::Error::Infeasible) => return Solved::Infeasible,
        Err(error) => panic!("the LP solver failed: {error}"),
    };
    let Ok(solution) = outcome.into_solution() else {
        panic!("the LP solver stopped without an answer");
    };
    ITERATIONS.fetch_add(solution.stats().lp_iterations, Ordering::Relaxed);
    let Some(duals) = solution.duals() else {
        panic!("the LP solver gave no dual values");
    };
    Solved::Optimal {
        x: vars.iter().map(|&v| solution.var_value(v)).collect(),
        duals: duals.to_vec(),
    }
}

/// Whether `x` solves the LP (maximise `cost · x`, `rows · x = rhs`,
/// `0 ≤ x ≤ upper`): within its bounds and balances ([`BALANCE_TOLERANCE`],
/// [`BALANCE_FLOOR`]), and optimal by the dual certificate of `duals`
/// ([`OPTIMALITY_TOLERANCE`]). The failure, described, if not.
///
/// The certificate: for any `y`, every feasible `x'` has
/// `cost · x' = y · rhs + d · x'` with `d = cost − rowsᵀ y`, so
/// `cost · x' ≤ y · rhs + Σ max(d_j, 0) u_j` (for a variable with no upper
/// bound, `d_j` must not be above zero). That bound less `cost · x` is
/// `y · (rhs − rows · x) + Σ (max(d_j, 0) u_j − d_j x_j)`, summed so, term
/// by term, to keep its rounding small.
pub fn check(
    rows: &DMatrix<f64>,
    rhs: &DVector<f64>,
    cost: &DVector<f64>,
    upper: &[Option<f64>],
    x: &[f64],
    duals: &[f64],
) -> Result<(), String> {
    let (m, k) = (rows.nrows(), rows.ncols());
    if x.len() != k || duals.len() != m {
        return Err("sizes".into());
    }
    if x.iter().chain(duals).any(|v| !v.is_finite()) {
        return Err("a value is not finite".into());
    }
    for j in 0..k {
        let high = upper[j].unwrap_or(f64::INFINITY);
        if x[j] < -BALANCE_FLOOR || x[j] > high + BALANCE_FLOOR {
            return Err(format!(
                "variable {j} at {:.6e}, outside 0 to {high:.6e}",
                x[j]
            ));
        }
    }
    // The largest share of its allowance any row's imbalance takes, and
    // the largest imbalance (N·m or N).
    let mut worst: f64 = 0.0;
    let mut largest: f64 = 0.0;
    let mut residual = vec![0.0; m];
    for i in 0..m {
        let mut sum = -rhs[i];
        let mut scale = rhs[i].abs();
        for j in 0..k {
            let term = rows[(i, j)] * x[j];
            sum += term;
            scale = scale.max(term.abs());
        }
        residual[i] = sum;
        if sum.abs() > BALANCE_TOLERANCE * scale + BALANCE_FLOOR {
            return Err(format!(
                "row {i} unbalanced by {sum:.3e} (its largest term {scale:.3e})"
            ));
        }
        worst = worst.max(sum.abs() / (BALANCE_TOLERANCE * scale + BALANCE_FLOOR));
        largest = largest.max(sum.abs());
    }
    let objective: f64 = (0..k).map(|j| cost[j] * x[j]).sum();
    // The gap, and how far below zero the answer's own tolerated
    // imbalances and bound excesses can push it (an answer slightly
    // outside the feasible set can read slightly above every feasible
    // point's objective).
    let mut gap: f64 = (0..m).map(|i| -duals[i] * residual[i]).sum();
    let mut slack: f64 = (0..m).map(|i| (duals[i] * residual[i]).abs()).sum();
    for j in 0..k {
        let terms: Vec<f64> = (0..m).map(|i| rows[(i, j)] * duals[i]).collect();
        let exact = cost[j] - terms.iter().sum::<f64>();
        let size = terms.iter().fold(cost[j].abs(), |a, t| a.max(t.abs()));
        // A reduced cost within the dual tolerance of its terms is
        // rounding: counted as zero (else a bound of 1e18 N, which some
        // passive capacities reach, would turn 1e-18 into a gap of 1 N).
        let d = if exact.abs() <= DUAL_TOLERANCE * size {
            if size > 0.0 {
                raise(&WORST_DUAL, exact.abs() / size);
            }
            0.0
        } else {
            exact
        };
        let high = upper[j].unwrap_or(f64::INFINITY);
        slack += exact.abs() * (x[j] - high).max(-x[j]).max(0.0);
        match upper[j] {
            Some(high) => gap += d.max(0.0) * high - d * x[j],
            None if d > 0.0 => {
                return Err(format!(
                    "variable {j} has no upper bound but a reduced cost of {d:.3e}: no certificate"
                ))
            }
            None => gap += -d * x[j],
        }
    }
    let allowed = OPTIMALITY_TOLERANCE * objective.abs().max(1.0);
    if gap > allowed || gap < -(allowed + slack) {
        return Err(format!(
            "optimality gap {gap:.3e} at objective {objective:.6e} (allowed {allowed:.3e} above, {:.3e} below)",
            allowed + slack
        ));
    }
    raise(&WORST_BALANCE, worst);
    raise(&LARGEST_IMBALANCE, largest);
    let relative_gap = gap.max(0.0) / objective.abs().max(1.0);
    raise(&WORST_GAP, relative_gap);
    log(&format!(
        "{worst:.3e} {largest:.3e} {relative_gap:.3e} {objective:.6e} {m} {k}"
    ));
    Ok(())
}

/// `KENOMA_LP_LOG`: a file to which each checked answer appends a line:
/// the largest share of its allowance a row's imbalance takes, the
/// largest imbalance (N·m or N), its optimality
/// gap (fraction of the objective), the objective, and the LP's rows and
/// columns (hand round H2v's survey of the checks).
fn log(line: &str) {
    if let Ok(path) = std::env::var("KENOMA_LP_LOG") {
        use std::io::Write;
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            let _ = writeln!(file, "{line}");
        }
    }
}

/// `KENOMA_LP_DUMP`: a directory to which every `KENOMA_LP_DUMP_EVERY`th
/// LP (default every one) is appended as a JSON line (`lps.jsonl`: rows,
/// right-hand side, cost, upper bounds, the answer or null when proved
/// infeasible), and every LP whose answer fails its check
/// (`failures.jsonl`), for an independent solver to check (hand round
/// H2v: `tools/research/h2v/cross_check_lps.py`).
fn dump(
    rows: &DMatrix<f64>,
    rhs: &DVector<f64>,
    cost: &DVector<f64>,
    upper: &[Option<f64>],
    x: Option<&[f64]>,
    failed: bool,
) {
    static COUNT: AtomicU64 = AtomicU64::new(0);
    let Ok(dir) = std::env::var("KENOMA_LP_DUMP") else {
        return;
    };
    let every = std::env::var("KENOMA_LP_DUMP_EVERY")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(1)
        .max(1);
    let n = COUNT.fetch_add(1, Ordering::Relaxed);
    if !failed && !n.is_multiple_of(every) {
        return;
    }
    let line = serde_json::json!({
        "rows": (0..rows.nrows()).map(|i| rows.row(i).iter().copied().collect::<Vec<f64>>()).collect::<Vec<_>>(),
        "rhs": rhs.iter().copied().collect::<Vec<f64>>(),
        "cost": cost.iter().copied().collect::<Vec<f64>>(),
        "upper": upper,
        "x": x,
    });
    let name = if failed {
        "failures.jsonl"
    } else {
        "lps.jsonl"
    };
    use std::io::Write;
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::path::Path::new(&dir).join(name))
    {
        let _ = writeln!(file, "{line}");
    }
}

/// The least summed violation of `rows · x = rhs` over `0 ≤ x ≤ upper`
/// (each row's violation in its own units), from a checked LP that always
/// has an answer, and the scale the balance tolerance applies to (each
/// row's largest possible term, summed).
fn least_violation(rows: &DMatrix<f64>, rhs: &DVector<f64>, upper: &[Option<f64>]) -> (f64, f64) {
    let (m, k) = (rows.nrows(), rows.ncols());
    // Variables x (k), then each row's excess and shortfall.
    let mut extended = DMatrix::<f64>::zeros(m, k + 2 * m);
    extended.view_mut((0, 0), (m, k)).copy_from(rows);
    for i in 0..m {
        extended[(i, k + 2 * i)] = 1.0;
        extended[(i, k + 2 * i + 1)] = -1.0;
    }
    let mut cost = DVector::<f64>::zeros(k + 2 * m);
    for c in cost.rows_mut(k, 2 * m).iter_mut() {
        *c = -1.0;
    }
    let bounds: Vec<Option<f64>> = upper.iter().copied().chain(vec![None; 2 * m]).collect();
    let Solved::Optimal { x, duals } = solve(&extended, rhs, &cost, &bounds) else {
        panic!("the least violation of an LP's rows has no answer");
    };
    if let Err(failure) = check(&extended, rhs, &cost, &bounds, &x, &duals) {
        panic!("the least violation of an LP's rows fails its check: {failure}");
    }
    let least = x[k..].iter().sum::<f64>();
    let scale = (0..m)
        .map(|i| {
            (0..k).fold(rhs[i].abs(), |a, j| {
                a.max((rows[(i, j)] * upper[j].unwrap_or(0.0)).abs())
            })
        })
        .sum();
    (least, scale)
}

/// A muscle's fibres in pose `q` with a rigid tendon, as [`capacity`]
/// reckons them: their length over the optimal (the passive curve's
/// argument), and their length along the tendon and their own length (m).
pub fn fibre_stretch(
    arm: &Arm,
    muscle: &str,
    q: &DVector<f64>,
) -> Result<(f64, f64, f64), Box<dyn Error>> {
    let index = arm.muscle(muscle).ok_or("no muscle")?;
    let p = &arm.model.muscles()[index].parameters;
    let length = super::path_length(arm, muscle, q)?;
    let height = p.optimal_fiber_length * p.pennation_at_optimal.sin();
    let along = (length - p.tendon_slack_length).max(1e-6);
    let fibre = (along * along + height * height).sqrt();
    Ok((fibre / p.optimal_fiber_length, along, fibre))
}

/// The force a muscle can exert at full activation in pose `q`, with a
/// rigid tendon: its active and passive fibre force along the tendon.
///
/// Hand round H2w: beyond the passive curve's measured range (`persad2021`,
/// to l = 1.344; `biomech_arm::passive_range`) the passive part is the
/// curve's extrapolation, which the arm keeps (passive round M2: flag, not
/// fit). It grows e-fold every 0.05 of l, so a pose that stretches a muscle
/// far past the range gives it an unphysical capacity: H2v found 1e12 to
/// 4e18 N, in thumb poses where the CMC's deflection had left its range
/// on another branch of its angles (hand round H2w). [`beyond_measured`]
/// names a strength LP's muscles past the range, so that its test can flag
/// the reading.
pub fn capacity(arm: &Arm, muscle: &str, q: &DVector<f64>) -> Result<f64, Box<dyn Error>> {
    let index = arm.muscle(muscle).ok_or("no muscle")?;
    let p = &arm.model.muscles()[index].parameters;
    let (norm, along, fibre) = fibre_stretch(arm, muscle, q)?;
    let active = active_force_length(norm).0;
    let passive = p.passive_force_length.value(norm).0;
    if std::env::var_os("KENOMA_H2W_CAPLOG").is_some() && norm > 1.344 {
        eprintln!("H2WCAP {muscle} norm {norm:.4} cap {:.4e} q {:?}", p.max_isometric_force * (active + passive) * along / fibre, q.iter().map(|v| (v.to_degrees()*10.0).round()/10.0).collect::<Vec<_>>());
    }
    Ok(p.max_isometric_force * (active + passive) * along / fibre)
}

/// Hand round H2w: the muscles of `muscles` whose fibres in pose `q` (rigid
/// tendon, as [`capacity`] reckons them) are longer than the passive
/// curve's measured range, each with its normalised fibre length. Empty
/// when the arm's curve has no measured range.
pub fn beyond_measured(
    arm: &Arm,
    muscles: &[String],
    q: &DVector<f64>,
) -> Result<Vec<(String, f64)>, Box<dyn Error>> {
    let Some(limit) = biomech_arm::passive_range::measured_to(arm) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for muscle in muscles {
        let (norm, ..) = fibre_stretch(arm, muscle, q)?;
        if norm > limit {
            out.push((muscle.clone(), norm));
        }
    }
    Ok(out)
}
