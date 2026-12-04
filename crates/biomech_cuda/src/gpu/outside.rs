//! The blocks of a resident matrix outside its fixed pattern, kept on the
//! device (lane GPU5; `kernels/outside.cu`).
//!
//! The contact between bodies couples nodes the fixed pattern does not: on
//! the curl 86–96 thousand blocks an assembly (6–7 MB). Lane GPU4 formed
//! them on the device and copied them back to the host's map of extra
//! blocks; each factorisation then copied them up again for its gather.
//! Here they stay where they were formed ([`DeviceOutside`]): the host
//! keeps their places (row and column) only, a factorisation puts them in
//! its values through the places of a pattern ([`OutsidePlaces`], copied
//! up once per pattern and set of blocks), and a product with the matrix
//! adds them on the device ([`OutsidePlan`]). The host reads their values
//! only when something asks for them there ([`DeviceOutside::download`]).
//!
//! **Unsafe code.** The module's only unsafe operations are kernel
//! launches. Their invariants:
//!
//! - **Lengths.** Every index a kernel reads is checked on the host before
//!   the launch against what it indexes: an [`OutsidePlan`]'s rows,
//!   starts and columns when it is made (against the node count and the
//!   blocks), and again at each use against the blocks it is used with;
//!   an [`OutsidePlaces`]'s places when they are made (against the
//!   pattern's entries) and at each use against the blocks and the values
//!   written.
//! - **Streams.** A [`DeviceOutside`]'s values are written only when it is
//!   made, on its own stream, which is waited for before it is handed out
//!   ([`super::Bricks::contact_blocks_kept`]); afterwards they are only read,
//!   on any stream, while the value lives. Every reader waits for its
//!   reads on its own stream before it returns.
#![allow(unsafe_code)]

use std::sync::Arc;

use cudarc::driver::{CudaSlice, CudaStream, PushKernelArg};

use super::kernels::Kernels;
use super::resident::{spread, UNFILLED};
use crate::CudaError;

fn driver(error: cudarc::driver::DriverError) -> CudaError {
    CudaError::Driver(error.to_string())
}

fn to_i32(what: &'static str, value: usize) -> Result<i32, CudaError> {
    i32::try_from(value).map_err(|_| CudaError::TooLarge { what, value })
}

fn to_u32(what: &'static str, value: usize) -> Result<u32, CudaError> {
    u32::try_from(value).map_err(|_| CudaError::TooLarge { what, value })
}

/// Blocks outside a matrix's fixed pattern, on the device: `9 × count`
/// values, each block column major, in the order of their places (rows,
/// then columns, increasing), which the caller keeps. Cloning shares them;
/// they are never written again.
#[derive(Clone)]
pub struct DeviceOutside {
    values: Arc<CudaSlice<f64>>,
    count: usize,
    stream: Arc<CudaStream>,
}

impl std::fmt::Debug for DeviceOutside {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeviceOutside")
            .field("count", &self.count)
            .finish()
    }
}

impl DeviceOutside {
    /// `values` (at least `9 × count` long), finished on `stream` before
    /// this is called.
    pub(crate) fn new(
        values: CudaSlice<f64>,
        count: usize,
        stream: Arc<CudaStream>,
    ) -> Result<Self, CudaError> {
        if values.len() < 9 * count {
            return Err(CudaError::WrongLength {
                what: "blocks outside the pattern",
                expected: 9 * count,
                found: values.len(),
            });
        }
        Ok(Self {
            values: Arc::new(values),
            count,
            stream,
        })
    }

    /// Number of blocks.
    pub fn count(&self) -> usize {
        self.count
    }

    /// The `9 × count` values on the device (read only).
    pub(crate) fn values(&self) -> &CudaSlice<f64> {
        &self.values
    }

    /// Copies the blocks to the host: `9 × count` values, each block column
    /// major (as `nalgebra` stores a 3 × 3 matrix).
    pub fn download(&self, out: &mut [f64]) -> Result<(), CudaError> {
        let length = 9 * self.count;
        if out.len() != length {
            return Err(CudaError::WrongLength {
                what: "downloaded blocks outside the pattern",
                expected: length,
                found: out.len(),
            });
        }
        if length == 0 {
            return Ok(());
        }
        let stream = &self.stream;
        stream.context().bind_to_thread().map_err(driver)?;
        stream
            .memcpy_dtoh(&self.values.slice(0..length), out)
            .map_err(driver)?;
        stream.synchronize().map_err(driver)?;
        super::fetched::<f64>(length);
        Ok(())
    }
}

