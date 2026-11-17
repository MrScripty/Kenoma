//! The tissue's weight and inertia.
//!
//! Without this module the tissue is massless: it is in balance at the end
//! of every step, and its weight and inertia are counted in the rigid
//! segments of the skeleton. Here each body is given the mass of its tissue,
//! from a density per brick, and two things follow from it, each switched on
//! separately ([`TissueDynamics`]).
//!
//! **Weight.** A constant body force `ρ g` on every Gauss point of every
//! brick, carried to the corners by the shape functions:
//! `f_a = g Σ_g m_g N_a(ξ_g)`, with `m_g` the mass the Gauss point stands for
//! (its share of the brick's volume, as the energy is integrated, times the
//! density). The shape functions sum to one, so the loads sum to the body's
//! weight. For a body force that is constant in space the consistent nodal
//! loads and the lumped ones are the same numbers. The weight enters the
//! potential as `−Σ f_a · x_a` ([`Weight`]), so the joint forces stay minus
//! the derivative of the potential with respect to the joint coordinates.
//!
//! **Inertia.** Each step of the tissue minimises the incremental potential
//!
//! ```text
//! Π(x) = ½ c (x − x̂)ᵀ M (x − x̂) + E(x) − f · x
//! ```
//!
//! whose stationarity is `M c (x − x̂) + ∇E(x) = f`, the momentum equation of
//! the integrator once `c (x − x̂)` is that integrator's acceleration at the
//! end of the step (Gast et al. 2015, `gast2015-optimization-integrator`,
//! for backward Euler; the same form holds for the others below). The
//! integrators differ only in `c` and `x̂` and in how the velocity is
//! updated afterwards ([`Integrator`]), so the search for balance is the
//! same Newton search on a potential that has one more, positive definite,
//! term ([`Inertia`]): `c M` is added to the stiffness, on its diagonal
//! blocks for a lumped mass and on the bricks' own blocks for a consistent
//! one, so the matrix's pattern does not change.
//!
//! The bound nodes are held where the skeleton puts them, as before. Their
//! share of the inertia term then does not change the shape, but it does
//! change the force that holds them, so the reaction on the bones includes
//! the inertial force of the tissue they carry.

use nalgebra::{Matrix3, SMatrix, Vector3};

use super::solid::{Curvature, Solid, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;

/// How the tissue's mass is spread over its nodes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MassMatrix {
    /// Each node carries the row sum of the consistent matrix: a diagonal
    /// matrix. The row sums are positive for the trilinear brick.
    #[default]
    Lumped,
    /// `M_ab = Σ_g m_g N_a(ξ_g) N_b(ξ_g)` over the bricks' Gauss points:
    /// the mass matrix of the interpolation itself, integrated exactly by
    /// the 2×2×2 rule for a brick whose Jacobian is constant.
    Consistent,
}

/// How the tissue's motion is advanced through a step. Every one of them
/// makes each step a minimisation ([`Integrator::predict`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Integrator {
    /// First order; damps a mode of angular frequency `ω` by
    /// `1/√(1 + (ω Δt)²)` a step, whatever the material does.
    BackwardEuler,
    /// The Newmark family with the Bossak (Wood–Bossak–Zienkiewicz) shift of
    /// the inertia, `(1 − α_m) M a₁ + α_m M a₀ + ∇E(x₁) = f`, with
    /// `x₁ = x₀ + Δt v₀ + Δt² ((½ − β) a₀ + β a₁)` and
    /// `v₁ = v₀ + Δt ((1 − γ) a₀ + γ a₁)`. `α_m = 0, β = ¼, γ = ½` is the
    /// trapezoidal rule (average acceleration), second order and without
    /// numerical damping; [`Integrator::bossak`] gives the second-order
    /// members with damping controlled by their spectral radius at infinite
    /// frequency.
    Newmark { beta: f64, gamma: f64, alpha_m: f64 },
    /// The two-step backward differentiation formula: second order,
    /// L-stable, and damping. A step whose length differs from the one
    /// before it, or that has none before it, is taken by backward Euler.
    Bdf2,
}

