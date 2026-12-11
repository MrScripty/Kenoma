//! The direct solver's patterns factorised on the GPU (feature `cuda`,
//! [`super::super::backend::SolverBackend::Cuda`]).
//!
//! The GPU factorises the same lower triangle of the free–free stiffness the
//! CPU would, in double precision, and reports a matrix that is not positive
//! definite as the CPU does. What differs is the order of elimination, which
//! cuDSS chooses (nested dissection), the order of its sums, and the pattern
//! it is given, which may hold more entries than the matrix (below), as
//! explicit zeros. All three change the factor's rounding only.
//!
//! **Covering patterns.** Contact between bodies changes which blocks the
//! stiffness holds outside its fixed pattern every few iterations, and the
//! CPU analyses each new pattern afresh. Here a pattern is analysed once with
//! the blocks outside the fixed pattern that it has *and* those the search's
//! last pattern had (as long as that at most doubles them,
//! [`KEEP_FACTOR`]), and serves every later matrix whose blocks it covers;
//! the entries a matrix lacks are zeros. A new analysis is needed only when a
//! matrix has a block the pattern lacks.
//!
//! **Lent orders.** Choosing an order costs cuDSS about 80 ms on the curl's
//! tissue (12,000 unknowns), against about 4 ms to analyse a pattern in an
//! order given to it. A new pattern of a search therefore borrows the order
//! of the search's last one when they have the same unknowns: any order
//! factorises the matrix exactly, only the factor's fill depends on it. The
//! order is chosen afresh when the borrowed one fills the factor more than
//! [`REORDER_GROWTH`] times what it did on the pattern it was chosen for.
//!
//! When the GPU fails (an error of the driver or of cuDSS, not a matrix that
//! is not positive definite), the CPU factorises the matrix instead, with a
//! warning.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

use faer::sparse::linalg::solvers::{Llt, SymbolicLlt};
use faer::sparse::{SparseColMat, Triplet};
use faer::Side;

use super::super::counters::{self, Counter};
use super::super::sparse::{BlockMatrix, Held};

/// A lent order is kept while the factor it gives has at most this many
/// times the entries it had where the order was chosen.
const REORDER_GROWTH: f64 = 1.2;

/// The blocks of the last pattern are kept in a new one while the two
/// together are at most this many times the new matrix's own.
const KEEP_FACTOR: usize = 2;

/// Warnings printed before they are only counted.
const WARNINGS: u64 = 5;

/// A place in the values that no entry of the matrix fills.
const NONE: u32 = u32::MAX;

/// The host's share of the GPU back end's work, in nanoseconds: laying out
/// patterns (with the extra blocks kept) and gathering each matrix's values
/// into its layout ([`work`]).
static LAYOUTS: AtomicU64 = AtomicU64::new(0);
static LAYOUT_NANOS: AtomicU64 = AtomicU64::new(0);
static GATHERS: AtomicU64 = AtomicU64::new(0);
/// Covering patterns made without a pattern of the same fixed blocks to
/// lend its blocks, with its blocks kept, and with them dropped (the union
/// more than [`KEEP_FACTOR`] times the matrix's own); the blocks outside
/// the fixed pattern the matrices had, and those laid out (lane GPU3).
static UNLENT: AtomicU64 = AtomicU64::new(0);
static UNIONS_KEPT: AtomicU64 = AtomicU64::new(0);
static UNIONS_DROPPED: AtomicU64 = AtomicU64::new(0);
static OWN_EXTRA: AtomicU64 = AtomicU64::new(0);
static NEW_BLOCKS: AtomicU64 = AtomicU64::new(0);
/// Values outside the fixed pattern copied up for gathers on the device.
static OUTSIDE_VALUES: AtomicU64 = AtomicU64::new(0);
static NEW_ROWS: AtomicU64 = AtomicU64::new(0);
static LAID_EXTRA: AtomicU64 = AtomicU64::new(0);
static GATHER_NANOS: AtomicU64 = AtomicU64::new(0);
/// Places of blocks outside the fixed pattern kept on the GPU, made and
/// copied up; layouts made with a matrix's candidates (`cover`), and the
/// blocks outside the fixed pattern they had with them (lane GPU5).
static KEPT_PLACES: AtomicU64 = AtomicU64::new(0);
static COVERED: AtomicU64 = AtomicU64::new(0);
static COVER_EXTRA: AtomicU64 = AtomicU64::new(0);
/// The factor entries of the patterns analysed, summed (lane GPU5).
static FACTOR_ENTRIES: AtomicU64 = AtomicU64::new(0);

/// Whether solvers share their covering patterns (lane GPU5):
/// `KENOMA_CUDA_SHARE=on`. Off unless set: every solver analyses its own,
/// lent only the last of its own search, as lanes GPU1–GPU4 did. With it
/// the run takes another path to the same balances (the factor rounds
/// differently); measured on the curl's setup and 12 steps only (lane
/// GPU5's report), a whole curl against the CPU's spread is still to be
/// run.
pub(in super::super) const SHARE_VARIABLE: &str = "KENOMA_CUDA_SHARE";

