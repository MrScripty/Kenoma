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
    /// The pattern's blocks kept on the GPU (lane GPU3, [`Resident`]):
    /// while set, `blocks` is not read; the values are those on the device,
    /// copied to the host only when something reads them here.
    #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
    resident: Option<std::sync::Arc<Resident>>,
    /// Blocks outside the pattern kept on the GPU (lane GPU5,
    /// [`Outside`]): while set, `extra` holds nothing; they are copied to
    /// the host only when something reads their values there, and taken
    /// into `extra` before anything is added outside the pattern.
    #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
    outside: Option<std::sync::Arc<Outside>>,
    /// The places outside the pattern that the matrix's system may come to
    /// fill (its contact candidates, lane GPU5), in increasing order: what
    /// a covering pattern made for this matrix also lays out. No value is
    /// read from or added to them.
    #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
    cover: Option<std::sync::Arc<Vec<(usize, usize)>>>,
}

/// A [`BlockMatrix`]'s blocks outside its pattern kept on the GPU (feature
/// `cuda`, lane GPU5): the contact terms' blocks between bodies as the
/// device formed them, with their places on the host, in the order of
/// `(row, column)`; their copy on the host, made the first time the host
/// reads them; and their places for the device's products, made on the
/// first.
#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
#[derive(Debug)]
pub(super) struct Outside {
    keys: std::sync::Arc<Vec<(usize, usize)>>,
    device: biomech_cuda::DeviceOutside,
    host: OnceLock<Vec<Matrix3<f64>>>,
    plan: OnceLock<Option<biomech_cuda::OutsidePlan>>,
}

#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
impl Outside {
    /// The blocks' places, in increasing order.
    pub(super) fn keys(&self) -> &std::sync::Arc<Vec<(usize, usize)>> {
        &self.keys
    }

    /// The blocks on the device.
    pub(super) fn device(&self) -> &biomech_cuda::DeviceOutside {
        &self.device
    }

    /// The blocks on the host, copied from the device the first time
    /// (counted: [`outside_downloads`]); blocks of NaN, with a warning,
    /// when the device fails.
    fn host(&self) -> &[Matrix3<f64>] {
        self.host.get_or_init(|| {
            let mut values = vec![0.0; 9 * self.device.count()];
            if let Err(error) = self.device.download(&mut values) {
                eprintln!(
                    "CUDA back end: blocks outside a pattern kept on the GPU could not be read \
                     back ({error}); they are NaN"
                );
                values.fill(f64::NAN);
            }
            OUTSIDE_DOWNLOADS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            values
                .chunks_exact(9)
                .map(Matrix3::from_column_slice)
                .collect()
        })
    }
}

/// Matrices whose blocks outside the pattern were kept on the GPU, and
/// those whose blocks there the host read back (lane GPU5).
#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
static OUTSIDE_KEPT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
static OUTSIDE_DOWNLOADS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// How many matrices kept their blocks outside the pattern on the GPU so
/// far in this process, and how many of those the host read back (lane
/// GPU5).
#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
pub(super) fn outside_counts() -> (u64, u64) {
    (
        OUTSIDE_KEPT.load(std::sync::atomic::Ordering::Relaxed),
        OUTSIDE_DOWNLOADS.load(std::sync::atomic::Ordering::Relaxed),
    )
}

/// A [`BlockMatrix`]'s pattern blocks kept on the GPU by the CUDA back end's
/// assembly (feature `cuda`, lane GPU3), and their copy on the host, made
/// the first time the host reads them. The factorisation on the GPU reads
/// them where they are (`direct/gpu.rs`); a matrix the host changes takes
/// its blocks back first ([`BlockMatrix::materialise`]).
#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
#[derive(Debug)]
pub(super) struct Resident {
    device: biomech_cuda::DeviceBlocks,
    host: OnceLock<Vec<Matrix3<f64>>>,
    /// The pattern on the device for products, made on the first.
    plan: OnceLock<Option<biomech_cuda::RowPlan>>,
}

