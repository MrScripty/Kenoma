//! Plane elasticity on bilinear quadrilaterals, and a banded solver.
//!
//! A body is a slice of unit depth, or of a stated thickness, in the x–y
//! plane. Each node has two unknowns, its displacements `u_x` and `u_y`,
//! numbered `2 n` and `2 n + 1` for node `n`. The material is linear and
//! isotropic, with Young's modulus `E` and Poisson's ratio `ν`, in one of
//! the two plane states:
//!
//! - **plane strain** (`σ = D ε` with `D = E/((1+ν)(1−2ν)) [[1−ν, ν, 0],
//!   [ν, 1−ν, 0], [0, 0, (1−2ν)/2]]`): a slice of a long body that cannot
//!   stretch along its length;
//! - **plane stress** (`D = E/(1−ν²) [[1, ν, 0], [ν, 1, 0], [0, 0, (1−ν)/2]]`):
//!   a thin sheet free to thin or thicken, which does not lock however
//!   close `ν` comes to ½.
//!
//! The element is the four-node bilinear quadrilateral with 2 × 2 Gauss
//! points, the standard one of a first course in finite elements
//! (Bower, *Applied Mechanics of Solids*, chapter 8; `bower-solids`).
//!
//! Strains are small: these models are for the properties of interfaces
//! that a linear problem already shows.

use nalgebra::{Matrix3, SMatrix, Vector3};

/// Why a plane model could not be built or solved.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum PlaneError {
    /// A size, a material constant or a load is out of its valid range.
    #[error("invalid input: {0}")]
    Invalid(String),
    /// The matrix is not positive definite: the body is not held against
    /// every rigid motion, or a law has lost its stiffness.
    #[error("the stiffness matrix is not positive definite (pivot {0})")]
    NotPositiveDefinite(usize),
    /// A Newton search did not reach its tolerance.
    #[error("the search did not converge in {0} iterations")]
    NoConvergence(usize),
}

/// Which of the two plane states the slice is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaneState {
    /// A slice of a long body that cannot stretch along its length.
    Strain,
    /// A thin sheet free to change its thickness.
    Stress,
}

/// A linear isotropic material in a plane state, with the slice's
/// thickness (its depth out of the plane), in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Elastic {
    /// Young's modulus, in pascals.
    pub young: f64,
    /// Poisson's ratio.
    pub poisson: f64,
    /// Depth of the slice out of the plane, in metres.
    pub thickness: f64,
    /// Plane strain or plane stress.
    pub state: PlaneState,
}

impl Elastic {
    /// Checks the constants: `E > 0`, thickness `> 0`, `−1 < ν < ½`.
    pub fn validated(self) -> Result<Self, PlaneError> {
        let ok = self.young.is_finite()
            && self.young > 0.0
            && self.thickness.is_finite()
            && self.thickness > 0.0
            && self.poisson > -1.0
            && self.poisson < 0.5;
        if ok {
            Ok(self)
        } else {
            Err(PlaneError::Invalid(format!(
                "material E = {} Pa, ν = {}, thickness = {} m",
                self.young, self.poisson, self.thickness
            )))
        }
    }

    /// The matrix `D` of `σ = D ε`, with `ε = (ε_xx, ε_yy, γ_xy)` and
    /// `σ = (σ_xx, σ_yy, σ_xy)`.
    pub fn moduli(&self) -> Matrix3<f64> {
        let (e, nu) = (self.young, self.poisson);
        match self.state {
            PlaneState::Strain => {
                let c = e / ((1.0 + nu) * (1.0 - 2.0 * nu));
                Matrix3::new(
                    c * (1.0 - nu),
                    c * nu,
                    0.0,
                    c * nu,
                    c * (1.0 - nu),
                    0.0,
                    0.0,
                    0.0,
                    c * (1.0 - 2.0 * nu) / 2.0,
                )
            }
            PlaneState::Stress => {
                let c = e / (1.0 - nu * nu);
                Matrix3::new(
                    c,
                    c * nu,
                    0.0,
                    c * nu,
                    c,
                    0.0,
                    0.0,
                    0.0,
                    c * (1.0 - nu) / 2.0,
                )
            }
        }
    }
}