impl Integrator {
    /// The trapezoidal rule: Newmark with `β = ¼, γ = ½`.
    pub const TRAPEZOIDAL: Self = Self::Newmark {
        beta: 0.25,
        gamma: 0.5,
        alpha_m: 0.0,
    };

    /// The Bossak member of the generalised-α family (Chung & Hulbert 1993
    /// with `α_f = 0`): second order, its amplification at infinite frequency
    /// `spectral_radius` (1 is the trapezoidal rule; 0.5 is a common choice).
    /// `α_m = (ρ∞ − 1)/(ρ∞ + 1)`, `γ = ½ − α_m`, `β = ¼ (1 − α_m)²`.
    pub fn bossak(spectral_radius: f64) -> Self {
        let rho = spectral_radius.clamp(0.0, 1.0);
        let alpha_m = (rho - 1.0) / (rho + 1.0);
        Self::Newmark {
            beta: 0.25 * (1.0 - alpha_m) * (1.0 - alpha_m),
            gamma: 0.5 - alpha_m,
            alpha_m,
        }
    }

    /// The coefficient `c` and the anchor `x̂` of the inertia term for a
    /// step of `time_step` seconds from positions `x` with `motion`: the
    /// minimiser of `½ c (x − x̂)ᵀ M (x − x̂) + E(x) − f·x` is the
    /// integrator's position at the end of the step.
    pub fn predict(&self, time_step: f64, x: &[Vector3<f64>], motion: &NodeMotion) -> Prediction {
        let dt = time_step;
        let (v, a) = (&motion.velocities, &motion.accelerations);
        match self.effective(dt, motion) {
            Self::Newmark {
                beta,
                gamma: _,
                alpha_m,
            } => {
                let coefficient = (1.0 - alpha_m) / (beta * dt * dt);
                let anchor = (0..x.len())
                    .map(|n| {
                        let predicted = x[n] + v[n] * dt + a[n] * (dt * dt * (0.5 - beta));
                        predicted - a[n] * (alpha_m / coefficient)
                    })
                    .collect();
                Prediction {
                    coefficient,
                    anchor,
                }
            }
            Self::Bdf2 => {
                // `effective` returns BDF2 only with a previous step.
                let (xp, vp) = match &motion.previous {
                    Some((xp, vp, _)) => (xp, vp),
                    None => (&motion.velocities, &motion.velocities),
                };
                let anchor = (0..x.len())
                    .map(|n| {
                        let base = x[n] * (4.0 / 3.0) - xp[n] / 3.0;
                        let speed = v[n] * (4.0 / 3.0) - vp[n] / 3.0;
                        base + speed * (2.0 / 3.0 * dt)
                    })
                    .collect();
                Prediction {
                    coefficient: 9.0 / (4.0 * dt * dt),
                    anchor,
                }
            }
            Self::BackwardEuler => Prediction {
                coefficient: 1.0 / (dt * dt),
                anchor: (0..x.len()).map(|n| x[n] + v[n] * dt).collect(),
            },
        }
    }

