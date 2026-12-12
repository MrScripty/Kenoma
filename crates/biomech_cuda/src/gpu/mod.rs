//! The GPU back end proper (feature `cuda`).

mod bricks;
mod cholesky;
mod clock;
mod contact;
mod ffi;
mod kernels;
mod mixed;
mod nvrtc;
mod outside;
mod resident;

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use cudarc::driver::CudaContext;

pub use bricks::{
    brick_form, brick_timings, set_brick_form, BlockPlan, BrickForm, BrickMesh, Bricks, Points,
    Responses, SummedTerm, Viscous, BRICK_FORM_VARIABLE, FIBRE_PARAMETERS,
};
pub use cholesky::{timings, Factor, ShiftBase, SparseCholesky, Timings};
pub use clock::kernel_timings;
pub use contact::contact_timings;
pub use contact::{
    AnchorLaw, CarriedPoint, ContactActivity, ContactNear, ContactPlan, ContactSet, GridShape,
    MeshTerm, ObstacleTerm, OutsideBlocks, OutsideMerge, Plane, Tether, TetherTerm,
};
pub use mixed::counts as mixed_counts;
pub use outside::{DeviceOutside, OutsidePlaces, OutsidePlan};
pub use resident::{DeviceBlocks, Gather, GatherMap, RowPlan, UNFILLED};

use crate::CudaError;

/// Bytes copied from the host to the device and back, over the process
/// (relaxed atomic sums; see [`transfer_bytes`]).
static BYTES_UP: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static BYTES_DOWN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// `items` (each a row and a value, in order) grouped by row in compressed
/// rows: the `rows + 1` row starts, and the values, each row's in the
/// order they came (a counting sort). `None` when a row is not below
/// `rows` or the count does not fit `u32`.
pub(crate) fn compressed_rows<T: Copy + Default>(
    rows: usize,
    items: &[(usize, T)],
) -> Option<(Vec<u32>, Vec<T>)> {
    let mut start = vec![0_u32; rows + 1];
    for &(row, _) in items {
        if row >= rows {
            return None;
        }
        let slot = start.get_mut(row + 1)?;
        *slot = slot.checked_add(1)?;
    }
    for row in 0..rows {
        let before = *start.get(row)?;
        let slot = start.get_mut(row + 1)?;
        *slot = slot.checked_add(before)?;
    }
    let mut next = start.clone();
    let mut grouped = vec![T::default(); items.len()];
    for &(row, value) in items {
        let place = next.get_mut(row)?;
        *grouped.get_mut(*place as usize)? = value;
        *place += 1;
    }
    Some((start, grouped))
}

/// Counts `count` values of `T` copied to the device.
#[track_caller]
pub(crate) fn sent<T>(count: usize) {
    let bytes = (count * std::mem::size_of::<T>()) as u64;
    BYTES_UP.fetch_add(bytes, std::sync::atomic::Ordering::Relaxed);
    copy_sites::record(std::panic::Location::caller(), true, bytes);
}

/// Counts `count` values of `T` copied back to the host.
#[track_caller]
pub(crate) fn fetched<T>(count: usize) {
    let bytes = (count * std::mem::size_of::<T>()) as u64;
    BYTES_DOWN.fetch_add(bytes, std::sync::atomic::Ordering::Relaxed);
    copy_sites::record(std::panic::Location::caller(), false, bytes);
}

/// Lane GPU8: the copies counted by [`sent`] and [`fetched`], by the place
/// in the source that makes them, when `KENOMA_CUDA_COPY_PROFILE=1`
/// ([`copy_sites`]). Counting changes no result.
mod copy_sites {
    use std::collections::BTreeMap;
    use std::panic::Location;
    use std::sync::{Mutex, OnceLock};

    /// (file, line, to the device) → (copies, bytes).
    type Sites = BTreeMap<(&'static str, u32, bool), (u64, u64)>;

    fn sites() -> Option<&'static Mutex<Sites>> {
        static SITES: OnceLock<Option<Mutex<Sites>>> = OnceLock::new();
        SITES
            .get_or_init(|| {
                let wanted = std::env::var("KENOMA_CUDA_COPY_PROFILE")
                    .is_ok_and(|value| matches!(value.trim(), "1" | "on" | "yes"));
                wanted.then(|| Mutex::new(BTreeMap::new()))
            })
            .as_ref()
    }

    pub(super) fn record(place: &'static Location<'static>, up: bool, bytes: u64) {
        let Some(sites) = sites() else {
            return;
        };
        if let Ok(mut sites) = sites.lock() {
            let entry = sites
                .entry((place.file(), place.line(), up))
                .or_insert((0, 0));
            entry.0 += 1;
            entry.1 += bytes;
        }
    }

