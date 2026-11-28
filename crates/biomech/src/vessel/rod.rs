//! An artery as a rod that can buckle: a chain of nodes along its centre
//! line with axial and bending stiffness, held at its branch points and
//! free to slide and fold in between (R18b section 6, step 3).
//!
//! **What the rod stores.** Nodes `x₀ … x_n` joined by segments of
//! stress-free length `L₀ⱼ`. The atlas draws the artery in situ, where it
//! is axially prestretched, so the stress-free lengths are the atlas
//! segment lengths over the prestretch ([`Rod::from_centreline`]).
//!
//! **Energy.** The equilibrium is the minimum of
//!
//! ```text
//! E = Σⱼ L₀ⱼ ∫₁^λⱼ N(λ) dλ               axial, λⱼ = ℓⱼ / L₀ⱼ
//!   + Σᵢ ½ EI φᵢ² / ℓ̄ᵢ                     bending, φᵢ the turning angle at node i,
//!                                           ℓ̄ᵢ the mean stress-free length of its two segments
//!   + Σ ½ k_c (dᵢ − c)²  where dᵢ > c       the channel: node i at distance dᵢ from the
//!                                           channel's path, with clearance c
//!   + Σ ½ k_s (D − |xᵢ − xⱼ|)²  where closer  self-contact of non-neighbouring nodes
//! ```
//!
//! over the nodes that are not tied. `N(λ)` is the *effective* axial force
//! ([`AxialLaw`]): for a pressurised artery the wall's force less the
//! pressure on the lumen, `N_wall − p A` ([`TubeAxial`], from
//! [`ThinTube::effective_axial_force`]). That one term is how blood
//! pressure loads the rod: the pressure's potential is `−p V`, and with the
//! lumen volume `V = A ℓ` its derivative along the rod is `−p A`. On a bent
//! rod the same term produces the outward push `p A κ` per unit length, the
//! resultant `2 p A sin(φ/2)` over a bend through φ that R18b section 3.3
//! computes (*derived*). So a pressurised tube held at a fixed length
//! buckles once `p A` exceeds its wall tension plus the Euler load of its
//! free span, and every tie that shortens the span raises that load.
//!
//! **Ties.** A tied node is held at a given point: the branch points where
//! side arteries fix the trunk to bone and septa (R18b 1.4). Rotation is
//! free there (a pinned end).
//!
//! **Solver.** Minimisation by FIRE (Bitzek et al. 2006, the fast inertial
//! relaxation engine), which needs only the energy's gradient and, being a
//! descent, leaves an unstable straight state for the buckled one when an
//! imperfection is present.
//!
//! Units are SI. Torsion is not modelled: a round tube's twist does not
//! couple to its bending at this order (*judgement*).

use nalgebra::Vector3;

use super::wall::{ThinTube, WallError};

type V3 = Vector3<f64>;

/// The effective axial force of a segment as a function of its stretch.
pub trait AxialLaw {
    /// Axial force (N, tension positive) at stretch `λ = ℓ / L₀`.
    fn force(&self, stretch: f64) -> f64;
    /// `∫₁^λ N dλ'` (N): the axial energy per unit stress-free length.
    fn energy(&self, stretch: f64) -> f64;
}

/// A linear axial law `N = EA (λ − 1) − p A`, with a constant lumen load.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinearAxial {
    /// `EA`, N.
    pub axial_stiffness: f64,
    /// `p A`, N: the lumen pressure times the lumen area.
    pub pressure_force: f64,
}

impl AxialLaw for LinearAxial {
    fn force(&self, stretch: f64) -> f64 {
        self.axial_stiffness * (stretch - 1.0) - self.pressure_force
    }
    fn energy(&self, stretch: f64) -> f64 {
        let e = stretch - 1.0;
        0.5 * self.axial_stiffness * e * e - self.pressure_force * e
    }
}

