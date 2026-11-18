//! A thin sheet carried by a lattice body: triangles whose corners are
//! points embedded in the body's cubes (tissue round 11, R14b).
//!
//! An aponeurosis is about half a millimetre thick, far thinner than the
//! cubes that carry a muscle. As cubes it is a slab many times too stiff in
//! bending ([`super::membrane`] gives the law; R14b section 6.2 the
//! arithmetic). Here it is a membrane instead: each triangle of a part of
//! the body's surface stores, per unit of its reference area, the energy of
//! [`super::membrane`]'s incompressible sheet,
//!
//! ```text
//! W = t₀ [ C₁ (tr C + 1/det C − 3) + ½ E_f ⟨λ_f − 1⟩² ]
//! ```
//!
//! with `C = Fᵀ F` the triangle's in-plane right Cauchy–Green tensor (2 × 2,
//! from its two edges now and in the reference shape), `λ_f² = nᵀ C n` the
//! stretch along the sheet's fibres (unit direction `n` in the triangle's
//! reference plane), `⟨x⟩ = max(x, 0)` (the fibres carry tension only) and
//! `t₀` the thickness. The matrix's small-strain modulus in the plane is
//! `6 C₁`; the fibres add `E_f` along `n`. Unlike [`super::membrane::SheetLaw`]
//! the stretches are not assumed principal: shear in the plane is resisted
//! by the matrix alone.
//!
//! A triangle's corners are trilinear in the corners of the cubes that hold
//! them, so the sheet's forces reach the body's nodes through the same
//! weights that place its corners. The sheet has no bending stiffness of
//! its own; it bends as the cubes carrying it do.

use nalgebra::{Matrix2, Matrix3, SMatrix, SVector, Vector2, Vector3};

use super::material::MaterialError;
use super::solid::{Curvature, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;

/// The sheet's law (see the module description).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmbeddedSheetLaw {
    /// Reference thickness `t₀`, in metres.
    pub thickness: f64,
    /// Matrix constant `C₁`, in pascals.
    pub matrix_c1: f64,
    /// Modulus `E_f` of the fibres, all families together, in pascals.
    pub fibre_modulus: f64,
}

/// One family of fibres in a triangle: its angle to the triangle's fibre
/// direction (radians, in the plane) and its share of `E_f`.
pub type Family = (f64, f64);

/// One family along the fibre direction: an aponeurosis.
pub const ALONG: [Family; 2] = [(0.0, 1.0), (0.0, 0.0)];

/// One triangle of a sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct SheetTriangle {
    /// The eight corners of the cube holding each of the triangle's three
    /// corners, in the body's numbering of nodes.
    pub nodes: [[usize; 8]; 3],
    /// Each such node's share in the corner's position (trilinear weights).
    pub weights: [[f64; 8]; 3],
    /// Inverse of the reference edge matrix in the triangle's own frame:
    /// `F = [e₁ e₂] B` maps the frame to the present edges.
    pub inverse: Matrix2<f64>,
    /// Unit fibre direction of each family in the triangle's own frame,
    /// with its share of `E_f`.
    pub families: [(Vector2<f64>, f64); 2],
    /// Reference area, in square metres.
    pub area: f64,
}

impl SheetTriangle {
    /// The triangle with corners `corners` (reference positions, metres),
    /// carried by `nodes` with `weights`, its fibre families at their
    /// angles to the projection of `fibre` onto its plane (turning from it
    /// toward `normal × fibre`). `None` for a degenerate triangle or a fibre
    /// square to its plane.
    pub fn new(
        corners: [Vector3<f64>; 3],
        nodes: [[usize; 8]; 3],
        weights: [[f64; 8]; 3],
        fibre: &Vector3<f64>,
        families: [Family; 2],
    ) -> Option<Self> {
        let e1 = corners[1] - corners[0];
        let e2 = corners[2] - corners[0];
        let normal = e1.cross(&e2);
        let area = 0.5 * normal.norm();
        if area <= 0.0 || !area.is_finite() {
            return None;
        }
        let normal = normal / (2.0 * area);
        let u = e1.try_normalize(1e-15)?;
        let v = normal.cross(&u);
        let reference = Matrix2::new(e1.dot(&u), e2.dot(&u), e1.dot(&v), e2.dot(&v));
        let inverse = reference.try_inverse()?;
        let along = Vector2::new(fibre.dot(&u), fibre.dot(&v)).try_normalize(1e-6)?;
        let turned = |(angle, share): Family| {
            let (sin, cos) = f64::sin_cos(angle);
            (
                Vector2::new(
                    cos * along[0] - sin * along[1],
                    sin * along[0] + cos * along[1],
                ),
                share,
            )
        };
        Some(Self {
            nodes,
            weights,
            inverse,
            families: families.map(turned),
            area,
        })
    }