/// The places of a [`DeviceOutside`]'s blocks for products with the
/// matrix: the rows that have blocks, each row's blocks and their columns.
pub struct OutsidePlan {
    row: CudaSlice<u32>,
    start: CudaSlice<u32>,
    column: CudaSlice<u32>,
    rows: usize,
    blocks: usize,
    nodes: usize,
}

impl std::fmt::Debug for OutsidePlan {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("OutsidePlan")
            .field("rows", &self.rows)
            .field("blocks", &self.blocks)
            .finish()
    }
}

impl OutsidePlan {
    /// The plan of blocks at `keys` (row and column, strictly increasing,
    /// each below `nodes`), copied to the device.
    pub fn new(keys: &[(usize, usize)], nodes: usize) -> Result<Self, CudaError> {
        let invalid =
            |reason: &str| Err(CudaError::InvalidPattern(format!("outside plan: {reason}")));
        if keys
            .windows(2)
            .any(|pair| matches!(pair, &[a, b] if a >= b))
        {
            return invalid("the places do not increase");
        }
        if keys
            .iter()
            .any(|&(row, column)| row >= nodes || column >= nodes)
        {
            return invalid("a place is beyond the nodes");
        }
        let mut row = Vec::new();
        let mut start = Vec::new();
        let mut column = Vec::with_capacity(keys.len());
        for (k, &(r, c)) in keys.iter().enumerate() {
            if row.last() != Some(&to_u32("rows", r)?) {
                row.push(to_u32("rows", r)?);
                start.push(to_u32("blocks", k)?);
            }
            column.push(to_u32("columns", c)?);
        }
        start.push(to_u32("blocks", keys.len())?);
        let device = super::device()?;
        device.context().bind_to_thread().map_err(driver)?;
        let stream = device.context().default_stream();
        let upload = |values: &[u32]| -> Result<CudaSlice<u32>, CudaError> {
            if values.is_empty() {
                stream.alloc_zeros::<u32>(1).map_err(driver)
            } else {
                stream.clone_htod(values).map_err(driver)
            }
        };
        let plan = Self {
            row: upload(&row)?,
            start: upload(&start)?,
            column: upload(&column)?,
            rows: row.len(),
            blocks: keys.len(),
            nodes,
        };
        stream.synchronize().map_err(driver)?;
        super::sent::<u32>(row.len() + start.len() + column.len());
        Ok(plan)
    }

    /// Number of blocks the plan places.
    pub fn blocks(&self) -> usize {
        self.blocks
    }
}

/// `y += B x` on `stream` for the blocks `outside` placed by `plan`, after
/// the pattern's product in `y` (`3 × nodes` values); `x` the same length.
pub(super) fn add_product(
    kernels: &Kernels,
    stream: &Arc<CudaStream>,
    outside: &DeviceOutside,
    plan: &OutsidePlan,
    x: &CudaSlice<f64>,
    y: &mut CudaSlice<f64>,
) -> Result<(), CudaError> {
    if plan.blocks != outside.count {
        return Err(CudaError::WrongLength {
            what: "outside plan",
            expected: outside.count,
            found: plan.blocks,
        });
    }
    if x.len() < 3 * plan.nodes || y.len() < 3 * plan.nodes {
        return Err(CudaError::WrongLength {
            what: "outside product's vectors",
            expected: 3 * plan.nodes,
            found: x.len().min(y.len()),
        });
    }
    if plan.rows == 0 {
        return Ok(());
    }
    let rows = to_i32("rows with blocks outside the pattern", plan.rows)?;
    let mark = super::clock::start(&stream);
    let mut launch = stream.launch_builder(&kernels.outside_product);
    launch
        .arg(&rows)
        .arg(&plan.row)
        .arg(&plan.start)
        .arg(&plan.column)
        .arg(outside.values())
        .arg(x)
        .arg(y);
    // SAFETY: one thread per row and axis below `3 × rows`; row r reads its
    // node (below `nodes`: checked in `OutsidePlan::new`), its starts
    // (`rows + 1`, increasing from 0 to the blocks), its blocks' columns
    // (each below `nodes`) and values (`9 × count` long, the plan's blocks
    // being the outside's count: checked above), and `x` (at least `3 ×
    // nodes`); it reads and writes its own entry of `y` (at least `3 ×
    // nodes`): the rows are distinct, so no two threads touch one entry.
    // The outside's values are not written while it lives (module
    // invariants).
    unsafe { launch.launch(spread(3 * plan.rows)?) }.map_err(driver)?;
    super::clock::stop(&stream, "outside_product", mark);
    Ok(())
}