    pub(super) fn list() -> Vec<(String, bool, u64, u64)> {
        let Some(sites) = sites() else {
            return Vec::new();
        };
        let Ok(sites) = sites.lock() else {
            return Vec::new();
        };
        let mut list: Vec<(String, bool, u64, u64)> = sites
            .iter()
            .map(|(&(file, line, up), &(copies, bytes))| {
                let file = file.rsplit('/').next().unwrap_or(file);
                (format!("{file}:{line}"), up, copies, bytes)
            })
            .collect();
        list.sort_by(|a, b| b.3.cmp(&a.3));
        list
    }
}

/// The counted copies by their place in the source: (place, to the device,
/// copies, bytes), the most bytes first; empty unless
/// `KENOMA_CUDA_COPY_PROFILE=1` (lane GPU8).
pub fn copy_sites() -> Vec<(String, bool, u64, u64)> {
    copy_sites::list()
}

/// Bytes the back end has copied so far in this process: to the device,
/// and back to the host (every copy of the factorisation's and the
/// bricks' values, set-ups included).
pub fn transfer_bytes() -> (u64, u64) {
    (
        BYTES_UP.load(std::sync::atomic::Ordering::Relaxed),
        BYTES_DOWN.load(std::sync::atomic::Ordering::Relaxed),
    )
}

/// The cuDSS release this back end is written against (`tools/cuda/`).
const CUDSS_LIBRARY: &str = "libcudss.so.1";

/// Where `tools/cuda/install.sh` puts the libraries, under the checkout.
const TOOLS_LIBRARY_DIRECTORY: &str = ".tools/cuda-13.2/lib";

/// The GPU the back end runs on, with cuDSS loaded: made once per process
/// by [`device`] and kept for the rest of it.
pub struct Device {
    context: Arc<CudaContext>,
    cudss: ffi::Cudss,
    name: String,
    capability: (i32, i32),
    memory: usize,
    library: PathBuf,
}

impl std::fmt::Debug for Device {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.describe())
    }
}

impl Device {
    /// A one-line description: the device, its compute capability and
    /// memory, and the cuDSS library loaded.
    pub fn describe(&self) -> String {
        format!(
            "{} (compute capability {}.{}, {:.1} GB), cuDSS from {}",
            self.name,
            self.capability.0,
            self.capability.1,
            self.memory as f64 / 1e9,
            self.library.display()
        )
    }

    /// The directory cuDSS was loaded from, when it was loaded by path.
    pub(crate) fn library_directory(&self) -> Option<&Path> {
        self.library
            .parent()
            .filter(|directory| !directory.as_os_str().is_empty())
    }

    /// The device's compute capability, `(major, minor)`.
    pub(crate) fn capability(&self) -> (i32, i32) {
        self.capability
    }

    pub(crate) fn context(&self) -> &Arc<CudaContext> {
        &self.context
    }

    pub(crate) fn cudss(&self) -> &ffi::Cudss {
        &self.cudss
    }
}

/// The first CUDA device, with cuDSS loaded; found on the first call, and
/// the same answer (the device, or why there is none) on every later call.
pub fn device() -> Result<&'static Device, CudaError> {
    static DEVICE: OnceLock<Result<Device, CudaError>> = OnceLock::new();
    DEVICE.get_or_init(open).as_ref().map_err(Clone::clone)
}

fn open() -> Result<Device, CudaError> {
    // The driver: `libcuda.so` from the system (cudarc loads it). A missing
    // driver makes cudarc panic, so the panic is caught and reported.
    let context = std::panic::catch_unwind(|| CudaContext::new(0))
        .map_err(|_| CudaError::NoDevice("the CUDA driver library could not be loaded".into()))?
        .map_err(|error| CudaError::NoDevice(error.to_string()))?;
    let name = context
        .name()
        .map_err(|error| CudaError::Driver(error.to_string()))?;
    let capability = context
        .compute_capability()
        .map_err(|error| CudaError::Driver(error.to_string()))?;
    let memory = context
        .total_mem()
        .map_err(|error| CudaError::Driver(error.to_string()))?;
    let library = find_cudss();
    let cudss = ffi::Cudss::load(&library)?;
    Ok(Device {
        context,
        cudss,
        name,
        capability,
        memory,
        library,
    })
}

/// cuDSS in `KENOMA_CUDA_LIB`, else in `.tools/cuda-13.2/lib` of this
/// checkout or of a checkout it lies in (a worktree), else its bare name
/// for the system's library search.
fn find_cudss() -> PathBuf {
    if let Some(directory) = std::env::var_os("KENOMA_CUDA_LIB") {
        return Path::new(&directory).join(CUDSS_LIBRARY);
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|directory| directory.join(TOOLS_LIBRARY_DIRECTORY).join(CUDSS_LIBRARY))
        .find(|candidate| candidate.is_file())
        .unwrap_or_else(|| PathBuf::from(CUDSS_LIBRARY))
}
