//! Factors in single precision with their solves refined in double (lane
//! GPU3; [`crate::Precision::Single`]).
//!
//! The matrix is formed in double precision on the device, as for a factor
//! in double; a copy rounded to single precision is factorised, and each
//! solve is refined: `x ← x + F⁻¹ (b − K x)`, the residual `b − K x` formed
//! in double precision from the matrix in double (on the device, by the
//! pattern's symmetric product), the correction by the single factor `F`.
//! While `κ(K) · u₃₂ < 1` (`u₃₂ = 6 × 10⁻⁸`) each step gains digits, and the
//! refined solution reaches the accuracy a factor in double gives
//! (Higham, *Accuracy and Stability of Numerical Algorithms*, 2nd ed.,
//! chapter 12). A solve that does not settle within [`MAX_STEPS`] steps is
//! made instead with the same matrix factorised in double precision (the
//! pattern analysed again in the same order, once, when first needed), so
//! that no solve is less accurate than the double back end's.
//!
//! Whether the matrix is positive definite is decided by the factor in
//! single precision; with `κ · u₃₂` near one that answer can differ from
//! double precision's. The solve's fallback catches a factor that passed but
//! cannot be refined; [`counts`] reports how often each happened.
//!
//! **Unsafe code**: the kernel launches of the rounding and the product,
//! with their invariants at each launch.
#![allow(unsafe_code)]

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use cudarc::driver::{CudaSlice, CudaStream, PushKernelArg};

use super::cholesky::Inner;
use super::kernels::Kernels;
use super::resident::spread;
use super::Device;
use crate::CudaError;

fn driver(error: cudarc::driver::DriverError) -> CudaError {
    CudaError::Driver(error.to_string())
}

fn to_i32(what: &'static str, value: usize) -> Result<i32, CudaError> {
    i32::try_from(value).map_err(|_| CudaError::TooLarge { what, value })
}

/// Refinement steps a solve may take before it falls back on a factor in
/// double precision.
const MAX_STEPS: usize = 10;

/// A refined solution is taken when its last correction is at most this
/// fraction of it (largest components): about the accuracy of a solve with
/// a factor in double precision of these matrices (lane GPU1 measured
/// relative residuals of 10⁻¹³ there).
const SETTLED: f64 = 1e-12;

static REFINED: AtomicU64 = AtomicU64::new(0);
static STEPS: AtomicU64 = AtomicU64::new(0);
static FALLBACKS: AtomicU64 = AtomicU64::new(0);
static INDEFINITE: AtomicU64 = AtomicU64::new(0);
static PRODUCT_NANOS: AtomicU64 = AtomicU64::new(0);
static FALLBACK_NANOS: AtomicU64 = AtomicU64::new(0);
static SETUP_NANOS: AtomicU64 = AtomicU64::new(0);

/// Adds the time since `started` to `counter`.
fn add_since(counter: &AtomicU64, started: std::time::Instant) {
    counter.fetch_add(started.elapsed().as_nanos() as u64, Ordering::Relaxed);
}

/// What the refinement did so far in this process: solves refined, their
/// steps, solves that fell back on a factor in double precision, and those
/// whose matrix the factor in double then found not positive definite.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MixedCounts {
    pub refined: u64,
    pub steps: u64,
    pub fallbacks: u64,
    pub indefinite: u64,
    /// Seconds in the refinement's products, in the fallbacks (the
    /// factor in double made and solved with), and in making the
    /// products' listings.
    pub product_seconds: f64,
    pub fallback_seconds: f64,
    pub setup_seconds: f64,
}

/// [`MixedCounts`] so far.
pub fn counts() -> MixedCounts {
    MixedCounts {
        refined: REFINED.load(Ordering::Relaxed),
        steps: STEPS.load(Ordering::Relaxed),
        fallbacks: FALLBACKS.load(Ordering::Relaxed),
        indefinite: INDEFINITE.load(Ordering::Relaxed),
        product_seconds: PRODUCT_NANOS.load(Ordering::Relaxed) as f64 * 1e-9,
        fallback_seconds: FALLBACK_NANOS.load(Ordering::Relaxed) as f64 * 1e-9,
        setup_seconds: SETUP_NANOS.load(Ordering::Relaxed) as f64 * 1e-9,
    }
}

