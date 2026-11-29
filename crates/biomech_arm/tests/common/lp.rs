//! A small dense linear programme for the hand's strength tests (hand H2
//! and H2b): the most a set of bounded forces can hold.

#![allow(clippy::indexing_slicing)] // small dense tableaux, indices in range

use std::error::Error;

use biomech::muscle::curves::{active_force_length, passive_force_length};
use biomech_arm::Arm;
use nalgebra::{DMatrix, DVector};

/// The largest `t` with `rows · f = t · goal`, `0 ≤ f ≤ upper`: a small
/// dense simplex (big-M, Bland's rule). Returns `t` and `f`.
pub fn largest(rows: &DMatrix<f64>, goal: &DVector<f64>, upper: &[f64]) -> Option<(f64, Vec<f64>)> {
    largest_with(rows, goal, &DVector::zeros(rows.nrows()), upper)
}

/// The largest `t ≥ 0` with `rows · f + offset = t · goal`, `0 ≤ f ≤ upper`
/// (hand H2h: `offset` a fixed load the forces must hold as well, such as a
/// joint's passive moment in its pose). `None` when no `t` is feasible.
pub fn largest_with(
    rows: &DMatrix<f64>,
    goal: &DVector<f64>,
    offset: &DVector<f64>,
    upper: &[f64],
) -> Option<(f64, Vec<f64>)> {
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
/// `0 ≤ x ≤ upper` (no bound where `upper` is `None`): a small dense
/// simplex (big-M, Bland's rule). `None` when no `x` is feasible (an
/// artificial variable still above zero) or the pivoting does not end.
/// Hand H2h: [`largest_with`] is laid on it with its variables and rows in
/// the order the earlier tableau had, so that its pivots are the same; and
/// a second phase (the least deflection at a found load) uses it directly.
pub fn optimum(
    rows: &DMatrix<f64>,
    rhs: &DVector<f64>,
    cost: &DVector<f64>,
    upper: &[Option<f64>],
) -> Option<Vec<f64>> {
    let (m, k) = (rows.nrows(), rows.ncols());
    let bounded: Vec<usize> = (0..k).filter(|&j| upper[j].is_some()).collect();
    let b = bounded.len();
    // Variables: x (k), slacks of the bounded x (b), artificials (m).
    let vars = k + b + m;
    let constraints = m + b;
    let mut tab = DMatrix::<f64>::zeros(constraints + 1, vars + 1);
    for i in 0..m {
        // Made non-negative on the right.
        let sign = if rhs[i] < 0.0 { -1.0 } else { 1.0 };
        for j in 0..k {
            tab[(i, j)] = sign * rows[(i, j)];
        }
        tab[(i, k + b + i)] = 1.0;
        tab[(i, vars)] = sign * rhs[i];
    }
    for (s, &j) in bounded.iter().enumerate() {
        tab[(m + s, j)] = 1.0;
        tab[(m + s, k + s)] = 1.0;
        tab[(m + s, vars)] = upper[j].unwrap_or(0.0);
    }
    let mut basis: Vec<usize> = (0..m)
        .map(|i| k + b + i)
        .chain((0..b).map(|s| k + s))
        .collect();
    // Objective row (maximise cost · x − M Σ artificials), as reduced costs.
    let big = 1e6;
    let mut full = DVector::<f64>::zeros(vars);
    full.rows_mut(0, k).copy_from(cost);
    for i in 0..m {
        full[k + b + i] = -big;
    }
    for _ in 0..20000 {
        // Reduced costs c_j − c_B B⁻¹ A_j.
        let mut entering = None;
        for j in 0..vars {
            if basis.contains(&j) {
                continue;
            }
            let reduced = full[j]
                - (0..constraints)
                    .map(|i| full[basis[i]] * tab[(i, j)])
                    .sum::<f64>();
            if reduced > 1e-9 {
                entering = Some(j);
                break;
            }
        }
        let Some(j) = entering else {
            let mut x = vec![0.0; k];
            // With a zero right-hand side, x = 0 is feasible, so the
            // artificials leave at zero; otherwise one still above zero
            // means no x is feasible.
            let tolerance = 1e-9 * (1.0 + rhs.amax());
            for (i, &v) in basis.iter().enumerate() {
                if v < k {
                    x[v] = tab[(i, vars)];
                } else if v >= k + b && rhs.amax() > 0.0 && tab[(i, vars)] > tolerance {
                    return None;
                }
            }
            return Some(x);
        };
        let mut leaving = None;
        let mut best = f64::INFINITY;
        for i in 0..constraints {
            if tab[(i, j)] > 1e-12 {
                let ratio = tab[(i, vars)] / tab[(i, j)];
                if ratio < best - 1e-12
                    || (ratio <= best + 1e-12
                        && leaving.is_some_and(|l: usize| basis[i] < basis[l]))
                {
                    best = ratio;
                    leaving = Some(i);
                }
            }
        }
        let i = leaving?;
        let pivot = tab[(i, j)];
        for c in 0..=vars {
            tab[(i, c)] /= pivot;
        }
        for r in 0..constraints {
            if r != i {
                let factor = tab[(r, j)];
                if factor != 0.0 {
                    for c in 0..=vars {
                        tab[(r, c)] -= factor * tab[(i, c)];
                    }
                }
            }
        }
        basis[i] = j;
    }
    None
}

/// The force a muscle can exert at full activation in pose `q`, with a
/// rigid tendon: its active and passive fibre force along the tendon.
pub fn capacity(arm: &Arm, muscle: &str, q: &DVector<f64>) -> Result<f64, Box<dyn Error>> {
    let index = arm.muscle(muscle).ok_or("no muscle")?;
    let p = &arm.model.muscles()[index].parameters;
    let length = super::path_length(arm, muscle, q)?;
    let height = p.optimal_fiber_length * p.pennation_at_optimal.sin();
    let along = (length - p.tendon_slack_length).max(1e-6);
    let fibre = (along * along + height * height).sqrt();
    let norm = fibre / p.optimal_fiber_length;
    let active = active_force_length(norm).0;
    let passive = passive_force_length(norm, p.passive_strain_at_one_norm_force).0;
    Ok(p.max_isometric_force * (active + passive) * along / fibre)
}