fn sharing_wanted() -> bool {
    static WANTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WANTED.get_or_init(|| {
        std::env::var(SHARE_VARIABLE).is_ok_and(|value| {
            matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "on" | "1" | "yes"
            )
        })
    })
}

/// The patterns shared between solvers, at most this many (lane GPU5): a
/// search's groups each keep theirs, the bound nodes' predictor finds its
/// group's there.
const SHARED_PATTERNS: usize = 4;

/// The last patterns analysed, each with the held coordinates it was made
/// for, the newest last (lane GPU5).
type Shared = Vec<(Vec<Held>, Arc<Pattern>)>;

static SHARED: std::sync::Mutex<Shared> = std::sync::Mutex::new(Vec::new());

/// Analyses another solver's pattern served instead (lane GPU5).
static SHARED_HITS: AtomicU64 = AtomicU64::new(0);

fn shared_list() -> std::sync::MutexGuard<'static, Shared> {
    SHARED
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// A shared pattern made for `held` that covers `matrix`, if one is kept
/// (lane GPU5): the newest that does.
pub(super) fn shared(matrix: &BlockMatrix, held: &[Held]) -> Option<Arc<Pattern>> {
    if !sharing_wanted() {
        return None;
    }
    let found = shared_list()
        .iter()
        .rev()
        .find(|(made_for, pattern)| made_for.as_slice() == held && pattern.covers(matrix))
        .map(|(_, pattern)| Arc::clone(pattern));
    if found.is_some() {
        SHARED_HITS.fetch_add(1, Ordering::Relaxed);
    }
    found
}

/// A shared pattern made for `held` with `matrix`'s fixed pattern, to lend
/// its blocks and order to a new one (lane GPU5).
pub(super) fn lender(matrix: &BlockMatrix, held: &[Held]) -> Option<Arc<Pattern>> {
    if !sharing_wanted() {
        return None;
    }
    shared_list()
        .iter()
        .rev()
        .find(|(made_for, pattern)| {
            made_for.as_slice() == held
                && pattern.layout.node_count == matrix.node_count()
                && pattern.layout.fixed.matches(matrix)
        })
        .map(|(_, pattern)| Arc::clone(pattern))
}

/// Keeps `pattern`, made for `held`, for other solvers (lane GPU5), in
/// place of one made for the same held coordinates and fixed pattern.
pub(super) fn remember(held: &[Held], pattern: &Arc<Pattern>) {
    if !sharing_wanted() {
        return;
    }
    let mut list = shared_list();
    list.retain(|(made_for, kept)| {
        !(made_for.as_slice() == held && kept.layout.fixed == pattern.layout.fixed)
    });
    list.push((held.to_vec(), Arc::clone(pattern)));
    if list.len() > SHARED_PATTERNS {
        list.remove(0);
    }
}

/// The GPU back end's work so far in this process: the host's layouts and
/// gathers, and the device's analyses, factorisations and solves (each
/// with its copies), as counts and seconds.
pub(in super::super) fn work() -> String {
    let read = |counter: &AtomicU64| counter.load(Ordering::Relaxed);
    let device = biomech_cuda::timings();
    let mixed = biomech_cuda::mixed_counts();
    format!(
        "layouts {} in {:.2} s (none lent {}, union kept {}, dropped {}; outside blocks {} own, \
         {} laid out; new to the lent pattern {} in {} rows; made with the matrix's candidates {}, with {} outside blocks; factor entries {}; another solver's served {}), gathers {} in {:.2} s ({} values outside the fixed pattern copied up, places of kept ones made {}); on the device: analyses {} in {:.2} s, \
         factorisations {} in {:.2} s (not positive definite {} in {:.2} s), solves {} in {:.2} s; single-precision solves refined {} \
         (steps {}, fallen back on double {}, of them not positive definite {}; products {:.2} s, \
         fallbacks' factors {:.2} s, listings {:.2} s)",
        read(&LAYOUTS),
        read(&LAYOUT_NANOS) as f64 * 1e-9,
        read(&UNLENT),
        read(&UNIONS_KEPT),
        read(&UNIONS_DROPPED),
        read(&OWN_EXTRA),
        read(&LAID_EXTRA),
        read(&NEW_BLOCKS),
        read(&NEW_ROWS),
        read(&COVERED),
        read(&COVER_EXTRA),
        read(&FACTOR_ENTRIES),
        read(&SHARED_HITS),
        read(&GATHERS),
        read(&GATHER_NANOS) as f64 * 1e-9,
        read(&OUTSIDE_VALUES),
        read(&KEPT_PLACES),
        device.analyses,
        device.analysis_nanos as f64 * 1e-9,
        device.factorisations,
        device.factorisation_nanos as f64 * 1e-9,
        device.failed_factorisations,
        device.failed_factorisation_nanos as f64 * 1e-9,
        device.solves,
        device.solve_nanos as f64 * 1e-9,
        mixed.refined,
        mixed.steps,
        mixed.fallbacks,
        mixed.indefinite,
        mixed.product_seconds,
        mixed.fallback_seconds,
        mixed.setup_seconds,
    )
}

