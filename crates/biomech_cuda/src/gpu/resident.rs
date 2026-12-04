//! A tissue system's reduced matrix kept on the device between its
//! assembly and its factorisations (lane GPU3), and the kernels that use
//! it there (`kernels/resident.cu`).
//!
//! Lane GPU2 copied the reduced matrix (12.6 MB on the curl) back to the
//! host after every assembly, and the factorisation gathered its lower
//! triangle there and copied it to the device again (about 9 MB, twice
//! when the exact stiffness was tried and then shifted). Here the
//! assembly leaves the matrix on the device ([`DeviceBlocks`]); a
//! factorisation gathers the lower triangle there, from the blocks through
//! a map made once per pattern ([`GatherMap`]), with only the blocks
//! outside the fixed pattern (contact between bodies, kept on the host)
//! copied up. The host reads the matrix only when something asks for its
//! values there ([`DeviceBlocks::download`]).
//!
//! **Unsafe code.** The module's only unsafe operations are kernel
//! launches. Their invariants:
//!
//! - **Lengths.** Every index a kernel reads is checked on the host before
//!   the launch against the length of what it indexes
//!   ([`GatherMap`]'s sources against the blocks'
//!   length at each use, the places of the scattered values against the
//!   pattern's entries).
//! - **Streams.** A [`BlockBuffer`] is written only on its own stream, by
//!   the assembly that made it, which waits for its kernels before it is
//!   handed out; afterwards it is only read, on any stream, while a
//!   [`DeviceBlocks`] holds it. The pool reuses a buffer only when no
//!   [`DeviceBlocks`] holds it, and every reader waits for its reads on
//!   its own stream before it returns (`cholesky.rs`), so no write starts
//!   while a read is pending.
#![allow(unsafe_code)]

use std::sync::Arc;

use cudarc::driver::{CudaSlice, CudaStream, LaunchConfig, PushKernelArg};

use super::kernels::Kernels;
use crate::CudaError;

fn driver(error: cudarc::driver::DriverError) -> CudaError {
    CudaError::Driver(error.to_string())
}

fn to_i32(what: &'static str, value: usize) -> Result<i32, CudaError> {
    i32::try_from(value).map_err(|_| CudaError::TooLarge { what, value })
}

/// Threads per block of the kernels that take one thread per value.
const THREADS: u32 = 256;

pub(super) fn spread(count: usize) -> Result<LaunchConfig, CudaError> {
    let count = u32::try_from(count).map_err(|_| CudaError::TooLarge {
        what: "threads",
        value: count,
    })?;
    Ok(LaunchConfig {
        grid_dim: (count.div_ceil(THREADS).max(1), 1, 1),
        block_dim: (THREADS, 1, 1),
        shared_mem_bytes: 0,
    })
}

/// A value a gather fills with zero ([`GatherMap`]).
pub const UNFILLED: u32 = u32::MAX;

/// The device memory of a resident matrix: `9 × blocks` values (each
/// block column major), and the stream it was written on.
pub(crate) struct BlockBuffer {
    pub(crate) values: CudaSlice<f64>,
    pub(crate) blocks: usize,
    pub(crate) stream: Arc<CudaStream>,
}

/// A block matrix's blocks kept on the device, as an assembly left them
/// ([`super::Bricks::assemble_resident`]). Cloning shares them; they are
/// never written again while any clone lives.
#[derive(Clone)]
pub struct DeviceBlocks {
    buffer: Arc<BlockBuffer>,
}

impl std::fmt::Debug for DeviceBlocks {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeviceBlocks")
            .field("blocks", &self.buffer.blocks)
            .finish()
    }
}

impl DeviceBlocks {
    pub(crate) fn new(buffer: Arc<BlockBuffer>) -> Self {
        Self { buffer }
    }

    /// Number of blocks.
    pub fn blocks(&self) -> usize {
        self.buffer.blocks
    }

    /// The `9 × blocks` values on the device (read only).
    pub(crate) fn values(&self) -> &CudaSlice<f64> {
        &self.buffer.values
    }

    /// Copies the blocks to the host: `9 × blocks` values, each block
    /// column major (as `nalgebra` stores a 3 × 3 matrix).
    pub fn download(&self, out: &mut [f64]) -> Result<(), CudaError> {
        let length = 9 * self.buffer.blocks;
        if out.len() != length {
            return Err(CudaError::WrongLength {
                what: "downloaded blocks",
                expected: length,
                found: out.len(),
            });
        }
        if length == 0 {
            return Ok(());
        }
        let stream = &self.buffer.stream;
        stream.context().bind_to_thread().map_err(driver)?;
        stream
            .memcpy_dtoh(&self.buffer.values.slice(0..length), out)
            .map_err(driver)?;
        stream.synchronize().map_err(driver)?;
        super::fetched::<f64>(length);
        Ok(())
    }
}

