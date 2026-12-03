//! Fat as layers of six-node prisms (wedges) on nodes of their own
//! (soft-tissue rounds ST2 and ST3; R25a sections 3.4–3.5, R25b section 4).
//!
//! The subcutaneous fat is 2.6–5.5 mm thick on the arm (`neumann2018`) and
//! thins to nothing over the olecranon (R25b M1): below even a 4 mm lattice.
//! R25a therefore builds it as one layer of wedges between the skin's
//! triangulation and an inner face offset by the measured thickness, and
//! R25b showed that one wedge through the fat matches a resolved layer
//! within 3.4 % when the fat slides on its inner face. The elbow's fat pads
//! (ST2) are the same law in a thicker layer on the humerus's fossae, with
//! several wedges through it.
//!
//! **Element.** Nodes 0–2 are one triangular face and 3–5 the other, node
//! `i + 3` across from node `i`. The shape functions are the triangle's
//! area coordinates times `(1 ∓ ζ)/2` through the thickness; the energy is
//! sampled at six points (the triangle's three-point rule, `1/6`, `2/3`,
//! times two Gauss points through the thickness). As in the bricks
//! ([`super::element`]) the energy is split (Simo, Taylor & Pister 1985):
//! the shape-changing neo-Hookean part `μ/2 (Ī₁ − 3)` at each point
//! ([`super::material::isochoric_response`]) and the volume-changing part
//! `V U(θ)`, `U = (K/2)(ln θ)²`, on the element's mean volume ratio `θ`
//! (mean dilatation), so that a nearly incompressible layer does not lock.

use nalgebra::{Matrix3, SMatrix, SVector, Vector3};

