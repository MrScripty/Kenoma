//! A prototype of the mixed displacement–pressure solve for one body.
//!
//! The brick's volume-changing energy uses one mean volume ratio `θ` per
//! brick (mean dilatation), so each brick's stiffness is
//!
//! `K_e = A_e + c_e g_e g_eᵀ`, `g_e = ∇θ`, `c_e = V U''(θ)`,
//!
//! with `A_e` the shape-changing part and the geometric part of the
//! volume-changing one. Summed, `K = A + Bᵀ C B`, `B` the rows `g_eᵀ`. The
//! condensed system `K u = f` is the same as the saddle-point system
//!
//! ```text
//! [ A   Bᵀ  ] [u]   [f]
//! [ B  −C⁻¹ ] [q] = [0]      (q = C B u, a pressure times a volume)
//! ```
//!
//! so keeping the brick's pressure as an unknown changes the solve, not the
//! element or its answer. In the condensed form the bulk part, `κ/μ ≈ 2·10⁴`
//! times the shear part, dominates the matrix and slows a multigrid that
//! works on it to a crawl; in the mixed form the displacement block holds
//! shear-scale entries only and the bulk modulus appears as the small
//! `C⁻¹`, which a block preconditioner handles for any `κ` (Klawonn 1998,
//! `klawonn1998`, for saddle points with a penalty term; Silvester & Wathen
//! 1994, `silvester-wathen-1994`, for block-diagonal ones).
//!
//! A fraction `augmentation` of each `c_e` is left in the displacement
//! block, `A' = A + Bᵀ C₀ B`, `C = C₀ + C₁`: the shape-changing part alone
//! does not resist volume change at all, and a small bulk part makes `A'`
//! an ordinary compressible elasticity for the multigrid. The system solved
//! is then `[A' Bᵀ; B −C₁⁻¹]`, still exactly equivalent.
//!
//! The preconditioner is block diagonal, `diag(M_A, S̃)`: one V-cycle of
//! the multigrid of `A'`, and for each brick the diagonal approximation of
//! the pressure's Schur complement `C₁⁻¹ + B A'⁻¹ Bᵀ`,
//! `S̃_e = 1/c₁ₑ + g_eᵀ D⁻¹ g_e`, `D` the node blocks of `A'`. MINRES then
//! solves the symmetric indefinite system.

use nalgebra::{Matrix3, SMatrix, SVector, Vector3};

use super::csr::Csr;
use super::hierarchy::{Hierarchy, MultigridError, MultigridOptions};
use super::krylov::{self, KrylovReport};
use super::{flatten, stiffness_hierarchy, unflatten};
use crate::tissue::solid::{Curvature, Solid, SolidError};
use crate::tissue::sparse::{BlockMatrix, Held};

/// One body's stiffness split into its displacement block and its bricks'
/// volume-changing parts.
pub struct MixedSystem {
    /// `A' = A + Bᵀ C₀ B`, held coordinates included as in the stiffness.
    pub displacement: BlockMatrix,
    /// Each brick's nodes and `g_e` (zero on held coordinates).
    rows: Vec<([usize; 8], SVector<f64, 24>)>,
    /// Each brick's `c₁`.
    remaining: Vec<f64>,
    held: Vec<Held>,
}

/// Why a mixed solve failed.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum MixedError {
    #[error(transparent)]
    Solid(#[from] SolidError),
    #[error(transparent)]
    Multigrid(#[from] MultigridError),
    /// `augmentation` must be at least 0 and below 1.
    #[error("augmentation {0} is outside [0, 1)")]
    Augmentation(f64),
    /// The split keeps one pressure per brick; a solid whose bricks share
    /// volume laws ([`Solid::with_aggregates`]) is not supported.
    #[error(
        "the mixed split keeps one pressure per brick, but the solid's bricks share volume laws"
    )]
    Aggregated,
}

impl MixedSystem {
    /// The split of `solid`'s exact stiffness in shape `x`, with its
    /// fibres held still, a fraction `augmentation` of each brick's
    /// volume-changing stiffness left in the displacement block.
    pub fn for_solid(
        solid: &Solid,
        x: &[Vector3<f64>],
        activations: &[f64],
        held: &[Held],
        augmentation: f64,
    ) -> Result<Self, MixedError> {
        Self::split(solid, x, activations, held, augmentation, false)
    }