    /// The motion at the end of a step of `time_step` seconds that went from
    /// `start` (with `motion`) to `end`.
    pub fn advance(
        &self,
        time_step: f64,
        start: &[Vector3<f64>],
        end: &[Vector3<f64>],
        motion: &NodeMotion,
    ) -> NodeMotion {
        let dt = time_step;
        let (v, a) = (&motion.velocities, &motion.accelerations);
        let count = start.len();
        let (velocities, accelerations): (Vec<_>, Vec<_>) = match self.effective(dt, motion) {
            Self::Newmark {
                beta,
                gamma,
                alpha_m: _,
            } => (0..count)
                .map(|n| {
                    let predicted = start[n] + v[n] * dt + a[n] * (dt * dt * (0.5 - beta));
                    let a1 = (end[n] - predicted) / (beta * dt * dt);
                    (v[n] + (a[n] * (1.0 - gamma) + a1 * gamma) * dt, a1)
                })
                .unzip(),
            Self::Bdf2 => {
                let (xp, vp) = match &motion.previous {
                    Some((xp, vp, _)) => (xp, vp),
                    None => (&motion.velocities, &motion.velocities),
                };
                (0..count)
                    .map(|n| {
                        let base = start[n] * (4.0 / 3.0) - xp[n] / 3.0;
                        let speed = v[n] * (4.0 / 3.0) - vp[n] / 3.0;
                        let v1 = (end[n] - base) * (1.5 / dt);
                        (v1, (v1 - speed) * (1.5 / dt))
                    })
                    .unzip()
            }
            Self::BackwardEuler => (0..count)
                .map(|n| {
                    let v1 = (end[n] - start[n]) / dt;
                    (v1, (v1 - v[n]) / dt)
                })
                .unzip(),
        };
        NodeMotion {
            velocities,
            accelerations,
            previous: Some((start.to_vec(), v.clone(), dt)),
            strain: None,
        }
    }

    /// The integrator this step is taken with: BDF2 falls back to backward
    /// Euler without a previous step of the same length.
    fn effective(&self, time_step: f64, motion: &NodeMotion) -> Self {
        match self {
            Self::Bdf2 => match &motion.previous {
                Some((_, _, last)) if (last - time_step).abs() <= 1e-12 * time_step => Self::Bdf2,
                _ => Self::BackwardEuler,
            },
            other => *other,
        }
    }
}

/// The inertia term of one step: its coefficient and anchor
/// ([`Integrator::predict`]).
#[derive(Clone, Debug, PartialEq)]
pub struct Prediction {
    /// `c`, in 1/s².
    pub coefficient: f64,
    /// `x̂` for every node, in metres.
    pub anchor: Vec<Vector3<f64>>,
}

/// The velocity and acceleration of every node, and what a two-step
/// integrator needs of the step before.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeMotion {
    pub velocities: Vec<Vector3<f64>>,
    pub accelerations: Vec<Vector3<f64>>,
    /// Positions and velocities at the start of the last step, and its
    /// length.
    #[allow(clippy::type_complexity)]
    previous: Option<(Vec<Vector3<f64>>, Vec<Vector3<f64>>, f64)>,
    /// The strain rates of the damped bodies' Gauss points, when the
    /// tissue has viscous damping stepped by the Newmark rule
    /// ([`super::viscosity::StrainMotion`]); `None` otherwise.
    pub(crate) strain: Option<super::viscosity::StrainMotion>,
}

impl NodeMotion {
    /// `count` nodes at rest.
    pub fn at_rest(count: usize) -> Self {
        Self {
            velocities: vec![Vector3::zeros(); count],
            accelerations: vec![Vector3::zeros(); count],
            previous: None,
            strain: None,
        }
    }
}

/// Which of the tissue's weight and inertia are modelled. Both are off by
/// default, and with both off nothing changes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TissueDynamics {
    /// The acceleration of gravity acting on the tissue, in m/s² (the
    /// skeleton's, [`crate::multibody::Multibody::gravity`]); `None` leaves
    /// the tissue weightless.
    pub gravity: Option<Vector3<f64>>,
    /// The tissue's inertia over a time step; `None` keeps it quasi-static.
    pub inertia: Option<InertiaOptions>,
}

/// How the tissue's inertia is modelled.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InertiaOptions {
    pub integrator: Integrator,
    pub mass: MassMatrix,
}