#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
impl Resident {
    /// The blocks on the device.
    pub(super) fn device(&self) -> &biomech_cuda::DeviceBlocks {
        &self.device
    }

    /// The blocks on the host, copied from the device the first time
    /// (counted: [`resident_downloads`]). A device that fails gives
    /// blocks of NaN, with a warning, so that no factorisation or product
    /// with them passes for a result.
    fn host(&self) -> &[Matrix3<f64>] {
        self.host.get_or_init(|| {
            let count = self.device.blocks();
            let mut values = vec![0.0; 9 * count];
            if let Err(error) = self.device.download(&mut values) {
                eprintln!(
                    "CUDA back end: a matrix kept on the GPU could not be read back ({error}); \
                     its blocks are NaN"
                );
                values.fill(f64::NAN);
            }
            RESIDENT_DOWNLOADS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            values
                .chunks_exact(9)
                .map(Matrix3::from_column_slice)
                .collect()
        })
    }
}

/// Resident matrices whose blocks the host read back (lane GPU3).
#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
static RESIDENT_DOWNLOADS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Products formed on the GPU with a matrix kept there (lane GPU3).
#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
static RESIDENT_PRODUCTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// How many matrices kept on the GPU the host has read back so far in this
/// process, and how many products were formed there (lane GPU3).
#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
pub(super) fn resident_downloads() -> (u64, u64) {
    (
        RESIDENT_DOWNLOADS.load(std::sync::atomic::Ordering::Relaxed),
        RESIDENT_PRODUCTS.load(std::sync::atomic::Ordering::Relaxed),
    )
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

    /// The matrix's slot of block `(row, column)`, if its pattern has one.
    #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
    pub(super) fn slot(&self, row: usize, column: usize) -> Option<usize> {
        let (start, end) = (self.row_start[row], self.row_start[row + 1]);
        self.columns[start..end]
            .binary_search(&column)
            .ok()
            .map(|offset| start + offset)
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
            #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
            resident: None,
            #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
            outside: None,
            #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
            cover: None,
        }
    }

    /// Lane GPU9: the zero matrix [`Self::for_elements`] makes from this
    /// pattern's groups and `groups` together: each row's columns are the
    /// union, in increasing order, of this pattern's row and the nodes
    /// `groups` couple to it. The same pattern, to the slot, as making it
    /// from every group at once, for the cost of the new groups and a copy.
    #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
    pub(super) fn with_groups<E: AsRef<[usize]>>(&self, groups: &[E]) -> Self {
        let node_count = self.node_count();
        let mut neighbours: Vec<Vec<usize>> = vec![Vec::new(); node_count];
        for group in groups {
            let group = group.as_ref();
            for &a in group {
                for &b in group {
                    neighbours[a].push(b);
                }
            }
        }
        let mut row_start = Vec::with_capacity(node_count + 1);
        let mut columns = Vec::with_capacity(self.columns.len());
        row_start.push(0);
        for (node, list) in neighbours.iter_mut().enumerate() {
            let kept = &self.columns[self.row_start[node]..self.row_start[node + 1]];
            if list.is_empty() {
                columns.extend_from_slice(kept);
            } else {
                // Both increasing, each node once: merged, each once.
                list.sort_unstable();
                list.dedup();
                let (mut i, mut j) = (0, 0);
                while i < kept.len() || j < list.len() {
                    let next = match (kept.get(i), list.get(j)) {
                        (Some(&a), Some(&b)) if a < b => {
                            i += 1;
                            a
                        }
                        (Some(&a), Some(&b)) if b < a => {
                            j += 1;
                            b
                        }
                        (Some(&a), Some(_)) => {
                            i += 1;
                            j += 1;
                            a
                        }
                        (Some(&a), None) => {
                            i += 1;
                            a
                        }
                        (None, Some(&b)) => {
                            j += 1;
                            b
                        }
                        (None, None) => break,
                    };
                    columns.push(next);
                }
            }
            row_start.push(columns.len());
        }
        let blocks = vec![Matrix3::zeros(); columns.len()];
        Self {
            row_start,
            columns,
            blocks,
            extra: ExtraBlocks::default(),
            resident: None,
            outside: None,
            cover: None,
        }
    }

    /// The pattern's blocks: the host's, or those kept on the GPU, copied
    /// back the first time they are read.
    fn values(&self) -> &[Matrix3<f64>] {
        #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
        if let Some(resident) = &self.resident {
            return resident.host();
        }
        &self.blocks
    }

    /// Takes the pattern's blocks back from the GPU before the host changes
    /// them (nothing to do for a matrix that is not kept there).
    fn materialise(&mut self) {
        #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
        if let Some(resident) = self.resident.take() {
            let host = resident.host();
            if host.len() == self.blocks.len() {
                self.blocks.copy_from_slice(host);
            } else {
                self.blocks.fill(Matrix3::from_element(f64::NAN));
            }
        }
    }

    /// The pattern's blocks kept on the GPU, if they are (lane GPU3).
    #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
    pub(super) fn resident(&self) -> Option<&Resident> {
        self.resident.as_deref()
    }

    /// Makes `device` the pattern's blocks (one per slot, in the order of
    /// the slots): the host's blocks are no longer read. `false`, and
    /// nothing changed, when it does not have one block per slot.
    #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
    pub(super) fn keep_on_device(&mut self, device: biomech_cuda::DeviceBlocks) -> bool {
        if device.blocks() != self.blocks.len() {
            return false;
        }
        self.resident = Some(std::sync::Arc::new(Resident {
            device,
            host: OnceLock::new(),
            plan: OnceLock::new(),
        }));
        true
    }

    pub fn node_count(&self) -> usize {
        self.row_start.len() - 1
    }

    /// Sets every block to zero and forgets the blocks outside the pattern.
    pub fn clear(&mut self) {
        #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
        {
            self.resident = None;
            self.outside = None;
            self.cover = None;
        }
        self.blocks.fill(Matrix3::zeros());
        self.extra.clear();
    }

    /// Number of blocks held outside the pattern the matrix was built with.
    pub fn extra_block_count(&self) -> usize {
        self.extra.len() + self.outside_keys().len()
    }

    /// The places of the blocks outside the pattern kept on the GPU (lane
    /// GPU5), in order; none without the `cuda` feature.
    fn outside_keys(&self) -> &[(usize, usize)] {
        #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
        if let Some(outside) = &self.outside {
            return outside.keys.as_slice();
        }
        &[]
    }

    /// The blocks outside the pattern kept on the GPU, in the order of
    /// [`Self::outside_keys`], copied to the host the first time.
    fn outside_values(&self) -> &[Matrix3<f64>] {
        #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
        if let Some(outside) = &self.outside {
            return outside.host();
        }
        &[]
    }

    /// Takes the blocks outside the pattern kept on the GPU into the host's
    /// list before the host adds to it: each is the sum the host would have
    /// formed (nothing to do for a matrix that keeps none there).
    fn take_outside(&mut self) {
        #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
        if let Some(outside) = self.outside.take() {
            for (key, block) in outside.keys.iter().zip(outside.host()) {
                self.extra.add(*key, block);
            }
        }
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
        // At most one of the two holds blocks ([`Self::take_outside`]).
        self.outside_keys()
            .iter()
            .copied()
            .chain(self.extra.ordered().map(|(key, _)| *key))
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
        if self.extra_block_count() > 0 {
            return None;
        }
        self.materialise();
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
        self.values()
    }

    /// The blocks of the pattern, in the order of its slots, to be written.
    pub(super) fn pattern_blocks_mut(&mut self) -> &mut [Matrix3<f64>] {
        self.materialise();
        &mut self.blocks
    }

    /// The blocks held outside the pattern, in order, as
    /// `(row, column, block)`.
    pub(super) fn extra_entries(&self) -> impl Iterator<Item = (usize, usize, &Matrix3<f64>)> {
        // At most one of the two holds blocks ([`Self::take_outside`]).
        self.outside_keys()
            .iter()
            .zip(self.outside_values())
            .map(|(&(row, column), block)| (row, column, block))
            .chain(
                self.extra
                    .ordered()
                    .map(|((row, column), block)| (*row, *column, block)),
            )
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
            Some(slot) => {
                self.materialise();
                self.blocks[slot] += block
            }
            None => {
                assert!(
                    column < self.node_count(),
                    "node {column} is outside the matrix"
                );
                self.take_outside();
                self.extra.add((row, column), block);
            }
        }
    }

    /// Largest entry on the matrix diagonal.
    pub fn largest_diagonal(&self) -> f64 {
        // A matrix kept on the GPU copies back its diagonal blocks only.
        #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
        if let Some(largest) = self.resident_largest_diagonal() {
            return largest;
        }
        (0..self.node_count())
            .map(|node| self.diagonal(node).diagonal().max())
            .fold(0.0, f64::max)
    }

    /// Adds `value` to every diagonal entry.
    pub fn add_to_diagonal(&mut self, value: f64) {
        let amounts: Vec<(usize, f64)> = (0..self.node_count()).map(|node| (node, value)).collect();
        self.add_identity_to_nodes(&amounts);
    }

    /// Adds the identity times `value` to the diagonal block of each
    /// `(node, value)`, in turn: [`Self::add`] of `Matrix3::identity() *
    /// value` for each. A matrix kept on the GPU is changed there, the same
    /// values bit for bit (lane GPU3).
    pub fn add_identity_to_nodes(&mut self, amounts: &[(usize, f64)]) {
        #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
        if self.add_identity_on_device(amounts) {
            return;
        }
        for &(node, value) in amounts {
            self.add(node, node, &(Matrix3::identity() * value));
        }
    }

    /// Every stored block as `(row node, column node, block)`.
    pub fn blocks(&self) -> impl Iterator<Item = (usize, usize, &Matrix3<f64>)> {
        let blocks = self.values();
        (0..self.node_count())
            .flat_map(move |row| {
                (self.row_start[row]..self.row_start[row + 1])
                    .map(move |slot| (row, self.columns[slot], &blocks[slot]))
            })
            .chain(self.extra_entries())
    }

    pub fn diagonal(&self, node: usize) -> Matrix3<f64> {
        self.slot(node, node)
            .map_or_else(Matrix3::zeros, |slot| self.values()[slot])
    }

    /// The product of the matrix with `x`.
    pub fn multiply(&self, x: &[Vector3<f64>]) -> Vec<Vector3<f64>> {
        // The product on the GPU, and whether it took in the blocks outside
        // the pattern kept there.
        #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
        let found = self.multiply_on_device(x);
        #[cfg(not(all(feature = "cuda", not(target_arch = "wasm32"))))]
        let found: Option<(Vec<Vector3<f64>>, bool)> = None;
        let with_outside = found.as_ref().is_some_and(|(_, with)| *with);
        let mut out = match found {
            Some((out, _)) => out,
            None => {
                let blocks = self.values();
                let mut out = vec![Vector3::zeros(); x.len()];
                for (row, value) in out.iter_mut().enumerate() {
                    for slot in self.row_start[row]..self.row_start[row + 1] {
                        *value += blocks[slot] * x[self.columns[slot]];
                    }
                }
                out
            }
        };
        if !with_outside {
            for (&(row, column), block) in self.outside_keys().iter().zip(self.outside_values()) {
                out[row] += block * x[column];
            }
        }
        for ((row, column), block) in self.extra.ordered() {
            out[*row] += block * x[*column];
        }
        out
    }
}

