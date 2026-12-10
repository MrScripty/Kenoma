//! Sparse Cholesky factorisation on the GPU by cuDSS, in double precision.
//!
//! A [`SparseCholesky`] holds one pattern's analysis (the order of
//! elimination and where the factor's non-zeros fall), done once. Each
//! [`SparseCholesky::factorise`] then copies a matrix's values to the GPU and
//! factorises them there, and reports whether the matrix is positive
//! definite: cuDSS's Cholesky stops at the first pivot that is not positive
//! and says so (`CUDSS_DATA_INFO`), as `faer`'s does on the CPU. A [`Factor`]
//! solves with the factor it was made with for as long as it is kept.
//!
//! The tissue's search keeps the last factor that worked while it tries the
//! next one (for its predictor and its conjugate-gradient fallback), so a
//! failed factorisation must not overwrite a factor still kept. Each pattern
//! therefore has several slots, each a cuDSS factor with its own copy of the
//! analysis; a factorisation goes into a slot no kept [`Factor`] uses, and a
//! new slot is made only when every slot is in use (two in the search). Every
//! slot eliminates in the same order: the first slot's, given to the others.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use super::ffi::{self, Config, ConfigParam, Data, DataParam, Handle, Matrix, Values};
use super::resident::{Gather, GatherMap};
use super::Device;
use crate::{CudaError, LowerPattern, Precision};

/// Time spent in each phase on the GPU side, in nanoseconds, over the
/// process (relaxed atomic sums; see [`timings`]).
static ANALYSIS_NANOS: AtomicU64 = AtomicU64::new(0);
static FACTOR_NANOS: AtomicU64 = AtomicU64::new(0);
static SOLVE_NANOS: AtomicU64 = AtomicU64::new(0);
static ANALYSES: AtomicU64 = AtomicU64::new(0);
static FACTORISATIONS: AtomicU64 = AtomicU64::new(0);
static SOLVES: AtomicU64 = AtomicU64::new(0);
static BASES: AtomicU64 = AtomicU64::new(0);
static BASE_NANOS: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicU64 = AtomicU64::new(0);
static FAILED_NANOS: AtomicU64 = AtomicU64::new(0);

/// The work done by the GPU solver so far in this process: counts and the
/// wall time of each phase, including the copies to and from the device.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timings {
    pub analyses: u64,
    pub analysis_nanos: u64,
    pub factorisations: u64,
    pub factorisation_nanos: u64,
    pub solves: u64,
    pub solve_nanos: u64,
    /// Matrices kept on the device for shifted factorisations, and the
    /// time their copies took.
    pub shift_bases: u64,
    pub shift_base_nanos: u64,
    /// Factorisations that found a pivot not positive, and their time
    /// (lane GPU8; part of the counts and times above).
    pub failed_factorisations: u64,
    pub failed_factorisation_nanos: u64,
}

/// The GPU solver's work so far in this process.
pub fn timings() -> Timings {
    let read = |counter: &AtomicU64| counter.load(Ordering::Relaxed);
    Timings {
        analyses: read(&ANALYSES),
        analysis_nanos: read(&ANALYSIS_NANOS),
        factorisations: read(&FACTORISATIONS),
        factorisation_nanos: read(&FACTOR_NANOS),
        solves: read(&SOLVES),
        solve_nanos: read(&SOLVE_NANOS),
        shift_bases: read(&BASES),
        shift_base_nanos: read(&BASE_NANOS),
        failed_factorisations: read(&FAILED),
        failed_factorisation_nanos: read(&FAILED_NANOS),
    }
}

fn add_time(counter: &AtomicU64, started: Instant) {
    counter.fetch_add(started.elapsed().as_nanos() as u64, Ordering::Relaxed);
}

fn driver(error: cudarc::driver::DriverError) -> CudaError {
    CudaError::Driver(error.to_string())
}

/// One factor: cuDSS's data (its analysis and factor), the matrix it was
/// made from and the vectors of its solves.
struct Slot {
    data: Data,
    matrix: Matrix,
    solution: Matrix,
    rhs: Matrix,
    /// The matrix's values in double precision, for a factor in single
    /// precision: the refinement's residuals are formed from them (lane
    /// GPU3, [`super::mixed`]).
    double: Option<cudarc::driver::CudaSlice<f64>>,
    /// Held by every [`Factor`] made in this slot: the slot is free when
    /// only the slot holds it.
    kept: Arc<()>,
}

