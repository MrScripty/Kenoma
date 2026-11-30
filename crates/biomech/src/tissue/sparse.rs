//! A symmetric sparse matrix of 3×3 blocks, one row of blocks per mesh node,
//! and a preconditioned conjugate-gradient solver for it.

use std::collections::hash_map::Entry;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};
use std::sync::OnceLock;

use nalgebra::{Matrix3, Vector3};

/// Sparse matrix whose entry `(i, j)` is the 3×3 coupling between nodes `i` and `j`.
///
/// The matrix is built with a fixed pattern of blocks, one wherever two
/// nodes share an element. Couplings that arise only during a solve (two
/// bodies coming into contact) fall outside that pattern; they are kept in a
/// separate list of extra blocks, which every operation includes, in the
/// order of `(row, column)`.
#[derive(Clone, Debug)]
pub struct BlockMatrix {
    row_start: Vec<usize>,
    columns: Vec<usize>,
    blocks: Vec<Matrix3<f64>>,
    /// Blocks outside the pattern.
    extra: ExtraBlocks,
}

/// Where a [`BlockMatrix`] has blocks in its pattern, without their values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Pattern {
    row_start: Vec<usize>,
    columns: Vec<usize>,
}

impl Pattern {
    /// Whether `matrix` has this pattern (what it holds outside the pattern
    /// aside).
    pub(super) fn matches(&self, matrix: &BlockMatrix) -> bool {
        self.row_start == matrix.row_start && self.columns == matrix.columns
    }
}

/// The blocks of a [`BlockMatrix`] outside its pattern: each block's sum is
/// kept in the order its parts were added, found through a hash of its
/// `(row, column)`, and read in the order of `(row, column)`. Contact
/// between bodies puts tens of thousands of blocks here; an ordered tree
/// made every addition a walk of its levels, and that was most of the cost
/// of reducing a matrix to the unknowns (`docs/plans/accurate-arm-baseline/
/// reports/p1-solver-performance.md`, section 3). Each block is the same
/// sum, added in the same order, as in a tree, so every value is the same
/// bit for bit.
#[derive(Clone, Debug, Default)]
struct ExtraBlocks {
    /// Place in `entries` of each block, by `(row, column)`.
    index: HashMap<(usize, usize), usize, BuildHasherDefault<PairHasher>>,
    /// `(row, column)` and sum of each block, in the order each was first
    /// added.
    entries: Vec<((usize, usize), Matrix3<f64>)>,
    /// Places in `entries` in the order of `(row, column)`, made when first
    /// read and forgotten when a block is added.
    order: OnceLock<Vec<usize>>,
}

impl ExtraBlocks {
    fn clear(&mut self) {
        self.index.clear();
        self.entries.clear();
        self.order = OnceLock::new();
    }

    fn add(&mut self, key: (usize, usize), block: &Matrix3<f64>) {
        match self.index.entry(key) {
            Entry::Occupied(place) => self.entries[*place.get()].1 += block,
            Entry::Vacant(place) => {
                place.insert(self.entries.len());
                // Begun from zero and added to, as a new entry of a map is.
                let mut sum = Matrix3::zeros();
                sum += block;
                self.entries.push((key, sum));
                self.order = OnceLock::new();
            }
        }
    }

    fn len(&self) -> usize {
        self.entries.len()
    }

    /// The blocks in the order of `(row, column)`.
    fn ordered(&self) -> impl Iterator<Item = &((usize, usize), Matrix3<f64>)> {
        let order = self.order.get_or_init(|| {
            let mut order: Vec<usize> = (0..self.entries.len()).collect();
            order.sort_unstable_by_key(|&place| self.entries[place].0);
            order
        });
        order.iter().map(|&place| &self.entries[place])
    }
}

/// Adds to the rows `rows` of a [`BlockMatrix`] only, so that several bands
/// of rows can be added to side by side ([`BlockMatrix::add_in_bands`]).
#[cfg(feature = "parallel")]
pub(super) struct Band<'a> {
    rows: std::ops::Range<usize>,
    /// The matrix's pattern, and the blocks of the band's rows, the first
    /// being the matrix's slot `first`.
    row_start: &'a [usize],
    columns: &'a [usize],
    first: usize,
    blocks: &'a mut [Matrix3<f64>],
    /// The band's blocks outside the pattern.
    extra: ExtraBlocks,
}