/// Corners of a quadrilateral, counter-clockwise, in metres.
pub type Corners = [[f64; 2]; 4];

/// Local coordinates of the corners: `(−1, −1), (1, −1), (1, 1), (−1, 1)`.
const LOCAL: [[f64; 2]; 4] = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];

/// The 2 × 2 Gauss points, at `±1/√3`, each of weight 1.
fn gauss_points() -> [[f64; 2]; 4] {
    let g = 1.0 / 3.0_f64.sqrt();
    [[-g, -g], [g, -g], [g, g], [-g, g]]
}

/// The strain–displacement matrix `B` at `(ξ, η)` and the Jacobian
/// determinant there.
fn strain_matrix(
    corners: &Corners,
    xi: f64,
    eta: f64,
) -> Result<(SMatrix<f64, 3, 8>, f64), PlaneError> {
    let mut dxi = [0.0; 4];
    let mut deta = [0.0; 4];
    for (a, [sa, ta]) in LOCAL.iter().enumerate() {
        dxi[a] = 0.25 * sa * (1.0 + ta * eta);
        deta[a] = 0.25 * ta * (1.0 + sa * xi);
    }
    let (mut j11, mut j12, mut j21, mut j22) = (0.0, 0.0, 0.0, 0.0);
    for a in 0..4 {
        j11 += dxi[a] * corners[a][0];
        j12 += dxi[a] * corners[a][1];
        j21 += deta[a] * corners[a][0];
        j22 += deta[a] * corners[a][1];
    }
    let det = j11 * j22 - j12 * j21;
    if !(det > 0.0) {
        return Err(PlaneError::Invalid(
            "a quadrilateral is folded or its corners run clockwise".into(),
        ));
    }
    let mut b = SMatrix::<f64, 3, 8>::zeros();
    for a in 0..4 {
        let dx = (j22 * dxi[a] - j12 * deta[a]) / det;
        let dy = (-j21 * dxi[a] + j11 * deta[a]) / det;
        b[(0, 2 * a)] = dx;
        b[(1, 2 * a + 1)] = dy;
        b[(2, 2 * a)] = dy;
        b[(2, 2 * a + 1)] = dx;
    }
    Ok((b, det))
}

/// The 8 × 8 stiffness of one quadrilateral, unknowns ordered
/// `(u_x, u_y)` corner by corner.
pub fn quad_stiffness(
    corners: &Corners,
    material: &Elastic,
) -> Result<SMatrix<f64, 8, 8>, PlaneError> {
    let d = material.moduli();
    let mut k = SMatrix::<f64, 8, 8>::zeros();
    for [xi, eta] in gauss_points() {
        let (b, det) = strain_matrix(corners, xi, eta)?;
        k += b.transpose() * d * b * (det * material.thickness);
    }
    Ok(k)
}

/// Stress `(σ_xx, σ_yy, σ_xy)` in pascals at the local point `(ξ, η)` of a
/// quadrilateral whose corners have moved by `u` (ordered as in
/// [`quad_stiffness`]).
pub fn quad_stress(
    corners: &Corners,
    u: &[f64; 8],
    material: &Elastic,
    (xi, eta): (f64, f64),
) -> Result<Vector3<f64>, PlaneError> {
    let (b, _) = strain_matrix(corners, xi, eta)?;
    let strain = b * SMatrix::<f64, 8, 1>::from_column_slice(u);
    Ok(material.moduli() * strain)
}