/// The state behind the mutex. The slots are declared before the handle so
/// that they are dropped first (their cuDSS data was made with it).
pub(super) struct Inner {
    slots: Vec<Slot>,
    config: Config,
    handle: Handle,
    /// The pattern on the host, for each new slot's matrix.
    row_start: Vec<i32>,
    columns: Vec<i32>,
    /// The order of elimination every slot uses, once the first chose it.
    permutation: Option<Vec<i32>>,
    /// For a factor in single precision: the pattern's symmetric product on
    /// the device, and the same pattern analysed in double precision for
    /// the solves single precision cannot refine (both made when first
    /// needed; lane GPU3).
    product: Option<super::mixed::Product>,
    companion: Option<SparseCholesky>,
}

/// A matrix pattern analysed for factorisation on the GPU.
pub struct SparseCholesky {
    device: &'static Device,
    n: usize,
    entries: usize,
    precision: Precision,
    inner: Arc<Mutex<Inner>>,
}

impl std::fmt::Debug for SparseCholesky {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SparseCholesky")
            .field("n", &self.n)
            .field("entries", &self.entries)
            .finish()
    }
}

fn lock(inner: &Mutex<Inner>) -> MutexGuard<'_, Inner> {
    // A panic while the lock was held leaves nothing half-written that a
    // later call relies on: each call sets every input it reads.
    inner
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn to_i32(what: &'static str, value: usize) -> Result<i32, CudaError> {
    i32::try_from(value).map_err(|_| CudaError::TooLarge { what, value })
}

impl SparseCholesky {
    /// Analyses `pattern` (checked first) for the GPU. With `permutation`
    /// (`permutation[k]` the unknown eliminated `k`-th, a permutation of
    /// `0..n`) the factor eliminates in that order; without, in the order
    /// cuDSS chooses (nested dissection).
    pub fn analyse(
        device: &'static Device,
        pattern: LowerPattern<'_>,
        permutation: Option<&[usize]>,
    ) -> Result<Self, CudaError> {
        Self::analyse_in(device, pattern, permutation, Precision::Double)
    }

    /// [`Self::analyse`], the factor computed in `precision`
    /// ([`Precision::Single`] only for measurements: the tissue's solver
    /// uses [`Precision::Double`]).
    pub fn analyse_in(
        device: &'static Device,
        pattern: LowerPattern<'_>,
        permutation: Option<&[usize]>,
        precision: Precision,
    ) -> Result<Self, CudaError> {
        pattern.check()?;
        let row_start = pattern
            .column_start
            .iter()
            .map(|&start| to_i32("entries", start))
            .collect::<Result<Vec<_>, _>>()?;
        let columns = pattern
            .row_index
            .iter()
            .map(|&row| to_i32("unknowns", row))
            .collect::<Result<Vec<_>, _>>()?;
        let permutation = match permutation {
            None => None,
            Some(order) => {
                if order.len() != pattern.n {
                    return Err(CudaError::WrongLength {
                        what: "permutation",
                        expected: pattern.n,
                        found: order.len(),
                    });
                }
                let mut seen = vec![false; pattern.n];
                for &unknown in order {
                    match seen.get_mut(unknown) {
                        Some(flag) if !*flag => *flag = true,
                        _ => {
                            return Err(CudaError::InvalidPattern(
                                "the order is not a permutation".into(),
                            ))
                        }
                    }
                }
                Some(
                    order
                        .iter()
                        .map(|&unknown| to_i32("unknowns", unknown))
                        .collect::<Result<Vec<_>, _>>()?,
                )
            }
        };
        let context = device.context();
        context.bind_to_thread().map_err(driver)?;
        let stream = context.new_stream().map_err(driver)?;
        let handle = Handle::new(device_cudss(device), stream)?;
        let mut config = Config::new(device_cudss(device))?;
        // The same factor bit for bit from run to run.
        config.set_i32(ConfigParam::DeterministicMode, 1)?;
        let solver = Self {
            device,
            n: pattern.n,
            entries: pattern.entries(),
            precision,
            inner: Arc::new(Mutex::new(Inner {
                slots: Vec::new(),
                config,
                handle,
                row_start,
                columns,
                permutation,
                product: None,
                companion: None,
            })),
        };
        // The first slot is made, and the pattern analysed, now.
        {
            let mut inner = lock(&solver.inner);
            solver.new_slot(&mut inner)?;
        }
        Ok(solver)
    }

