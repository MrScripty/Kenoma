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
    /// Held by every [`Factor`] made in this slot: the slot is free when
    /// only the slot holds it.
    kept: Arc<()>,
}

/// The state behind the mutex. The slots are declared before the handle so
/// that they are dropped first (their cuDSS data was made with it).
struct Inner {
    slots: Vec<Slot>,
    config: Config,
    handle: Handle,
    /// The pattern on the host, for each new slot's matrix.
    row_start: Vec<i32>,
    columns: Vec<i32>,
    /// The order of elimination every slot uses, once the first chose it.
    permutation: Option<Vec<i32>>,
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
        inner.slots.push(Slot {
            data,
            matrix,
            solution,
            rhs,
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
        self.device.context().bind_to_thread().map_err(driver)?;
        let started = Instant::now();
        let inner = lock(&self.inner);
        let stream = inner.handle.stream().clone();
        let base = ShiftBase {
            values: stream.clone_htod(values).map_err(driver)?,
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
        super::sent::<f64>(values.len() + weights.len());
        super::sent::<u32>(positions.len());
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
        match fill {
            Fill::Host(values) => {
                slot.matrix
                    .values_mut()
                    .upload(&stream, values)
                    .map_err(driver)?;
                super::sent::<f64>(values.len());
            }
            Fill::Shifted(base, size) => {
                let Some(values) = slot.matrix.values_mut().double_mut() else {
                    return Err(CudaError::InvalidPattern(
                        "a shifted factorisation needs double precision".into(),
                    ));
                };
                stream.memcpy_dtod(&base.values, values).map_err(driver)?;
                super::kernels::shift_diagonal(
                    super::kernels::kernels(self.device)?,
                    &stream,
                    &base.positions,
                    &base.weights,
                    base.count,
                    size,
                    values,
                )?;
            }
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
            return Ok(None);
        }
        Ok(Some(Factor {
            inner: Arc::clone(&self.inner),
            device: self.device,
            slot: index,
            n: self.n,
            _kept: Arc::clone(&slot.kept),
        }))
    }
}

/// Where a factorisation's values come from.
enum Fill<'a> {
    Host(&'a [f64]),
    Shifted(&'a ShiftBase, f64),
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
        let Inner {
            slots,
            config,
            handle,
            ..
        } = &mut *inner;
        let Some(slot) = slots.get_mut(self.slot) else {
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
        let mut solution = vec![0.0; self.n];
        slot.solution
            .values()
            .download(&stream, &mut solution)
            .map_err(driver)?;
        stream.synchronize().map_err(driver)?;
        SOLVES.fetch_add(1, Ordering::Relaxed);
        super::fetched::<f64>(self.n);
        add_time(&SOLVE_NANOS, started);
        Ok(solution)
    }
}