/// Prints a failure of the GPU to standard error, the first few times.
pub(super) fn warn(message: &str) {
    static PRINTED: AtomicU64 = AtomicU64::new(0);
    if PRINTED.fetch_add(1, Ordering::Relaxed) < WARNINGS {
        eprintln!("CUDA back end: {message}; the CPU takes over");
    }
}

/// An order of elimination and the factor entries it gave where it was
/// chosen.
struct Order {
    permutation: Vec<usize>,
    entries: i64,
}

/// Where each entry of a covered matrix's lower triangle goes in the
/// pattern's values.
struct Layout {
    node_count: usize,
    /// The fixed pattern the layout was made for (its blocks themselves,
    /// not only their number: two systems of one search's bodies can have
    /// as many blocks in different places).
    fixed: super::super::sparse::Pattern,
    /// The lower triangle's pattern, in compressed columns.
    column_start: Vec<usize>,
    row_index: Vec<usize>,
    /// For each stored value, its source among the fixed pattern's blocks
    /// (`9 × slot + row + 3 × column` of the block, column major as
    /// `nalgebra` stores it), or [`NONE`].
    source: Vec<u32>,
    /// The blocks outside the fixed pattern, in increasing `(row, column)`
    /// (the order [`BlockMatrix::extra_entries`] reads a matrix's), and the
    /// place of each of their nine entries in the values ([`NONE`] where it
    /// is not stored).
    extra_keys: Vec<(usize, usize)>,
    extra_places: Vec<[u32; 9]>,
}

impl Layout {
    /// The layout of the fixed pattern of `matrix` with the blocks `extra`
    /// outside it (in increasing order, each once), for the free coordinates `index` (`count` of them).
    fn new(
        matrix: &BlockMatrix,
        index: &[[usize; 3]],
        count: usize,
        extra: &[(usize, usize)],
    ) -> Option<Self> {
        // Each lower entry: its column, its row, and where it comes from
        // (a fixed slot's entry, or `9 × k + entry` of extra block `k`,
        // marked by the top bit).
        const EXTRA_BIT: u64 = 1 << 63;
        let mut entries: Vec<(usize, usize, u64)> = Vec::new();
        let mut visit = |row: usize, column: usize, source: u64| {
            for a in 0..3 {
                for b in 0..3 {
                    let (i, j) = (index[row][a], index[column][b]);
                    if i != usize::MAX && j != usize::MAX && i >= j {
                        entries.push((j, i, source + (a + 3 * b) as u64));
                    }
                }
            }
        };
        for (slot, (row, column)) in matrix.pattern_entries().enumerate() {
            visit(row, column, 9 * slot as u64);
        }
        for (k, &(row, column)) in extra.iter().enumerate() {
            visit(row, column, EXTRA_BIT | (9 * k) as u64);
        }
        // The keys are distinct (checked below), so the order is the same
        // however it is sorted; on several threads with `parallel`.
        #[cfg(feature = "parallel")]
        {
            use rayon::prelude::*;
            entries.par_sort_unstable_by_key(|&(column, row, _)| (column, row));
        }
        #[cfg(not(feature = "parallel"))]
        entries.sort_unstable_by_key(|&(column, row, _)| (column, row));
        if entries
            .windows(2)
            .any(|pair| pair[0].0 == pair[1].0 && pair[0].1 == pair[1].1)
        {
            // Two blocks give the same entry: the pattern is not what the
            // direct solver assumes (each node pair once).
            return None;
        }
        let mut column_start = vec![0; count + 1];
        for &(column, _, _) in &entries {
            column_start[column + 1] += 1;
        }
        for column in 0..count {
            column_start[column + 1] += column_start[column];
        }
        let row_index: Vec<usize> = entries.iter().map(|&(_, row, _)| row).collect();
        let mut source = vec![NONE; entries.len()];
        let mut places: Vec<[u32; 9]> = vec![[NONE; 9]; extra.len()];
        for (place, &(_, _, from)) in entries.iter().enumerate() {
            let place = u32::try_from(place).ok().filter(|&p| p != NONE)?;
            if from & EXTRA_BIT == 0 {
                source[place as usize] = u32::try_from(from).ok()?;
            } else {
                let from = (from & !EXTRA_BIT) as usize;
                places[from / 9][from % 9] = place;
            }
        }
        Some(Self {
            node_count: matrix.node_count(),
            fixed: matrix.pattern(),
            column_start,
            row_index,
            source,
            extra_keys: extra.to_vec(),
            extra_places: places,
        })
    }

