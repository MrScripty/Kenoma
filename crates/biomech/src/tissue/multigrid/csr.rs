//! Sparse matrices of scalars in compressed rows: the operators, the
//! prolongations and their transposes of the multigrid levels.

use super::par;
use crate::tissue::sparse::{BlockMatrix, Held};

/// A sparse matrix in compressed rows. The columns of each row are sorted.
#[derive(Clone, Debug, Default)]
pub struct Csr {
    pub(super) rows: usize,
    pub(super) cols: usize,
    pub(super) row_start: Vec<usize>,
    pub(super) columns: Vec<usize>,
    pub(super) values: Vec<f64>,
}

impl Csr {
    /// Number of stored entries.
    pub fn nonzeros(&self) -> usize {
        self.values.len()
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Every stored entry as `(row, column, value)`, row by row.
    pub fn entries(&self) -> impl Iterator<Item = (usize, usize, f64)> + '_ {
        (0..self.rows).flat_map(move |row| self.row(row).map(move |(c, v)| (row, c, v)))
    }

    /// A matrix from rows given as `(column, value)` lists, each sorted by
    /// column.
    pub(super) fn from_rows(cols: usize, rows: Vec<Vec<(usize, f64)>>) -> Self {
        let mut row_start = Vec::with_capacity(rows.len() + 1);
        row_start.push(0);
        let total = rows.iter().map(Vec::len).sum();
        let mut columns = Vec::with_capacity(total);
        let mut values = Vec::with_capacity(total);
        for row in &rows {
            for &(column, value) in row {
                columns.push(column);
                values.push(value);
            }
            row_start.push(columns.len());
        }
        Self {
            rows: rows.len(),
            cols,
            row_start,
            columns,
            values,
        }
    }

    /// The scalar matrix of a [`BlockMatrix`], coordinate `3 n + axis` for
    /// node `n`, with each held coordinate's row and column replaced by
    /// those of the identity: the held coordinates are then decoupled, and
    /// a solve leaves them at what the right-hand side holds there (zero).
    /// Entries that are exactly zero are left out.
    pub fn from_blocks(matrix: &BlockMatrix, held: &[Held]) -> Self {
        let nodes = matrix.node_count();
        let mut by_row: Vec<Vec<(usize, &nalgebra::Matrix3<f64>)>> = vec![Vec::new(); nodes];
        for (row, column, block) in matrix.blocks() {
            by_row[row].push((column, block));
        }
        let is_held = |node: usize, axis: usize| held.get(node).is_some_and(|flags| flags[axis]);
        let rows: Vec<Vec<(usize, f64)>> = par::map(3 * nodes, |dof| {
            let (node, axis) = (dof / 3, dof % 3);
            if is_held(node, axis) {
                return vec![(dof, 1.0)];
            }
            let mut entries: Vec<(usize, f64)> = Vec::with_capacity(3 * by_row[node].len());
            for &(column, block) in &by_row[node] {
                for b in 0..3 {
                    let value = block[(axis, b)];
                    if value != 0.0 && !is_held(column, b) {
                        entries.push((3 * column + b, value));
                    }
                }
            }
            entries.sort_unstable_by_key(|&(column, _)| column);
            // Blocks of the pattern and blocks outside it never share an
            // entry; merge any that do all the same.
            entries.dedup_by(|later, earlier| {
                if later.0 == earlier.0 {
                    earlier.1 += later.1;
                    true
                } else {
                    false
                }
            });
            entries
        });
        Self::from_rows(3 * nodes, rows)
    }

    /// `y = A x`.
    pub fn multiply_into(&self, x: &[f64], y: &mut [f64]) {
        par::fill_chunks(y, |first, piece| {
            for (offset, value) in piece.iter_mut().enumerate() {
                let row = first + offset;
                let mut sum = 0.0;
                for slot in self.row_start[row]..self.row_start[row + 1] {
                    sum += self.values[slot] * x[self.columns[slot]];
                }
                *value = sum;
            }
        });
    }

    /// `y = A x`, allocated.
    pub fn multiply(&self, x: &[f64]) -> Vec<f64> {
        let mut y = vec![0.0; self.rows];
        self.multiply_into(x, &mut y);
        y
    }

