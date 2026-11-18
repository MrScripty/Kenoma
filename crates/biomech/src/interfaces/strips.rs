//! Two strips side by side, held at one end and pulled at the other by
//! different forces, joined along their shared side by an interface law:
//! the miniature of two subtendons of one tendon (Handsfield et al. 2017,
//! `handsfield2017`, found that sliding between subtendons makes the
//! displacement of a tendon nonuniform).
//!
//! Strip A lies on `0 ≤ y ≤ w`, strip B on `w ≤ y ≤ 2w`, both from `x = 0`
//! (held) to `x = L` (pulled). Each node of A's upper edge faces a node of
//! B's lower edge at the same place; the pair stands for the area
//! `A` of its share of the edge times the depth, and stores, with
//! `δ = u_A − u_B` the difference of their displacements:
//!
//! - **bonded:** `½ k A |δ|²`, a tie (`crate::tissue::tie`);
//! - **frictionless, tied normal:** `½ k A δ_y²`, the sides kept together
//!   across the interface and free along it;
//! - **bounded shear:** the tied normal plus `A φ(δ_x)`, with
//!   `φ(s) = (τ²/k_t) ln cosh(k_t s/τ)`, the saturating law of
//!   `crate::tissue::interface::SaturatingShear` (R13c, section 4.4).
//!
//! The strips are plane stress (a thin layer free to thin), so a material
//! as nearly incompressible as tendon does not lock.

use super::plane::{hold, quad_stiffness, Elastic, PlaneError, Triplets};
use crate::tissue::interface::SaturatingShear;

/// How the two strips are joined along their shared side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Join {
    /// No slip and no separation.
    Bonded,
    /// No separation; free sliding.
    Frictionless,
    /// No separation; sliding resisted by `τ tanh(k_t s / τ)`.
    BoundedShear {
        /// `k_t`, pascals per metre of slip.
        stiffness: f64,
        /// `τ`, the largest shear traction, pascals.
        limit: f64,
    },
}

/// The two strips. Lengths in metres, forces in newtons.
#[derive(Clone, Debug, PartialEq)]
pub struct Strips {
    /// Length of each strip.
    pub length: f64,
    /// Width of each strip.
    pub width: f64,
    /// Quadrilaterals along and across each strip.
    pub along: usize,
    /// Quadrilaterals across each strip.
    pub across: usize,
    /// Material of both strips (plane stress).
    pub material: Elastic,
    /// Force pulling the far end of strip A, and of strip B.
    pub forces: (f64, f64),
    /// Stiffness holding the two sides together, pascals per metre.
    pub penalty: f64,
}

/// The pulled strips.
#[derive(Clone, Debug, PartialEq)]
pub struct Pulled {
    /// x of each interface pair.
    pub positions: Vec<f64>,
    /// Displacement along the strips of A's side of each pair, metres.
    pub along_a: Vec<f64>,
    /// The same for B's side.
    pub along_b: Vec<f64>,
    /// Shear traction on A from B at each pair, pascals (positive along +x).
    pub shear: Vec<f64>,
    /// Mean displacement along x of the far end of A, and of B.
    pub ends: (f64, f64),
    /// Force passed from B to A across the interface along x, newtons.
    pub passed: f64,
    /// Newton iterations.
    pub iterations: usize,
    /// Displacement of every unknown, `2 n` and `2 n + 1` for node `n`
    /// ([`Strips::node`]).
    pub displacements: Vec<f64>,
}

impl Strips {
    fn rows(&self) -> usize {
        2 * (self.across + 1)
    }

    /// Node `(i, j)` of strip A (`b = false`) or B.
    pub fn node(&self, b: bool, i: usize, j: usize) -> usize {
        i * self.rows() + if b { self.across + 1 } else { 0 } + j
    }

    fn position(&self, b: bool, i: usize, j: usize) -> [f64; 2] {
        let y0 = if b { self.width } else { 0.0 };
        [
            self.length * i as f64 / self.along as f64,
            y0 + self.width * j as f64 / self.across as f64,
        ]
    }