/// A rectangle cut into `columns × rows` equal quadrilaterals. Nodes are
/// numbered column by column from the lower left: node `(i, j)`, the
/// `i`-th from the left and `j`-th from the bottom, is `first + i (rows + 1) + j`.
#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    /// Lower left corner, in metres.
    pub origin: [f64; 2],
    /// Width and height, in metres.
    pub size: [f64; 2],
    /// Quadrilaterals across and up.
    pub columns: usize,
    /// Quadrilaterals up.
    pub rows: usize,
    /// Number of the first node in the model.
    pub first: usize,
}

impl Grid {
    /// A grid; fails unless the sizes are positive and there is at least
    /// one quadrilateral each way.
    pub fn new(
        origin: [f64; 2],
        size: [f64; 2],
        columns: usize,
        rows: usize,
        first: usize,
    ) -> Result<Self, PlaneError> {
        if columns == 0 || rows == 0 || !(size[0] > 0.0) || !(size[1] > 0.0) {
            return Err(PlaneError::Invalid(format!(
                "a grid of {columns} × {rows} over {} × {} m",
                size[0], size[1]
            )));
        }
        Ok(Self {
            origin,
            size,
            columns,
            rows,
            first,
        })
    }

    /// Number of nodes.
    pub fn node_count(&self) -> usize {
        (self.columns + 1) * (self.rows + 1)
    }

    /// The model's number of node `(i, j)`.
    pub fn node(&self, i: usize, j: usize) -> usize {
        self.first + i * (self.rows + 1) + j
    }

    /// Position of node `(i, j)`, in metres.
    pub fn position(&self, i: usize, j: usize) -> [f64; 2] {
        [
            self.origin[0] + self.size[0] * i as f64 / self.columns as f64,
            self.origin[1] + self.size[1] * j as f64 / self.rows as f64,
        ]
    }

    /// The four nodes of quadrilateral `(i, j)`, counter-clockwise from its
    /// lower left corner.
    pub fn quad(&self, i: usize, j: usize) -> [usize; 4] {
        [
            self.node(i, j),
            self.node(i + 1, j),
            self.node(i + 1, j + 1),
            self.node(i, j + 1),
        ]
    }

    /// Corners of quadrilateral `(i, j)`.
    pub fn corners(&self, i: usize, j: usize) -> Corners {
        [
            self.position(i, j),
            self.position(i + 1, j),
            self.position(i + 1, j + 1),
            self.position(i, j + 1),
        ]
    }