impl DeviceBlocks {
    fn kernels(&self) -> Result<&'static Kernels, CudaError> {
        super::kernels::kernels(super::device()?)
    }

    /// Checks `slots` against the blocks: each below their number, and
    /// (when `once`) each named once.
    fn check_slots(&self, slots: &[u32], once: bool) -> Result<(), CudaError> {
        let mut seen = vec![false; self.buffer.blocks];
        for &slot in slots {
            match seen.get_mut(slot as usize) {
                Some(flag) if !(once && *flag) => *flag = true,
                _ => {
                    return Err(CudaError::InvalidPattern(
                        "a block is out of range or named twice".into(),
                    ))
                }
            }
        }
        Ok(())
    }

    /// A copy of these blocks with the identity times `amounts[k]` added to
    /// block `slots[k]` (each named once), as the host adds
    /// `Matrix3::identity() * amount` to a block: the same values bit for
    /// bit. The copy is made on the device; only the slots and amounts are
    /// copied up.
    pub fn with_identity_added(&self, slots: &[u32], amounts: &[f64]) -> Result<Self, CudaError> {
        if slots.len() != amounts.len() {
            return Err(CudaError::WrongLength {
                what: "diagonal amounts",
                expected: slots.len(),
                found: amounts.len(),
            });
        }
        self.check_slots(slots, true)?;
        let kernels = self.kernels()?;
        let stream = &self.buffer.stream;
        stream.context().bind_to_thread().map_err(driver)?;
        let length = 9 * self.buffer.blocks;
        let mut values = stream.alloc_zeros::<f64>(length.max(1)).map_err(driver)?;
        if length > 0 {
            stream
                .memcpy_dtod(
                    &self.buffer.values.slice(0..length),
                    &mut values.slice_mut(0..length),
                )
                .map_err(driver)?;
        }
        if !slots.is_empty() {
            let count = to_i32("diagonal blocks", slots.len())?;
            let on_device = stream.clone_htod(slots).map_err(driver)?;
            let added = stream.clone_htod(amounts).map_err(driver)?;
            super::sent::<u32>(slots.len());
            super::sent::<f64>(amounts.len());
            let mark = super::clock::start(&stream);
            let mut launch = stream.launch_builder(&kernels.add_identity);
            launch
                .arg(&count)
                .arg(&on_device)
                .arg(&added)
                .arg(&mut values);
            // SAFETY: one thread per entry of the `count` blocks; block k
            // reads `slots[k]` (below the blocks: checked above) and
            // `amounts[k]` (both `count` long) and writes its 9 entries of
            // `values` (`9 × blocks` long); each slot is named once, so no
            // two threads write one entry.
            unsafe { launch.launch(spread(9 * slots.len())?) }.map_err(driver)?;
            super::clock::stop(&stream, "add_identity", mark);
        }
        // The new buffer is written only here; it is finished before it is
        // handed out (module invariants).
        stream.synchronize().map_err(driver)?;
        Ok(Self {
            buffer: Arc::new(BlockBuffer {
                values,
                blocks: self.buffer.blocks,
                stream: Arc::clone(stream),
            }),
        })
    }

    /// The blocks `slots` (9 values each, column major), copied to the
    /// host without the rest.
    pub fn download_blocks(&self, slots: &[u32]) -> Result<Vec<f64>, CudaError> {
        self.check_slots(slots, false)?;
        if slots.is_empty() {
            return Ok(Vec::new());
        }
        let kernels = self.kernels()?;
        let stream = &self.buffer.stream;
        stream.context().bind_to_thread().map_err(driver)?;
        let source: Vec<u32> = slots
            .iter()
            .flat_map(|&slot| (0..9).map(move |entry| 9 * slot + entry))
            .collect();
        let entries = to_i32("downloaded entries", source.len())?;
        let on_device = stream.clone_htod(&source).map_err(driver)?;
        super::sent::<u32>(source.len());
        let mut gathered = stream.alloc_zeros::<f64>(source.len()).map_err(driver)?;
        let mark = super::clock::start(&stream);
        let mut launch = stream.launch_builder(&kernels.gather_values);
        launch
            .arg(&entries)
            .arg(&on_device)
            .arg(&self.buffer.values)
            .arg(&mut gathered);
        // SAFETY: one thread per value below `entries`; it reads its
        // source, `9 · slot + entry` with every slot below the blocks
        // (checked above), so below their `9 × blocks` values, and writes
        // its own value of `gathered` (`entries` long).
        unsafe { launch.launch(spread(source.len())?) }.map_err(driver)?;
        super::clock::stop(&stream, "gather_values", mark);
        let mut out = vec![0.0; source.len()];
        stream.memcpy_dtoh(&gathered, &mut out).map_err(driver)?;
        stream.synchronize().map_err(driver)?;
        super::fetched::<f64>(out.len());
        Ok(out)
    }

    /// `y = B x` for these blocks as the pattern `plan` lays them out, `x`
    /// three numbers a node: each row's sum formed as the host forms it
    /// (`biomech`'s `BlockMatrix::multiply`, the blocks inside the pattern
    /// only), bit for bit.
    pub fn multiply(&self, plan: &RowPlan, x: &[f64]) -> Result<Vec<f64>, CudaError> {
        self.multiply_with(plan, None, x)
    }

    /// [`Self::multiply`] with the blocks outside the pattern kept on the
    /// device added after each row's pattern sum, each block's product in
    /// the order of their places (lane GPU5): the host's
    /// `BlockMatrix::multiply` with its extra blocks, bit for bit.
    pub fn multiply_with(
        &self,
        plan: &RowPlan,
        outside: Option<(&super::DeviceOutside, &super::OutsidePlan)>,
        x: &[f64],
    ) -> Result<Vec<f64>, CudaError> {
        if plan.blocks != self.buffer.blocks {
            return Err(CudaError::WrongLength {
                what: "product plan",
                expected: self.buffer.blocks,
                found: plan.blocks,
            });
        }
        if x.len() != 3 * plan.rows {
            return Err(CudaError::WrongLength {
                what: "product's vector",
                expected: 3 * plan.rows,
                found: x.len(),
            });
        }
        if plan.rows == 0 {
            return Ok(Vec::new());
        }
        let kernels = self.kernels()?;
        let stream = &self.buffer.stream;
        stream.context().bind_to_thread().map_err(driver)?;
        let on_device = stream.clone_htod(x).map_err(driver)?;
        super::sent::<f64>(x.len());
        let mut y = stream.alloc_zeros::<f64>(x.len()).map_err(driver)?;
        let rows = to_i32("rows", plan.rows)?;
        let mark = super::clock::start(&stream);
        let mut launch = stream.launch_builder(&kernels.block_product);
        launch
            .arg(&rows)
            .arg(&plan.start)
            .arg(&plan.column)
            .arg(&self.buffer.values)
            .arg(&on_device)
            .arg(&mut y);
        // SAFETY: one thread per row and axis below `3 × rows`; row r reads
        // its starts (`rows + 1` of them, non-decreasing up to the blocks:
        // `RowPlan::new`), its blocks' columns (each below `rows`) and
        // values (`9 × blocks` long: the plan's blocks are these blocks',
        // checked above) and `x` (`3 × rows` long), and writes its own
        // entry of `y`.
        unsafe { launch.launch(spread(3 * plan.rows)?) }.map_err(driver)?;
        super::clock::stop(&stream, "block_product", mark);
        if let Some((kept, kept_plan)) = outside {
            super::outside::add_product(kernels, stream, kept, kept_plan, &on_device, &mut y)?;
        }
        let mut out = vec![0.0; x.len()];
        stream.memcpy_dtoh(&y, &mut out).map_err(driver)?;
        stream.synchronize().map_err(driver)?;
        super::fetched::<f64>(out.len());
        Ok(out)
    }
}

