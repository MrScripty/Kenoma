//! Hand round H2v: the hand tests' linear programmes (`common::lp`) against
//! problems whose answers are known, and their checks against answers that
//! are wrong.
//!
//! H2u found the small dense simplex the hand tests used breaking joint
//! balances by up to 0.04 N·m. Its replacement (`microlp`, checked by
//! `common::lp::check`) is tested here: on random small problems against
//! every vertex of their feasible set, on a degenerate and an infeasible
//! problem, and with the check shown to refuse a broken balance, a point
//! outside its bounds and an answer short of the optimum.

#![allow(clippy::indexing_slicing)] // small dense matrices, indices in range

mod common;

use common::lp::{check, largest, largest_with, optimum, BALANCE_TOLERANCE};
use common::TestResult;
use nalgebra::{DMatrix, DVector};

/// A small deterministic generator (a linear congruential one), so that
/// the random problems are the same on every run.
struct Lcg(u64);

impl Lcg {
    /// A number in `[0, 1)`.
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// The largest `cost · x` over the vertices of `rows · x = rhs`,
/// `0 ≤ x ≤ upper` (every upper bound finite): each choice of `m` basic
/// columns, the others at either bound. `None` when no vertex is feasible.
fn by_vertices(
    rows: &DMatrix<f64>,
    rhs: &DVector<f64>,
    cost: &DVector<f64>,
    upper: &[f64],
) -> Option<f64> {
    let (m, n) = (rows.nrows(), rows.ncols());
    let mut best: Option<f64> = None;
    for mask in 0u32..(1 << n) {
        if mask.count_ones() as usize != m {
            continue;
        }
        let basic: Vec<usize> = (0..n).filter(|j| mask & (1 << j) != 0).collect();
        let other: Vec<usize> = (0..n).filter(|j| mask & (1 << j) == 0).collect();
        let basis = DMatrix::from_fn(m, m, |i, k| rows[(i, basic[k])]);
        let Some(inverse) = basis.clone().try_inverse() else {
            continue;
        };
        if basis.determinant().abs() < 1e-9 {
            continue;
        }
        for at in 0u32..(1 << other.len()) {
            let mut x = DVector::zeros(n);
            for (k, &j) in other.iter().enumerate() {
                if at & (1 << k) != 0 {
                    x[j] = upper[j];
                }
            }
            let rest = rhs - rows * &x;
            let solved = &inverse * rest;
            for (k, &j) in basic.iter().enumerate() {
                x[j] = solved[k];
            }
            if (0..n).all(|j| x[j] >= -1e-9 && x[j] <= upper[j] + 1e-9) {
                let value = cost.dot(&x);
                best = Some(best.map_or(value, |b: f64| b.max(value)));
            }
        }
    }
    best
}

#[test]
fn the_lp_finds_the_best_vertex_of_random_bounded_problems() -> TestResult {
    let mut random = Lcg(20_261_201);
    let mut feasible = 0;
    let mut infeasible = 0;
    for _ in 0..300 {
        let (m, n) = (
            2 + (random.next() * 2.0) as usize,
            6 + (random.next() * 2.0) as usize,
        );
        // Entries of mixed sign and scale (10⁻³ to 1, as moment arms in
        // metres are), bounds of 1 to 1,000 (as forces in newtons are).
        let rows = DMatrix::from_fn(m, n, |_, _| {
            let sign = if random.next() < 0.5 { -1.0 } else { 1.0 };
            sign * 10f64.powf(-3.0 * random.next())
        });
        let upper: Vec<f64> = (0..n).map(|_| 10f64.powf(3.0 * random.next())).collect();
        let cost = DVector::from_fn(n, |_, _| random.next() - 0.3);
        // A right-hand side from a point inside the box half the time, so
        // that both feasible and infeasible problems are drawn.
        let rhs = if random.next() < 0.5 {
            let inside = DVector::from_fn(n, |j, _| upper[j] * random.next());
            &rows * inside
        } else {
            DVector::from_fn(m, |_, _| 10.0 * (random.next() - 0.5))
        };
        let bounds: Vec<Option<f64>> = upper.iter().map(|&u| Some(u)).collect();
        let expected = by_vertices(&rows, &rhs, &cost, &upper);
        match (optimum(&rows, &rhs, &cost, &bounds), expected) {
            (Some(x), Some(best)) => {
                let value = cost.dot(&DVector::from_column_slice(&x));
                assert!(
                    (value - best).abs() <= 1e-8 * best.abs().max(1.0),
                    "{value} against the best vertex's {best}"
                );
                feasible += 1;
            }
            (None, None) => infeasible += 1,
            (found, best) => {
                return Err(format!("the LP gives {found:?}, the vertices {best:?}").into())
            }
        }
    }
    println!(
        "{feasible} feasible and {infeasible} infeasible problems agree with their vertices; {}",
        common::lp::summary()
    );
    assert!(feasible > 50 && infeasible > 50);
    Ok(())
}

#[test]
fn the_largest_load_of_a_small_balance_is_its_known_value() -> TestResult {
    // Two forces of at most 10 and 4 N on levers of 0.02 and 0.05 m hold a
    // load `t` on a lever of 0.01 m: 0.02 f1 + 0.05 f2 = 0.01 t; the most is
    // (0.2 + 0.2) / 0.01 = 40 N, with both forces at their bounds.
    let rows = DMatrix::from_row_slice(1, 2, &[0.02, 0.05]);
    let goal = DVector::from_column_slice(&[0.01]);
    let (t, f) = largest(&rows, &goal, &[10.0, 4.0]).ok_or("no answer")?;
    assert!((t - 40.0).abs() < 1e-9, "{t}");
    assert!(
        (f[0] - 10.0).abs() < 1e-9 && (f[1] - 4.0).abs() < 1e-9,
        "{f:?}"
    );
    // A fixed load of 0.1 N·m against them leaves 30 N.
    let offset = DVector::from_column_slice(&[-0.1]);
    let (t, _) = largest_with(&rows, &goal, &offset, &[10.0, 4.0]).ok_or("no answer")?;
    assert!((t - 30.0).abs() < 1e-9, "{t}");
    // A fixed load the forces cannot hold even with no load at all.
    let offset = DVector::from_column_slice(&[-1.0]);
    assert!(largest_with(&rows, &goal, &offset, &[10.0, 4.0]).is_none());
    Ok(())
}

#[test]
fn a_degenerate_problem_ends_at_its_optimum() -> TestResult {
    // Beale's cycling example, as equalities with slacks (bounded here by
    // 100 so that every variable has a finite bound): the textbook problem
    // on which a simplex without an anti-cycling rule never ends. The
    // optimum is 1/20 at x = (1/25, 0, 1, 0).
    let rows = DMatrix::from_row_slice(
        3,
        7,
        &[
            0.25, -60.0, -0.04, 9.0, 1.0, 0.0, 0.0, //
            0.5, -90.0, -0.02, 3.0, 0.0, 1.0, 0.0, //
            0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0,
        ],
    );
    let rhs = DVector::from_column_slice(&[0.0, 0.0, 1.0]);
    let cost = DVector::from_column_slice(&[0.75, -150.0, 0.02, -6.0, 0.0, 0.0, 0.0]);
    let bounds = vec![Some(100.0); 7];
    let x = optimum(&rows, &rhs, &cost, &bounds).ok_or("no answer")?;
    let value = cost.dot(&DVector::from_column_slice(&x));
    assert!((value - 0.05).abs() < 1e-9, "{value}");
    Ok(())
}

#[test]
fn the_check_refuses_a_broken_balance_a_point_out_of_bounds_and_a_short_answer() -> TestResult {
    let rows = DMatrix::from_row_slice(1, 3, &[0.02, 0.05, -0.01]);
    let rhs = DVector::from_column_slice(&[0.0]);
    let cost = DVector::from_column_slice(&[0.0, 0.0, 1.0]);
    let bounds = [Some(10.0), Some(4.0), None];
    let x = optimum(&rows, &rhs, &cost, &bounds).ok_or("no answer")?;
    // The duals of the optimum: the load's column gives y = -100 (one N·m
    // more of the balance is 100 N less load).
    let duals = [-100.0];
    check(&rows, &rhs, &cost, &bounds, &x, &duals)?;
    // H2u's failure: a balance broken by 0.04 N·m (the load raised by 4 N).
    let mut broken = x.clone();
    broken[2] += 4.0;
    let refused = check(&rows, &rhs, &cost, &bounds, &broken, &duals);
    println!("broken balance: {refused:?}");
    assert!(refused.is_err());
    // A force past its bound.
    let mut outside = x.clone();
    outside[0] += 1e-6;
    outside[2] += 2e-6;
    assert!(check(&rows, &rhs, &cost, &bounds, &outside, &duals).is_err());
    // A balanced answer short of the most: a 1 N smaller load (the second
    // force 0.2 N less), which the dual bound shows is not the largest.
    let short = [10.0, 3.8, 39.0];
    let refused = check(&rows, &rhs, &cost, &bounds, &short, &duals);
    println!("short answer: {refused:?}");
    assert!(refused.is_err());
    // The tolerance itself: an imbalance of half of it passes.
    let mut near = x.clone();
    near[2] += 0.5 * BALANCE_TOLERANCE * 0.4 / 0.01;
    check(&rows, &rhs, &cost, &bounds, &near, &duals)?;
    Ok(())
}
