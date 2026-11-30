//! The back end's own kernels: compiled once per process by NVRTC for the
//! device's compute capability and loaded into its context.
//!
//! The kernels are compiled by NVRTC 13.2 from beside cuDSS
//! ([`super::nvrtc`]) straight to the device's machine code (`sm_120` on
//! the RTX 5090 Laptop GPU), once per process.
//!
//! The kernels are compiled **without contraction into fused
//! multiply-adds** (`--fmad=false`): the CPU's Rust code rounds every
//! product and sum separately, and the kernels form their sums in the
//! CPU's order, so that most values agree bit for bit and the rest by the
//! last digits of `pow`, `sqrt` and division (measured in `biomech`'s
//! `tests/tissue_cuda_bricks.rs`).

use std::sync::{Arc, OnceLock};

use cudarc::driver::{CudaFunction, CudaModule};
use cudarc::nvrtc::Ptx;

use super::Device;
use crate::CudaError;

/// The brick element's kernels, their assembly and reduction.
const BRICKS: &str = include_str!("kernels/bricks.cu");
/// The Prony series laws on the same bricks (after [`BRICKS`], whose
/// functions it uses), and the addition of the host's blocks.
const PRONY: &str = include_str!("kernels/prony.cu");

/// The compiled kernels.
pub(crate) struct Kernels {
    _module: Arc<CudaModule>,
    pub(crate) brick_points: CudaFunction,
    pub(crate) brick_response: CudaFunction,
    pub(crate) assemble_blocks: CudaFunction,
    pub(crate) reduce_blocks: CudaFunction,
    pub(crate) prony_response: CudaFunction,
    pub(crate) add_blocks: CudaFunction,
}

/// The kernels for `device`, compiled on the first call; the same answer
/// (the kernels, or why they could not be made) on every later call.
pub(crate) fn kernels(device: &'static Device) -> Result<&'static Kernels, CudaError> {
    static KERNELS: OnceLock<Result<Kernels, CudaError>> = OnceLock::new();
    KERNELS
        .get_or_init(|| compile(device))
        .as_ref()
        .map_err(Clone::clone)
}

fn compile(device: &'static Device) -> Result<Kernels, CudaError> {
    let code = super::nvrtc::compile(
        device.library_directory(),
        &format!("{BRICKS}\n{PRONY}"),
        "bricks.cu",
        device.capability(),
        &["--fmad=false"],
    )?;
    let ptx = Ptx::from_binary(code);
    let context = device.context();
    let module = context
        .load_module(ptx)
        .map_err(|error| CudaError::Driver(error.to_string()))?;
    let function = |name: &str| {
        module
            .load_function(name)
            .map_err(|error| CudaError::Driver(format!("{name}: {error}")))
    };
    Ok(Kernels {
        brick_points: function("brick_points")?,
        brick_response: function("brick_response")?,
        assemble_blocks: function("assemble_blocks")?,
        reduce_blocks: function("reduce_blocks")?,
        prony_response: function("prony_response")?,
        add_blocks: function("add_blocks")?,
        _module: module,
    })
}