    /// As [`Self::for_solid`], with each brick's shape-changing part `A_e`
    /// stripped of its negative curvature (its negative eigenvalues set to
    /// zero) before the volume-changing part, which is positive, is added
    /// back: the mixed form's own positive stiffness. It is not the
    /// positive stiffness of the condensed brick, which clamps `K_e` whole
    /// (P4 section 7, item 5).
    pub fn for_solid_positive(
        solid: &Solid,
        x: &[Vector3<f64>],
        activations: &[f64],
        held: &[Held],
        augmentation: f64,
    ) -> Result<Self, MixedError> {
        Self::split(solid, x, activations, held, augmentation, true)
    }

    fn split(
        solid: &Solid,
        x: &[Vector3<f64>],
        activations: &[f64],
        held: &[Held],
        augmentation: f64,
        positive: bool,
    ) -> Result<Self, MixedError> {
        if !(0.0..1.0).contains(&augmentation) {
            return Err(MixedError::Augmentation(augmentation));
        }
        if solid.has_aggregates() {
            return Err(MixedError::Aggregated);
        }
        solid.check(x, x.len(), None)?;
        let mut displacement = solid.stiffness_pattern();
        let mut rows = Vec::with_capacity(solid.elements().len());
        let mut remaining = Vec::with_capacity(solid.elements().len());
        for (index, element) in solid.elements().iter().enumerate() {
            let response = solid.respond(index, x, activations, None, true, Curvature::Exact)?;
            let weight = solid.weight(index);
            let mut g = response.dilatation_gradient;
            let c = weight * response.volumetric_curvature;
            let kept = augmentation * c;
            // A_e = w H − c g gᵀ, then A'_e = A_e + c₀ g gᵀ.
            let mut shape = response.hessian * weight - g * g.transpose() * c;
            if positive {
                let eigen = shape.symmetric_eigen();
                let clamped = eigen.eigenvalues.map(|value| value.max(0.0));
                shape = eigen.eigenvectors
                    * SMatrix::<f64, 24, 24>::from_diagonal(&clamped)
                    * eigen.eigenvectors.transpose();
            }
            let hessian = shape + g * g.transpose() * kept;
            for (a, &row) in element.nodes.iter().enumerate() {
                for (b, &column) in element.nodes.iter().enumerate() {
                    let block: Matrix3<f64> = hessian.fixed_view::<3, 3>(3 * a, 3 * b).into_owned();
                    displacement.add(row, column, &block);
                }
            }
            for (a, &node) in element.nodes.iter().enumerate() {
                for axis in 0..3 {
                    if held.get(node).is_some_and(|flags| flags[axis]) {
                        g[3 * a + axis] = 0.0;
                    }
                }
            }
            rows.push((element.nodes, g));
            remaining.push(c - kept);
        }
        Ok(Self {
            displacement,
            rows,
            remaining,
            held: held.to_vec(),
        })
    }

    /// The condensed matrix `A' + Bᵀ C₁ B` as blocks, for a direct solve of
    /// the same system (held coordinates as in the displacement block).
    pub fn condensed(&self) -> BlockMatrix {
        let mut matrix = self.displacement.clone();
        for ((nodes, g), c) in self.rows.iter().zip(&self.remaining) {
            let outer = g * g.transpose() * *c;
            for (a, &row) in nodes.iter().enumerate() {
                for (b, &column) in nodes.iter().enumerate() {
                    let block: Matrix3<f64> = outer.fixed_view::<3, 3>(3 * a, 3 * b).into_owned();
                    matrix.add(row, column, &block);
                }
            }
        }
        matrix
    }

    /// Unknowns of the saddle-point system: three per node, one per brick.
    pub fn size(&self) -> usize {
        3 * self.displacement.node_count() + self.rows.len()
    }

    /// `y_q = B u` for every brick.
    fn divergence(&self, u: &[f64], out: &mut [f64]) {
        for ((nodes, g), value) in self.rows.iter().zip(out.iter_mut()) {
            let mut sum = 0.0;
            for (a, &node) in nodes.iter().enumerate() {
                for axis in 0..3 {
                    sum += g[3 * a + axis] * u[3 * node + axis];
                }
            }
            *value = sum;
        }
    }

    /// `y_u += Bᵀ q`.
    fn add_gradient(&self, q: &[f64], out: &mut [f64]) {
        for ((nodes, g), value) in self.rows.iter().zip(q) {
            for (a, &node) in nodes.iter().enumerate() {
                for axis in 0..3 {
                    out[3 * node + axis] += g[3 * a + axis] * value;
                }
            }
        }
    }