    /// The corners' present positions from the nodes at `x` (with `offset`
    /// added to every node number).
    fn corners(&self, x: &[Vector3<f64>], offset: usize) -> [Vector3<f64>; 3] {
        let mut corners = [Vector3::zeros(); 3];
        for (corner, place) in corners.iter_mut().enumerate() {
            for (node, weight) in self.nodes[corner].iter().zip(&self.weights[corner]) {
                *place += x[node + offset] * *weight;
            }
        }
        corners
    }
}

/// The energy of one triangle as a function of its three corners' positions
/// (stacked in a 9-vector), with its gradient and second derivative.
struct TriangleResponse {
    energy: f64,
    gradient: SVector<f64, 9>,
    hessian: SMatrix<f64, 9, 9>,
}

impl EmbeddedSheetLaw {
    /// Energy per unit reference area at in-plane tensor `c = (C₁₁, C₁₂, C₂₂)`
    /// and fibre direction `n`, with its gradient and second derivative in
    /// `c`. `None` where `det C ≤ 0`.
    fn in_c(
        &self,
        c: &Vector3<f64>,
        families: &[(Vector2<f64>, f64); 2],
    ) -> Option<(f64, Vector3<f64>, Matrix3<f64>)> {
        let t0 = self.thickness;
        let d = c[0] * c[2] - c[1] * c[1];
        if d.is_nan() || d <= 0.0 {
            return None;
        }
        let dd = Vector3::new(c[2], -2.0 * c[1], c[0]);
        let mut d2d = Matrix3::zeros();
        d2d[(0, 2)] = 1.0;
        d2d[(2, 0)] = 1.0;
        d2d[(1, 1)] = -2.0;
        let c1 = self.matrix_c1;
        let mut energy = c1 * (c[0] + c[2] + 1.0 / d - 3.0);
        let mut gradient = Vector3::new(c1, 0.0, c1) - dd * (c1 / (d * d));
        let mut hessian = (dd * dd.transpose() * (2.0 / (d * d * d)) - d2d / (d * d)) * c1;
        for (n, share) in families {
            if *share <= 0.0 {
                continue;
            }
            let q = Vector3::new(n[0] * n[0], 2.0 * n[0] * n[1], n[1] * n[1]);
            let squared = q.dot(c);
            if squared > 1.0 {
                let lambda = squared.sqrt();
                let e = share * self.fibre_modulus;
                let slope = e * (lambda - 1.0);
                energy += 0.5 * e * (lambda - 1.0).powi(2);
                let first = slope / (2.0 * lambda);
                let second = (e - slope / lambda) / (4.0 * squared);
                gradient += q * first;
                hessian += q * q.transpose() * second;
            }
        }
        Some((t0 * energy, gradient * t0, hessian * t0))
    }

    /// One triangle's response at its corners `corners`.
    fn triangle(
        &self,
        triangle: &SheetTriangle,
        corners: &[Vector3<f64>; 3],
    ) -> Option<TriangleResponse> {
        let b = &triangle.inverse;
        let e = [corners[1] - corners[0], corners[2] - corners[0]];
        // Columns of F: f_a = Σ_j e_j B_ja.
        let f = [
            e[0] * b[(0, 0)] + e[1] * b[(1, 0)],
            e[0] * b[(0, 1)] + e[1] * b[(1, 1)],
        ];
        let c = Vector3::new(f[0].dot(&f[0]), f[0].dot(&f[1]), f[1].dot(&f[1]));
        let (w, wc, wcc) = self.in_c(&c, &triangle.families)?;
        // Derivative of c with respect to (f₁, f₂), 3 × 6.
        let mut j = SMatrix::<f64, 3, 6>::zeros();
        for k in 0..3 {
            j[(0, k)] = 2.0 * f[0][k];
            j[(1, k)] = f[1][k];
            j[(1, 3 + k)] = f[0][k];
            j[(2, 3 + k)] = 2.0 * f[1][k];
        }
        let gradient_f = j.transpose() * wc;
        let mut hessian_f = j.transpose() * wcc * j;
        let identity = Matrix3::<f64>::identity();
        let mut add_block = |row: usize, column: usize, block: Matrix3<f64>| {
            let mut view = hessian_f.fixed_view_mut::<3, 3>(3 * row, 3 * column);
            view += block;
        };
        add_block(0, 0, identity * (2.0 * wc[0]));
        add_block(0, 1, identity * wc[1]);
        add_block(1, 0, identity * wc[1]);
        add_block(1, 1, identity * (2.0 * wc[2]));
        // (f₁, f₂) from the corners: f_a = Σ_j B_ja (x_j − x₀), a 6 × 9 map.
        let mut map = SMatrix::<f64, 6, 9>::zeros();
        for a in 0..2 {
            for jj in 0..2 {
                let share = b[(jj, a)];
                for k in 0..3 {
                    map[(3 * a + k, 3 * (jj + 1) + k)] += share;
                    map[(3 * a + k, k)] -= share;
                }
            }
        }
        Some(TriangleResponse {
            energy: w * triangle.area,
            gradient: map.transpose() * gradient_f * triangle.area,
            hessian: map.transpose() * hessian_f * map * triangle.area,
        })
    }
}