/// A block pattern in compressed rows on the device, for
/// [`DeviceBlocks::multiply`]: row `r`'s blocks are `start[r] .. start[r +
/// 1]`, block `s` in column `column[s]`.
pub struct RowPlan {
    start: CudaSlice<u32>,
    column: CudaSlice<u32>,
    rows: usize,
    blocks: usize,
}

impl std::fmt::Debug for RowPlan {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RowPlan")
            .field("rows", &self.rows)
            .field("blocks", &self.blocks)
            .finish()
    }
}

impl RowPlan {
    /// The plan of a pattern of `start.len() - 1` rows (checked: starts from
    /// 0 to the columns, not decreasing, every column below the rows),
    /// copied to the device.
    pub fn new(start: &[u32], column: &[u32]) -> Result<Self, CudaError> {
        let invalid = |reason: &str| Err(CudaError::InvalidPattern(format!("row plan: {reason}")));
        let Some(rows) = start.len().checked_sub(1) else {
            return invalid("no starts");
        };
        if start.first() != Some(&0)
            || start.last().map(|&end| end as usize) != Some(column.len())
            || start
                .windows(2)
                .any(|pair| matches!(pair, &[a, b] if b < a))
        {
            return invalid("the starts do not run from 0 to the blocks");
        }
        if column.iter().any(|&c| c as usize >= rows) {
            return invalid("a column is beyond the rows");
        }
        let device = super::device()?;
        device.context().bind_to_thread().map_err(driver)?;
        let stream = device.context().default_stream();
        let start_on = stream.clone_htod(start).map_err(driver)?;
        let column_on = if column.is_empty() {
            stream.alloc_zeros::<u32>(1).map_err(driver)?
        } else {
            stream.clone_htod(column).map_err(driver)?
        };
        stream.synchronize().map_err(driver)?;
        super::sent::<u32>(start.len() + column.len());
        Ok(Self {
            start: start_on,
            column: column_on,
            rows,
            blocks: column.len(),
        })
    }
}

