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
/// The matrix kept on the device: the host's parts added after the
/// reduction, the factorisation's values gathered from the blocks, their
/// rounding to single precision and the symmetric product (lane GPU3).
const RESIDENT: &str = include_str!("kernels/resident.cu");
/// The arm's fibre laws at the Gauss points (lane GPU3).
const FIBRE: &str = include_str!("kernels/fibre.cu");
/// The contact terms (lane GPU4).
const CONTACT: &str = include_str!("kernels/contact.cu");
/// The blocks outside a resident matrix's pattern kept on the device
/// (lane GPU5).
const OUTSIDE: &str = include_str!("kernels/outside.cu");
/// The Kelvin–Voigt viscosity of a step on the bricks (lane GPU7; after
/// [`BRICKS`], whose functions it uses).
const VOIGT: &str = include_str!("kernels/voigt.cu");

/// The compiled kernels.
pub(crate) struct Kernels {
    _module: Arc<CudaModule>,
    pub(crate) brick_points: CudaFunction,
    pub(crate) brick_response: CudaFunction,
    pub(crate) brick_response_shared: CudaFunction,
    pub(crate) brick_response_single: CudaFunction,
    pub(crate) assemble_blocks: CudaFunction,
    pub(crate) reduce_blocks: CudaFunction,
    pub(crate) prony_response: CudaFunction,
    pub(crate) prony_response_shared: CudaFunction,
    pub(crate) prony_response_single: CudaFunction,
    pub(crate) add_blocks: CudaFunction,
    pub(crate) shift_diagonal: CudaFunction,
    pub(crate) positive_part: CudaFunction,
    pub(crate) positive_part_shared: CudaFunction,
    pub(crate) add_values: CudaFunction,
    pub(crate) gather_blocks: CudaFunction,
    pub(crate) node_forces: CudaFunction,
    pub(crate) fibre_laws: CudaFunction,
    pub(crate) scatter_blocks: CudaFunction,
    pub(crate) gather_values: CudaFunction,
    pub(crate) scatter_values: CudaFunction,
    pub(crate) round_single: CudaFunction,
    pub(crate) symmetric_product: CudaFunction,
    pub(crate) add_identity: CudaFunction,
    pub(crate) block_product: CudaFunction,
    pub(crate) obstacle_items: CudaFunction,
    pub(crate) obstacle_energies: CudaFunction,
    pub(crate) plane_items: CudaFunction,
    pub(crate) plane_energies: CudaFunction,
    pub(crate) contact_forces: CudaFunction,
    pub(crate) contact_blocks: CudaFunction,
    pub(crate) tether_items: CudaFunction,
    pub(crate) tether_energies: CudaFunction,
    pub(crate) add_slotted_blocks: CudaFunction,
    pub(crate) merge_outside: CudaFunction,
    pub(crate) scatter_outside: CudaFunction,
    pub(crate) outside_product: CudaFunction,
    pub(crate) voigt_response: CudaFunction,
    pub(crate) term_node_sums: CudaFunction,
    pub(crate) aggregate_vectors: CudaFunction,
    pub(crate) prony_fibre_laws: CudaFunction,
    pub(crate) brick_theta: CudaFunction,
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
        &format!("{BRICKS}\n{PRONY}\n{RESIDENT}\n{FIBRE}\n{CONTACT}\n{OUTSIDE}\n{VOIGT}"),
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
        brick_response_shared: function("brick_response_shared")?,
        brick_response_single: function("brick_response_single")?,
        assemble_blocks: function("assemble_blocks")?,
        reduce_blocks: function("reduce_blocks")?,
        prony_response: function("prony_response")?,
        prony_response_shared: function("prony_response_shared")?,
        prony_response_single: function("prony_response_single")?,
        add_blocks: function("add_blocks")?,
        shift_diagonal: function("shift_diagonal")?,
        positive_part: function("positive_part")?,
        positive_part_shared: function("positive_part_shared")?,
        add_values: function("add_values")?,
        gather_blocks: function("gather_blocks")?,
        node_forces: function("node_forces")?,
        fibre_laws: function("fibre_laws")?,
        scatter_blocks: function("scatter_blocks")?,
        gather_values: function("gather_values")?,
        scatter_values: function("scatter_values")?,
        round_single: function("round_single")?,
        symmetric_product: function("symmetric_product")?,
        add_identity: function("add_identity")?,
        block_product: function("block_product")?,
        obstacle_items: function("obstacle_items")?,
        obstacle_energies: function("obstacle_energies")?,
        plane_items: function("plane_items")?,
        plane_energies: function("plane_energies")?,
        contact_forces: function("contact_forces")?,
        contact_blocks: function("contact_blocks")?,
        tether_items: function("tether_items")?,
        tether_energies: function("tether_energies")?,
        add_slotted_blocks: function("add_slotted_blocks")?,
        merge_outside: function("merge_outside")?,
        scatter_outside: function("scatter_outside")?,
        outside_product: function("outside_product")?,
        voigt_response: function("voigt_response")?,
        term_node_sums: function("term_node_sums")?,
        aggregate_vectors: function("aggregate_vectors")?,
        prony_fibre_laws: function("prony_fibre_laws")?,
        brick_theta: function("brick_theta")?,
        _module: module,
    })
}

/// Adds `size · weights[k]` to `values[positions[k]]` for `k < count`
/// (`kernels/prony.cu`'s `shift_diagonal`), on `stream`.
#[allow(unsafe_code)]
pub(crate) fn shift_diagonal(
    kernels: &Kernels,
    stream: &Arc<cudarc::driver::CudaStream>,
    positions: &cudarc::driver::CudaSlice<u32>,
    weights: &cudarc::driver::CudaSlice<f64>,
    count: usize,
    size: f64,
    values: &mut cudarc::driver::CudaSlice<f64>,
) -> Result<(), CudaError> {
    use cudarc::driver::{LaunchConfig, PushKernelArg};
    if count == 0 {
        return Ok(());
    }
    let driver = |error: cudarc::driver::DriverError| CudaError::Driver(error.to_string());
    if positions.len() < count || weights.len() < count {
        return Err(CudaError::WrongLength {
            what: "shift positions",
            expected: count,
            found: positions.len().min(weights.len()),
        });
    }
    let threads = 256_u32;
    let count_i32 = i32::try_from(count).map_err(|_| CudaError::TooLarge {
        what: "shifted entries",
        value: count,
    })?;
    let blocks = u32::try_from(count.div_ceil(256)).map_err(|_| CudaError::TooLarge {
        what: "shifted entries",
        value: count,
    })?;
    let mut launch = stream.launch_builder(&kernels.shift_diagonal);
    launch
        .arg(&count_i32)
        .arg(positions)
        .arg(weights)
        .arg(&size)
        .arg(values);
    // SAFETY: one thread per k < count; it reads positions[k] and
    // weights[k] (both at least `count` long, checked above) and adds to
    // values[positions[k]]. The caller (`SparseCholesky::shift_base`)
    // checked every position below the values' length (the pattern's
    // entries, the length `values` was allocated with) and each named
    // once, so no two threads write one entry.
    unsafe {
        launch.launch(LaunchConfig {
            grid_dim: (blocks, 1, 1),
            block_dim: (threads, 1, 1),
            shared_mem_bytes: 0,
        })
    }
    .map_err(driver)?;
    Ok(())
}