/// Where each value of a [`DeviceOutside`] goes in a factorisation's
/// values ([`super::SparseCholesky::outside_places`]): `9 × count` places,
/// [`UNFILLED`] for a value the factorisation does not store (the upper
/// triangle, a held coordinate). Copied to the device once.
pub struct OutsidePlaces {
    places: CudaSlice<u32>,
    count: usize,
    pub(crate) entries: usize,
}

impl std::fmt::Debug for OutsidePlaces {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("OutsidePlaces")
            .field("blocks", &self.count)
            .finish()
    }
}

impl OutsidePlaces {
    /// `places` (`9 ×` the blocks), each below `entries` or [`UNFILLED`],
    /// none named twice, copied up on `stream`.
    pub(crate) fn new(
        stream: &Arc<CudaStream>,
        places: &[u32],
        entries: usize,
    ) -> Result<Self, CudaError> {
        if !places.len().is_multiple_of(9) {
            return Err(CudaError::WrongLength {
                what: "outside places",
                expected: 9 * (places.len() / 9 + 1),
                found: places.len(),
            });
        }
        let mut seen = vec![false; entries];
        for &place in places {
            if place == UNFILLED {
                continue;
            }
            match seen.get_mut(place as usize) {
                Some(flag) if !*flag => *flag = true,
                _ => {
                    return Err(CudaError::InvalidPattern(
                        "an outside place is beyond the pattern or named twice".into(),
                    ))
                }
            }
        }
        let on_device = if places.is_empty() {
            stream.alloc_zeros::<u32>(1).map_err(driver)?
        } else {
            stream.clone_htod(places).map_err(driver)?
        };
        stream.synchronize().map_err(driver)?;
        super::sent::<u32>(places.len());
        Ok(Self {
            places: on_device,
            count: places.len() / 9,
            entries,
        })
    }

    /// Number of blocks placed.
    pub fn blocks(&self) -> usize {
        self.count
    }
}

/// Puts `outside`'s values at their `places` in `out` (a factorisation's
/// `places.entries` values) on `stream`.
pub(super) fn scatter(
    kernels: &Kernels,
    stream: &Arc<CudaStream>,
    outside: &DeviceOutside,
    places: &OutsidePlaces,
    out: &mut CudaSlice<f64>,
) -> Result<(), CudaError> {
    if places.count != outside.count {
        return Err(CudaError::WrongLength {
            what: "outside places",
            expected: outside.count,
            found: places.count,
        });
    }
    if out.len() < places.entries {
        return Err(CudaError::WrongLength {
            what: "values the outside blocks go to",
            expected: places.entries,
            found: out.len(),
        });
    }
    if outside.count == 0 {
        return Ok(());
    }
    let count = to_i32("outside values", 9 * outside.count)?;
    let mark = super::clock::start(&stream);
    let mut launch = stream.launch_builder(&kernels.scatter_outside);
    launch
        .arg(&count)
        .arg(&places.places)
        .arg(outside.values())
        .arg(out);
    // SAFETY: one thread per value below `9 × count`; it reads its place
    // (`places` holds `9 × count`: the counts are equal, checked above)
    // and its value (`9 × count` long), and unless the place is
    // `UNFILLED` writes `out` there: every other place is below the
    // pattern's entries (checked in `OutsidePlaces::new`; `out` at least
    // that long, checked above) and named once, so no two threads write
    // one entry. The outside's values are not written while it lives.
    unsafe { launch.launch(spread(9 * outside.count)?) }.map_err(driver)?;
    super::clock::stop(&stream, "scatter_outside", mark);
    Ok(())
}