/// The operations a matrix kept on the GPU does there (lane GPU3), each
/// giving the host's values bit for bit, or `None`/`false` (and the host
/// does it) when the matrix is not kept there or the GPU fails.
#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
impl BlockMatrix {
    /// The slots of the nodes' diagonal blocks, in the order of the nodes
    /// (nodes without one left out), and their nodes.
    fn diagonal_slots(&self) -> (Vec<u32>, Vec<usize>) {
        let mut slots = Vec::with_capacity(self.node_count());
        let mut nodes = Vec::with_capacity(self.node_count());
        for node in 0..self.node_count() {
            if let Some(slot) = self.slot(node, node) {
                if let Ok(slot) = u32::try_from(slot) {
                    slots.push(slot);
                    nodes.push(node);
                }
            }
        }
        (slots, nodes)
    }

    /// [`Self::largest_diagonal`] of a matrix kept on the GPU whose blocks
    /// the host has not read: from its diagonal blocks alone.
    fn resident_largest_diagonal(&self) -> Option<f64> {
        let resident = self.resident.as_ref()?;
        if resident.host.get().is_some() {
            return None;
        }
        let (slots, nodes) = self.diagonal_slots();
        let values = resident.device.download_blocks(&slots).ok()?;
        let mut diagonals = vec![Matrix3::zeros(); self.node_count()];
        for (node, block) in nodes.iter().zip(values.chunks_exact(9)) {
            diagonals[*node] = Matrix3::from_column_slice(block);
        }
        Some(
            diagonals
                .iter()
                .map(|block| block.diagonal().max())
                .fold(0.0, f64::max),
        )
    }