    /// The places of the nine entries of each block of `keys` (in
    /// increasing order) outside the fixed pattern, `None` for a block the
    /// layout lacks: a walk along the two ordered lists.
    fn places<'a>(
        &'a self,
        keys: impl Iterator<Item = (usize, usize)> + 'a,
    ) -> impl Iterator<Item = Option<&'a [u32; 9]>> + 'a {
        let mut next = 0;
        keys.map(move |key| {
            while self.extra_keys.get(next).is_some_and(|&known| known < key) {
                next += 1;
            }
            (self.extra_keys.get(next) == Some(&key))
                .then(|| self.extra_places.get(next))
                .flatten()
        })
    }

    /// The values of a matrix kept on the GPU that its blocks there do not
    /// give: the places and values of the blocks outside the fixed pattern
    /// the host holds (lane GPU3; those kept on the GPU, lane GPU5, are
    /// placed by [`Self::kept_places`]), each place once, in the order the
    /// host's gather puts them; `None` when it does not fit.
    fn outside_values(&self, matrix: &BlockMatrix) -> Option<(Vec<u32>, Vec<f64>)> {
        if self.node_count != matrix.node_count() || !self.fixed.matches(matrix) {
            return None;
        }
        let mut places = Vec::new();
        let mut values = Vec::new();
        let keys = matrix
            .host_extra_entries()
            .map(|(row, column, _)| (row, column));
        let blocks = matrix.host_extra_entries().map(|(_, _, block)| block);
        for (place, block) in self.places(keys).zip(blocks) {
            for (place, value) in place?.iter().zip(block.as_slice()) {
                if *place != NONE {
                    places.push(*place);
                    values.push(*value);
                }
            }
        }
        Some((places, values))
    }

    /// The places of the nine entries of each block at `keys` (in
    /// increasing order, outside the fixed pattern) in this layout's
    /// values, [`NONE`] for an entry it does not store, in the order of
    /// the blocks (lane GPU5); `None` when it lacks a block.
    fn kept_places(&self, keys: &[(usize, usize)]) -> Option<Vec<u32>> {
        let mut places = Vec::with_capacity(9 * keys.len());
        for place in self.places(keys.iter().copied()) {
            places.extend_from_slice(place?);
        }
        Some(places)
    }

    /// Whether `matrix` fits this layout: the same fixed pattern, and no
    /// block outside it that the layout lacks.
    fn covers(&self, matrix: &BlockMatrix) -> bool {
        self.node_count == matrix.node_count()
            && self.fixed.matches(matrix)
            && self
                .places(matrix.extra_keys())
                .all(|place| place.is_some())
    }

    /// The values of `matrix`'s lower triangle in this layout, zero where
    /// it has no entry; `None` when it does not fit.
    fn gather(&self, matrix: &BlockMatrix) -> Option<Vec<f64>> {
        if self.node_count != matrix.node_count() || !self.fixed.matches(matrix) {
            return None;
        }
        let blocks = matrix.pattern_blocks();
        let read = |from: &u32| -> f64 {
            if *from == NONE {
                return 0.0;
            }
            let from = *from as usize;
            blocks
                .get(from / 9)
                .and_then(|block| block.as_slice().get(from % 9))
                .copied()
                .unwrap_or(0.0)
        };
        #[cfg(feature = "parallel")]
        let mut values: Vec<f64> = {
            use rayon::prelude::*;
            self.source
                .par_iter()
                .with_min_len(1 << 14)
                .map(read)
                .collect()
        };
        #[cfg(not(feature = "parallel"))]
        let mut values: Vec<f64> = self.source.iter().map(read).collect();
        let blocks = matrix.extra_entries().map(|(_, _, block)| block);
        let keys = matrix.extra_keys();
        for (place, block) in self.places(keys).zip(blocks) {
            let places = place?;
            for (place, value) in places.iter().zip(block.as_slice()) {
                if let Some(slot) = values.get_mut(*place as usize) {
                    *slot = *value;
                }
            }
        }
        Some(values)
    }
}

/// One pattern analysed on the GPU.
pub(super) struct Pattern {
    layout: Layout,
    solver: biomech_cuda::SparseCholesky,
    order: Arc<Order>,
    /// The layout's sources on the device, for matrices kept there (lane
    /// GPU3): made the first time one is factorised; `None` when the GPU
    /// could not keep it.
    map: std::sync::OnceLock<Option<biomech_cuda::GatherMap>>,
    /// The places of the last set of blocks outside the fixed pattern kept
    /// on the GPU (lane GPU5), on the device, with their keys: a search's
    /// matrices share a set until the contact changes.
    kept_places: std::sync::Mutex<Option<KeptPlaces>>,
}

/// A set of blocks outside the fixed pattern and their places in a
/// pattern's values, on the device (lane GPU5).
type KeptPlaces = (Arc<Vec<(usize, usize)>>, Arc<biomech_cuda::OutsidePlaces>);

/// What a factorisation of a matrix kept on the GPU reads there (lanes
/// GPU3 and GPU5): the layout's map, the matrix's blocks, the places and
/// values of the blocks outside the fixed pattern the host holds, and
/// those kept on the GPU with their places.
struct OnDevice<'a> {
    map: &'a biomech_cuda::GatherMap,
    blocks: &'a biomech_cuda::DeviceBlocks,
    places: Vec<u32>,
    values: Vec<f64>,
    outside: Option<(
        &'a biomech_cuda::DeviceOutside,
        Arc<biomech_cuda::OutsidePlaces>,
    )>,
}

impl OnDevice<'_> {
    fn gather(&self) -> biomech_cuda::Gather<'_> {
        biomech_cuda::Gather {
            map: self.map,
            blocks: self.blocks,
            places: &self.places,
            values: &self.values,
            outside: self
                .outside
                .as_ref()
                .map(|(blocks, places)| (*blocks, &**places)),
        }
    }
}