/// The host's finishing touch on some blocks of a resident matrix,
/// before it is handed out ([`super::Bricks::assemble_resident`]): the
/// blocks `slots` (each named once) are copied to the host, `finish`
/// changes them there (9 values a block, column major, in the order of
/// `slots`), and they are written back. Only those blocks move.
pub(super) fn touch_up(
    kernels: &Kernels,
    stream: &Arc<CudaStream>,
    slots: &[u32],
    finish: &mut dyn FnMut(&mut [f64]),
    out: &mut CudaSlice<f64>,
) -> Result<(), CudaError> {
    if slots.is_empty() {
        return Ok(());
    }
    let mut seen = vec![false; out.len() / 9];
    for &slot in slots {
        match seen.get_mut(slot as usize) {
            Some(flag) if !*flag => *flag = true,
            _ => {
                return Err(CudaError::InvalidPattern(
                    "a touched block is out of range or named twice".into(),
                ))
            }
        }
    }
    let count = to_i32("touched blocks", slots.len())?;
    let on_device = stream.clone_htod(slots).map_err(driver)?;
    super::sent::<u32>(slots.len());
    let mut gathered = stream.alloc_zeros::<f64>(9 * slots.len()).map_err(driver)?;
    let mark = super::clock::start(&stream);
    let mut launch = stream.launch_builder(&kernels.gather_blocks);
    launch
        .arg(&count)
        .arg(&on_device)
        .arg(&*out)
        .arg(&mut gathered);
    // SAFETY: one thread per entry of the `count` blocks; block k reads
    // `slots[k]` (below `out.len() / 9`: checked above) and that block's 9
    // values of `out`, and writes its own 9 values of `gathered` (`9 ×
    // count` long).
    unsafe { launch.launch(spread(9 * slots.len())?) }.map_err(driver)?;
    super::clock::stop(&stream, "gather_blocks", mark);
    let mut host = vec![0.0; 9 * slots.len()];
    stream.memcpy_dtoh(&gathered, &mut host).map_err(driver)?;
    stream.synchronize().map_err(driver)?;
    super::fetched::<f64>(host.len());
    finish(&mut host);
    stream.memcpy_htod(&host, &mut gathered).map_err(driver)?;
    super::sent::<f64>(host.len());
    let mark = super::clock::start(&stream);
    let mut launch = stream.launch_builder(&kernels.scatter_blocks);
    launch.arg(&count).arg(&on_device).arg(&gathered).arg(out);
    // SAFETY: one thread per entry of the `count` blocks; block k reads its
    // 9 values of `gathered` and writes block `slots[k]` of `out` (in
    // range: checked above); each slot is named once, so no two threads
    // write one entry.
    unsafe { launch.launch(spread(9 * slots.len())?) }.map_err(driver)?;
    super::clock::stop(&stream, "scatter_blocks", mark);
    Ok(())
}

/// Where each value of a factorisation's lower triangle comes from among
/// a resident matrix's block values (`9 · block + entry`), or
/// [`UNFILLED`]: made once per pattern ([`super::SparseCholesky::gather_map`]).
pub struct GatherMap {
    pub(crate) source: CudaSlice<u32>,
    pub(crate) entries: usize,
    /// One more than the largest source, to check against the blocks'
    /// values at each use.
    pub(crate) reach: usize,
}

