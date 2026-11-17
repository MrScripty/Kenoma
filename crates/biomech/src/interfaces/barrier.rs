//! The barrier of incremental potential contact (IPC), the time of impact
//! along a straight path, and a block pressed onto a rigid table.
//!
//! # The barrier
//!
//! Li et al. 2020 (`li2020-ipc`, section 4) keep two surfaces apart by an
//! energy that is zero beyond a distance `d̂` and grows without bound as the
//! distance `d` between them falls to zero:
//!
//! ```text
//! b(d) = −(d − d̂)² ln(d / d̂)   for 0 < d < d̂,     b(d) = 0 for d ≥ d̂.
//! ```
//!
//! A point standing for the area `A` stores `κ A b(d)`, with `κ` the barrier
//! stiffness in pascals per metre (the unit of a penalty stiffness), and
//! is pushed away with the pressure `−κ b′(d)`. `b`, `b′` and `b″` all vanish
//! at `d = d̂`, so the clamped function has a continuous second derivative,
//! and on `(0, d̂)` it is decreasing and convex. Those properties are
//! proved in `proofs/Kenoma/Interfaces.lean`.
//!
//! # A step that never crosses
//!
//! A distance that changes linearly along a step, from `d₀ > 0` at its
//! start to `d₁` at its end, is `d₀ + t (d₁ − d₀)` at the fraction `t` of the
//! step. When `d₁ ≤ 0` it reaches zero at the *time of impact*
//! `t* = d₀ / (d₀ − d₁)`. Any fraction below `t*` keeps the distance
//! positive along the whole of the shortened step: the line search of IPC
//! never takes a step beyond a certified time of impact.
//!
//! # The block on the table
//!
//! [`Table`] is a rectangular block of [`super::plane`] elasticity whose
//! underside starts a stated gap above a rigid, frictionless table, pressed
//! down by a rigid, frictionless plate on its top (the plate's push is the
//! load). Its underside nodes are kept off the table in one of three ways
//! ([`Enforcement`]): a penalty `½ k A max(0, −g)²`, the same with
//! augmented-Lagrangian updates of a pressure `λ` between solves (as
//! `crate::tissue::contact::Augmented` does), or the barrier with a
//! search whose steps are cut to 0.9 of the time of impact.

use super::plane::{hold, Elastic, Grid, PlaneError, Triplets};

/// The barrier `b(d) = −(d − d̂)² ln(d/d̂)` on `0 < d < d̂`, zero beyond, and
/// `+∞` at or below zero. `reach` is `d̂`.
pub fn barrier(distance: f64, reach: f64) -> f64 {
    if distance <= 0.0 {
        f64::INFINITY
    } else if distance >= reach {
        0.0
    } else {
        -(distance - reach).powi(2) * (distance / reach).ln()
    }
}

/// `b′(d) = −2 (d − d̂) ln(d/d̂) − (d − d̂)²/d` on `0 < d < d̂`, zero beyond.
pub fn barrier_slope(distance: f64, reach: f64) -> f64 {
    if distance >= reach {
        0.0
    } else {
        let s = distance - reach;
        -2.0 * s * (distance / reach).ln() - s * s / distance
    }
}

/// `b″(d) = −2 ln(d/d̂) − 4 (d − d̂)/d + (d − d̂)²/d²` on `0 < d < d̂`, zero beyond.
pub fn barrier_curvature(distance: f64, reach: f64) -> f64 {
    if distance >= reach {
        0.0
    } else {
        let s = distance - reach;
        -2.0 * (distance / reach).ln() - 4.0 * s / distance + s * s / (distance * distance)
    }
}

/// The fraction `t*` of a straight step at which a distance going from
/// `start > 0` to `end` reaches zero, `start / (start − end)`; `None` when
/// `end > 0`, since a linear distance positive at both ends is positive
/// all along.
pub fn time_of_impact(start: f64, end: f64) -> Option<f64> {
    if end > 0.0 {
        None
    } else {
        Some(start / (start - end))
    }
}

/// How the block's underside is kept off the table.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Enforcement {
    /// `½ k A max(0, −g)²`, `k` in pascals per metre of overlap.
    Penalty { stiffness: f64 },
    /// The penalty with a pressure `λ` per point, `p = max(0, λ − k g)`,
    /// updated to `λ ← p` after each solve while the deepest overlap is
    /// more than `tolerance` metres, at most `updates` times.
    Augmented {
        stiffness: f64,
        tolerance: f64,
        updates: usize,
    },
    /// `κ A b(g)` with reach `d̂`.
    Barrier { stiffness: f64, reach: f64 },
}