/// What a factorisation found.
pub(super) enum Outcome {
    /// Factorised on the GPU.
    Factor(biomech_cuda::Factor),
    /// A pivot was not positive.
    NotPositiveDefinite,
    /// The GPU failed and the CPU factorised instead: its factor, or `None`
    /// when the matrix is not positive definite.
    Cpu(Option<Llt<usize, f64>>),
}

impl Pattern {
    /// Analyses `matrix`'s pattern on the GPU for the free coordinates
    /// `index` (`count` of them): with the blocks of `lent` (the search's
    /// last pattern) too, if that at most doubles them; in the order `given`
    /// if there is one, else in `lent`'s when it has the same unknowns and
    /// does not fill the factor much more, else in an order cuDSS chooses.
    /// `None`, with a warning, when the GPU cannot.
    pub(super) fn analyse(
        matrix: &BlockMatrix,
        index: &[[usize; 3]],
        count: usize,
        given: Option<Vec<usize>>,
        lent: Option<&Pattern>,
    ) -> Option<Self> {
        let device = match biomech_cuda::device() {
            Ok(device) => device,
            Err(error) => {
                warn(&error.to_string());
                return None;
            }
        };
        let mut extra = matrix.extra_blocks();
        OWN_EXTRA.fetch_add(extra.len() as u64, Ordering::Relaxed);
        // Lane GPU5: the places the matrix's system may come to fill (its
        // contact candidates) laid out too, so that the pattern serves the
        // step's later matrices.
        if let Some(cover) = matrix.cover() {
            extra = super::super::sparse::sorted_union(&extra, cover);
            COVERED.fetch_add(1, Ordering::Relaxed);
            COVER_EXTRA.fetch_add(extra.len() as u64, Ordering::Relaxed);
        }
        if let Some(lent) = lent.filter(|lent| {
            lent.layout.node_count == matrix.node_count() && lent.layout.fixed.matches(matrix)
        }) {
            let fresh: Vec<(usize, usize)> = extra
                .iter()
                .copied()
                .filter(|key| lent.layout.extra_keys.binary_search(key).is_err())
                .collect();
            NEW_BLOCKS.fetch_add(fresh.len() as u64, Ordering::Relaxed);
            let mut rows: Vec<usize> = fresh.iter().map(|&(row, _)| row).collect();
            rows.sort_unstable();
            rows.dedup();
            NEW_ROWS.fetch_add(rows.len() as u64, Ordering::Relaxed);
            let mut union = lent.layout.extra_keys.clone();
            union.extend_from_slice(&extra);
            union.sort_unstable();
            union.dedup();
            if union.len() <= KEEP_FACTOR * extra.len().max(1) {
                extra = union;
                UNIONS_KEPT.fetch_add(1, Ordering::Relaxed);
            } else {
                UNIONS_DROPPED.fetch_add(1, Ordering::Relaxed);
            }
        } else {
            UNLENT.fetch_add(1, Ordering::Relaxed);
        }
        LAID_EXTRA.fetch_add(extra.len() as u64, Ordering::Relaxed);
        let laying = Instant::now();
        let layout = Layout::new(matrix, index, count, &extra);
        LAYOUTS.fetch_add(1, Ordering::Relaxed);
        LAYOUT_NANOS.fetch_add(laying.elapsed().as_nanos() as u64, Ordering::Relaxed);
        let Some(layout) = layout else {
            warn("the stiffness's pattern could not be laid out");
            return None;
        };
        let pattern = biomech_cuda::LowerPattern {
            n: count,
            column_start: &layout.column_start,
            row_index: &layout.row_index,
        };
        let analysed = |order: Option<&[usize]>| {
            let precision = match super::super::backend::gpu_precision() {
                super::super::backend::GpuPrecision::Double => biomech_cuda::Precision::Double,
                super::super::backend::GpuPrecision::Mixed => biomech_cuda::Precision::Single,
            };
            let solver =
                biomech_cuda::SparseCholesky::analyse_in(device, pattern, order, precision)?;
            let entries = solver.factor_entries()?;
            Ok::<_, biomech_cuda::CudaError>((solver, entries))
        };
        let outcome =
            (|| -> Result<(biomech_cuda::SparseCholesky, Arc<Order>), biomech_cuda::CudaError> {
                if let Some(permutation) = given {
                    let (solver, entries) = analysed(Some(&permutation))?;
                    let order = Arc::new(Order {
                        permutation,
                        entries,
                    });
                    return Ok((solver, order));
                }
                if let Some(lent) = lent.filter(|lent| lent.order.permutation.len() == count) {
                    let (solver, entries) = analysed(Some(&lent.order.permutation))?;
                    if entries as f64 <= REORDER_GROWTH * lent.order.entries as f64 {
                        return Ok((solver, Arc::clone(&lent.order)));
                    }
                }
                let (solver, entries) = analysed(None)?;
                let permutation = solver.permutation();
                Ok((
                    solver,
                    Arc::new(Order {
                        permutation,
                        entries,
                    }),
                ))
            })();
        match outcome {
            Ok((solver, order)) => {
                // Lane GPU5: the factor's size, for the cost of covering
                // more blocks.
                if let Ok(entries) = solver.factor_entries() {
                    FACTOR_ENTRIES.fetch_add(entries.max(0) as u64, Ordering::Relaxed);
                }
                Some(Self {
                    layout,
                    solver,
                    order,
                    map: std::sync::OnceLock::new(),
                    kept_places: std::sync::Mutex::new(None),
                })
            }
            Err(error) => {
                warn(&error.to_string());
                None
            }
        }
    }

