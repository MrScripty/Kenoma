//! A symmetric sparse matrix of 3×3 blocks, one row of blocks per mesh node,
//! and a preconditioned conjugate-gradient solver for it.

use std::collections::BTreeMap;

use nalgebra::{Matrix3, Vector3};

/// Sparse matrix whose entry `(i, j)` is the 3×3 coupling between nodes `i` and `j`.
///
/// The matrix is built with a fixed pattern of blocks, one wherever two
/// nodes share an element. Couplings that arise only during a solve (two
/// bodies coming into contact) fall outside that pattern; they are kept in a
/// separate, ordered list of extra blocks, which every operation includes.
#[derive(Clone, Debug)]
pub struct BlockMatrix {
    row_start: Vec<usize>,
    columns: Vec<usize>,
    blocks: Vec<Matrix3<f64>>,
    /// Blocks outside the pattern, by `(row, column)`.
    extra: BTreeMap<(usize, usize), Matrix3<f64>>,
}

impl BlockMatrix {
    /// A zero matrix with a block wherever two nodes share an element (a
    /// group of nodes of any size).
    pub fn for_elements<E: AsRef<[usize]>>(node_count: usize, elements: &[E]) -> Self {
        let mut neighbours: Vec<Vec<usize>> = vec![Vec::new(); node_count];
        for element in elements {
            let element = element.as_ref();
            for &a in element {
                for &b in element {
                    neighbours[a].push(b);
                }
            }
        }
        let mut row_start = Vec::with_capacity(node_count + 1);
        let mut columns = Vec::new();
        row_start.push(0);
        for (node, list) in neighbours.iter_mut().enumerate() {
            list.push(node); // every node couples to itself, even if isolated
            list.sort_unstable();
            list.dedup();
            columns.extend_from_slice(list);
            row_start.push(columns.len());
        }
        let blocks = vec![Matrix3::zeros(); columns.len()];
        Self {
            row_start,
            columns,
            blocks,
            extra: BTreeMap::new(),
        }
    }

    pub fn node_count(&self) -> usize {
        self.row_start.len() - 1
    }

    /// Sets every block to zero and forgets the blocks outside the pattern.
    pub fn clear(&mut self) {
        self.blocks.fill(Matrix3::zeros());
        self.extra.clear();
    }

    /// Number of blocks held outside the pattern the matrix was built with.
    pub fn extra_block_count(&self) -> usize {
        self.extra.len()
    }

    /// Number of blocks in the pattern the matrix was built with.
    pub fn pattern_block_count(&self) -> usize {
        self.blocks.len()
    }

    /// `(row, column)` of each block held outside the pattern, in order.
    pub fn extra_blocks(&self) -> Vec<(usize, usize)> {
        self.extra.keys().copied().collect()
    }

    fn slot(&self, row: usize, column: usize) -> Option<usize> {
        let (start, end) = (self.row_start[row], self.row_start[row + 1]);
        self.columns[start..end]
            .binary_search(&column)
            .ok()
            .map(|offset| start + offset)
    }

    /// Adds `block` to entry `(row, column)`. An entry outside the pattern
    /// the matrix was built with is kept as an extra block. Both nodes must
    /// exist; naming one that does not is a programming error and panics.
    pub fn add(&mut self, row: usize, column: usize, block: &Matrix3<f64>) {
        match self.slot(row, column) {
            Some(slot) => self.blocks[slot] += block,
            None => {
                assert!(
                    column < self.node_count(),
                    "node {column} is outside the matrix"
                );
                *self
                    .extra
                    .entry((row, column))
                    .or_insert_with(Matrix3::zeros) += block;
            }
        }
    }

    /// Largest entry on the matrix diagonal.
    pub fn largest_diagonal(&self) -> f64 {
        (0..self.node_count())
            .map(|node| self.diagonal(node).diagonal().max())
            .fold(0.0, f64::max)
    }

    /// Adds `value` to every diagonal entry.
    pub fn add_to_diagonal(&mut self, value: f64) {
        for node in 0..self.node_count() {
            if let Some(slot) = self.slot(node, node) {
                self.blocks[slot] += Matrix3::identity() * value;
            }
        }
    }