    /// The condensed product `K u = A' u + Bᵀ C₁ B u`.
    pub fn condensed_multiply(&self, a: &Csr, u: &[f64]) -> Vec<f64> {
        let mut out = a.multiply(u);
        let mut q = vec![0.0; self.rows.len()];
        self.divergence(u, &mut q);
        for (value, c) in q.iter_mut().zip(&self.remaining) {
            *value *= c;
        }
        self.add_gradient(&q, &mut out);
        out
    }

    /// Solves `K u = f` through the saddle-point system by MINRES with the
    /// block preconditioner, to a fall of `tolerance` in the preconditioned
    /// residual. Returns `u`, the report, and the condensed system's
    /// relative residual `‖f − K u‖ / ‖f‖`.
    pub fn solve(
        &self,
        f: &[Vector3<f64>],
        positions: &[Vector3<f64>],
        options: &MultigridOptions,
        tolerance: f64,
        max_iterations: usize,
    ) -> Result<(Vec<Vector3<f64>>, KrylovReport, f64), MixedError> {
        let hierarchy = stiffness_hierarchy(&self.displacement, &self.held, positions, options)?;
        let (u, report, residual) = self.solve_with(&hierarchy, f, tolerance, max_iterations);
        Ok((u, report, residual))
    }

    /// [`Self::solve`] with a hierarchy already made for the displacement
    /// block.
    pub fn solve_with(
        &self,
        hierarchy: &Hierarchy,
        f: &[Vector3<f64>],
        tolerance: f64,
        max_iterations: usize,
    ) -> (Vec<Vector3<f64>>, KrylovReport, f64) {
        let Some(a) = hierarchy.matrix() else {
            return (
                vec![Vector3::zeros(); f.len()],
                KrylovReport {
                    iterations: 0,
                    relative_residual: 0.0,
                    truncated: false,
                    preconditioner_failed: false,
                    converged: true,
                },
                0.0,
            );
        };
        let n = a.rows();
        let schur = self.schur_diagonal(a);
        let multiply = |x: &[f64], y: &mut [f64]| {
            let (u, q) = x.split_at(n);
            let (yu, yq) = y.split_at_mut(n);
            a.multiply_into(u, yu);
            self.add_gradient(q, yu);
            self.divergence(u, yq);
            for ((value, qi), c) in yq.iter_mut().zip(q).zip(&self.remaining) {
                *value -= qi / c;
            }
        };
        let precondition = |r: &[f64], z: &mut [f64]| {
            let (ru, rq) = r.split_at(n);
            let (zu, zq) = z.split_at_mut(n);
            hierarchy.apply(ru, zu);
            for ((value, ri), s) in zq.iter_mut().zip(rq).zip(&schur) {
                *value = ri / s;
            }
        };
        let mut b = flatten(f, &self.held);
        b.resize(n + self.rows.len(), 0.0);
        let (x, report) = krylov::minres(&multiply, &b, &precondition, tolerance, max_iterations);
        let u = &x[..n];
        let ku = self.condensed_multiply(a, u);
        let norm = |v: &[f64]| v.iter().map(|value| value * value).sum::<f64>().sqrt();
        let f_flat = &b[..n];
        let difference: Vec<f64> = f_flat.iter().zip(&ku).map(|(p, q)| p - q).collect();
        let residual = norm(&difference) / norm(f_flat).max(f64::MIN_POSITIVE);
        (unflatten(u), report, residual)
    }

    /// `S̃_e = 1/c₁ₑ + g_eᵀ D⁻¹ g_e`.
    fn schur_diagonal(&self, a: &Csr) -> Vec<f64> {
        let nodes = self.displacement.node_count();
        let inverses: Vec<Matrix3<f64>> = (0..nodes)
            .map(|node| {
                let block = a.dense_block(3 * node..3 * node + 3);
                let m = Matrix3::from_row_slice(&block);
                m.cholesky().map_or_else(
                    || Matrix3::identity() / m.norm().max(f64::MIN_POSITIVE),
                    |f| f.inverse(),
                )
            })
            .collect();
        self.rows
            .iter()
            .zip(&self.remaining)
            .map(|((element_nodes, g), c)| {
                let mut sum = 1.0 / c;
                for (corner, &node) in element_nodes.iter().enumerate() {
                    let part: Vector3<f64> = g.fixed_rows::<3>(3 * corner).into_owned();
                    sum += part.dot(&(inverses[node] * part));
                }
                sum
            })
            .collect()
    }
}