impl std::fmt::Debug for GatherMap {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GatherMap")
            .field("entries", &self.entries)
            .finish()
    }
}

/// What a factorisation of a matrix kept on the device reads (lanes GPU3
/// and GPU5): its pattern's blocks through a map, the values of its blocks
/// outside the fixed pattern that the host holds, and those kept on the
/// device with their places in the factorisation's values.
#[derive(Clone, Copy, Debug)]
pub struct Gather<'a> {
    pub map: &'a GatherMap,
    pub blocks: &'a DeviceBlocks,
    /// `values[k]` goes to `places[k]` (each place once).
    pub places: &'a [u32],
    pub values: &'a [f64],
    pub outside: Option<(&'a super::DeviceOutside, &'a super::OutsidePlaces)>,
}

/// Fills `out` (the pattern's `map.entries` values) on `stream`: each value
/// from the blocks through the map, then the host's values at their
/// places, then the blocks kept outside the pattern at theirs.
pub(super) fn gather(
    kernels: &Kernels,
    stream: &Arc<CudaStream>,
    gather: Gather<'_>,
    out: &mut CudaSlice<f64>,
) -> Result<(), CudaError> {
    let Gather {
        map,
        blocks,
        places,
        values,
        outside,
    } = gather;
    if let Some((_, kept_places)) = outside {
        if kept_places.entries != map.entries {
            return Err(CudaError::WrongLength {
                what: "outside places' pattern",
                expected: map.entries,
                found: kept_places.entries,
            });
        }
    }
    if out.len() < map.entries {
        return Err(CudaError::WrongLength {
            what: "gathered values",
            expected: map.entries,
            found: out.len(),
        });
    }
    if map.reach > 9 * blocks.blocks() || blocks.values().len() < 9 * blocks.blocks() {
        return Err(CudaError::InvalidPattern(
            "the gather reads beyond the matrix's blocks".into(),
        ));
    }
    if places.len() != values.len() {
        return Err(CudaError::WrongLength {
            what: "scattered values",
            expected: places.len(),
            found: values.len(),
        });
    }
    if places.iter().any(|&place| place as usize >= map.entries) {
        return Err(CudaError::InvalidPattern(
            "a scattered value is beyond the pattern".into(),
        ));
    }
    if map.entries > 0 {
        let entries = to_i32("entries", map.entries)?;
        let mark = super::clock::start(&stream);
        let mut launch = stream.launch_builder(&kernels.gather_values);
        launch
            .arg(&entries)
            .arg(&map.source)
            .arg(blocks.values())
            .arg(&mut *out);
        // SAFETY: one thread per value below `entries`; it reads
        // `source[i]` (`map.source` holds `entries` values: made so by
        // `gather_map`) and, unless it is `UNFILLED`, that value of the
        // blocks (below `map.reach`, at most the blocks' values: checked
        // above), and writes `out[i]` (`out` at least `entries` long:
        // checked above). The blocks are not written while a
        // `DeviceBlocks` holds them (module invariants).
        unsafe { launch.launch(spread(map.entries)?) }.map_err(driver)?;
        super::clock::stop(&stream, "gather_values", mark);
    }
    if !places.is_empty() {
        let count = to_i32("scattered values", places.len())?;
        let places = stream.clone_htod(places).map_err(driver)?;
        let values = stream.clone_htod(values).map_err(driver)?;
        super::sent::<u32>(places.len());
        super::sent::<f64>(values.len());
        let mark = super::clock::start(&stream);
        let mut launch = stream.launch_builder(&kernels.scatter_values);
        launch.arg(&count).arg(&places).arg(&values).arg(&mut *out);
        // SAFETY: one thread per value below `count`; it reads `places[k]`
        // and `values[k]` (both `count` long) and writes `out[places[k]]`,
        // every place below the pattern's entries (checked above; `out` is
        // at least that long). The host names each place once (the layout
        // gives every stored entry one place), and the kernel is ordered
        // after the gather on the same stream.
        unsafe { launch.launch(spread(places.len())?) }.map_err(driver)?;
        super::clock::stop(&stream, "scatter_values", mark);
    }
    if let Some((kept, kept_places)) = outside {
        super::outside::scatter(kernels, stream, kept, kept_places, out)?;
    }
    Ok(())
}