    /// Number of unknowns.
    pub fn free(&self) -> usize {
        self.n
    }

    /// Makes a slot, analysed in the order every slot shares.
    fn new_slot(&self, inner: &mut Inner) -> Result<usize, CudaError> {
        let started = Instant::now();
        let cudss = device_cudss(self.device);
        let stream = inner.handle.stream().clone();
        let n = i64::from(to_i32("unknowns", self.n)?);
        let row_start = stream.clone_htod(&inner.row_start).map_err(driver)?;
        let columns = stream.clone_htod(&inner.columns).map_err(driver)?;
        super::sent::<i32>(inner.row_start.len() + inner.columns.len());
        let single = self.precision == Precision::Single;
        let zeros = |count: usize| Values::zeros(&stream, count, single).map_err(driver);
        let matrix =
            Matrix::upper_csr(cudss, &stream, n, row_start, columns, zeros(self.entries)?)?;
        let solution = Matrix::column(cudss, &stream, zeros(self.n)?)?;
        let rhs = Matrix::column(cudss, &stream, zeros(self.n)?)?;
        let data = Data::new(&inner.handle)?;
        if let Some(order) = &inner.permutation {
            inner.handle.data_set_permutation(&data, order)?;
        }
        inner.handle.execute(
            ffi::PHASE_ANALYSIS,
            &inner.config,
            &data,
            &matrix,
            &solution,
            &rhs,
        )?;
        if inner.permutation.is_none() {
            let mut order = vec![0_i32; self.n];
            inner
                .handle
                .data_get_i32s(&data, DataParam::PermReorderRow, &mut order)?;
            inner.permutation = Some(order);
        }
        stream.synchronize().map_err(driver)?;
        let double = if single {
            Some(
                stream
                    .alloc_zeros::<f64>(self.entries.max(1))
                    .map_err(driver)?,
            )
        } else {
            None
        };
        inner.slots.push(Slot {
            data,
            matrix,
            solution,
            rhs,
            double,
            kept: Arc::new(()),
        });
        ANALYSES.fetch_add(1, Ordering::Relaxed);
        add_time(&ANALYSIS_NANOS, started);
        Ok(inner.slots.len() - 1)
    }