/// A block on a table, pressed by a plate. Lengths in metres.
#[derive(Clone, Debug, PartialEq)]
pub struct Table {
    /// The block's quadrilaterals; its underside is the grid's bottom row,
    /// at height 0 of the grid's own frame.
    pub grid: Grid,
    /// The block's material and depth.
    pub material: Elastic,
    /// Gap between the underside and the table before anything moves.
    pub start_gap: f64,
    /// How far the plate moves down from where it first touches the top.
    pub press: f64,
    /// The part of the top the plate covers, as `(from, to)` in x.
    pub plate: (f64, f64),
}

/// The pressed block.
#[derive(Clone, Debug, PartialEq)]
pub struct Pressed {
    /// Displacement of every unknown, `2 n` and `2 n + 1` for node `n`.
    pub displacements: Vec<f64>,
    /// x of each underside node, left to right.
    pub positions: Vec<f64>,
    /// Gap between each underside node and the table (negative: overlap).
    pub gaps: Vec<f64>,
    /// Contact pressure at each underside node, in pascals.
    pub pressures: Vec<f64>,
    /// Force the table carries, in newtons.
    pub table_force: f64,
    /// Force the plate presses with, in newtons.
    pub plate_force: f64,
    /// Newton iterations over every solve.
    pub iterations: usize,
    /// Balances solved (one, plus one per augmented-Lagrangian update).
    pub solves: usize,
    /// Steps of the barrier's search cut short to keep off the table.
    pub cut_steps: usize,
}

impl Pressed {
    /// Deepest overlap, in metres (zero if none).
    pub fn deepest(&self) -> f64 {
        self.gaps.iter().fold(0.0_f64, |m, g| m.max(-g))
    }

    /// Smallest gap, in metres (negative when overlapping).
    pub fn smallest_gap(&self) -> f64 {
        self.gaps.iter().copied().fold(f64::INFINITY, f64::min)
    }
}

/// Unbalanced force, in newtons, below which a search has converged.
const FORCE_TOLERANCE: f64 = 1e-10;
/// Newton iterations allowed in one search.
const MOST_ITERATIONS: usize = 200;
/// Share of the time of impact a barrier step may go.
const IMPACT_SHARE: f64 = 0.9;

/// One underside point's contact law at gap `g`: (energy per area,
/// pressure, d pressure / d g negated: the stiffness per area).
fn law(enforcement: &Enforcement, gap: f64, multiplier: f64) -> (f64, f64, f64) {
    match *enforcement {
        Enforcement::Penalty { stiffness } => {
            let depth = (-gap).max(0.0);
            (
                0.5 * stiffness * depth * depth,
                stiffness * depth,
                if depth > 0.0 { stiffness } else { 0.0 },
            )
        }
        Enforcement::Augmented { stiffness, .. } => {
            let p = (multiplier - stiffness * gap).max(0.0);
            (
                (p * p - multiplier * multiplier) / (2.0 * stiffness),
                p,
                if p > 0.0 { stiffness } else { 0.0 },
            )
        }
        Enforcement::Barrier { stiffness, reach } => (
            stiffness * barrier(gap, reach),
            -stiffness * barrier_slope(gap, reach),
            stiffness * barrier_curvature(gap, reach),
        ),
    }
}

impl Table {
    /// Checks the sizes: positive gap for the barrier, plate on the top.
    fn validate(&self, enforcement: &Enforcement) -> Result<(), PlaneError> {
        self.material.validated()?;
        let (from, to) = self.plate;
        let x0 = self.grid.origin[0];
        if !(to > from) || from < x0 - 1e-12 || to > x0 + self.grid.size[0] + 1e-12 {
            return Err(PlaneError::Invalid(
                "the plate must lie on the block's top".into(),
            ));
        }
        if !(self.start_gap >= 0.0) || !(self.press >= 0.0) {
            return Err(PlaneError::Invalid(
                "gap and press must not be negative".into(),
            ));
        }
        let positive = match *enforcement {
            Enforcement::Penalty { stiffness } | Enforcement::Augmented { stiffness, .. } => {
                stiffness > 0.0
            }
            Enforcement::Barrier { stiffness, reach } => stiffness > 0.0 && reach > 0.0,
        };
        if !positive {
            return Err(PlaneError::Invalid(
                "a stiffness and a reach must be positive".into(),
            ));
        }
        Ok(())
    }