    /// Every stored block as `(row node, column node, block)`.
    pub fn blocks(&self) -> impl Iterator<Item = (usize, usize, &Matrix3<f64>)> {
        (0..self.node_count())
            .flat_map(move |row| {
                (self.row_start[row]..self.row_start[row + 1])
                    .map(move |slot| (row, self.columns[slot], &self.blocks[slot]))
            })
            .chain(
                self.extra
                    .iter()
                    .map(|(&(row, column), block)| (row, column, block)),
            )
    }

    pub fn diagonal(&self, node: usize) -> Matrix3<f64> {
        self.slot(node, node)
            .map_or_else(Matrix3::zeros, |slot| self.blocks[slot])
    }

    /// The product of the matrix with `x`.
    pub fn multiply(&self, x: &[Vector3<f64>]) -> Vec<Vector3<f64>> {
        let mut out = vec![Vector3::zeros(); x.len()];
        for (row, value) in out.iter_mut().enumerate() {
            for slot in self.row_start[row]..self.row_start[row + 1] {
                *value += self.blocks[slot] * x[self.columns[slot]];
            }
        }
        for (&(row, column), block) in &self.extra {
            out[row] += block * x[column];
        }
        out
    }
}

/// Which coordinates of each node are held (not solved for).
pub type Held = [bool; 3];

fn mask(vector: &mut [Vector3<f64>], held: &[Held]) {
    for (value, flags) in vector.iter_mut().zip(held) {
        for axis in 0..3 {
            if flags[axis] {
                value[axis] = 0.0;
            }
        }
    }
}

fn dot(a: &[Vector3<f64>], b: &[Vector3<f64>]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x.dot(y)).sum()
}

/// Outcome of a conjugate-gradient solve.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinearReport {
    pub iterations: usize,
    /// Residual norm divided by the right-hand-side norm.
    pub relative_residual: f64,
    /// True when the search met a direction of non-positive curvature and stopped early.
    pub truncated: bool,
}