    /// [`Self::add_identity_to_nodes`] on the GPU: `false`, and nothing
    /// changed, when the matrix is not kept there or the GPU fails.
    fn add_identity_on_device(&mut self, amounts: &[(usize, f64)]) -> bool {
        let Some(resident) = self.resident.as_ref() else {
            return false;
        };
        // Each node's additions in turn: one pass on the device per run of
        // distinct nodes.
        let mut device = resident.device.clone();
        let mut rest = amounts;
        while !rest.is_empty() {
            let mut seen = std::collections::HashSet::new();
            let mut slots = Vec::new();
            let mut values = Vec::new();
            let mut taken = 0;
            for &(node, value) in rest {
                if !seen.insert(node) {
                    break;
                }
                taken += 1;
                // A node without a diagonal block (or beyond the matrix) is
                // left to the host.
                let Some(slot) = (node < self.node_count())
                    .then(|| self.slot(node, node))
                    .flatten()
                    .and_then(|slot| u32::try_from(slot).ok())
                else {
                    return false;
                };
                slots.push(slot);
                values.push(value);
            }
            device = match device.with_identity_added(&slots, &values) {
                Ok(device) => device,
                Err(_) => return false,
            };
            rest = &rest[taken..];
        }
        self.resident = Some(std::sync::Arc::new(Resident {
            device,
            host: OnceLock::new(),
            plan: OnceLock::new(),
        }));
        true
    }