    /// Whether `matrix` can be factorised with this analysis.
    pub(super) fn covers(&self, matrix: &BlockMatrix) -> bool {
        self.layout.covers(matrix)
    }

    /// The layout's map on the device (made on first use), for a matrix
    /// kept there.
    fn gather_map(&self) -> Option<&biomech_cuda::GatherMap> {
        self.map
            .get_or_init(|| match self.solver.gather_map(&self.layout.source) {
                Ok(map) => Some(map),
                Err(error) => {
                    warn(&format!(
                        "a gather map could not be kept on the GPU ({error})"
                    ));
                    None
                }
            })
            .as_ref()
    }

    /// For a matrix whose blocks are kept on the GPU (lane GPU3): the map,
    /// its blocks there, the places and values of the blocks outside the
    /// fixed pattern the host holds, and those kept on the GPU (lane GPU5)
    /// with their places. `None` when it is not kept there, or when it does
    /// not fit (the host's gather then reads it, or reports it).
    fn on_device<'m>(&'m self, matrix: &'m BlockMatrix) -> Option<OnDevice<'m>> {
        let blocks = matrix.resident()?.device();
        let map = self.gather_map()?;
        let gathering = Instant::now();
        let (places, values) = self.layout.outside_values(matrix)?;
        let outside = match matrix.outside() {
            Some(outside) => Some((outside.device(), self.kept_places_of(outside.keys())?)),
            None => None,
        };
        OUTSIDE_VALUES.fetch_add(places.len() as u64, Ordering::Relaxed);
        GATHERS.fetch_add(1, Ordering::Relaxed);
        GATHER_NANOS.fetch_add(gathering.elapsed().as_nanos() as u64, Ordering::Relaxed);
        Some(OnDevice {
            map,
            blocks,
            places,
            values,
            outside,
        })
    }

    /// The places on the device of the blocks at `keys` kept on the GPU
    /// (lane GPU5): the last ones made when they are of the same blocks,
    /// else made and copied up. `None` (with a warning when the GPU
    /// failed) when the layout lacks a block or they cannot be kept.
    fn kept_places_of(
        &self,
        keys: &Arc<Vec<(usize, usize)>>,
    ) -> Option<Arc<biomech_cuda::OutsidePlaces>> {
        let mut kept = self
            .kept_places
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((known, places)) = kept.as_ref() {
            if Arc::ptr_eq(known, keys) || known == keys {
                return Some(Arc::clone(places));
            }
        }
        let places = self.layout.kept_places(keys)?;
        let made = match self.solver.outside_places(&places) {
            Ok(made) => Arc::new(made),
            Err(error) => {
                warn(&format!(
                    "the places of blocks outside the pattern could not be kept on the GPU \
                     ({error})"
                ));
                return None;
            }
        };
        KEPT_PLACES.fetch_add(1, Ordering::Relaxed);
        *kept = Some((Arc::clone(keys), Arc::clone(&made)));
        Some(made)
    }

    /// Factorises `matrix`, whose pattern this one covers, for the free
    /// coordinates `index` (`count` of them).
    pub(super) fn factorise(
        &self,
        matrix: &BlockMatrix,
        index: &[[usize; 3]],
        count: usize,
    ) -> Outcome {
        counters::count(Counter::Factorisations);
        let started = Instant::now();
        if let Some(on_device) = self.on_device(matrix) {
            let outcome = match self.solver.factorise_blocks(on_device.gather()) {
                Ok(Some(factor)) => Outcome::Factor(factor),
                Ok(None) => Outcome::NotPositiveDefinite,
                Err(error) => {
                    warn(&format!("a factorisation on the GPU failed ({error})"));
                    Outcome::Cpu(cpu_factor(matrix, index, count))
                }
            };
            counters::add(
                Counter::FactorisationNanos,
                started.elapsed().as_nanos() as u64,
            );
            return outcome;
        }
        let gathering = Instant::now();
        let gathered = self.layout.gather(matrix);
        GATHERS.fetch_add(1, Ordering::Relaxed);
        GATHER_NANOS.fetch_add(gathering.elapsed().as_nanos() as u64, Ordering::Relaxed);
        let outcome = match gathered {
            None => Err("the matrix has a block its analysis lacks".to_owned()),
            Some(values) => self
                .solver
                .factorise(&values)
                .map_err(|error| format!("a factorisation on the GPU failed ({error})")),
        };
        let outcome = match outcome {
            Ok(Some(factor)) => Outcome::Factor(factor),
            Ok(None) => Outcome::NotPositiveDefinite,
            Err(message) => {
                warn(&message);
                Outcome::Cpu(cpu_factor(matrix, index, count))
            }
        };
        counters::add(
            Counter::FactorisationNanos,
            started.elapsed().as_nanos() as u64,
        );
        outcome
    }
}