    fn validate(&self, join: &Join) -> Result<(), PlaneError> {
        self.material.validated()?;
        let sizes = self.length > 0.0 && self.width > 0.0 && self.along > 0 && self.across > 0;
        let law = match *join {
            Join::BoundedShear { stiffness, limit } => stiffness > 0.0 && limit > 0.0,
            _ => true,
        };
        if !sizes
            || !law
            || !(self.penalty > 0.0)
            || !self.forces.0.is_finite()
            || !self.forces.1.is_finite()
        {
            return Err(PlaneError::Invalid(
                "strip sizes, forces and laws must be positive".into(),
            ));
        }
        Ok(())
    }

    /// Pulls the strips with the interface `join`.
    pub fn pull(&self, join: Join) -> Result<Pulled, PlaneError> {
        self.validate(&join)?;
        let size = 2 * (self.along + 1) * self.rows();
        let mut base = Triplets::new(size);
        for b in [false, true] {
            for i in 0..self.along {
                for j in 0..self.across {
                    let corners = [
                        self.position(b, i, j),
                        self.position(b, i + 1, j),
                        self.position(b, i + 1, j + 1),
                        self.position(b, i, j + 1),
                    ];
                    let nodes = [
                        self.node(b, i, j),
                        self.node(b, i + 1, j),
                        self.node(b, i + 1, j + 1),
                        self.node(b, i, j + 1),
                    ];
                    let k = quad_stiffness(&corners, &self.material)?;
                    for (p, np) in nodes.iter().enumerate() {
                        for (q, nq) in nodes.iter().enumerate() {
                            for (r, c) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                                base.add(2 * np + r, 2 * nq + c, k[(2 * p + r, 2 * q + c)]);
                            }
                        }
                    }
                }
            }
        }
        // Pairs along the shared side, each with its area.
        let h = self.length / self.along as f64;
        let pairs: Vec<(usize, usize, f64)> = (0..=self.along)
            .map(|i| {
                let share = if i == 0 || i == self.along {
                    h / 2.0
                } else {
                    h
                };
                (
                    self.node(false, i, self.across),
                    self.node(true, i, 0),
                    share * self.material.thickness,
                )
            })
            .collect();
        // Held end, and the pull spread over each far end as a uniform traction.
        let mut held = Vec::new();
        let mut load = vec![0.0; size];
        for b in [false, true] {
            let force = if b { self.forces.1 } else { self.forces.0 };
            for j in 0..=self.across {
                let n = self.node(b, 0, j);
                held.push(2 * n);
                held.push(2 * n + 1);
                let share = if j == 0 || j == self.across { 0.5 } else { 1.0 };
                load[2 * self.node(b, self.along, j)] += force * share / self.across as f64;
            }
            // The frictionless sheath: the outer edges keep their line.
            let outer = if b { self.across } else { 0 };
            for i in 1..=self.along {
                held.push(2 * self.node(b, i, outer) + 1);
            }
        }
        for (a, b, area) in &pairs {
            match join {
                Join::Bonded => {
                    base.add_outer(&[(2 * a, 1.0), (2 * b, -1.0)], self.penalty * area);
                    base.add_outer(&[(2 * a + 1, 1.0), (2 * b + 1, -1.0)], self.penalty * area);
                }
                Join::Frictionless | Join::BoundedShear { .. } => {
                    base.add_outer(&[(2 * a + 1, 1.0), (2 * b + 1, -1.0)], self.penalty * area);
                }
            }
        }