    /// The order of elimination: `permutation[k]` is the unknown eliminated
    /// `k`-th (the one given to [`Self::analyse`], or cuDSS's choice).
    pub fn permutation(&self) -> Vec<usize> {
        let inner = lock(&self.inner);
        inner
            .permutation
            .as_ref()
            .map(|order| {
                order
                    .iter()
                    .map(|&unknown| usize::try_from(unknown).unwrap_or(usize::MAX))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Number of entries the factor has, as cuDSS reports it.
    pub fn factor_entries(&self) -> Result<i64, CudaError> {
        let inner = lock(&self.inner);
        let Some(slot) = inner.slots.first() else {
            return Ok(0);
        };
        inner.handle.data_get_i64(&slot.data, DataParam::LuNnz)
    }

    /// Factorises the matrix with this pattern and the lower triangle's
    /// `values` (in the pattern's order). `None` when it is not positive
    /// definite: a pivot was not positive.
    pub fn factorise(&self, values: &[f64]) -> Result<Option<Factor>, CudaError> {
        if values.len() != self.entries {
            return Err(CudaError::WrongLength {
                what: "values",
                expected: self.entries,
                found: values.len(),
            });
        }
        self.factorise_from(Fill::Host(values))
    }

    /// Keeps on the device the lower triangle's `values` (in the pattern's
    /// order) of a matrix to be factorised with shifts of its diagonal
    /// ([`Self::factorise_shifted`]): `size · weights[k]` added at
    /// `positions[k]` (each a diagonal entry, each named once).
    pub fn shift_base(
        &self,
        values: &[f64],
        positions: &[u32],
        weights: &[f64],
    ) -> Result<ShiftBase, CudaError> {
        if values.len() != self.entries {
            return Err(CudaError::WrongLength {
                what: "values",
                expected: self.entries,
                found: values.len(),
            });
        }
        self.check_shift(positions, weights)?;
        self.device.context().bind_to_thread().map_err(driver)?;
        let started = Instant::now();
        let inner = lock(&self.inner);
        let stream = inner.handle.stream().clone();
        let gathered = stream.clone_htod(values).map_err(driver)?;
        super::sent::<f64>(values.len());
        let base = self.base_from(&stream, gathered, positions, weights)?;
        add_time(&BASE_NANOS, started);
        BASES.fetch_add(1, Ordering::Relaxed);
        Ok(base)
    }

    /// Factorises the matrix `base` keeps with its shift of `size`, formed
    /// on the device (no copy from the host). `None` when it is not
    /// positive definite.
    pub fn factorise_shifted(
        &self,
        base: &ShiftBase,
        size: f64,
    ) -> Result<Option<Factor>, CudaError> {
        if base.entries != self.entries {
            return Err(CudaError::WrongLength {
                what: "shift base",
                expected: self.entries,
                found: base.entries,
            });
        }
        self.factorise_from(Fill::Shifted(base, size))
    }

    /// The map from a resident matrix's block values to this pattern's
    /// values ([`GatherMap`]): `source[k]` is the place among the blocks'
    /// values (`9 · block + entry`) of the pattern's value `k`, or
    /// [`super::resident::UNFILLED`] for a value filled otherwise (zero, or
    /// a value given at each factorisation). Copied to the device once.
    pub fn gather_map(&self, source: &[u32]) -> Result<GatherMap, CudaError> {
        if source.len() != self.entries {
            return Err(CudaError::WrongLength {
                what: "gather sources",
                expected: self.entries,
                found: source.len(),
            });
        }
        let reach = source
            .iter()
            .filter(|&&from| from != super::resident::UNFILLED)
            .map(|&from| from as usize + 1)
            .max()
            .unwrap_or(0);
        self.device.context().bind_to_thread().map_err(driver)?;
        let inner = lock(&self.inner);
        let stream = inner.handle.stream().clone();
        let source = if source.is_empty() {
            stream.alloc_zeros::<u32>(1).map_err(driver)?
        } else {
            stream.clone_htod(source).map_err(driver)?
        };
        stream.synchronize().map_err(driver)?;
        super::sent::<u32>(self.entries);
        Ok(GatherMap {
            source,
            entries: self.entries,
            reach,
        })
    }

    /// [`Self::factorise`] of a matrix kept on the device (lane GPU3): its
    /// values gathered there from its blocks through the map, then the
    /// host's values of its blocks outside the fixed pattern put at their
    /// places, then those kept on the device at theirs (lane GPU5). No copy
    /// of the whole matrix.
    pub fn factorise_blocks(&self, gather: Gather<'_>) -> Result<Option<Factor>, CudaError> {
        if gather.map.entries != self.entries {
            return Err(CudaError::WrongLength {
                what: "gather map",
                expected: self.entries,
                found: gather.map.entries,
            });
        }
        self.factorise_from(Fill::Blocks(gather))
    }

    /// The places in this pattern's values of the `9 ×` blocks' values of
    /// a [`super::DeviceOutside`] (each below the entries or
    /// [`super::resident::UNFILLED`], none named twice), copied to the
    /// device once for every factorisation of matrices with those blocks
    /// (lane GPU5).
    pub fn outside_places(&self, places: &[u32]) -> Result<super::OutsidePlaces, CudaError> {
        self.device.context().bind_to_thread().map_err(driver)?;
        let inner = lock(&self.inner);
        let stream = inner.handle.stream().clone();
        super::OutsidePlaces::new(&stream, places, self.entries)
    }

    /// [`Self::shift_base`] of a matrix kept on the device, gathered as
    /// [`Self::factorise_blocks`] gathers it.
    pub fn shift_base_blocks(
        &self,
        gather: Gather<'_>,
        positions: &[u32],
        weights: &[f64],
    ) -> Result<ShiftBase, CudaError> {
        if gather.map.entries != self.entries {
            return Err(CudaError::WrongLength {
                what: "gather map",
                expected: self.entries,
                found: gather.map.entries,
            });
        }
        self.check_shift(positions, weights)?;
        self.device.context().bind_to_thread().map_err(driver)?;
        let started = Instant::now();
        let inner = lock(&self.inner);
        let stream = inner.handle.stream().clone();
        let mut gathered = stream
            .alloc_zeros::<f64>(self.entries.max(1))
            .map_err(driver)?;
        super::resident::gather(
            super::kernels::kernels(self.device)?,
            &stream,
            gather,
            &mut gathered,
        )?;
        let base = self.base_from(&stream, gathered, positions, weights)?;
        // The gather has read the blocks before this returns (module
        // invariants of `resident`).
        stream.synchronize().map_err(driver)?;
        add_time(&BASE_NANOS, started);
        BASES.fetch_add(1, Ordering::Relaxed);
        Ok(base)
    }

    /// Checks a shift's positions (each below the entries, named once) and
    /// weights (one a position).
    fn check_shift(&self, positions: &[u32], weights: &[f64]) -> Result<(), CudaError> {
        if weights.len() != positions.len() {
            return Err(CudaError::WrongLength {
                what: "shift weights",
                expected: positions.len(),
                found: weights.len(),
            });
        }
        let mut seen = vec![false; self.entries];
        for &position in positions {
            match seen.get_mut(position as usize) {
                Some(flag) if !*flag => *flag = true,
                _ => {
                    return Err(CudaError::InvalidPattern(
                        "a shift's position is out of range or named twice".into(),
                    ))
                }
            }
        }
        Ok(())
    }

    /// A [`ShiftBase`] of the values `gathered` (on the device), with the
    /// shift's positions and weights copied up.
    fn base_from(
        &self,
        stream: &Arc<cudarc::driver::CudaStream>,
        gathered: cudarc::driver::CudaSlice<f64>,
        positions: &[u32],
        weights: &[f64],
    ) -> Result<ShiftBase, CudaError> {
        let base = ShiftBase {
            values: gathered,
            positions: if positions.is_empty() {
                stream.alloc_zeros::<u32>(1).map_err(driver)?
            } else {
                stream.clone_htod(positions).map_err(driver)?
            },
            weights: if weights.is_empty() {
                stream.alloc_zeros::<f64>(1).map_err(driver)?
            } else {
                stream.clone_htod(weights).map_err(driver)?
            },
            count: positions.len(),
            entries: self.entries,
        };
        super::sent::<f64>(weights.len());
        super::sent::<u32>(positions.len());
        Ok(base)
    }

    fn factorise_from(&self, fill: Fill<'_>) -> Result<Option<Factor>, CudaError> {
        self.device.context().bind_to_thread().map_err(driver)?;
        let mut inner = lock(&self.inner);
        let free = inner
            .slots
            .iter()
            .position(|slot| Arc::strong_count(&slot.kept) == 1);
        let index = match free {
            Some(index) => index,
            None => self.new_slot(&mut inner)?,
        };
        let started = Instant::now();
        let Inner {
            slots,
            config,
            handle,
            ..
        } = &mut *inner;
        let Some(slot) = slots.get_mut(index) else {
            return Err(CudaError::Driver("a slot went missing".into()));
        };
        let stream = handle.stream().clone();
        // The values in double precision: the factor's own, or (single
        // precision) the slot's copy, rounded into the factor's below.
        let target = match slot.double.as_mut() {
            Some(double) => double,
            None => match slot.matrix.values_mut().double_mut() {
                Some(values) => values,
                None => {
                    return Err(CudaError::InvalidPattern(
                        "a factor in single precision has no values in double".into(),
                    ))
                }
            },
        };
        match fill {
            Fill::Host(values) => {
                stream.memcpy_htod(values, target).map_err(driver)?;
                super::sent::<f64>(values.len());
            }
            Fill::Blocks(gather) => {
                super::resident::gather(
                    super::kernels::kernels(self.device)?,
                    &stream,
                    gather,
                    target,
                )?;
            }
            Fill::Shifted(base, size) => {
                stream.memcpy_dtod(&base.values, target).map_err(driver)?;
                super::kernels::shift_diagonal(
                    super::kernels::kernels(self.device)?,
                    &stream,
                    &base.positions,
                    &base.weights,
                    base.count,
                    size,
                    target,
                )?;
            }
            Fill::Device(values) => {
                stream
                    .memcpy_dtod(
                        &values.slice(0..self.entries),
                        &mut target.slice_mut(0..self.entries),
                    )
                    .map_err(driver)?;
            }
        }
        if let Some(double) = slot.double.as_ref() {
            let Some(single) = slot.matrix.values_mut().single_mut() else {
                return Err(CudaError::InvalidPattern(
                    "a factor in double precision has a copy in double".into(),
                ));
            };
            super::mixed::round(
                super::kernels::kernels(self.device)?,
                &stream,
                double,
                self.entries,
                single,
            )?;
        }
        // The indicator stays set after a failure until reset.
        handle.reset_info(&slot.data)?;
        handle.execute(
            ffi::PHASE_FACTORIZATION,
            config,
            &slot.data,
            &slot.matrix,
            &slot.solution,
            &slot.rhs,
        )?;
        // Reading the indicator waits for the factorisation. It is the
        // order of the first leading minor found not positive definite.
        let info = handle.data_get_i32(&slot.data, DataParam::Info)?;
        FACTORISATIONS.fetch_add(1, Ordering::Relaxed);
        add_time(&FACTOR_NANOS, started);
        if info != 0 {
            FAILED.fetch_add(1, Ordering::Relaxed);
            add_time(&FAILED_NANOS, started);
            return Ok(None);
        }
        Ok(Some(Factor {
            inner: Arc::clone(&self.inner),
            device: self.device,
            slot: index,
            n: self.n,
            entries: self.entries,
            single: self.precision == Precision::Single,
            _kept: Arc::clone(&slot.kept),
        }))
    }

    /// The precision of the factor.
    pub fn precision(&self) -> Precision {
        self.precision
    }
}

/// Where a factorisation's values come from.
enum Fill<'a> {
    Host(&'a [f64]),
    Shifted(&'a ShiftBase, f64),
    /// Gathered on the device from a resident matrix, with the values
    /// outside its fixed pattern from the host or kept on the device.
    Blocks(Gather<'a>),
    /// Copied from values on the device (another slot's, lane GPU3), at
    /// least the pattern's entries long, written before this is called.
    Device(&'a cudarc::driver::CudaSlice<f64>),
}

/// A matrix's values kept on the device for factorisations with shifts of
/// its diagonal ([`SparseCholesky::shift_base`]).
pub struct ShiftBase {
    values: cudarc::driver::CudaSlice<f64>,
    positions: cudarc::driver::CudaSlice<u32>,
    weights: cudarc::driver::CudaSlice<f64>,
    count: usize,
    entries: usize,
}

impl std::fmt::Debug for ShiftBase {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ShiftBase")
            .field("entries", &self.entries)
            .field("shifted", &self.count)
            .finish()
    }
}

fn device_cudss(device: &'static Device) -> &'static ffi::Cudss {
    device.cudss()
}

/// A factor on the GPU, kept in its slot for as long as this lives.
pub struct Factor {
    inner: Arc<Mutex<Inner>>,
    device: &'static Device,
    slot: usize,
    n: usize,
    entries: usize,
    /// A factor in single precision, its solves refined in double.
    single: bool,
    _kept: Arc<()>,
}

impl std::fmt::Debug for Factor {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Factor")
            .field("slot", &self.slot)
            .field("n", &self.n)
            .finish()
    }
}

impl Factor {
    /// Solves `K x = rhs` with this factor.
    pub fn solve(&self, rhs: &[f64]) -> Result<Vec<f64>, CudaError> {
        if rhs.len() != self.n {
            return Err(CudaError::WrongLength {
                what: "right-hand side",
                expected: self.n,
                found: rhs.len(),
            });
        }
        self.device.context().bind_to_thread().map_err(driver)?;
        let started = Instant::now();
        let mut inner = lock(&self.inner);
        let solution = if self.single {
            super::mixed::refined_solve(self.device, &mut inner, self.slot, self.entries, rhs)?
        } else {
            solve_in_slot(&mut inner, self.slot, rhs)?
        };
        SOLVES.fetch_add(1, Ordering::Relaxed);
        add_time(&SOLVE_NANOS, started);
        Ok(solution)
    }
}

/// One solve with the factor in slot `slot` (rounded to the factor's
/// precision on the way in, and back to double on the way out).
fn solve_in_slot(inner: &mut Inner, slot: usize, rhs: &[f64]) -> Result<Vec<f64>, CudaError> {
    let Inner {
        slots,
        config,
        handle,
        ..
    } = inner;
    let Some(slot) = slots.get_mut(slot) else {
        return Err(CudaError::Driver("a slot went missing".into()));
    };
    let stream = handle.stream().clone();
    slot.rhs.values_mut().upload(&stream, rhs).map_err(driver)?;
    super::sent::<f64>(rhs.len());
    handle.execute(
        ffi::PHASE_SOLVE,
        config,
        &slot.data,
        &slot.matrix,
        &slot.solution,
        &slot.rhs,
    )?;
    let mut solution = vec![0.0; rhs.len()];
    slot.solution
        .values()
        .download(&stream, &mut solution)
        .map_err(driver)?;
    stream.synchronize().map_err(driver)?;
    super::fetched::<f64>(rhs.len());
    Ok(solution)
}

impl Inner {
    /// Makes the pattern's symmetric product on the device, once.
    pub(super) fn ensure_product(&mut self, device: &'static Device) -> Result<(), CudaError> {
        if self.product.is_none() {
            let stream = self.handle.stream().clone();
            let made = super::mixed::Product::new(device, &stream, &self.row_start, &self.columns)?;
            self.product = Some(made);
        }
        Ok(())
    }

    /// The pattern's symmetric product (once made) and slot `slot`'s values
    /// in double precision.
    pub(super) fn product_and_values(
        &self,
        slot: usize,
    ) -> Option<(&super::mixed::Product, &cudarc::driver::CudaSlice<f64>)> {
        Some((self.product.as_ref()?, self.double_values(slot)?))
    }

    /// The pattern analysed in double precision in the same order, made on
    /// first use, and slot `slot`'s values in double, for a solve the
    /// refinement could not finish.
    pub(super) fn companion_factor(
        &mut self,
        device: &'static Device,
        slot: usize,
    ) -> Result<Option<Factor>, CudaError> {
        if self.companion.is_none() {
            let n = self.row_start.len().saturating_sub(1);
            let column_start: Vec<usize> = self.row_start.iter().map(|&v| v as usize).collect();
            let row_index: Vec<usize> = self.columns.iter().map(|&v| v as usize).collect();
            let order: Option<Vec<usize>> = self
                .permutation
                .as_ref()
                .map(|order| order.iter().map(|&v| v as usize).collect());
            let pattern = LowerPattern {
                n,
                column_start: &column_start,
                row_index: &row_index,
            };
            self.companion = Some(SparseCholesky::analyse_in(
                device,
                pattern,
                order.as_deref(),
                Precision::Double,
            )?);
        }
        let (Some(companion), Some(values)) = (
            self.companion.as_ref(),
            self.slots.get(slot).and_then(|slot| slot.double.as_ref()),
        ) else {
            return Err(CudaError::Driver(
                "no values in double to fall back on".into(),
            ));
        };
        // The single slot's work on its values is finished (its
        // factorisation was waited for) before the companion's stream reads
        // them.
        self.handle.stream().synchronize().map_err(driver)?;
        companion.factorise_from(Fill::Device(values))
    }

    /// Slot `slot`'s values in double precision, if it keeps them.
    pub(super) fn double_values(&self, slot: usize) -> Option<&cudarc::driver::CudaSlice<f64>> {
        self.slots.get(slot).and_then(|slot| slot.double.as_ref())
    }

    /// The stream of the pattern's work.
    pub(super) fn stream(&self) -> Arc<cudarc::driver::CudaStream> {
        self.handle.stream().clone()
    }

    /// One solve with slot `slot`'s factor.
    pub(super) fn solve_with(&mut self, slot: usize, rhs: &[f64]) -> Result<Vec<f64>, CudaError> {
        solve_in_slot(self, slot, rhs)
    }
}