impl Pattern {
    /// `matrix`'s values (which the pattern must cover) kept on the GPU for
    /// factorisations with shifts of its diagonal: `size · weights[node]`
    /// (or `size` without weights) added to each free coordinate's diagonal
    /// entry, as `newton`'s `add_shift` adds it (lane GPU2). `None` (with a
    /// warning when the GPU failed) when it cannot be kept.
    pub(super) fn shift_base(
        &self,
        matrix: &BlockMatrix,
        index: &[[usize; 3]],
        weights: Option<&[f64]>,
    ) -> Option<biomech_cuda::ShiftBase> {
        let (positions, amounts) = self.shift_positions(index, weights)?;
        if let Some(on_device) = self.on_device(matrix) {
            return match self
                .solver
                .shift_base_blocks(on_device.gather(), &positions, &amounts)
            {
                Ok(base) => Some(base),
                Err(error) => {
                    warn(&format!("a matrix could not be kept on the GPU ({error})"));
                    None
                }
            };
        }
        let gathering = Instant::now();
        let values = self.layout.gather(matrix)?;
        GATHERS.fetch_add(1, Ordering::Relaxed);
        GATHER_NANOS.fetch_add(gathering.elapsed().as_nanos() as u64, Ordering::Relaxed);
        match self.solver.shift_base(&values, &positions, &amounts) {
            Ok(base) => Some(base),
            Err(error) => {
                warn(&format!("a matrix could not be kept on the GPU ({error})"));
                None
            }
        }
    }

    /// Each free coordinate's diagonal place in the layout and its weight
    /// (`weights[node]`, or 1), in the order of the nodes and axes.
    fn shift_positions(
        &self,
        index: &[[usize; 3]],
        weights: Option<&[f64]>,
    ) -> Option<(Vec<u32>, Vec<f64>)> {
        let mut positions = Vec::with_capacity(self.layout.column_start.len());
        let mut amounts = Vec::with_capacity(self.layout.column_start.len());
        for (node, coordinates) in index.iter().enumerate() {
            let weight = match weights {
                Some(list) => *list.get(node)?,
                None => 1.0,
            };
            for &coordinate in coordinates {
                if coordinate == usize::MAX {
                    continue;
                }
                // The diagonal is the first entry of its column.
                let place = *self.layout.column_start.get(coordinate)?;
                if self.layout.row_index.get(place) != Some(&coordinate) {
                    return None;
                }
                positions.push(u32::try_from(place).ok()?);
                amounts.push(weight);
            }
        }
        Some((positions, amounts))
    }

    /// The factor of the matrix `base` keeps with its shift of `size`,
    /// formed on the GPU; `None` (with a warning) when the GPU failed, and
    /// the caller must factorise the shifted matrix another way.
    pub(super) fn factorise_shifted(
        &self,
        base: &biomech_cuda::ShiftBase,
        size: f64,
    ) -> Option<Outcome> {
        counters::count(Counter::Factorisations);
        let started = Instant::now();
        let outcome = match self.solver.factorise_shifted(base, size) {
            Ok(Some(factor)) => Some(Outcome::Factor(factor)),
            Ok(None) => Some(Outcome::NotPositiveDefinite),
            Err(error) => {
                warn(&format!(
                    "a shifted factorisation on the GPU failed ({error})"
                ));
                None
            }
        };
        counters::add(
            Counter::FactorisationNanos,
            started.elapsed().as_nanos() as u64,
        );
        outcome
    }
}

/// The CPU's factor of `matrix` on the free coordinates `index`, analysed
/// afresh: what the GPU's failure falls back on. `None` when it is not
/// positive definite.
fn cpu_factor(matrix: &BlockMatrix, index: &[[usize; 3]], count: usize) -> Option<Llt<usize, f64>> {
    let mut triplets = Vec::new();
    for (row, column, block) in matrix.blocks() {
        for a in 0..3 {
            for b in 0..3 {
                let (i, j) = (index[row][a], index[column][b]);
                if i != usize::MAX && j != usize::MAX && i >= j {
                    triplets.push(Triplet::new(i, j, block[(a, b)]));
                }
            }
        }
    }
    let lower = SparseColMat::<usize, f64>::try_new_from_triplets(count, count, &triplets).ok()?;
    let symbolic = SymbolicLlt::try_new(lower.symbolic(), Side::Lower).ok()?;
    Llt::try_new_with_symbolic(symbolic, lower.as_ref(), Side::Lower).ok()
}

#[cfg(test)]
mod tests {
    use nalgebra::{Matrix3, Vector3};

    use super::super::DirectSolver;
    use super::*;