        // The bonded and frictionless joins are linear: one Newton step is
        // the answer. The bounded shear is convex: Newton with backtracking.
        let shear = |u: &[f64], a: usize, b: usize| -> Option<SaturatingShear> {
            match join {
                Join::BoundedShear { stiffness, limit } => {
                    let s = u[2 * a] - u[2 * b];
                    let mut law = SaturatingShear::at(s.abs(), stiffness, limit);
                    law.traction = law.traction.copysign(s);
                    Some(law)
                }
                _ => None,
            }
        };
        let quadratic = |u: &[f64]| -> Vec<f64> {
            // base u, without the held rows touched.
            let mut f = vec![0.0; u.len()];
            for &(r, c, v) in base_entries(&base) {
                f[r] += v * u[c];
                if r != c {
                    f[c] += v * u[r];
                }
            }
            f
        };
        let energy = |u: &[f64]| -> f64 {
            let ku = quadratic(u);
            let mut e: f64 = u.iter().zip(&ku).map(|(a, b)| 0.5 * a * b).sum::<f64>()
                - u.iter().zip(&load).map(|(a, b)| a * b).sum::<f64>();
            for &(a, b, area) in &pairs {
                if let Some(law) = shear(u, a, b) {
                    e += area * law.energy;
                }
            }
            e
        };
        let mut u = vec![0.0; size];
        let mut iterations = 0;
        let scale = self.forces.0.abs().max(self.forces.1.abs()).max(1e-6);
        for _ in 0..100 {
            let mut residual = quadratic(&u);
            for (r, l) in residual.iter_mut().zip(&load) {
                *r -= l;
            }
            let mut matrix = base.clone();
            for &(a, b, area) in &pairs {
                if let Some(law) = shear(&u, a, b) {
                    residual[2 * a] += area * law.traction;
                    residual[2 * b] -= area * law.traction;
                    matrix.add_outer(&[(2 * a, 1.0), (2 * b, -1.0)], area * law.curvature);
                }
            }
            for &d in &held {
                residual[d] = 0.0;
            }
            let largest = residual.iter().fold(0.0_f64, |m, r| m.max(r.abs()));
            if largest < 1e-11 * scale {
                break;
            }
            iterations += 1;
            hold(&mut matrix, &held);
            let mut step: Vec<f64> = residual.iter().map(|r| -r).collect();
            matrix.factor()?.solve(&mut step);
            let before = energy(&u);
            let slope: f64 = residual.iter().zip(&step).map(|(r, s)| r * s).sum();
            let mut alpha = 1.0;
            let mut trial = u.clone();
            for _ in 0..40 {
                for ((t, x), s) in trial.iter_mut().zip(&u).zip(&step) {
                    *t = x + alpha * s;
                }
                let after = energy(&trial);
                if after <= before + 1e-4 * alpha * slope || (after - before).abs() < 1e-15 * scale
                {
                    break;
                }
                alpha *= 0.5;
            }
            u = trial;
            if iterations == 100 {
                return Err(PlaneError::NoConvergence(iterations));
            }
        }

        let mut out = Pulled {
            positions: (0..=self.along).map(|i| h * i as f64).collect(),
            along_a: Vec::new(),
            along_b: Vec::new(),
            shear: Vec::new(),
            ends: (0.0, 0.0),
            passed: 0.0,
            iterations,
            displacements: Vec::new(),
        };
        for &(a, b, area) in &pairs {
            out.along_a.push(u[2 * a]);
            out.along_b.push(u[2 * b]);
            // Traction on A along x: minus the slope of the interface energy.
            let traction = match join {
                Join::Bonded => -self.penalty * (u[2 * a] - u[2 * b]),
                Join::Frictionless => 0.0,
                Join::BoundedShear { .. } => shear(&u, a, b).map_or(0.0, |l| -l.traction),
            };
            out.shear.push(traction);
            out.passed += traction * area;
        }
        let end = |b: bool| {
            (0..=self.across)
                .map(|j| u[2 * self.node(b, self.along, j)])
                .sum::<f64>()
                / (self.across + 1) as f64
        };
        out.ends = (end(false), end(true));
        out.displacements = u;
        Ok(out)
    }
}

fn base_entries(t: &Triplets) -> &[(usize, usize, f64)] {
    t.entries()
}