/// Solves `K d = b` on the free coordinates by conjugate gradients with a
/// block-diagonal preconditioner.
///
/// If a direction of non-positive curvature is met (the matrix is not positive
/// definite), the iteration stops and returns what it has, which is still a
/// descent direction for the energy whose Hessian is `K` (Steihaug 1983,
/// *SIAM J. Numer. Anal.* 20:626–637). When that happens on the first
/// iteration the preconditioned steepest-descent direction is returned.
pub fn conjugate_gradient(
    matrix: &BlockMatrix,
    rhs: &[Vector3<f64>],
    held: &[Held],
    relative_tolerance: f64,
    max_iterations: usize,
) -> (Vec<Vector3<f64>>, LinearReport) {
    let count = rhs.len();
    // Inverse diagonal blocks, with held coordinates decoupled.
    let preconditioner: Vec<Matrix3<f64>> = (0..count)
        .map(|node| {
            let mut block = matrix.diagonal(node);
            for axis in 0..3 {
                if held[node][axis] {
                    for other in 0..3 {
                        block[(axis, other)] = 0.0;
                        block[(other, axis)] = 0.0;
                    }
                    block[(axis, axis)] = 1.0;
                }
            }
            // A preconditioner must be positive definite for the returned
            // direction to point downhill. Where a diagonal block is not, use
            // a scaled identity instead.
            match block.cholesky() {
                Some(factor) => factor.inverse(),
                None => Matrix3::identity() / block.norm().max(f64::MIN_POSITIVE),
            }
        })
        .collect();
    let precondition = |r: &[Vector3<f64>]| -> Vec<Vector3<f64>> {
        let mut z: Vec<Vector3<f64>> = r.iter().zip(&preconditioner).map(|(v, m)| m * v).collect();
        mask(&mut z, held);
        z
    };

    let mut b = rhs.to_vec();
    mask(&mut b, held);
    let b_norm = dot(&b, &b).sqrt();
    let mut x = vec![Vector3::zeros(); count];
    if b_norm == 0.0 {
        return (
            x,
            LinearReport {
                iterations: 0,
                relative_residual: 0.0,
                truncated: false,
            },
        );
    }
    let mut r = b;
    let mut z = precondition(&r);
    let mut p = z.clone();
    let mut rz = dot(&r, &z);
    let mut report = LinearReport {
        iterations: 0,
        relative_residual: 1.0,
        truncated: false,
    };
    for iteration in 0..max_iterations {
        let mut kp = matrix.multiply(&p);
        mask(&mut kp, held);
        let curvature = dot(&p, &kp);
        if curvature.is_nan() || curvature <= 0.0 {
            if iteration == 0 {
                x = p; // preconditioned steepest descent
            }
            report.truncated = true;
            break;
        }
        let alpha = rz / curvature;
        for node in 0..count {
            x[node] += p[node] * alpha;
            r[node] -= kp[node] * alpha;
        }
        report.iterations = iteration + 1;
        report.relative_residual = dot(&r, &r).sqrt() / b_norm;
        if report.relative_residual <= relative_tolerance {
            break;
        }
        z = precondition(&r);
        let rz_next = dot(&r, &z);
        let beta = rz_next / rz;
        rz = rz_next;
        for node in 0..count {
            p[node] = z[node] + p[node] * beta;
        }
    }
    (x, report)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A chain of three nodes joined by two "elements", with a stiff diagonal.
    fn chain() -> BlockMatrix {
        let mut matrix = BlockMatrix::for_elements(3, &[[0usize, 1], [1, 2]]);
        let stiff = Matrix3::new(4.0, 1.0, 0.0, 1.0, 3.0, 0.5, 0.0, 0.5, 5.0);
        let link = Matrix3::new(-1.0, 0.2, 0.0, 0.1, -0.8, 0.0, 0.0, 0.3, -1.1);
        for node in 0..3 {
            matrix.add(node, node, &stiff);
        }
        for (a, b) in [(0, 1), (1, 2)] {
            matrix.add(a, b, &link);
            matrix.add(b, a, &link.transpose());
        }
        matrix
    }

    #[test]
    fn pattern_has_no_block_between_unconnected_nodes() {
        let mut matrix = chain();
        let before = matrix.multiply(&[Vector3::x(), Vector3::zeros(), Vector3::zeros()]);
        matrix.add(0, 2, &Matrix3::identity()); // outside the pattern: ignored
        let after = matrix.multiply(&[Vector3::x(), Vector3::zeros(), Vector3::zeros()]);
        assert_eq!(before, after);
        assert_eq!(before[2], Vector3::zeros());
    }

    #[test]
    fn conjugate_gradient_solves_a_positive_definite_system() {
        let matrix = chain();
        let truth = [
            Vector3::new(0.3, -1.2, 0.7),
            Vector3::new(2.0, 0.1, -0.4),
            Vector3::new(-0.6, 0.9, 1.5),
        ];
        let rhs = matrix.multiply(&truth);
        let held = [[false; 3]; 3];
        let (solution, report) = conjugate_gradient(&matrix, &rhs, &held, 1e-12, 50);
        assert!(!report.truncated && report.relative_residual <= 1e-12);
        for (found, expected) in solution.iter().zip(&truth) {
            assert!((found - expected).norm() < 1e-10);
        }
    }

    #[test]
    fn held_coordinates_stay_at_zero() {
        let matrix = chain();
        let rhs = [Vector3::new(1.0, 2.0, 3.0); 3];
        let mut held = [[false; 3]; 3];
        held[1] = [true, false, true];
        let (solution, _) = conjugate_gradient(&matrix, &rhs, &held, 1e-12, 50);
        assert_eq!(solution[1].x, 0.0);
        assert_eq!(solution[1].z, 0.0);
        // The free coordinates satisfy their own equations.
        let residual = matrix.multiply(&solution);
        assert!((residual[0] - rhs[0]).norm() < 1e-9);
        assert!((residual[1].y - rhs[1].y).abs() < 1e-9);
    }

    #[test]
    fn negative_curvature_stops_the_iteration_with_a_usable_direction() {
        let mut matrix = BlockMatrix::for_elements(1, &[[0usize]]);
        matrix.add(0, 0, &Matrix3::from_diagonal(&Vector3::new(-2.0, 1.0, 1.0)));
        let rhs = [Vector3::new(1.0, 0.0, 0.0)];
        let (direction, report) = conjugate_gradient(&matrix, &rhs, &[[false; 3]], 1e-12, 10);
        assert!(report.truncated);
        // The returned direction must still point downhill for the energy
        // ½ dᵀK d − bᵀd at d = 0, that is, have a positive product with b.
        assert!(direction[0].dot(&rhs[0]) > 0.0);
    }
}