    /// A chain of nodes, stiff on its diagonal, with the couplings `extra`
    /// outside its pattern, one node partly held: the free coordinates,
    /// their number and the matrix.
    fn chain(extra: &[[usize; 2]]) -> (Vec<[usize; 3]>, usize, BlockMatrix) {
        let count = 30;
        let links: Vec<[usize; 2]> = (0..count - 1).map(|n| [n, n + 1]).collect();
        let mut matrix = BlockMatrix::for_elements(count, &links);
        for node in 0..count {
            matrix.add(node, node, &(Matrix3::identity() * 40.0));
        }
        for (k, [a, b]) in links.iter().chain(extra).enumerate() {
            let link = Matrix3::from_fn(|i, j| ((k * 7 + 3 * i + j) % 5) as f64 * 0.3 - 0.6);
            matrix.add(*a, *b, &link);
            matrix.add(*b, *a, &link.transpose());
        }
        let mut index = vec![[usize::MAX; 3]; count];
        let mut free = 0;
        for (node, place) in index.iter_mut().enumerate() {
            for (axis, slot) in place.iter_mut().enumerate() {
                if !(node == 4 && axis != 1) {
                    *slot = free;
                    free += 1;
                }
            }
        }
        (index, free, matrix)
    }

    /// Lane GPU2: a layout is of its fixed pattern itself, not only of its
    /// number of blocks. Two systems can have as many blocks in different
    /// places (a search's terms declare other couplings); a layout must not
    /// cover the other's matrices, nor lend it its blocks outside the
    /// pattern (which could then be inside the other's, and lay one entry
    /// out twice: seen once on each of two curls before the fix).
    #[test]
    fn a_layout_covers_only_its_own_fixed_pattern() {
        if let Err(error) = biomech_cuda::device() {
            eprintln!("skipped: {error}");
            return;
        }
        let count = 12;
        let links_a: Vec<[usize; 2]> = (0..count - 1).map(|n| [n, n + 1]).collect();
        // As many links, one of them elsewhere.
        let mut links_b = links_a.clone();
        links_b[5] = [2, 9];
        let make = |links: &[[usize; 2]], extra: &[[usize; 2]]| {
            let mut matrix = BlockMatrix::for_elements(count, links);
            for node in 0..count {
                matrix.add(node, node, &(Matrix3::identity() * 40.0));
            }
            for [a, b] in links.iter().chain(extra) {
                let link = Matrix3::identity() * -1.0;
                matrix.add(*a, *b, &link);
                matrix.add(*b, *a, &link);
            }
            matrix
        };
        // The first's blocks outside its pattern are in the second's.
        let first = make(&links_a, &[[2, 9]]);
        let second = make(&links_b, &[]);
        assert_eq!(first.pattern_block_count(), second.pattern_block_count());
        let index: Vec<[usize; 3]> = (0..count).map(|n| [3 * n, 3 * n + 1, 3 * n + 2]).collect();
        let Some(analysed) = Pattern::analyse(&first, &index, 3 * count, None, None) else {
            panic!("the first pattern is analysed");
        };
        assert!(analysed.covers(&first));
        assert!(!analysed.covers(&second));
        // Lent to the second, it gives it nothing that would lay one entry
        // out twice.
        let Some(lent) = Pattern::analyse(&second, &index, 3 * count, None, Some(&analysed)) else {
            panic!("the second pattern is analysed with the first lent");
        };
        assert!(lent.covers(&second) && !lent.covers(&first));
    }

    #[test]
    fn a_covering_pattern_solves_each_matrix_it_covers_as_the_cpu_does() {
        if let Err(error) = biomech_cuda::device() {
            eprintln!("skipped: {error}");
            return;
        }
        let (index, count, first) = chain(&[[2, 17], [5, 29]]);
        // As many couplings outside the pattern, so that keeping the
        // first's too at most doubles them ([`KEEP_FACTOR`]).
        let (_, _, second) = chain(&[[11, 23], [3, 19]]);
        let Some(analysed) = Pattern::analyse(&first, &index, count, None, None) else {
            panic!("the first pattern is analysed");
        };
        assert!(analysed.covers(&first));
        assert!(!analysed.covers(&second));
        // The second pattern keeps the first's blocks: it covers both.
        let Some(covering) = Pattern::analyse(&second, &index, count, None, Some(&analysed)) else {
            panic!("the covering pattern is analysed");
        };
        assert!(covering.covers(&first) && covering.covers(&second));
        let held: Vec<[bool; 3]> = index
            .iter()
            .map(|place| place.map(|coordinate| coordinate == usize::MAX))
            .collect();
        let rhs: Vec<Vector3<f64>> = (0..index.len())
            .map(|n| Vector3::new(n as f64, 1.0, -0.5 * n as f64))
            .collect();
        for matrix in [&first, &second] {
            let Outcome::Factor(factor) = covering.factorise(matrix, &index, count) else {
                panic!("positive definite, factorised on the GPU");
            };
            let mut free = vec![0.0; count];
            for (node, value) in rhs.iter().enumerate() {
                for axis in 0..3 {
                    if let Some(slot) = free.get_mut(index[node][axis]) {
                        *slot = value[axis];
                    }
                }
            }
            let Ok(gpu) = factor.solve(&free) else {
                panic!("the GPU solves");
            };
            let cpu = DirectSolver::analyse(matrix, &held).and_then(|s| s.solve(matrix, &rhs));
            let Some(cpu) = cpu else {
                panic!("the CPU solves");
            };
            for (node, value) in cpu.iter().enumerate() {
                for axis in 0..3 {
                    if let Some(&x) = gpu.get(index[node][axis]) {
                        assert!((x - value[axis]).abs() <= 1e-12 * value.norm().max(1.0));
                    }
                }
            }
        }
    }
}