/// A sheet carried by one body: its law and triangles, numbered in the
/// body's nodes.
#[derive(Clone, Debug, PartialEq)]
pub struct EmbeddedSheet {
    pub law: EmbeddedSheetLaw,
    pub triangles: Vec<SheetTriangle>,
}

impl EmbeddedSheet {
    /// The sheet's energy when the body's nodes are at `x`, in joules.
    pub fn energy(&self, x: &[Vector3<f64>]) -> Option<f64> {
        let mut total = 0.0;
        for triangle in &self.triangles {
            total += self.law.triangle(triangle, &triangle.corners(x, 0))?.energy;
        }
        Some(total)
    }

    /// Reference area of the sheet, in square metres.
    pub fn area(&self) -> f64 {
        self.triangles.iter().map(|t| t.area).sum()
    }

    /// The sheet as a term of a system in which the body's first node is
    /// node `offset`.
    pub fn term(&self, offset: usize) -> SheetTerm<'_> {
        SheetTerm {
            sheet: self,
            offset,
        }
    }
}

/// An [`EmbeddedSheet`] in a system's numbering of nodes.
pub struct SheetTerm<'a> {
    pub sheet: &'a EmbeddedSheet,
    pub offset: usize,
}

impl EnergyTerm for SheetTerm<'_> {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let mut energy = 0.0;
        for (index, triangle) in self.sheet.triangles.iter().enumerate() {
            if let Some(&node) = triangle
                .nodes
                .iter()
                .flatten()
                .find(|&&node| node + self.offset >= x.len())
            {
                return Err(SolidError::WrongLength {
                    expected: node + self.offset + 1,
                    found: x.len(),
                });
            }
            let corners = triangle.corners(x, self.offset);
            let response = self.sheet.law.triangle(triangle, &corners).ok_or({
                SolidError::Deformation {
                    element: index,
                    source: MaterialError::Inverted(0.0),
                }
            })?;
            energy += response.energy;
            for corner in 0..3 {
                let force = response.gradient.fixed_rows::<3>(3 * corner).into_owned();
                for (node, weight) in triangle.nodes[corner].iter().zip(&triangle.weights[corner]) {
                    gradient[node + self.offset] += force * *weight;
                }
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
                        * SMatrix::<f64, 9, 9>::from_diagonal(&clamped)
                        * eigen.eigenvectors.transpose()
                }
            };
            for a in 0..3 {
                for b in 0..3 {
                    let block: Matrix3<f64> = hessian.fixed_view::<3, 3>(3 * a, 3 * b).into_owned();
                    for (row, wa) in triangle.nodes[a].iter().zip(&triangle.weights[a]) {
                        for (column, wb) in triangle.nodes[b].iter().zip(&triangle.weights[b]) {
                            let scale = wa * wb;
                            if scale != 0.0 {
                                matrix.add(
                                    row + self.offset,
                                    column + self.offset,
                                    &(block * scale),
                                );
                            }
                        }
                    }
                }
            }
        }
        Ok(energy)
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        // Every pair of nodes of two different cubes lies in one of four
        // groups of half a cube each; pairs within one cube lie in the
        // body's own element.
        let mut groups = Vec::new();
        for triangle in &self.sheet.triangles {
            for a in 0..3 {
                for b in a + 1..3 {
                    if triangle.nodes[a] == triangle.nodes[b] {
                        continue;
                    }
                    for first in [0, 4] {
                        for second in [0, 4] {
                            let mut group = [0; 8];
                            for k in 0..4 {
                                group[k] = triangle.nodes[a][first + k] + self.offset;
                                group[4 + k] = triangle.nodes[b][second + k] + self.offset;
                            }
                            groups.push(group);
                        }
                    }
                }
            }
        }
        groups.sort_unstable();
        groups.dedup();
        groups
    }
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)]
mod tests {
    use super::*;