    /// Area each underside node stands for: its share of the underside
    /// times the depth.
    fn areas(&self) -> Vec<f64> {
        let n = self.grid.columns;
        let h = self.grid.size[0] / n as f64;
        (0..=n)
            .map(|i| if i == 0 || i == n { h / 2.0 } else { h } * self.material.thickness)
            .collect()
    }

    /// Unknowns under the plate (their y is prescribed) and the one held
    /// sideways, to remove the rigid slide along the frictionless faces.
    fn prescribed(&self) -> (Vec<usize>, usize) {
        let g = &self.grid;
        let (from, to) = self.plate;
        let top: Vec<usize> = (0..=g.columns)
            .filter(|&i| {
                let x = g.position(i, g.rows)[0];
                x >= from - 1e-12 && x <= to + 1e-12
            })
            .map(|i| 2 * g.node(i, g.rows) + 1)
            .collect();
        let middle = 2 * g.node(g.columns / 2, 0);
        (top, middle)
    }

    /// Presses the block with `enforcement`.
    pub fn press(&self, enforcement: Enforcement) -> Result<Pressed, PlaneError> {
        self.validate(&enforcement)?;
        let g = &self.grid;
        let size = 2 * g.node_count();
        let mut stiffness = Triplets::new(size);
        g.assemble(&self.material, &mut stiffness)?;
        let areas = self.areas();
        let bottom: Vec<usize> = (0..=g.columns).map(|i| 2 * g.node(i, 0) + 1).collect();
        let (top, sideways) = self.prescribed();
        let mut held = top.clone();
        held.push(sideways);

        // Prescribed motion of the plate; the first guess stretches it
        // linearly down the block, with the underside where it starts (or,
        // for the barrier, at least the reach above the table).
        let lift = match enforcement {
            Enforcement::Barrier { reach, .. } => (reach - self.start_gap).max(0.0),
            _ => 0.0,
        };
        let height = g.size[1];
        let mut u = vec![0.0; size];
        for i in 0..=g.columns {
            for j in 0..=g.rows {
                let y = g.position(i, j)[1] - g.origin[1];
                u[2 * g.node(i, j) + 1] = lift * (1.0 - y / height) - self.press * y / height;
            }
        }
        for &d in &top {
            u[d] = -self.press;
        }
        u[sideways] = 0.0;

        let mut multipliers = vec![0.0; bottom.len()];
        let mut out = Pressed {
            displacements: Vec::new(),
            positions: (0..=g.columns).map(|i| g.position(i, 0)[0]).collect(),
            gaps: Vec::new(),
            pressures: Vec::new(),
            table_force: 0.0,
            plate_force: 0.0,
            iterations: 0,
            solves: 0,
            cut_steps: 0,
        };
        let updates = match enforcement {
            Enforcement::Augmented { updates, .. } => updates,
            _ => 0,
        };
        let mut sweep = 0;
        loop {
            self.search(
                &enforcement,
                &stiffness,
                &held,
                &bottom,
                &areas,
                &multipliers,
                &mut u,
                &mut out,
            )?;
            out.solves += 1;
            let Enforcement::Augmented {
                stiffness: k,
                tolerance,
                ..
            } = enforcement
            else {
                break;
            };
            let deepest = bottom
                .iter()
                .fold(0.0_f64, |m, &d| m.max(-(self.start_gap + u[d])));
            if deepest <= tolerance || sweep >= updates {
                break;
            }
            for (lambda, &d) in multipliers.iter_mut().zip(&bottom) {
                *lambda = (*lambda - k * (self.start_gap + u[d])).max(0.0);
            }
            sweep += 1;
        }

        out.gaps = bottom.iter().map(|&d| self.start_gap + u[d]).collect();
        out.pressures = out
            .gaps
            .iter()
            .zip(&multipliers)
            .map(|(&gap, &lambda)| law(&enforcement, gap, lambda).1)
            .collect();
        out.table_force = out.pressures.iter().zip(&areas).map(|(p, a)| p * a).sum();
        // The plate's force is the elastic force on its nodes.
        let internal = stiffness.apply(&u);
        out.plate_force = -top.iter().map(|&d| internal[d]).sum::<f64>();
        out.displacements = u;
        Ok(out)
    }