/// The effective axial force of a pressurised [`ThinTube`] at a fixed
/// lumen pressure, tabulated in stretch and interpolated linearly (so that
/// the energy, integrated exactly from the table, is consistent with it).
#[derive(Clone, Debug, PartialEq)]
pub struct TubeAxial {
    lo: f64,
    step: f64,
    forces: Vec<f64>,
    /// `∫_lo^{λₖ} N` at each table point.
    cumulative: Vec<f64>,
    /// `∫_lo^1 N`.
    at_one: f64,
}

/// Stretches tabulated by [`TubeAxial`].
const TABLE_LO: f64 = 0.6;
const TABLE_HI: f64 = 1.9;
const TABLE_STEP: f64 = 0.001;

impl TubeAxial {
    /// Tabulates `tube`'s effective axial force at `pressure` (Pa).
    pub fn new(tube: &ThinTube, pressure: f64) -> Result<Self, WallError> {
        let count = ((TABLE_HI - TABLE_LO) / TABLE_STEP).round() as usize + 1;
        let forces = (0..count)
            .map(|k| tube.effective_axial_force(pressure, TABLE_LO + TABLE_STEP * k as f64))
            .collect::<Result<Vec<_>, _>>()?;
        let mut cumulative = Vec::with_capacity(count);
        let mut acc = 0.0;
        for k in 0..count {
            if k > 0 {
                acc += 0.5 * (forces[k - 1] + forces[k]) * TABLE_STEP;
            }
            cumulative.push(acc);
        }
        let mut table = Self {
            lo: TABLE_LO,
            step: TABLE_STEP,
            forces,
            cumulative,
            at_one: 0.0,
        };
        table.at_one = table.integral(1.0);
        Ok(table)
    }

    /// Cell index and position in it, clamped to the table's end cells
    /// (outside the table the law is extended linearly).
    fn cell(&self, stretch: f64) -> (usize, f64) {
        let last = self.forces.len() - 2;
        let x = (stretch - self.lo) / self.step;
        let k = (x.floor().max(0.0) as usize).min(last);
        (k, x - k as f64)
    }

    fn integral(&self, stretch: f64) -> f64 {
        let (k, t) = self.cell(stretch);
        let (a, b) = (self.forces[k], self.forces[k + 1]);
        // ∫ over the part t of cell k of the linear interpolant
        self.cumulative[k] + self.step * (a * t + 0.5 * (b - a) * t * t)
    }
}

impl AxialLaw for TubeAxial {
    fn force(&self, stretch: f64) -> f64 {
        let (k, t) = self.cell(stretch);
        self.forces[k] + (self.forces[k + 1] - self.forces[k]) * t
    }
    fn energy(&self, stretch: f64) -> f64 {
        self.integral(stretch) - self.at_one
    }
}

/// A node held at a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tie {
    pub node: usize,
    pub position: V3,
}

/// The channel the rod lies in: a path in the tissue it may slide along
/// freely, and leave only by `clearance` before the tissue pushes back.
#[derive(Clone, Debug, PartialEq)]
pub struct Channel {
    pub path: Vec<V3>,
    /// m.
    pub clearance: f64,
    /// N/m.
    pub stiffness: f64,
}

/// Self-contact: non-neighbouring nodes closer than `diameter` push apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelfContact {
    /// The rod's outer diameter, m.
    pub diameter: f64,
    /// N/m.
    pub stiffness: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Rod<L> {
    /// Stress-free length of each segment, m.
    pub rest_lengths: Vec<f64>,
    /// `EI`, N·m².
    pub bending_stiffness: f64,
    pub axial: L,
    pub ties: Vec<Tie>,
    pub channel: Option<Channel>,
    pub contact: Option<SelfContact>,
}

/// Settings of the minimisation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solve {
    /// Converged when no free node's net force exceeds this, N.
    pub tolerance: f64,
    pub max_iterations: usize,
}