#[cfg(feature = "parallel")]
impl Band<'_> {
    /// The rows this band adds to.
    pub(super) fn rows(&self) -> std::ops::Range<usize> {
        self.rows.clone()
    }

    /// Adds `block` to entry `(row, column)`, as [`BlockMatrix::add`] does.
    /// `row` must be one of the band's rows; another is a programming error
    /// and panics.
    pub(super) fn add(&mut self, row: usize, column: usize, block: &Matrix3<f64>) {
        assert!(self.rows.contains(&row), "row {row} is outside the band");
        let (start, end) = (self.row_start[row], self.row_start[row + 1]);
        match self.columns[start..end].binary_search(&column) {
            Ok(offset) => self.blocks[start + offset - self.first] += block,
            Err(_) => {
                assert!(
                    column + 1 < self.row_start.len(),
                    "node {column} is outside the matrix"
                );
                self.extra.add((row, column), block);
            }
        }
    }
}

/// A hash of a pair of node numbers: one multiply and rotate per word, as
/// in the Firefox and rustc hashers. The keys are node numbers the program
/// makes, not input from outside, so the strength of a keyed hash buys
/// nothing.
#[derive(Clone, Copy, Debug, Default)]
struct PairHasher(u64);

impl PairHasher {
    const SEED: u64 = 0x51_7c_c1_b7_27_22_0a_95;

    fn mix(&mut self, word: u64) {
        self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(Self::SEED);
    }
}

