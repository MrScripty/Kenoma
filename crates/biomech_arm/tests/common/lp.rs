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
    // Variables: f (n), t, slacks of f ≤ upper (n), artificials (m).
    let vars = 2 * n + 1 + m;
    let constraints = m + n;
    let mut tab = DMatrix::<f64>::zeros(constraints + 1, vars + 1);
    for i in 0..m {
        // rows f − t goal = −offset, made non-negative on the right.
        let sign = if offset[i] > 0.0 { -1.0 } else { 1.0 };
        for j in 0..n {
            tab[(i, j)] = sign * rows[(i, j)];
        }
        tab[(i, n)] = -sign * goal[i];
        tab[(i, 2 * n + 1 + i)] = 1.0;
        tab[(i, vars)] = -sign * offset[i];
    }
    for j in 0..n {
        tab[(m + j, j)] = 1.0;
        tab[(m + j, n + 1 + j)] = 1.0;
        tab[(m + j, vars)] = upper[j];
    }
    let mut basis: Vec<usize> = (0..m)
        .map(|i| 2 * n + 1 + i)
        .chain((0..n).map(|j| n + 1 + j))
        .collect();
    // Objective row (maximise t − M Σ artificials), as reduced costs.
    let big = 1e6;
    let mut cost = DVector::<f64>::zeros(vars);
    cost[n] = 1.0;
    for i in 0..m {
        cost[2 * n + 1 + i] = -big;
    }
    for _ in 0..20000 {
        // Reduced costs c_j − c_B B⁻¹ A_j.
        let mut entering = None;
        for j in 0..vars {
            if basis.contains(&j) {
                continue;
            }
            let reduced = cost[j]
                - (0..constraints)
                    .map(|i| cost[basis[i]] * tab[(i, j)])
                    .sum::<f64>();
            if reduced > 1e-9 {
                entering = Some(j);
                break;
            }
        }
        let Some(j) = entering else {
            let mut f = vec![0.0; n];
            let mut t = 0.0;
            // With no offset, t = 0 and f = 0 are feasible, so the artificials
            // leave at zero; with one, an artificial still above zero means no
            // t is feasible.
            let tolerance = 1e-9 * (1.0 + offset.amax());
            for (i, &b) in basis.iter().enumerate() {
                if b < n {
                    f[b] = tab[(i, vars)];
                } else if b == n {
                    t = tab[(i, vars)];
                } else if b > 2 * n && offset.amax() > 0.0 && tab[(i, vars)] > tolerance {
                    return None;
                }
            }
            return Some((t, f));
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