/// Rounds the first `entries` values of `double` into `single`, on
/// `stream`.
pub(super) fn round(
    kernels: &Kernels,
    stream: &Arc<CudaStream>,
    double: &CudaSlice<f64>,
    entries: usize,
    single: &mut CudaSlice<f32>,
) -> Result<(), CudaError> {
    if entries == 0 {
        return Ok(());
    }
    if double.len() < entries || single.len() < entries {
        return Err(CudaError::WrongLength {
            what: "rounded values",
            expected: entries,
            found: double.len().min(single.len()),
        });
    }
    let count = to_i32("entries", entries)?;
    let mut launch = stream.launch_builder(&kernels.round_single);
    launch.arg(&count).arg(double).arg(single);
    // SAFETY: one thread per value below `entries`; it reads `double[i]`
    // and writes `single[i]`, both at least `entries` long (checked above).
    unsafe { launch.launch(spread(entries)?) }.map_err(driver)?;
    Ok(())
}

/// A symmetric matrix's product from its lower triangle in compressed
/// columns: every row's entries of both triangles listed, in increasing
/// column, as places among the values.
pub(super) struct Product {
    start: CudaSlice<u32>,
    place: CudaSlice<u32>,
    column: CudaSlice<u32>,
    n: usize,
    entries: usize,
}

impl Product {
    /// The listing for the lower triangle whose column `j` holds rows
    /// `rows[column_start[j] .. column_start[j + 1]]` (as `SparseCholesky`
    /// keeps it: checked when it was analysed).
    pub(super) fn new(
        device: &'static Device,
        stream: &Arc<CudaStream>,
        column_start: &[i32],
        rows: &[i32],
    ) -> Result<Self, CudaError> {
        let n = column_start.len().saturating_sub(1);
        let entries = rows.len();
        let place_of = |value: i32| usize::try_from(value).ok();
        let mut counts = vec![0_usize; n + 1];
        for column in 0..n {
            let (Some(first), Some(last)) = (
                column_start.get(column).copied().and_then(place_of),
                column_start.get(column + 1).copied().and_then(place_of),
            ) else {
                return Err(CudaError::InvalidPattern("column starts".into()));
            };
            for place in first..last {
                let Some(row) = rows
                    .get(place)
                    .copied()
                    .and_then(place_of)
                    .filter(|&r| r < n)
                else {
                    return Err(CudaError::InvalidPattern("a row out of range".into()));
                };
                counts[row + 1] += 1;
                if row != column {
                    counts[column + 1] += 1;
                }
            }
        }
        for row in 0..n {
            counts[row + 1] += counts[row];
        }
        let total = counts[n];
        let mut next = counts.clone();
        let mut place = vec![0_u32; total];
        let mut column_of = vec![0_u32; total];
        let mut put = |row: usize, at: usize, other: usize| -> Result<(), CudaError> {
            let slot = next[row];
            next[row] += 1;
            place[slot] = u32::try_from(at).map_err(|_| CudaError::TooLarge {
                what: "entries",
                value: at,
            })?;
            column_of[slot] = u32::try_from(other).map_err(|_| CudaError::TooLarge {
                what: "unknowns",
                value: other,
            })?;
            Ok(())
        };
        for column in 0..n {
            let first = column_start[column] as usize;
            let last = column_start[column + 1] as usize;
            for at in first..last {
                let row = rows[at] as usize;
                put(row, at, column)?;
                if row != column {
                    put(column, at, row)?;
                }
            }
        }
        let start: Vec<u32> = counts
            .iter()
            .map(|&c| {
                u32::try_from(c).map_err(|_| CudaError::TooLarge {
                    what: "entries",
                    value: c,
                })
            })
            .collect::<Result<_, _>>()?;
        device.context().bind_to_thread().map_err(driver)?;
        let upload = |values: &[u32]| -> Result<CudaSlice<u32>, CudaError> {
            if values.is_empty() {
                stream.alloc_zeros::<u32>(1).map_err(driver)
            } else {
                stream.clone_htod(values).map_err(driver)
            }
        };
        let made = Self {
            start: upload(&start)?,
            place: upload(&place)?,
            column: upload(&column_of)?,
            n,
            entries,
        };
        super::sent::<u32>(start.len() + place.len() + column_of.len());
        Ok(made)
    }