    /// A triangle whose corners are nodes 0, 1, 2 themselves (weight one on
    /// the first of eight nodes, nothing on the rest).
    fn plain(corners: [Vector3<f64>; 3], fibre: Vector3<f64>) -> SheetTriangle {
        let nodes = [
            [0, 3, 3, 3, 3, 3, 3, 3],
            [1, 3, 3, 3, 3, 3, 3, 3],
            [2, 3, 3, 3, 3, 3, 3, 3],
        ];
        let mut weights = [[0.0; 8]; 3];
        for corner in &mut weights {
            corner[0] = 1.0;
        }
        SheetTriangle::new(corners, nodes, weights, &fibre, ALONG).unwrap_or_else(|| unreachable!())
    }

    fn law() -> EmbeddedSheetLaw {
        EmbeddedSheetLaw {
            thickness: 5e-4,
            matrix_c1: 1e6 / 6.0,
            fibre_modulus: 2e8,
        }
    }

    fn corners() -> [Vector3<f64>; 3] {
        [
            Vector3::new(0.0, 0.0, 0.0),
            Vector3::new(0.01, 0.0, 0.0),
            Vector3::new(0.002, 0.008, 0.001),
        ]
    }

    #[test]
    fn the_reference_shape_stores_nothing_and_is_balanced() {
        let sheet = EmbeddedSheet {
            law: law(),
            triangles: vec![plain(corners(), Vector3::x())],
        };
        let mut x: Vec<Vector3<f64>> = corners().to_vec();
        x.push(Vector3::zeros());
        let mut gradient = vec![Vector3::zeros(); 4];
        let energy = sheet
            .term(0)
            .accumulate(&x, &mut gradient, None, Curvature::Exact)
            .unwrap_or_else(|_| unreachable!());
        assert!(energy.abs() < 1e-15, "{energy}");
        assert!(gradient.iter().all(|g| g.norm() < 1e-9), "{gradient:?}");
    }

    #[test]
    fn a_stretch_along_the_fibres_costs_the_fibres_and_the_matrix() {
        // Stretched by 1 % along the fibres with the cross direction free to
        // narrow: the matrix's uniaxial modulus 6 C₁ (to first order) and the
        // fibres' E_f.
        let triangle = plain(corners(), Vector3::x());
        let law = law();
        let stretch = 1.01;
        // The cross stretch that minimises the energy, by a scan.
        let energy = |cross: f64| {
            let moved = corners().map(|p| Vector3::new(p.x * stretch, p.y * cross, p.z * cross));
            law.triangle(&triangle, &moved)
                .map_or(f64::INFINITY, |r| r.energy)
        };
        let best = (0..2000)
            .map(|k| 0.98 + 2e-5 * f64::from(k))
            .min_by(|a, b| energy(*a).total_cmp(&energy(*b)))
            .unwrap_or(1.0);
        let per_area = energy(best) / triangle.area;
        let expected =
            0.5 * (law.fibre_modulus + 6.0 * law.matrix_c1) * 0.01_f64.powi(2) * law.thickness;
        assert!(
            (per_area / expected - 1.0).abs() < 0.03,
            "{per_area} against {expected}"
        );
    }

    #[test]
    fn the_derivatives_are_those_of_the_energy() {
        let mut triangle = plain(corners(), Vector3::new(1.0, 0.3, 0.0));
        let crossed = plain(corners(), Vector3::new(1.0, 0.3, 0.0));
        triangle.families = [(crossed.families[0].0, 0.5), (Vector2::new(0.6, 0.8), 0.5)];
        let law = law();
        let moved = [
            Vector3::new(0.0003, -0.0002, 0.0001),
            Vector3::new(0.0105, 0.0004, -0.0003),
            Vector3::new(0.0018, 0.0083, 0.0016),
        ];
        let at = |v: &SVector<f64, 9>| {
            let c = [
                Vector3::new(v[0], v[1], v[2]),
                Vector3::new(v[3], v[4], v[5]),
                Vector3::new(v[6], v[7], v[8]),
            ];
            law.triangle(&triangle, &c)
                .unwrap_or_else(|| unreachable!())
        };
        let mut v = SVector::<f64, 9>::zeros();
        for (k, p) in moved.iter().enumerate() {
            v.fixed_rows_mut::<3>(3 * k).copy_from(p);
        }
        let response = at(&v);
        let h = 1e-8;
        for k in 0..9 {
            let mut up = v;
            up[k] += h;
            let mut down = v;
            down[k] -= h;
            let slope = (at(&up).energy - at(&down).energy) / (2.0 * h);
            let scale = response.gradient.norm().max(1e-12);
            assert!(
                (slope - response.gradient[k]).abs() < 1e-5 * scale,
                "gradient {k}"
            );
            let column = (at(&up).gradient - at(&down).gradient) / (2.0 * h);
            let scale = response.hessian.norm().max(1e-12);
            for row in 0..9 {
                assert!(
                    (column[row] - response.hessian[(row, k)]).abs() < 1e-5 * scale,
                    "hessian {row} {k}"
                );
            }
        }
    }
}