use super::material::{isochoric_response_with, MaterialError};
use super::solid::{Curvature, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;

/// The arm's fat shear modulus, in pascals: 6.68 kPa (derived, arm-specific),
/// fitted by R25b on all 95 MULTIS in vivo subjects' indentation trials
/// (`neumann2018`; one modulus for the four arm sites, linear plane-strain
/// model). The solver's own neo-Hookean fit with the sexes weighted equally
/// is soft-tissue round ST3's (`reports/soft-tissue-st2-st3.md`); this is
/// the value it starts from and the elbow's fat pads' analogue (R39a 2.2).
pub const ARM_FAT_SHEAR_MODULUS_R25B: f64 = 6.68e3;
/// The arm's fat shear modulus, pascals: 6.33 kPa (derived, arm-specific):
/// R25b's plane-strain section of the MULTIS probe fitted again on all 95
/// in vivo subjects' indentation trials (`neumann2018`; 48 F, 47 M) with
/// each sex's trials weighted equally (the owner's rule) and the skin's
/// in-plane modulus across the limb 0.16 MPa, R39a's skin constants at
/// small strain (B4: 0.155–0.172) in place of R25b's 0.13
/// (`tools/research/st3/fit_fat.py linear:0.16`; with 0.13, 6.68 kPa).
/// Subgroups, recorded for personalisation: women 5.87, men 8.76 kPa; the
/// young lean men 9.65. A fit in the solver's own section (skin membrane,
/// neo-Hookean wedges) did not converge (soft-tissue round ST2/ST3's
/// report, section 3). The elbow's fat pads keep R25b's 6.68 kPa as their
/// analogue ([`ARM_FAT_SHEAR_MODULUS_R25B`]).
pub const ARM_FAT_SHEAR_MODULUS: f64 = 6.33e3;
/// Bulk over shear modulus of fat: 500, nearly incompressible (judged, as
/// R25a 3.3 and R25b's fit).
pub const FAT_BULK_RATIO: f64 = 500.0;

/// Gauss points of the wedge: area coordinates `(ξ, η)`, `ζ`, weight.
fn points() -> [(f64, f64, f64, f64); 6] {
    let z = 1.0 / 3.0_f64.sqrt();
    let tri = [
        (1.0 / 6.0, 1.0 / 6.0),
        (2.0 / 3.0, 1.0 / 6.0),
        (1.0 / 6.0, 2.0 / 3.0),
    ];
    let mut out = [(0.0, 0.0, 0.0, 0.0); 6];
    for (k, &(xi, eta)) in tri.iter().enumerate() {
        out[2 * k] = (xi, eta, -z, 1.0 / 6.0);
        out[2 * k + 1] = (xi, eta, z, 1.0 / 6.0);
    }
    out
}

/// Derivatives of the six shape functions with respect to `(ξ, η, ζ)`.
fn natural_gradients(xi: f64, eta: f64, zeta: f64) -> [Vector3<f64>; 6] {
    let l = [1.0 - xi - eta, xi, eta];
    let dl = [(-1.0, -1.0), (1.0, 0.0), (0.0, 1.0)];
    let mut out = [Vector3::zeros(); 6];
    for i in 0..3 {
        for (side, sign) in [(0, -1.0), (1, 1.0)] {
            let along = 0.5 * (1.0 + sign * zeta);
            out[3 * side + i] = Vector3::new(dl[i].0 * along, dl[i].1 * along, l[i] * 0.5 * sign);
        }
    }
    out
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum PrismError {
    #[error("a prism is inside out or flat at a sampling point (det J = {0})")]
    Degenerate(f64),
}

/// One wedge's reference geometry: the shape-function gradients and the
/// weight (reference volume share) of each sampling point.
#[derive(Clone, Debug, PartialEq)]
pub struct Wedge {
    gradients: [[Vector3<f64>; 6]; 6],
    weights: [f64; 6],
}

/// One wedge's energy and derivatives in its corners' positions, ordered
/// `(corner 0 x, y, z, corner 1 x, …)`.
#[derive(Clone, Debug)]
pub struct WedgeResponse {
    pub energy: f64,
    pub gradient: SVector<f64, 18>,
    pub hessian: SMatrix<f64, 18, 18>,
    /// Mean volume ratio `θ`.
    pub volume_ratio: f64,
}

impl Wedge {
    /// The wedge with reference corners `corners`.
    pub fn new(corners: &[Vector3<f64>; 6]) -> Result<Self, PrismError> {
        let mut gradients = [[Vector3::zeros(); 6]; 6];
        let mut weights = [0.0; 6];
        for (g, &(xi, eta, zeta, w)) in points().iter().enumerate() {
            let natural = natural_gradients(xi, eta, zeta);
            let mut jacobian = Matrix3::zeros();
            for (corner, grad) in corners.iter().zip(&natural) {
                jacobian += corner * grad.transpose();
            }
            let det = jacobian.determinant();
            if det.is_nan() || det <= 0.0 {
                return Err(PrismError::Degenerate(det));
            }
            let inverse = jacobian.try_inverse().ok_or(PrismError::Degenerate(det))?;
            for a in 0..6 {
                gradients[g][a] = inverse.transpose() * natural[a];
            }
            weights[g] = w * det;
        }
        Ok(Self { gradients, weights })
    }

    /// The wedge's reference volume.
    pub fn volume(&self) -> f64 {
        self.weights.iter().sum()
    }

    /// The energy of a neo-Hookean wedge of shear modulus `shear` and bulk
    /// modulus `bulk` with its corners at `x`, and its derivatives.
    pub fn evaluate(
        &self,
        x: &[Vector3<f64>; 6],
        shear: f64,
        bulk: f64,
        with_hessian: bool,
    ) -> Result<WedgeResponse, MaterialError> {
        let volume = self.volume();
        let mut energy = 0.0;
        let mut gradient = SVector::<f64, 18>::zeros();
        let mut hessian = SMatrix::<f64, 18, 18>::zeros();
        let mut dilatation_gradient = SVector::<f64, 18>::zeros();
        let mut dilatation_hessian = SMatrix::<f64, 18, 18>::zeros();
        let mut current_volume = 0.0;
        for (grads, &weight) in self.gradients.iter().zip(&self.weights) {
            let mut f = Matrix3::zeros();
            for (corner, grad) in x.iter().zip(grads) {
                f += corner * grad.transpose();
            }
            let point = isochoric_response_with(&f, shear, None, with_hessian)?;
            let j = point.volume_ratio;
            let h = f
                .try_inverse()
                .map_or_else(Matrix3::zeros, |i| i.transpose());
            energy += weight * point.energy;
            current_volume += weight * j;
            let pushed: [Vector3<f64>; 6] = std::array::from_fn(|a| h * grads[a]);
            for a in 0..6 {
                let force = point.stress * grads[a];
                let volume_force = pushed[a] * j;
                for i in 0..3 {
                    gradient[3 * a + i] += weight * force[i];
                    dilatation_gradient[3 * a + i] += weight * volume_force[i] / volume;
                }
            }
            if !with_hessian {
                continue;
            }
            for a in 0..6 {
                for b in 0..6 {
                    for i in 0..3 {
                        for k in 0..3 {
                            let mut stiffness = 0.0;
                            for jj in 0..3 {
                                for l in 0..3 {
                                    stiffness += point.stiffness[(3 * i + jj, 3 * k + l)]
                                        * grads[a][jj]
                                        * grads[b][l];
                                }
                            }
                            let geometric =
                                j * (pushed[a][i] * pushed[b][k] - pushed[b][i] * pushed[a][k]);
                            hessian[(3 * a + i, 3 * b + k)] += weight * stiffness;
                            dilatation_hessian[(3 * a + i, 3 * b + k)] +=
                                weight * geometric / volume;
                        }
                    }
                }
            }
        }
        let theta = current_volume / volume;
        let log_theta = theta.ln();
        let pressure = bulk * log_theta / theta;
        let curvature = bulk * (1.0 - log_theta) / (theta * theta);
        energy += volume * 0.5 * bulk * log_theta * log_theta;
        gradient += dilatation_gradient * (volume * pressure);
        if with_hessian {
            hessian += dilatation_gradient * dilatation_gradient.transpose() * (volume * curvature)
                + dilatation_hessian * (volume * pressure);
        }
        Ok(WedgeResponse {
            energy,
            gradient,
            hessian,
            volume_ratio: theta,
        })
    }
}

/// A layer of wedges of one material on one body's nodes.
#[derive(Clone, Debug, PartialEq)]
pub struct PrismLayer {
    /// Each wedge's nodes (0–2 one face, 3–5 the other).
    pub nodes: Vec<[usize; 6]>,
    pub wedges: Vec<Wedge>,
    /// Shear modulus, in pascals.
    pub shear_modulus: f64,
    /// Bulk modulus, in pascals.
    pub bulk_modulus: f64,
}

impl PrismLayer {
    /// The layer of wedges on `nodes` built at `x`, each with its nodes
    /// ordered so that `(x₁ − x₀) × (x₂ − x₀)` points from its first face
    /// to its second; the index and error of the first wedge that does not.
    pub fn new(
        x: &[Vector3<f64>],
        nodes: Vec<[usize; 6]>,
        shear_modulus: f64,
        bulk_modulus: f64,
    ) -> Result<Self, (usize, PrismError)> {
        let wedges = nodes
            .iter()
            .enumerate()
            .map(|(index, element)| Wedge::new(&element.map(|n| x[n])).map_err(|e| (index, e)))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            nodes,
            wedges,
            shear_modulus,
            bulk_modulus,
        })
    }

    /// Reference volume of the layer, in cubic metres.
    pub fn volume(&self) -> f64 {
        self.wedges.iter().map(Wedge::volume).sum()
    }

    /// Present volume of the layer at `x` (its own numbering), from each
    /// wedge's mean volume ratio.
    pub fn present_volume(&self, x: &[Vector3<f64>]) -> Result<f64, MaterialError> {
        let mut total = 0.0;
        for (wedge, nodes) in self.wedges.iter().zip(&self.nodes) {
            let r = wedge.evaluate(
                &nodes.map(|n| x[n]),
                self.shear_modulus,
                self.bulk_modulus,
                false,
            )?;
            total += r.volume_ratio * wedge.volume();
        }
        Ok(total)
    }

    /// The layer's energy at `x` (its own numbering), in joules.
    pub fn energy(&self, x: &[Vector3<f64>]) -> Result<f64, MaterialError> {
        let mut total = 0.0;
        for (wedge, nodes) in self.wedges.iter().zip(&self.nodes) {
            total += wedge
                .evaluate(
                    &nodes.map(|n| x[n]),
                    self.shear_modulus,
                    self.bulk_modulus,
                    false,
                )?
                .energy;
        }
        Ok(total)
    }

    /// Adds the layer's energy at `x` to `gradient` and `stiffness`, its
    /// nodes numbered from `offset`.
    pub fn accumulate(
        &self,
        x: &[Vector3<f64>],
        offset: usize,
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let mut energy = 0.0;
        for (index, (wedge, nodes)) in self.wedges.iter().zip(&self.nodes).enumerate() {
            if let Some(&node) = nodes.iter().find(|&&node| node + offset >= x.len()) {
                return Err(SolidError::WrongLength {
                    expected: node + offset + 1,
                    found: x.len(),
                });
            }
            let corners = nodes.map(|n| x[n + offset]);
            let response = wedge
                .evaluate(
                    &corners,
                    self.shear_modulus,
                    self.bulk_modulus,
                    stiffness.is_some(),
                )
                .map_err(|source| SolidError::Deformation {
                    element: index,
                    source,
                })?;
            energy += response.energy;
            for corner in 0..6 {
                gradient[nodes[corner] + offset] +=
                    response.gradient.fixed_rows::<3>(3 * corner).into_owned();
            }
            let Some(matrix) = stiffness.as_deref_mut() else {
                continue;
            };
            let hessian = match curvature {
                Curvature::Exact => response.hessian,
                Curvature::Positive => {
                    let eigen = response.hessian.symmetric_eigen();
                    let clamped = eigen.eigenvalues.map(|value| value.max(0.0));
                    eigen.eigenvectors
                        * SMatrix::<f64, 18, 18>::from_diagonal(&clamped)
                        * eigen.eigenvectors.transpose()
                }
            };
            for a in 0..6 {
                for b in 0..6 {
                    let block: Matrix3<f64> = hessian.fixed_view::<3, 3>(3 * a, 3 * b).into_owned();
                    matrix.add(nodes[a] + offset, nodes[b] + offset, &block);
                }
            }
        }
        Ok(energy)
    }

    /// The layer as a term of a system in which its first node is `offset`.
    pub fn term(&self, offset: usize) -> PrismTerm<'_> {
        PrismTerm {
            layer: self,
            offset,
        }
    }
}