    /// `K x`, `K` the symmetric matrix whose lower triangle's `values` (at
    /// least the pattern's entries long) are on the device.
    fn apply(
        &self,
        kernels: &Kernels,
        stream: &Arc<CudaStream>,
        values: &CudaSlice<f64>,
        x: &[f64],
    ) -> Result<Vec<f64>, CudaError> {
        if x.len() != self.n || values.len() < self.entries {
            return Err(CudaError::WrongLength {
                what: "product",
                expected: self.n,
                found: x.len(),
            });
        }
        if self.n == 0 {
            return Ok(Vec::new());
        }
        let on_device = stream.clone_htod(x).map_err(driver)?;
        super::sent::<f64>(x.len());
        let mut y = stream.alloc_zeros::<f64>(self.n).map_err(driver)?;
        let n = to_i32("unknowns", self.n)?;
        let mut launch = stream.launch_builder(&kernels.symmetric_product);
        launch
            .arg(&n)
            .arg(&self.start)
            .arg(&self.place)
            .arg(&self.column)
            .arg(values)
            .arg(&on_device)
            .arg(&mut y);
        // SAFETY: one thread per row below `n`; row i reads its starts
        // (`n + 1`, from 0 to the listing's length, not decreasing: made so
        // in `new`), its entries' places (each below the pattern's entries,
        // at most `values.len()`: checked above) and columns (each below
        // `n`, the length of `x`), and writes `y[i]` (`n` long).
        unsafe { launch.launch(spread(self.n)?) }.map_err(driver)?;
        let mut out = vec![0.0; self.n];
        stream.memcpy_dtoh(&y, &mut out).map_err(driver)?;
        stream.synchronize().map_err(driver)?;
        super::fetched::<f64>(out.len());
        Ok(out)
    }
}

fn largest(values: &[f64]) -> f64 {
    values.iter().fold(0.0_f64, |high, v| high.max(v.abs()))
}

/// Solves `K x = rhs` with slot `slot`'s factor in single precision, refined
/// in double; falls back on the matrix factorised in double precision when
/// the refinement does not settle.
pub(super) fn refined_solve(
    device: &'static Device,
    inner: &mut Inner,
    slot: usize,
    entries: usize,
    rhs: &[f64],
) -> Result<Vec<f64>, CudaError> {
    let kernels = super::kernels::kernels(device)?;
    REFINED.fetch_add(1, Ordering::Relaxed);
    let mut x = inner.solve_with(slot, rhs)?;
    let stream = inner.stream();
    let setting = std::time::Instant::now();
    inner.ensure_product(device)?;
    add_since(&SETUP_NANOS, setting);
    for _ in 0..MAX_STEPS {
        if !x.iter().all(|v| v.is_finite()) {
            break;
        }
        STEPS.fetch_add(1, Ordering::Relaxed);
        let Some((product, values)) = inner.product_and_values(slot) else {
            return Err(CudaError::Driver(
                "the refinement's matrix went missing".into(),
            ));
        };
        if values.len() < entries {
            return Err(CudaError::WrongLength {
                what: "values in double",
                expected: entries,
                found: values.len(),
            });
        }
        let producing = std::time::Instant::now();
        let y = product.apply(kernels, &stream, values, &x)?;
        add_since(&PRODUCT_NANOS, producing);
        let residual: Vec<f64> = rhs.iter().zip(&y).map(|(b, k)| b - k).collect();
        let correction = inner.solve_with(slot, &residual)?;
        for (value, change) in x.iter_mut().zip(&correction) {
            *value += change;
        }
        if largest(&correction) <= SETTLED * largest(&x) {
            return Ok(x);
        }
    }
    FALLBACKS.fetch_add(1, Ordering::Relaxed);
    let falling = std::time::Instant::now();
    let factor = inner.companion_factor(device, slot);
    add_since(&FALLBACK_NANOS, falling);
    match factor? {
        Some(factor) => factor.solve(rhs),
        None => {
            INDEFINITE.fetch_add(1, Ordering::Relaxed);
            Err(CudaError::InvalidPattern(
                "the matrix factorised in single precision is not positive definite in double"
                    .into(),
            ))
        }
    }
}
