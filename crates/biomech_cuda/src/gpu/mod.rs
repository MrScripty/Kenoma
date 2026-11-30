//! The GPU back end proper (feature `cuda`).

mod bricks;
mod cholesky;
mod ffi;
mod kernels;
mod nvrtc;

use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};

use cudarc::driver::CudaContext;

pub use bricks::{brick_timings, BlockPlan, BrickMesh, Bricks, Points, Responses};
pub use cholesky::{timings, Factor, ShiftBase, SparseCholesky, Timings};

use crate::CudaError;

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