/// An equilibrium of the rod.
#[derive(Clone, Debug, PartialEq)]
pub struct RodState {
    pub positions: Vec<V3>,
    /// Effective axial force of each segment, N (tension positive).
    pub axial_forces: Vec<f64>,
    /// Turning angle at each interior node, rad.
    pub turning_angles: Vec<f64>,
    pub iterations: usize,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum RodError {
    #[error("a rod needs at least two segments and as many positions as nodes ({nodes} nodes, {positions} positions)")]
    Shape { nodes: usize, positions: usize },
    #[error("segment {0} has no positive stress-free length")]
    RestLength(usize),
    #[error("tie on node {0}, which the rod does not have")]
    Tie(usize),
    #[error("not converged after {iterations} iterations: largest force {residual} N")]
    NotConverged { iterations: usize, residual: f64 },
}

/// The angle between `a` and `b`, and `φ / sin φ` (1 at φ = 0).
fn angle(a: &V3, b: &V3) -> (f64, f64) {
    let s = a.cross(b).norm();
    let c = a.dot(b);
    let phi = s.atan2(c);
    let sin = phi.sin();
    (phi, if sin.abs() < 1e-12 { 1.0 } else { phi / sin })
}

/// Nearest point to `x` on the polyline `path`.
fn nearest(path: &[V3], x: &V3) -> V3 {
    let mut best = (f64::INFINITY, path[0]);
    for w in path.windows(2) {
        let (a, b) = (w[0], w[1]);
        let ab = b - a;
        let l2 = ab.dot(&ab);
        let t = if l2 > 0.0 {
            ((x - a).dot(&ab) / l2).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let q = a + ab * t;
        let d = (x - q).norm();
        if d < best.0 {
            best = (d, q);
        }
    }
    best.1
}

impl<L: AxialLaw> Rod<L> {
    /// The rod whose in-situ shape is `points` with axial prestretch
    /// `prestretch` (stress-free lengths are the in-situ ones over it).
    pub fn from_centreline(
        points: &[V3],
        prestretch: f64,
        bending_stiffness: f64,
        axial: L,
    ) -> Self {
        Self {
            rest_lengths: points
                .windows(2)
                .map(|w| (w[1] - w[0]).norm() / prestretch)
                .collect(),
            bending_stiffness,
            axial,
            ties: Vec::new(),
            channel: None,
            contact: None,
        }
    }

    pub fn nodes(&self) -> usize {
        self.rest_lengths.len() + 1
    }

    fn check(&self, x: &[V3]) -> Result<(), RodError> {
        if self.rest_lengths.len() < 2 || x.len() != self.nodes() {
            return Err(RodError::Shape {
                nodes: self.nodes(),
                positions: x.len(),
            });
        }
        if let Some(j) = self
            .rest_lengths
            .iter()
            .position(|l| !(l.is_finite() && *l > 0.0))
        {
            return Err(RodError::RestLength(j));
        }
        if let Some(t) = self.ties.iter().find(|t| t.node >= self.nodes()) {
            return Err(RodError::Tie(t.node));
        }
        Ok(())
    }

    /// Index distance beyond which two nodes are tested for self-contact:
    /// far enough apart along the rod that they could not touch unbent.
    fn contact_skip(&self, diameter: f64) -> usize {
        let shortest = self
            .rest_lengths
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min);
        (diameter / shortest).ceil() as usize + 2
    }

    /// The total energy at positions `x` (J).
    pub fn energy(&self, x: &[V3]) -> f64 {
        let mut e = 0.0;
        for (j, l0) in self.rest_lengths.iter().enumerate() {
            e += l0 * self.axial.energy((x[j + 1] - x[j]).norm() / l0);
        }
        for i in 1..self.nodes() - 1 {
            let (phi, _) = angle(&(x[i] - x[i - 1]), &(x[i + 1] - x[i]));
            let lbar = 0.5 * (self.rest_lengths[i - 1] + self.rest_lengths[i]);
            e += 0.5 * self.bending_stiffness * phi * phi / lbar;
        }
        if let Some(ch) = &self.channel {
            for xi in x {
                let d = (xi - nearest(&ch.path, xi)).norm();
                if d > ch.clearance {
                    e += 0.5 * ch.stiffness * (d - ch.clearance).powi(2);
                }
            }
        }
        if let Some(sc) = &self.contact {
            let skip = self.contact_skip(sc.diameter);
            for i in 0..x.len() {
                for j in i + skip..x.len() {
                    let d = (x[i] - x[j]).norm();
                    if d < sc.diameter {
                        e += 0.5 * sc.stiffness * (sc.diameter - d).powi(2);
                    }
                }
            }
        }
        e
    }

    /// The energy's gradient at `x` (N), tied nodes included.
    pub fn gradient(&self, x: &[V3]) -> Vec<V3> {
        let mut g = vec![V3::zeros(); x.len()];
        for (j, l0) in self.rest_lengths.iter().enumerate() {
            let e = x[j + 1] - x[j];
            let l = e.norm();
            if l > 0.0 {
                let f = e * (self.axial.force(l / l0) / l);
                g[j + 1] += f;
                g[j] -= f;
            }
        }
        for i in 1..self.nodes() - 1 {
            let (e1, e2) = (x[i] - x[i - 1], x[i + 1] - x[i]);
            let (n1, n2) = (e1.norm(), e2.norm());
            if n1 == 0.0 || n2 == 0.0 {
                continue;
            }
            let (u1, u2) = (e1 / n1, e2 / n2);
            let (_, ratio) = angle(&e1, &e2);
            let cos = u1.dot(&u2);
            let lbar = 0.5 * (self.rest_lengths[i - 1] + self.rest_lengths[i]);
            // dE/dφ = EI φ/ℓ̄; dφ/de₁ = −(û₂ − cos φ û₁)/(|e₁| sin φ), and alike for e₂
            let k = self.bending_stiffness / lbar * ratio;
            let de1 = -(u2 - u1 * cos) * (k / n1);
            let de2 = -(u1 - u2 * cos) * (k / n2);
            g[i - 1] -= de1;
            g[i] += de1 - de2;
            g[i + 1] += de2;
        }
        if let Some(ch) = &self.channel {
            for (i, xi) in x.iter().enumerate() {
                let r = xi - nearest(&ch.path, xi);
                let d = r.norm();
                if d > ch.clearance {
                    g[i] += r * (ch.stiffness * (d - ch.clearance) / d);
                }
            }
        }
        if let Some(sc) = &self.contact {
            let skip = self.contact_skip(sc.diameter);
            for i in 0..x.len() {
                for j in i + skip..x.len() {
                    let r = x[i] - x[j];
                    let d = r.norm();
                    if d < sc.diameter && d > 0.0 {
                        let f = r * (sc.stiffness * (sc.diameter - d) / d);
                        g[i] -= f;
                        g[j] += f;
                    }
                }
            }
        }
        g
    }

    /// A bound on the stiffest mode's stiffness (N/m), for the time step.
    fn stiffest(&self) -> f64 {
        let shortest = self
            .rest_lengths
            .iter()
            .copied()
            .fold(f64::INFINITY, f64::min);
        let d = 1e-4;
        let axial = ((self.axial.force(1.0 + d) - self.axial.force(1.0 - d)) / (2.0 * d)).abs();
        let mut k = 4.0 * axial / shortest + 16.0 * self.bending_stiffness / shortest.powi(3);
        if let Some(ch) = &self.channel {
            k += ch.stiffness;
        }
        if let Some(sc) = &self.contact {
            k += 2.0 * sc.stiffness;
        }
        k
    }

    /// The equilibrium reached from `start` (tied nodes are first moved to
    /// their ties).
    pub fn solve(&self, start: &[V3], settings: &Solve) -> Result<RodState, RodError> {
        self.check(start)?;
        let mut x = start.to_vec();
        let mut free = vec![true; x.len()];
        for t in &self.ties {
            x[t.node] = t.position;
            free[t.node] = false;
        }
        // FIRE with unit masses; the largest step resolves the stiffest mode
        let dt_max = 0.5 / self.stiffest().sqrt();
        let (n_min, f_inc, f_dec, alpha0, f_alpha) = (5usize, 1.1, 0.5, 0.1, 0.99);
        let mut dt = 0.1 * dt_max;
        let mut alpha = alpha0;
        let mut since_reset = 0usize;
        let mut v = vec![V3::zeros(); x.len()];
        let force = |x: &[V3]| -> Vec<V3> {
            let mut f: Vec<V3> = self.gradient(x).into_iter().map(|g| -g).collect();
            for (fi, is_free) in f.iter_mut().zip(&free) {
                if !is_free {
                    *fi = V3::zeros();
                }
            }
            f
        };
        let mut f = force(&x);
        for iteration in 0..settings.max_iterations {
            let residual = f.iter().map(|fi| fi.norm()).fold(0.0, f64::max);
            if residual <= settings.tolerance {
                return Ok(self.state(x, iteration));
            }
            let power: f64 = f.iter().zip(&v).map(|(fi, vi)| fi.dot(vi)).sum();
            if power > 0.0 {
                let vn = v.iter().map(|vi| vi.norm_squared()).sum::<f64>().sqrt();
                let fnorm = f.iter().map(|fi| fi.norm_squared()).sum::<f64>().sqrt();
                if fnorm > 0.0 {
                    for (vi, fi) in v.iter_mut().zip(&f) {
                        *vi = *vi * (1.0 - alpha) + fi * (alpha * vn / fnorm);
                    }
                }
                since_reset += 1;
                if since_reset > n_min {
                    dt = (dt * f_inc).min(dt_max);
                    alpha *= f_alpha;
                }
            } else {
                v.iter_mut().for_each(|vi| *vi = V3::zeros());
                dt *= f_dec;
                alpha = alpha0;
                since_reset = 0;
            }
            for ((xi, vi), fi) in x.iter_mut().zip(v.iter_mut()).zip(&f) {
                *vi += fi * dt;
                *xi += *vi * dt;
            }
            f = force(&x);
        }
        let residual = f.iter().map(|fi| fi.norm()).fold(0.0, f64::max);
        Err(RodError::NotConverged {
            iterations: settings.max_iterations,
            residual,
        })
    }

    fn state(&self, positions: Vec<V3>, iterations: usize) -> RodState {
        let axial_forces = self
            .rest_lengths
            .iter()
            .enumerate()
            .map(|(j, l0)| {
                self.axial
                    .force((positions[j + 1] - positions[j]).norm() / l0)
            })
            .collect();
        let turning_angles = (1..positions.len() - 1)
            .map(|i| {
                angle(
                    &(positions[i] - positions[i - 1]),
                    &(positions[i + 1] - positions[i]),
                )
                .0
            })
            .collect();
        RodState {
            positions,
            axial_forces,
            turning_angles,
            iterations,
        }
    }
}

impl RodState {
    /// The largest distance of a node from the straight line through `a`
    /// and `b`, m.
    pub fn largest_offset(&self, a: &V3, b: &V3) -> f64 {
        let axis = (b - a).normalize();
        self.positions
            .iter()
            .map(|x| {
                let r = x - a;
                (r - axis * r.dot(&axis)).norm()
            })
            .fold(0.0, f64::max)
    }