    /// Adds the stiffness of every quadrilateral to `matrix`.
    pub fn assemble(&self, material: &Elastic, matrix: &mut Triplets) -> Result<(), PlaneError> {
        for i in 0..self.columns {
            for j in 0..self.rows {
                let k = quad_stiffness(&self.corners(i, j), material)?;
                let nodes = self.quad(i, j);
                for (a, na) in nodes.iter().enumerate() {
                    for (b, nb) in nodes.iter().enumerate() {
                        for (r, c) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                            matrix.add(2 * na + r, 2 * nb + c, k[(2 * a + r, 2 * b + c)]);
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Stress at the middle of quadrilateral `(i, j)` for displacements `u`
    /// of the whole model.
    pub fn stress_at_centre(
        &self,
        material: &Elastic,
        u: &[f64],
        i: usize,
        j: usize,
    ) -> Result<Vector3<f64>, PlaneError> {
        let mut local = [0.0; 8];
        for (a, n) in self.quad(i, j).iter().enumerate() {
            local[2 * a] = u.get(2 * n).copied().unwrap_or(0.0);
            local[2 * a + 1] = u.get(2 * n + 1).copied().unwrap_or(0.0);
        }
        quad_stress(&self.corners(i, j), &local, material, (0.0, 0.0))
    }

    /// Nodal forces of a uniform pressure `pressure` (pascals, pushing in
    /// −y) on the grid's top edge: each edge of length `ℓ` gives half of
    /// `pressure ℓ t` to each of its two nodes. Returns `(node, force_y)`.
    pub fn top_pressure(
        &self,
        pressure: f64,
        thickness: f64,
        from: f64,
        to: f64,
    ) -> Vec<(usize, f64)> {
        let mut loads = Vec::new();
        let j = self.rows;
        for i in 0..self.columns {
            let (a, b) = (self.position(i, j)[0], self.position(i + 1, j)[0]);
            let (lo, hi) = (a.max(from), b.min(to));
            if hi <= lo {
                continue;
            }
            // Consistent loads of a uniform pressure on the covered part
            // [lo, hi] of the edge [a, b]: the integral of each linear shape.
            let length = b - a;
            let wa = ((b - lo).powi(2) - (b - hi).powi(2)) / (2.0 * length);
            let wb = ((hi - a).powi(2) - (lo - a).powi(2)) / (2.0 * length);
            loads.push((self.node(i, j), -pressure * thickness * wa));
            loads.push((self.node(i + 1, j), -pressure * thickness * wb));
        }
        loads
    }
}

/// A symmetric matrix collected entry by entry before it is factorised.
#[derive(Clone, Debug, Default)]
pub struct Triplets {
    size: usize,
    entries: Vec<(usize, usize, f64)>,
}

impl Triplets {
    /// An empty `size × size` matrix.
    pub fn new(size: usize) -> Self {
        Self {
            size,
            entries: Vec::new(),
        }
    }

    /// Adds `value` at `(row, column)`. Only the lower triangle is kept;
    /// an entry above the diagonal is the same as its mirror.
    pub fn add(&mut self, row: usize, column: usize, value: f64) {
        if row >= column {
            self.entries.push((row, column, value));
        }
    }

    /// Adds `value · c cᵀ` over the listed unknowns, `c` sparse.
    pub fn add_outer(&mut self, coefficients: &[(usize, f64)], value: f64) {
        for &(i, ci) in coefficients {
            for &(j, cj) in coefficients {
                self.add(i, j, value * ci * cj);
            }
        }
    }

    /// Number of rows.
    pub fn size(&self) -> usize {
        self.size
    }

    /// The entries `(row, column, value)` with `row ≥ column`; an entry may
    /// appear more than once, and the repeats add.
    pub fn entries(&self) -> &[(usize, usize, f64)] {
        &self.entries
    }

    /// The product of the whole symmetric matrix with `u`.
    pub fn apply(&self, u: &[f64]) -> Vec<f64> {
        let mut f = vec![0.0; u.len()];
        for &(r, c, v) in &self.entries {
            if let (Some(&ur), Some(&uc)) = (u.get(r), u.get(c)) {
                f[r] += v * uc;
                if r != c {
                    f[c] += v * ur;
                }
            }
        }
        f
    }

    /// The banded Cholesky factor `L` with `L Lᵀ` equal to this matrix.
    pub fn factor(&self) -> Result<Band, PlaneError> {
        let width = self
            .entries
            .iter()
            .map(|(r, c, _)| r - c)
            .max()
            .unwrap_or(0);
        let mut band = Band::zeros(self.size, width);
        for &(r, c, v) in &self.entries {
            if r >= self.size {
                return Err(PlaneError::Invalid(format!(
                    "entry ({r}, {c}) outside the matrix"
                )));
            }
            band.data[r * (width + 1) + (r - c)] += v;
        }
        band.factorise()?;
        Ok(band)
    }
}

/// The lower band of a symmetric matrix, factorised in place: row `i`
/// holds columns `i − width ..= i`.
#[derive(Clone, Debug)]
pub struct Band {
    size: usize,
    width: usize,
    data: Vec<f64>,
}

impl Band {
    fn zeros(size: usize, width: usize) -> Self {
        Self {
            size,
            width,
            data: vec![0.0; size * (width + 1)],
        }
    }

    fn at(&self, row: usize, column: usize) -> f64 {
        self.data[row * (self.width + 1) + (row - column)]
    }

    fn factorise(&mut self) -> Result<(), PlaneError> {
        let w = self.width;
        for i in 0..self.size {
            let start = i.saturating_sub(w);
            for j in start..=i {
                let mut sum = self.at(i, j);
                let from = start.max(j.saturating_sub(w));
                for k in from..j {
                    sum -= self.at(i, k) * self.at(j, k);
                }
                let slot = i * (w + 1) + (i - j);
                if i == j {
                    if !(sum > 0.0) {
                        return Err(PlaneError::NotPositiveDefinite(i));
                    }
                    self.data[slot] = sum.sqrt();
                } else {
                    self.data[slot] = sum / self.at(j, j);
                }
            }
        }
        Ok(())
    }

    /// Solves `L Lᵀ x = b`, overwriting `b` with `x`.
    #[allow(clippy::needless_range_loop)] // the band's index arithmetic reads best so
    pub fn solve(&self, b: &mut [f64]) {
        let w = self.width;
        for i in 0..self.size.min(b.len()) {
            let mut sum = b[i];
            for k in i.saturating_sub(w)..i {
                sum -= self.at(i, k) * b[k];
            }
            b[i] = sum / self.at(i, i);
        }
        for i in (0..self.size.min(b.len())).rev() {
            let mut sum = b[i];
            for k in i + 1..(i + w + 1).min(self.size) {
                sum -= self.at(k, i) * b[k];
            }
            b[i] = sum / self.at(i, i);
        }
    }

    /// Number of entries below the diagonal kept in each row.
    pub fn width(&self) -> usize {
        self.width
    }
}

/// Holds the listed unknowns at zero, by replacing their rows and columns
/// with the identity (the load on them is set to zero by the caller).
pub fn hold(matrix: &mut Triplets, held: &[usize]) {
    matrix
        .entries
        .retain(|(r, c, _)| !held.contains(r) && !held.contains(c));
    for &d in held {
        matrix.entries.push((d, d, 1.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rubber() -> Elastic {
        Elastic {
            young: 1.0e4,
            poisson: 0.3,
            thickness: 0.01,
            state: PlaneState::Strain,
        }
    }

    #[test]
    fn a_rigid_motion_stores_nothing() -> Result<(), PlaneError> {
        let corners = [[0.0, 0.0], [0.002, 0.0], [0.0025, 0.003], [-0.0005, 0.002]];
        let k = quad_stiffness(&corners, &rubber())?;
        // Translation, and a small rotation about the origin.
        let mut moves = Vec::new();
        moves.push(SMatrix::<f64, 8, 1>::from_column_slice(&[
            1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0,
        ]));
        let mut rotation = SMatrix::<f64, 8, 1>::zeros();
        for (a, [x, y]) in corners.iter().enumerate() {
            rotation[2 * a] = -y;
            rotation[2 * a + 1] = *x;
        }
        moves.push(rotation);
        for m in moves {
            assert!((k * m).norm() < 1e-9 * k.norm() * m.norm());
        }
        Ok(())
    }

    #[test]
    fn a_banded_solve_matches_a_dense_one() -> Result<(), PlaneError> {
        let mut t = Triplets::new(4);
        for (r, c, v) in [
            (0, 0, 4.0),
            (1, 0, 1.0),
            (1, 1, 3.0),
            (2, 1, -1.0),
            (2, 2, 5.0),
            (3, 2, 2.0),
            (3, 3, 6.0),
        ] {
            t.add(r, c, v);
        }
        let band = t.factor()?;
        let mut x = [1.0, 2.0, 3.0, 4.0];
        band.solve(&mut x);
        let a = nalgebra::Matrix4::new(
            4.0, 1.0, 0.0, 0.0, 1.0, 3.0, -1.0, 0.0, 0.0, -1.0, 5.0, 2.0, 0.0, 0.0, 2.0, 6.0,
        );
        let back = a * nalgebra::Vector4::from_column_slice(&x);
        for (i, want) in [1.0, 2.0, 3.0, 4.0].iter().enumerate() {
            assert!((back[i] - want).abs() < 1e-12);
        }
        Ok(())
    }
}