/// The values of the eight corners' trilinear shape functions at the eight
/// Gauss points, `[g][a]`, in the order of [`super::element`]: bit 0 of the
/// number is x, bit 1 y, bit 2 z, set for the positive side.
fn shape_values() -> [[f64; 8]; 8] {
    let point = 1.0 / 3.0_f64.sqrt();
    let sign = |number: usize, axis: usize| if (number >> axis) & 1 == 1 { 1.0 } else { -1.0 };
    std::array::from_fn(|g| {
        std::array::from_fn(|a| {
            (0..3)
                .map(|axis| 0.5 * (1.0 + sign(a, axis) * sign(g, axis) * point))
                .product()
        })
    })
}

/// Why a body's mass could not be formed.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum MassError {
    #[error("{found} densities were given for {expected} bricks")]
    WrongLength { expected: usize, found: usize },
    #[error("brick {element}: the density must be finite and not negative")]
    InvalidDensity { element: usize },
}

/// The mass of one body.
#[derive(Clone, Debug, PartialEq)]
pub struct BodyMass {
    /// Each brick's corner nodes.
    nodes: Vec<[usize; 8]>,
    /// Each brick's consistent mass matrix, in kilograms.
    matrices: Vec<SMatrix<f64, 8, 8>>,
    /// Each node's lumped mass, in kilograms.
    lumped: Vec<f64>,
}

impl BodyMass {
    /// The mass of `solid` with brick `e` of density `densities[e]`, in
    /// kg/m³. Each Gauss point stands for the volume the energy gives it
    /// ([`Solid::point_volumes`]).
    pub fn new(solid: &Solid, densities: &[f64]) -> Result<Self, MassError> {
        let elements = solid.elements();
        if densities.len() != elements.len() {
            return Err(MassError::WrongLength {
                expected: elements.len(),
                found: densities.len(),
            });
        }
        let shape = shape_values();
        let mut lumped = vec![0.0; solid.node_count()];
        let mut matrices = Vec::with_capacity(elements.len());
        for (index, (element, &density)) in elements.iter().zip(densities).enumerate() {
            if !(density.is_finite() && density >= 0.0) {
                return Err(MassError::InvalidDensity { element: index });
            }
            let volumes = solid.point_volumes(index);
            let mut matrix = SMatrix::<f64, 8, 8>::zeros();
            for (g, volume) in volumes.iter().enumerate() {
                let mass = density * volume;
                for a in 0..8 {
                    for b in 0..8 {
                        matrix[(a, b)] += mass * shape[g][a] * shape[g][b];
                    }
                }
            }
            for (a, &node) in element.nodes.iter().enumerate() {
                lumped[node] += matrix.row(a).sum();
            }
            matrices.push(matrix);
        }
        Ok(Self {
            nodes: elements.iter().map(|element| element.nodes).collect(),
            matrices,
            lumped,
        })
    }

    /// Each node's lumped mass, in kilograms.
    pub fn lumped(&self) -> &[f64] {
        &self.lumped
    }

    /// The body's mass, in kilograms.
    pub fn total(&self) -> f64 {
        self.lumped.iter().sum()
    }
}

/// The masses of the bodies solved together, in the numbering of their
/// system.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GroupMass {
    lumped: Vec<f64>,
    elements: Vec<([usize; 8], SMatrix<f64, 8, 8>)>,
}

impl GroupMass {
    /// The masses of `bodies`, each with the index of its first node in the
    /// group, over `node_count` nodes; a body without a mass is massless.
    pub fn new(bodies: &[(Option<&BodyMass>, usize)], node_count: usize) -> Self {
        let mut lumped = vec![0.0; node_count];
        let mut elements = Vec::new();
        for (mass, offset) in bodies {
            let Some(mass) = mass else {
                continue;
            };
            for (node, value) in mass.lumped.iter().enumerate() {
                lumped[offset + node] += value;
            }
            for (nodes, matrix) in mass.nodes.iter().zip(&mass.matrices) {
                elements.push((nodes.map(|node| node + offset), *matrix));
            }
        }
        Self { lumped, elements }
    }