    /// The row's entries as `(column, value)`.
    pub(super) fn row(&self, row: usize) -> impl Iterator<Item = (usize, f64)> + '_ {
        (self.row_start[row]..self.row_start[row + 1])
            .map(move |slot| (self.columns[slot], self.values[slot]))
    }

    /// The transpose.
    pub fn transpose(&self) -> Self {
        let mut counts = vec![0usize; self.cols + 1];
        for &column in &self.columns {
            counts[column + 1] += 1;
        }
        for index in 0..self.cols {
            counts[index + 1] += counts[index];
        }
        let row_start = counts.clone();
        let mut next = counts;
        let mut columns = vec![0; self.values.len()];
        let mut values = vec![0.0; self.values.len()];
        for row in 0..self.rows {
            for slot in self.row_start[row]..self.row_start[row + 1] {
                let column = self.columns[slot];
                let place = next[column];
                next[column] += 1;
                columns[place] = row;
                values[place] = self.values[slot];
            }
        }
        Self {
            rows: self.cols,
            cols: self.rows,
            row_start,
            columns,
            values,
        }
    }

    /// The product `self · other`, row by row (Gustavson's algorithm).
    pub fn product(&self, other: &Self) -> Self {
        let rows: Vec<Vec<(usize, f64)>> = {
            let rows_per_task = 256;
            let tasks = self.rows.div_ceil(rows_per_task);
            let pieces: Vec<Vec<Vec<(usize, f64)>>> = par::map(tasks, |task| {
                let mut accumulator = vec![0.0; other.cols];
                let mut marked = vec![false; other.cols];
                let mut touched: Vec<usize> = Vec::new();
                let first = task * rows_per_task;
                let last = (first + rows_per_task).min(self.rows);
                (first..last)
                    .map(|row| {
                        for (middle, a) in self.row(row) {
                            for (column, b) in other.row(middle) {
                                if !marked[column] {
                                    marked[column] = true;
                                    touched.push(column);
                                }
                                accumulator[column] += a * b;
                            }
                        }
                        touched.sort_unstable();
                        let entries: Vec<(usize, f64)> = touched
                            .iter()
                            .map(|&column| (column, accumulator[column]))
                            .collect();
                        for &column in &touched {
                            accumulator[column] = 0.0;
                            marked[column] = false;
                        }
                        touched.clear();
                        entries
                    })
                    .collect()
            });
            pieces.into_iter().flatten().collect()
        };
        Self::from_rows(other.cols, rows)
    }

    /// The dense submatrix of rows and columns `range` (a diagonal block).
    pub(super) fn dense_block(&self, range: std::ops::Range<usize>) -> Vec<f64> {
        let size = range.len();
        let mut block = vec![0.0; size * size];
        for (i, row) in range.clone().enumerate() {
            for (column, value) in self.row(row) {
                if range.contains(&column) {
                    block[i * size + (column - range.start)] = value;
                }
            }
        }
        block
    }
}

/// A dense symmetric positive definite matrix factorised as `L Lᵀ`, row by
/// row in one array (the coarsest level's solve, and each node's block of
/// the smoother).
#[derive(Clone, Debug)]
pub(super) struct DenseCholesky {
    size: usize,
    lower: Vec<f64>,
}

impl DenseCholesky {
    /// The factor of the `size × size` matrix `matrix` (row-major; its
    /// lower triangle is read). `None` when it is not positive definite.
    pub(super) fn new(size: usize, matrix: &[f64]) -> Option<Self> {
        let mut lower = vec![0.0; size * size];
        for i in 0..size {
            for j in 0..=i {
                let mut sum = matrix[i * size + j];
                for k in 0..j {
                    sum -= lower[i * size + k] * lower[j * size + k];
                }
                if i == j {
                    if sum.is_nan() || sum <= 0.0 {
                        return None;
                    }
                    lower[i * size + i] = sum.sqrt();
                } else {
                    lower[i * size + j] = sum / lower[j * size + j];
                }
            }
        }
        Some(Self { size, lower })
    }

    /// Solves `M x = b` in place.
    pub(super) fn solve_in_place(&self, x: &mut [f64]) {
        let n = self.size;
        for i in 0..n {
            let row = &self.lower[i * n..i * n + i];
            let sum = x[i] - row.iter().zip(&x[..i]).map(|(l, v)| l * v).sum::<f64>();
            x[i] = sum / self.lower[i * n + i];
        }
        for i in (0..n).rev() {
            let mut sum = x[i];
            for (k, value) in x.iter().enumerate().skip(i + 1) {
                sum -= self.lower[k * n + i] * value;
            }
            x[i] = sum / self.lower[i * n + i];
        }
    }

    /// The inverse, row-major.
    pub(super) fn inverse(&self) -> Vec<f64> {
        let n = self.size;
        let mut inverse = vec![0.0; n * n];
        let mut column = vec![0.0; n];
        for j in 0..n {
            column.fill(0.0);
            column[j] = 1.0;
            self.solve_in_place(&mut column);
            for i in 0..n {
                inverse[i * n + j] = column[i];
            }
        }
        inverse
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small() -> Csr {
        // [[4, 1, 0], [1, 3, 2], [0, 2, 5]]
        Csr::from_rows(
            3,
            vec![
                vec![(0, 4.0), (1, 1.0)],
                vec![(0, 1.0), (1, 3.0), (2, 2.0)],
                vec![(1, 2.0), (2, 5.0)],
            ],
        )
    }

    #[test]
    fn product_and_transpose_agree_with_dense_arithmetic() {
        let a = small();
        let p = Csr::from_rows(
            2,
            vec![vec![(0, 1.0)], vec![(0, 0.5), (1, 0.5)], vec![(1, 1.0)]],
        );
        let coarse = p.transpose().product(&a.product(&p));
        // Pᵀ A P by hand.
        let expected = [[5.75, 2.25], [2.25, 7.75]];
        for (i, row) in expected.iter().enumerate() {
            for (j, value) in row.iter().enumerate() {
                let found = coarse
                    .row(i)
                    .find(|&(column, _)| column == j)
                    .map_or(0.0, |(_, v)| v);
                assert!((found - value).abs() < 1e-12, "({i}, {j}): {found}");
            }
        }
    }

    #[test]
    fn dense_cholesky_solves_and_refuses_an_indefinite_matrix() {
        let a = small();
        let dense = a.dense_block(0..3);
        let Some(factor) = DenseCholesky::new(3, &dense) else {
            panic!("positive definite");
        };
        let mut x = vec![1.0, 2.0, 3.0];
        factor.solve_in_place(&mut x);
        let back = a.multiply(&x);
        for (found, expected) in back.iter().zip([1.0, 2.0, 3.0]) {
            assert!((found - expected).abs() < 1e-12);
        }
        assert!(DenseCholesky::new(2, &[1.0, 2.0, 2.0, 1.0]).is_none());
    }
}