    /// The smallest bend radius, `ℓ̄ / φ` at the interior nodes (m), from
    /// the deformed segment lengths.
    pub fn smallest_bend_radius(&self) -> f64 {
        self.turning_angles
            .iter()
            .enumerate()
            .map(|(k, phi)| {
                let i = k + 1;
                let lbar = 0.5
                    * ((self.positions[i] - self.positions[i - 1]).norm()
                        + (self.positions[i + 1] - self.positions[i]).norm());
                if *phi > 0.0 {
                    lbar / phi
                } else {
                    f64::INFINITY
                }
            })
            .fold(f64::INFINITY, f64::min)
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::PI;

    use super::*;
    use crate::vessel::hydrostatic::MMHG;
    use crate::vessel::wall::GohWall;

    const LENGTH: f64 = 0.1;
    const SEGMENTS: usize = 40;
    const EI: f64 = 1e-6;

    fn euler_load(length: f64) -> f64 {
        PI * PI * EI / (length * length)
    }

    /// Nodes evenly along x from 0 to `chord`, with a small half-sine
    /// imperfection in y (a thousandth of the length).
    fn line(chord: f64) -> Vec<V3> {
        (0..=SEGMENTS)
            .map(|k| {
                let s = k as f64 / SEGMENTS as f64;
                V3::new(chord * s, 1e-3 * LENGTH * (PI * s).sin(), 0.0)
            })
            .collect()
    }

    fn rod(prestretch: f64, axial: LinearAxial, chord: f64) -> Rod<LinearAxial> {
        let straight: Vec<V3> = (0..=SEGMENTS)
            .map(|k| V3::new(LENGTH * k as f64 / SEGMENTS as f64, 0.0, 0.0))
            .collect();
        let mut r = Rod::from_centreline(&straight, prestretch, EI, axial);
        r.ties = vec![
            Tie {
                node: 0,
                position: V3::zeros(),
            },
            Tie {
                node: SEGMENTS,
                position: V3::new(chord, 0.0, 0.0),
            },
        ];
        r
    }

    fn settings() -> Solve {
        Solve {
            tolerance: 1e-10,
            max_iterations: 400_000,
        }
    }

    #[test]
    fn the_gradient_is_the_energy_s_derivative() -> Result<(), RodError> {
        let mut r = rod(
            1.1,
            LinearAxial {
                axial_stiffness: 1.0,
                pressure_force: 3e-4,
            },
            0.08,
        );
        r.channel = Some(Channel {
            path: vec![V3::zeros(), V3::new(0.1, 0.0, 0.0)],
            clearance: 2e-3,
            stiffness: 50.0,
        });
        r.contact = Some(SelfContact {
            diameter: 8e-3,
            stiffness: 80.0,
        });
        // a coiled shape so that the channel and the self-contact both act
        let x: Vec<V3> = (0..=SEGMENTS)
            .map(|k| {
                let s = k as f64 / SEGMENTS as f64;
                V3::new(
                    0.03 * s + 0.004 * (9.0 * s).cos(),
                    0.006 * (9.0 * s).sin(),
                    0.001 * (3.0 * s).sin(),
                )
            })
            .collect();
        r.check(&x)?;
        let g = r.gradient(&x);
        let h = 1e-8;
        for i in [1, 7, 20, 33] {
            for c in 0..3 {
                let (mut a, mut b) = (x.clone(), x.clone());
                a[i][c] += h;
                b[i][c] -= h;
                let fd = (r.energy(&a) - r.energy(&b)) / (2.0 * h);
                assert!(
                    (fd - g[i][c]).abs() <= 1e-5 * g[i][c].abs().max(1e-3),
                    "{i} {c}: {fd} {}",
                    g[i][c]
                );
            }
        }
        Ok(())
    }

    /// A pinned rod shortened by 2 % buckles at the Euler load: the end
    /// load is `π² EI / L²` times `1 + Δ/(2L)` (the elastica, Δ the end
    /// shortening less the axial compression), and the midspan deflection
    /// is `(2L/π) √(Δ/L)`.
    #[test]
    fn a_compressed_rod_buckles_at_the_euler_load() -> Result<(), RodError> {
        let ea = 1.0;
        let chord = LENGTH * 0.98;
        let r = rod(
            1.0,
            LinearAxial {
                axial_stiffness: ea,
                pressure_force: 0.0,
            },
            chord,
        );
        let s = r.solve(&line(chord), &settings())?;
        let p_cr = euler_load(LENGTH);
        // at midspan the rod is parallel to the chord, so its axial force is
        // the end load (at the pins it is that times the cosine of the slope)
        let end = -s.axial_forces[SEGMENTS / 2];
        let delta = 0.02 - end / ea; // geometric shortening ratio
        let expected = p_cr * (1.0 + 0.5 * delta);
        assert!((end - expected).abs() < 0.01 * expected, "{end} {expected}");
        let a = s.largest_offset(&V3::zeros(), &V3::new(chord, 0.0, 0.0));
        let a_expected = 2.0 * LENGTH / PI * delta.sqrt();
        assert!(
            (a - a_expected).abs() < 0.05 * a_expected,
            "{a} {a_expected}"
        );
        Ok(())
    }

    /// Lumen pressure alone buckles a tube held at its stress-free length
    /// once `p A` exceeds the Euler load (the effective axial force
    /// `N_wall − p A` reaches `−π² EI/L²`), and not before.
    #[test]
    fn lumen_pressure_buckles_a_tube_held_at_its_length() -> Result<(), RodError> {
        let p_cr = euler_load(LENGTH);
        let ends = (V3::zeros(), V3::new(LENGTH, 0.0, 0.0));
        let below = rod(
            1.0,
            LinearAxial {
                axial_stiffness: 1.0,
                pressure_force: 0.5 * p_cr,
            },
            LENGTH,
        )
        .solve(&line(LENGTH), &settings())?;
        assert!(below.largest_offset(&ends.0, &ends.1) < 1e-6 * LENGTH);
        let above = rod(
            1.0,
            LinearAxial {
                axial_stiffness: 1.0,
                pressure_force: 2.0 * p_cr,
            },
            LENGTH,
        )
        .solve(&line(LENGTH), &settings())?;
        assert!(above.largest_offset(&ends.0, &ends.1) > 0.01 * LENGTH);
        // the effective force has fallen to (about) the Euler load
        assert!((-above.axial_forces[SEGMENTS / 2] - p_cr).abs() < 0.02 * p_cr);
        Ok(())
    }

    /// A tie at midspan halves the free span and so quadruples the load a
    /// pressurised tube can take before it buckles: the branch points are
    /// what keep an artery straight.
    #[test]
    fn a_tie_at_a_branch_point_raises_the_buckling_pressure() -> Result<(), RodError> {
        let p_cr = euler_load(LENGTH);
        let ends = (V3::zeros(), V3::new(LENGTH, 0.0, 0.0));
        for (load, buckles) in [(3.0, false), (5.0, true)] {
            let mut r = rod(
                1.0,
                LinearAxial {
                    axial_stiffness: 1.0,
                    pressure_force: load * p_cr,
                },
                LENGTH,
            );
            r.ties.push(Tie {
                node: SEGMENTS / 2,
                position: V3::new(0.5 * LENGTH, 0.0, 0.0),
            });
            // an imperfection the midspan tie does not remove: a full sine
            let start: Vec<V3> = (0..=SEGMENTS)
                .map(|k| {
                    let s = k as f64 / SEGMENTS as f64;
                    V3::new(LENGTH * s, 1e-3 * LENGTH * (2.0 * PI * s).sin(), 0.0)
                })
                .collect();
            let s = r.solve(&start, &settings())?;
            let offset = s.largest_offset(&ends.0, &ends.1);
            assert_eq!(
                offset > 0.01 * LENGTH,
                buckles,
                "load {load}: offset {offset}"
            );
        }
        Ok(())
    }

    /// R18b section 4.1's slack bound: a tube prestretched by λ can give up
    /// `L (1 − 1/λ)` of its length before its tension vanishes. Short of it
    /// the rod stays straight and taut; beyond it, it buckles.
    #[test]
    fn a_prestretched_rod_stays_taut_until_its_slack_is_used() -> Result<(), RodError> {
        let lambda = 1.2;
        let bound = LENGTH * (1.0 - 1.0 / lambda);
        let law = LinearAxial {
            axial_stiffness: 1.0,
            pressure_force: 0.0,
        };
        let taut_chord = LENGTH - 0.8 * bound;
        let taut = rod(lambda, law, taut_chord).solve(&line(taut_chord), &settings())?;
        assert!(taut.axial_forces[0] > 0.0);
        assert!(taut.largest_offset(&V3::zeros(), &V3::new(taut_chord, 0.0, 0.0)) < 1e-6 * LENGTH);
        let slack_chord = LENGTH - 1.2 * bound;
        let slack = rod(lambda, law, slack_chord).solve(&line(slack_chord), &settings())?;
        assert!(slack.axial_forces[0] < 0.0);
        assert!(
            slack.largest_offset(&V3::zeros(), &V3::new(slack_chord, 0.0, 0.0)) > 0.05 * LENGTH
        );
        Ok(())
    }

    /// In a channel the slack rod folds within the clearance (plus the
    /// penetration its push needs) instead of bowing out.
    #[test]
    fn a_channel_keeps_the_fold_within_its_clearance() -> Result<(), RodError> {
        let lambda = 1.2;
        let chord = LENGTH - 1.2 * LENGTH * (1.0 - 1.0 / lambda);
        let clearance = 2e-3;
        let mut r = rod(
            lambda,
            LinearAxial {
                axial_stiffness: 1.0,
                pressure_force: 0.0,
            },
            chord,
        );
        r.channel = Some(Channel {
            path: vec![V3::zeros(), V3::new(chord, 0.0, 0.0)],
            clearance,
            stiffness: 1e3,
        });
        r.contact = Some(SelfContact {
            diameter: 1e-3,
            stiffness: 1e3,
        });
        let s = r.solve(&line(chord), &settings())?;
        let offset = s.largest_offset(&V3::zeros(), &V3::new(chord, 0.0, 0.0));
        assert!(
            offset > 0.5 * clearance && offset < 1.2 * clearance,
            "{offset}"
        );
        Ok(())
    }

    /// A brachial-sized artery of the calibrated wall at mean pressure,
    /// prestretched 1.2 in situ (R18b's judgement, unmeasured), over a
    /// 100 mm span: taut with the elbow straight; once the span's chord has
    /// shortened by R18b's 45 mm (the atlas chord at 90° of flexion) it is
    /// slack and folds inside its channel.
    #[test]
    fn a_pressurised_artery_folds_when_the_elbow_takes_up_its_slack(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let p = (80.0 + 40.0 / 3.0) * MMHG;
        let lambda = 1.2;
        let tube = ThinTube::matching(
            GohWall::jadidi2021_young_femoral().with_k2(17.7),
            p,
            lambda,
            2.0e-3,
            62e3,
        )?;
        let law = TubeAxial::new(&tube, p)?;
        let ei = tube.bending_stiffness(p, lambda)?;
        let span = 0.1;
        let straight: Vec<V3> = (0..=50)
            .map(|k| V3::new(span * k as f64 / 50.0, 0.0, 0.0))
            .collect();
        let settings = Solve {
            tolerance: 1e-8,
            max_iterations: 2_000_000,
        };
        let make = |chord: f64| {
            let mut r = Rod::from_centreline(&straight, lambda, ei, law.clone());
            r.ties = vec![
                Tie {
                    node: 0,
                    position: V3::zeros(),
                },
                Tie {
                    node: 50,
                    position: V3::new(chord, 0.0, 0.0),
                },
            ];
            r.channel = Some(Channel {
                path: vec![V3::zeros(), V3::new(chord, 0.0, 0.0)],
                clearance: 3e-3,
                stiffness: 1e3,
            });
            r.contact = Some(SelfContact {
                diameter: 4.4e-3,
                stiffness: 1e3,
            });
            r
        };
        let start = |chord: f64| -> Vec<V3> {
            (0..=50)
                .map(|k| {
                    let s = k as f64 / 50.0;
                    V3::new(chord * s, 1e-4 * (PI * s).sin(), 0.0)
                })
                .collect()
        };
        let straight_state = make(span).solve(&start(span), &settings)?;
        assert!(straight_state.axial_forces[0] > 0.0);
        let folded = make(span - 0.045).solve(&start(span - 0.045), &settings)?;
        assert!(folded.axial_forces.iter().all(|n| *n < 0.0));
        let offset = folded.largest_offset(&V3::zeros(), &V3::new(span - 0.045, 0.0, 0.0));
        assert!(offset > 1e-3 && offset < 4e-3, "{offset}");
        Ok(())
    }
}