    /// Each node's lumped mass, in kilograms.
    pub fn lumped(&self) -> &[f64] {
        &self.lumped
    }

    /// The kinetic energy `½ vᵀ M v` of nodes moving at `velocities`, in
    /// joules.
    pub fn kinetic_energy(&self, kind: MassMatrix, velocities: &[Vector3<f64>]) -> f64 {
        match kind {
            MassMatrix::Lumped => {
                0.5 * self
                    .lumped
                    .iter()
                    .zip(velocities)
                    .map(|(m, v)| m * v.norm_squared())
                    .sum::<f64>()
            }
            MassMatrix::Consistent => {
                let mut energy = 0.0;
                for (nodes, matrix) in &self.elements {
                    for a in 0..8 {
                        for b in 0..8 {
                            energy += 0.5
                                * matrix[(a, b)]
                                * velocities[nodes[a]].dot(&velocities[nodes[b]]);
                        }
                    }
                }
                energy
            }
        }
    }

    /// The momentum `M v` summed over the nodes, in kg·m/s.
    pub fn momentum(&self, velocities: &[Vector3<f64>]) -> Vector3<f64> {
        // Both matrices have the same row sums.
        self.lumped
            .iter()
            .zip(velocities)
            .map(|(m, v)| v * *m)
            .sum()
    }
}

/// The tissue's weight as an energy term: `−Σ m_a g · x_a`.
pub struct Weight<'a> {
    /// Each node's lumped mass, in kilograms.
    pub masses: &'a [f64],
    /// The acceleration of gravity, in m/s².
    pub gravity: Vector3<f64>,
}

impl EnergyTerm for Weight<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        _stiffness: Option<&mut BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, SolidError> {
        if x.len() != self.masses.len() {
            return Err(SolidError::WrongLength {
                expected: self.masses.len(),
                found: x.len(),
            });
        }
        let mut energy = 0.0;
        for ((position, slot), &mass) in x.iter().zip(gradient.iter_mut()).zip(self.masses) {
            let force = self.gravity * mass;
            energy -= force.dot(position);
            *slot -= force;
        }
        Ok(energy)
    }
}

/// The inertia of one step as an energy term:
/// `½ c (x − x̂)ᵀ M (x − x̂)`. Positive definite, so its positive
/// curvature is its exact curvature.
pub struct Inertia<'a> {
    pub mass: &'a GroupMass,
    pub kind: MassMatrix,
    pub prediction: &'a Prediction,
}