/// A [`PrismLayer`] in a system's numbering of nodes.
pub struct PrismTerm<'a> {
    pub layer: &'a PrismLayer,
    pub offset: usize,
}

impl EnergyTerm for PrismTerm<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        self.layer
            .accumulate(x, self.offset, gradient, stiffness, curvature)
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        self.layer
            .nodes
            .iter()
            .map(|n| {
                let n = n.map(|node| node + self.offset);
                [n[0], n[1], n[2], n[3], n[4], n[5], n[0], n[1]]
            })
            .collect()
    }
}

/// The wedges of a layer between two faces of one triangulation: `inner`
/// and `outer` give, for each vertex of `triangles`, its node on the inner
/// and on the outer face. With `through` wedges across the thickness, the
/// in-between nodes are numbered from `first_free`, `through − 1` per
/// vertex (vertex-major), and their positions returned (interpolated
/// linearly between the faces). Each triangle must turn, by the
/// right-hand rule, toward the outer face.
pub fn layer_between(
    triangles: &[[usize; 3]],
    inner: &[usize],
    outer: &[usize],
    inner_x: &[Vector3<f64>],
    outer_x: &[Vector3<f64>],
    through: usize,
    first_free: usize,
) -> (Vec<[usize; 6]>, Vec<Vector3<f64>>) {
    let through = through.max(1);
    let vertices = inner.len();
    let mut extra = Vec::with_capacity(vertices * (through - 1));
    for v in 0..vertices {
        for k in 1..through {
            let t = k as f64 / through as f64;
            extra.push(inner_x[v] * (1.0 - t) + outer_x[v] * t);
        }
    }
    let node = |v: usize, level: usize| -> usize {
        if level == 0 {
            inner[v]
        } else if level == through {
            outer[v]
        } else {
            first_free + v * (through - 1) + (level - 1)
        }
    };
    let mut wedges = Vec::with_capacity(triangles.len() * through);
    for t in triangles {
        for level in 0..through {
            wedges.push([
                node(t[0], level),
                node(t[1], level),
                node(t[2], level),
                node(t[0], level + 1),
                node(t[1], level + 1),
                node(t[2], level + 1),
            ]);
        }
    }
    (wedges, extra)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests;