    /// Total energy of the block and its contact, `+∞` when the barrier is
    /// crossed.
    fn energy(
        &self,
        enforcement: &Enforcement,
        bottom: &[usize],
        areas: &[f64],
        multipliers: &[f64],
        u: &[f64],
        internal: &[f64],
    ) -> f64 {
        let elastic: f64 = 0.5 * u.iter().zip(internal).map(|(a, b)| a * b).sum::<f64>();
        let contact: f64 = bottom
            .iter()
            .zip(areas)
            .zip(multipliers)
            .map(|((&d, a), &l)| a * law(enforcement, self.start_gap + u[d], l).0)
            .sum();
        elastic + contact
    }

    /// One Newton search for the balance with fixed multipliers.
    #[allow(clippy::too_many_arguments)]
    fn search(
        &self,
        enforcement: &Enforcement,
        stiffness: &Triplets,
        held: &[usize],
        bottom: &[usize],
        areas: &[f64],
        multipliers: &[f64],
        u: &mut [f64],
        out: &mut Pressed,
    ) -> Result<(), PlaneError> {
        let size = u.len();
        for _ in 0..MOST_ITERATIONS {
            let internal = stiffness.apply(u);
            let mut residual = internal.clone();
            let mut matrix = stiffness.clone();
            for ((&d, a), &l) in bottom.iter().zip(areas).zip(multipliers) {
                let (_, pressure, curvature) = law(enforcement, self.start_gap + u[d], l);
                residual[d] -= pressure * a;
                matrix.add(d, d, curvature * a);
            }
            for &d in held {
                residual[d] = 0.0;
            }
            let largest = residual.iter().fold(0.0_f64, |m, r| m.max(r.abs()));
            if largest < FORCE_TOLERANCE {
                return Ok(());
            }
            out.iterations += 1;
            hold(&mut matrix, held);
            let factor = matrix.factor()?;
            let mut step: Vec<f64> = residual.iter().map(|r| -r).collect();
            factor.solve(&mut step);
            // Never step beyond the time of impact with the barrier.
            let mut alpha: f64 = 1.0;
            if matches!(enforcement, Enforcement::Barrier { .. }) {
                for &d in bottom {
                    let (start, end) = (self.start_gap + u[d], self.start_gap + u[d] + step[d]);
                    if let Some(t) = time_of_impact(start, end) {
                        alpha = alpha.min(IMPACT_SHARE * t);
                    }
                }
                if alpha < 1.0 {
                    out.cut_steps += 1;
                }
            }
            // Backtrack until the energy falls.
            let before = self.energy(enforcement, bottom, areas, multipliers, u, &internal);
            let slope: f64 = residual.iter().zip(&step).map(|(r, s)| r * s).sum();
            let mut trial = vec![0.0; size];
            let mut accepted = false;
            for _ in 0..40 {
                for i in 0..size {
                    trial[i] = u[i] + alpha * step[i];
                }
                let after = self.energy(
                    enforcement,
                    bottom,
                    areas,
                    multipliers,
                    &trial,
                    &stiffness.apply(&trial),
                );
                if after <= before + 1e-4 * alpha * slope
                    || (after - before).abs() <= 1e-14 * before.abs().max(1e-30)
                {
                    accepted = true;
                    break;
                }
                alpha *= 0.5;
            }
            if !accepted {
                return Err(PlaneError::NoConvergence(out.iterations));
            }
            u.copy_from_slice(&trial);
        }
        Err(PlaneError::NoConvergence(MOST_ITERATIONS))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_barrier_and_its_derivatives_vanish_at_the_reach() {
        let reach = 1e-3;
        for d in [reach, 1.5 * reach] {
            assert_eq!(barrier(d, reach), 0.0);
            assert_eq!(barrier_slope(d, reach), 0.0);
            assert_eq!(barrier_curvature(d, reach), 0.0);
        }
        let near = reach * (1.0 - 1e-6);
        assert!(barrier(near, reach) < 1e-20);
        assert!(barrier_slope(near, reach).abs() < 1e-14);
        assert!(barrier_curvature(near, reach).abs() < 1e-4);
    }

    #[test]
    fn the_slope_and_curvature_are_the_derivatives() {
        let reach = 1e-3;
        for d in [1e-5, 1e-4, 3e-4, 7e-4] {
            let h = d * 1e-5;
            let slope = (barrier(d + h, reach) - barrier(d - h, reach)) / (2.0 * h);
            let curvature = (barrier_slope(d + h, reach) - barrier_slope(d - h, reach)) / (2.0 * h);
            assert!((slope - barrier_slope(d, reach)).abs() < 1e-6 * barrier_slope(d, reach).abs());
            assert!(
                (curvature - barrier_curvature(d, reach)).abs()
                    < 1e-6 * barrier_curvature(d, reach).abs()
            );
        }
    }
}