    /// The product with the pattern's blocks of a matrix kept on the GPU
    /// whose blocks the host has not read, formed there, with the blocks
    /// outside the pattern kept there too when the host has not read them
    /// either (the second value says whether it did; the caller adds the
    /// others).
    fn multiply_on_device(&self, x: &[Vector3<f64>]) -> Option<(Vec<Vector3<f64>>, bool)> {
        let resident = self.resident.as_ref()?;
        if resident.host.get().is_some() || x.len() != self.node_count() {
            return None;
        }
        let plan = resident
            .plan
            .get_or_init(|| {
                let start: Option<Vec<u32>> = self
                    .row_start
                    .iter()
                    .map(|&s| u32::try_from(s).ok())
                    .collect();
                let column: Option<Vec<u32>> = self
                    .columns
                    .iter()
                    .map(|&c| u32::try_from(c).ok())
                    .collect();
                biomech_cuda::RowPlan::new(&start?, &column?).ok()
            })
            .as_ref()?;
        let flat: Vec<f64> = x.iter().flat_map(|v| [v.x, v.y, v.z]).collect();
        let node_count = self.node_count();
        let outside = self
            .outside
            .as_ref()
            .filter(|outside| outside.host.get().is_none())
            .and_then(|outside| {
                let plan = outside
                    .plan
                    .get_or_init(|| biomech_cuda::OutsidePlan::new(&outside.keys, node_count).ok())
                    .as_ref()?;
                Some((&outside.device, plan))
            });
        let product = resident.device.multiply_with(plan, outside, &flat).ok()?;
        RESIDENT_PRODUCTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        Some((
            product
                .chunks_exact(3)
                .map(|v| Vector3::new(v[0], v[1], v[2]))
                .collect(),
            outside.is_some(),
        ))
    }