impl Hasher for PairHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.mix(u64::from(byte));
        }
    }

    fn write_usize(&mut self, word: usize) {
        self.mix(word as u64);
    }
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
            extra: ExtraBlocks::default(),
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
        self.extra_keys().collect()
    }

    /// `(row, column)` of each block held outside the pattern, in order,
    /// without collecting them.
    pub fn extra_keys(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.extra.ordered().map(|(key, _)| *key)
    }

    /// Splits the rows into `count` bands of about equal numbers of pattern
    /// blocks and calls `fill` for each, side by side; each band adds to its own rows only ([`Band::add`]). Every
    /// block is then the sum [`Self::add`] forms when given, in the same
    /// order, the parts `fill` adds to that block's band: blocks of
    /// different rows never share a sum. `None`, and nothing added, when the
    /// matrix already holds blocks outside its pattern (their sums would
    /// have to be continued in a band).
    #[cfg(feature = "parallel")]
    pub(super) fn add_in_bands(
        &mut self,
        count: usize,
        fill: impl Fn(&mut Band<'_>) + Sync,
    ) -> Option<()> {
        if self.extra.len() > 0 {
            return None;
        }
        let nodes = self.node_count();
        let total = self.blocks.len().max(1);
        let count = count.clamp(1, nodes.max(1));
        // Band `b` begins at the first row whose first slot is at least
        // `b / count` of the way through the pattern.
        let mut starts: Vec<usize> = (0..count)
            .map(|band| {
                let slot = band * total / count;
                self.row_start
                    .partition_point(|&start| start < slot)
                    .min(nodes)
            })
            .collect();
        starts.push(nodes);
        starts.dedup();
        let (row_start, columns) = (&self.row_start, &self.columns);
        let mut bands: Vec<Band<'_>> = Vec::with_capacity(starts.len());
        let mut rest: &mut [Matrix3<f64>] = &mut self.blocks;
        for pair in starts.windows(2) {
            let (first, last) = (row_start[pair[0]], row_start[pair[1]]);
            let (here, after) = std::mem::take(&mut rest).split_at_mut(last - first);
            rest = after;
            bands.push(Band {
                rows: pair[0]..pair[1],
                row_start,
                columns,
                first,
                blocks: here,
                extra: ExtraBlocks::default(),
            });
        }
        {
            use rayon::prelude::*;
            bands.par_iter_mut().for_each(&fill);
        }
        let parts: Vec<ExtraBlocks> = bands.into_iter().map(|band| band.extra).collect();
        for part in parts {
            for (key, sum) in part.entries {
                self.extra.index.insert(key, self.extra.entries.len());
                self.extra.entries.push((key, sum));
            }
        }
        self.extra.order = OnceLock::new();
        Some(())
    }

    /// The matrix's pattern of blocks, without their values.
    pub(super) fn pattern(&self) -> Pattern {
        Pattern {
            row_start: self.row_start.clone(),
            columns: self.columns.clone(),
        }
    }

    /// `(row, column)` of every block of the pattern, in the order of the
    /// pattern's slots.
    /// The slot of row `row`'s first block in the pattern, and the columns
    /// of its blocks there, in order (the GPU's plan, feature `cuda`).
    #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
    pub(super) fn row_pattern(&self, row: usize) -> (usize, &[usize]) {
        let (start, end) = (self.row_start[row], self.row_start[row + 1]);
        (start, &self.columns[start..end])
    }

    pub(super) fn pattern_entries(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        (0..self.node_count()).flat_map(move |row| {
            self.columns[self.row_start[row]..self.row_start[row + 1]]
                .iter()
                .map(move |&column| (row, column))
        })
    }

    /// The blocks of the pattern, in the order of its slots.
    pub(super) fn pattern_blocks(&self) -> &[Matrix3<f64>] {
        &self.blocks
    }

    /// The blocks of the pattern, in the order of its slots, to be written.
    pub(super) fn pattern_blocks_mut(&mut self) -> &mut [Matrix3<f64>] {
        &mut self.blocks
    }

    /// The blocks held outside the pattern, in order, as
    /// `(row, column, block)`.
    pub(super) fn extra_entries(&self) -> impl Iterator<Item = (usize, usize, &Matrix3<f64>)> {
        self.extra
            .ordered()
            .map(|((row, column), block)| (*row, *column, block))
    }

    /// The slot of block `(row, column)` in the pattern, if it has one.
    pub(super) fn slot(&self, row: usize, column: usize) -> Option<usize> {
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
                self.extra.add((row, column), block);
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
            .chain(self.extra_entries())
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
        for ((row, column), block) in self.extra.ordered() {
            out[*row] += block * x[*column];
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
    fn blocks_outside_the_pattern_are_the_sums_an_ordered_map_gives_in_its_order() {
        // Blocks outside the pattern, added in a scrambled order and many
        // times over, read back in the order of (row, column) with each sum
        // formed in the order of its parts, bit for bit as an ordered map
        // that starts each block at zero forms it.
        let count = 40;
        let mut matrix = BlockMatrix::for_elements(count, &[[0usize, 1]]);
        let mut reference: std::collections::BTreeMap<(usize, usize), Matrix3<f64>> =
            std::collections::BTreeMap::new();
        let mut state: u64 = 12345;
        for step in 0..5000 {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let row = (state >> 33) as usize % count;
            let column = (state >> 17) as usize % count;
            let value = ((state >> 11) as f64 / (1u64 << 53) as f64 - 0.5) * 1e3;
            let block = Matrix3::new(
                value,
                -value * 0.3,
                1e-7 * value,
                0.1,
                -0.0,
                value / 7.0,
                step as f64,
                -value,
                0.0,
            );
            matrix.add(row, column, &block);
            if matrix.slot(row, column).is_none() {
                *reference
                    .entry((row, column))
                    .or_insert_with(Matrix3::zeros) += block;
            }
            if step == 2500 {
                // Reading in the middle must not disturb what follows.
                assert_eq!(matrix.extra_block_count(), reference.len());
            }
        }
        let found: Vec<(usize, usize, Matrix3<f64>)> = matrix
            .blocks()
            .skip(matrix.pattern_block_count())
            .map(|(row, column, block)| (row, column, *block))
            .collect();
        assert_eq!(found.len(), reference.len());
        for ((row, column, block), (key, expected)) in found.iter().zip(&reference) {
            assert_eq!((*row, *column), *key);
            for (a, b) in block.iter().zip(expected.iter()) {
                assert_eq!(a.to_bits(), b.to_bits());
            }
        }
        assert_eq!(
            matrix.extra_blocks(),
            reference.keys().copied().collect::<Vec<_>>()
        );
        matrix.clear();
        assert_eq!(matrix.extra_block_count(), 0);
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