impl EnergyTerm for Inertia<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let anchor = &self.prediction.anchor;
        if x.len() != anchor.len() || x.len() != self.mass.lumped.len() {
            return Err(SolidError::WrongLength {
                expected: anchor.len(),
                found: x.len(),
            });
        }
        let c = self.prediction.coefficient;
        let mut energy = 0.0;
        match self.kind {
            MassMatrix::Lumped => {
                for (node, (&mass, (position, target))) in self
                    .mass
                    .lumped
                    .iter()
                    .zip(x.iter().zip(anchor))
                    .enumerate()
                {
                    let away = position - target;
                    energy += 0.5 * c * mass * away.norm_squared();
                    gradient[node] += away * (c * mass);
                    if let Some(matrix) = stiffness.as_deref_mut() {
                        matrix.add(node, node, &(Matrix3::identity() * (c * mass)));
                    }
                }
            }
            MassMatrix::Consistent => {
                for (nodes, matrix) in &self.mass.elements {
                    let away: [Vector3<f64>; 8] =
                        std::array::from_fn(|a| x[nodes[a]] - anchor[nodes[a]]);
                    for a in 0..8 {
                        let mut force = Vector3::zeros();
                        for b in 0..8 {
                            force += away[b] * matrix[(a, b)];
                        }
                        energy += 0.5 * c * away[a].dot(&force);
                        gradient[nodes[a]] += force * c;
                        if let Some(stiffness) = stiffness.as_deref_mut() {
                            for b in 0..8 {
                                stiffness.add(
                                    nodes[a],
                                    nodes[b],
                                    &(Matrix3::identity() * (c * matrix[(a, b)])),
                                );
                            }
                        }
                    }
                }
            }
        }
        Ok(energy)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shape_functions_sum_to_one_at_every_gauss_point() {
        for row in shape_values() {
            assert!((row.iter().sum::<f64>() - 1.0).abs() < 1e-15);
        }
    }

    /// One mass on a spring, stepped by `integrator`, the step's
    /// minimisation solved exactly: returns the positions and velocities.
    fn oscillate(integrator: Integrator, omega: f64, dt: f64, steps: usize) -> Vec<(f64, f64)> {
        let mut x = vec![Vector3::new(1.0, 0.0, 0.0)];
        let mut motion = NodeMotion::at_rest(1);
        // Start at rest at the top of the swing: the acceleration there.
        motion.accelerations[0] = -x[0] * omega * omega;
        let mut out = vec![(x[0].x, 0.0)];
        for _ in 0..steps {
            let prediction = integrator.predict(dt, &x, &motion);
            // Minimiser of ½ c (x − x̂)² + ½ ω² x² (unit mass).
            let c = prediction.coefficient;
            let end = vec![prediction.anchor[0] * (c / (c + omega * omega))];
            motion = integrator.advance(dt, &x, &end, &motion);
            x = end;
            out.push((x[0].x, motion.velocities[0].x));
        }
        out
    }

    #[test]
    fn backward_euler_damps_a_spring_by_its_known_factor_and_the_trapezoidal_rule_does_not() {
        let omega = 2.0 * std::f64::consts::PI * 13.4;
        let dt = 0.005;
        let energy = |(x, v): (f64, f64)| 0.5 * v * v + 0.5 * omega * omega * x * x;
        let euler = oscillate(Integrator::BackwardEuler, omega, dt, 200);
        // Per step the energy falls by the square of the amplitude factor.
        let factor = 1.0 / (1.0 + (omega * dt).powi(2));
        for pair in euler.windows(2).skip(1).take(50) {
            let ratio = energy(pair[1]) / energy(pair[0]);
            assert!((ratio - factor).abs() < 1e-9, "{ratio} against {factor}");
        }
        let trapezoid = oscillate(Integrator::TRAPEZOIDAL, omega, dt, 2000);
        let first = energy(trapezoid[0]);
        for state in &trapezoid {
            assert!((energy(*state) / first - 1.0).abs() < 1e-12);
        }
    }

    #[test]
    fn bossak_and_bdf2_damp_less_than_backward_euler_and_are_of_second_order() {
        let omega = 2.0 * std::f64::consts::PI * 13.4;
        let period = 1.0 / 13.4;
        // Position after one period, from x = 1 at rest: 1 exactly.
        let error = |integrator: Integrator, dt: f64| {
            let steps = (period / dt).round() as usize;
            let dt = period / steps as f64;
            (oscillate(integrator, omega, dt, steps)
                .last()
                .map_or(0.0, |s| s.0)
                - 1.0)
                .abs()
        };
        for integrator in [
            Integrator::TRAPEZOIDAL,
            Integrator::bossak(0.5),
            Integrator::Bdf2,
        ] {
            let (coarse, fine) = (
                error(integrator, period / 40.0),
                error(integrator, period / 80.0),
            );
            assert!(
                coarse / fine > 3.5,
                "{integrator:?}: {coarse} then {fine} on halving the step"
            );
        }
        let (euler, bossak) = (
            error(Integrator::BackwardEuler, period / 15.0),
            error(Integrator::bossak(0.5), period / 15.0),
        );
        assert!(
            bossak < 0.2 * euler,
            "Bossak {bossak}, backward Euler {euler}"
        );
    }
}