    /// Keeps `device`, the blocks at `keys` (in increasing order, each
    /// outside the pattern, one block of `device` each), on the GPU as this
    /// matrix's blocks outside its pattern (lane GPU5). `false`, and
    /// nothing changed, when the matrix already holds blocks outside its
    /// pattern or the blocks do not fit.
    pub(super) fn keep_outside_on_device(
        &mut self,
        keys: std::sync::Arc<Vec<(usize, usize)>>,
        device: biomech_cuda::DeviceOutside,
    ) -> bool {
        let nodes = self.node_count();
        if self.extra_block_count() > 0
            || keys.len() != device.count()
            || keys
                .windows(2)
                .any(|pair| matches!(pair, &[a, b] if a >= b))
            || keys
                .iter()
                .any(|&(row, column)| row >= nodes || column >= nodes)
        {
            return false;
        }
        debug_assert!(keys
            .iter()
            .all(|&(row, column)| self.slot(row, column).is_none()));
        self.outside = Some(std::sync::Arc::new(Outside {
            keys,
            device,
            host: OnceLock::new(),
            plan: OnceLock::new(),
        }));
        OUTSIDE_KEPT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        true
    }

    /// The blocks outside the pattern kept on the GPU, if they are (lane
    /// GPU5).
    pub(super) fn outside(&self) -> Option<&Outside> {
        self.outside.as_deref()
    }

    /// Gives the places outside the pattern a covering pattern made for
    /// this matrix also lays out (lane GPU5; in increasing order).
    pub(super) fn set_cover(&mut self, cover: std::sync::Arc<Vec<(usize, usize)>>) {
        self.cover = Some(cover);
    }

    /// The places of [`Self::set_cover`], if given.
    pub(super) fn cover(&self) -> Option<&[(usize, usize)]> {
        self.cover.as_deref().map(Vec::as_slice)
    }

    /// Takes the blocks outside the pattern the host holds, in order (lane
    /// GPU5: to be merged with the contact's on the GPU); the host then
    /// holds none.
    pub(super) fn take_host_extra(&mut self) -> Vec<((usize, usize), Matrix3<f64>)> {
        let taken: Vec<((usize, usize), Matrix3<f64>)> = self
            .extra
            .ordered()
            .map(|(key, block)| (*key, *block))
            .collect();
        self.extra.clear();
        taken
    }

    /// The blocks outside the pattern the host holds (those kept on the
    /// GPU left out), in order, as `(row, column, block)`.
    pub(super) fn host_extra_entries(&self) -> impl Iterator<Item = (usize, usize, &Matrix3<f64>)> {
        self.extra
            .ordered()
            .map(|((row, column), block)| (*row, *column, block))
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

/// The union of two lists of places, each increasing, in increasing order.
#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
pub(super) fn sorted_union(a: &[(usize, usize)], b: &[(usize, usize)]) -> Vec<(usize, usize)> {
    let mut union = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < b.len() {
        match (a.get(i), b.get(j)) {
            (Some(&x), Some(&y)) if x == y => {
                union.push(x);
                i += 1;
                j += 1;
            }
            (Some(&x), Some(&y)) if x < y => {
                union.push(x);
                i += 1;
            }
            (Some(_), Some(&y)) | (None, Some(&y)) => {
                union.push(y);
                j += 1;
            }
            (Some(&x), None) => {
                union.push(x);
                i += 1;
            }
            (None, None) => break,
        }
    }
    union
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
