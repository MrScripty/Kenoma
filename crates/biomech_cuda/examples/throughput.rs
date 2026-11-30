//! Measures the GPU's arithmetic rate in 32-bit and 64-bit floating point:
//! chains of fused multiply-adds held in registers, so that memory plays no
//! part. Consumer GPUs run 64-bit arithmetic at a small fraction of the
//! 32-bit rate; this measures the fraction on the machine instead of taking
//! it from a specification sheet.
//!
//! ```text
//! cargo run --profile measure -p biomech_cuda --features cuda --example throughput
//! ```
//!
//! The kernel is compiled by NVRTC (the system's, to PTX for compute
//! capability 9.0, which the driver translates for the device).

#![allow(unsafe_code, clippy::unwrap_used, clippy::expect_used)]

use std::time::Instant;

use cudarc::driver::{CudaContext, LaunchConfig, PushKernelArg};
use cudarc::nvrtc::{compile_ptx_with_opts, CompileOptions};

const SOURCE: &str = r#"
template <typename T>
__device__ void chains(T* out, int iterations) {
    T a0 = threadIdx.x * 1e-3, a1 = a0 + 1, a2 = a0 + 2, a3 = a0 + 3;
    T a4 = a0 + 4, a5 = a0 + 5, a6 = a0 + 6, a7 = a0 + 7;
    const T b = 0.999999, c = 1e-7;
    for (int i = 0; i < iterations; ++i) {
        a0 = a0 * b + c; a1 = a1 * b + c; a2 = a2 * b + c; a3 = a3 * b + c;
        a4 = a4 * b + c; a5 = a5 * b + c; a6 = a6 * b + c; a7 = a7 * b + c;
    }
    out[blockIdx.x * blockDim.x + threadIdx.x] = a0 + a1 + a2 + a3 + a4 + a5 + a6 + a7;
}
extern "C" __global__ void fma32(float* out, int iterations) { chains<float>(out, iterations); }
extern "C" __global__ void fma64(double* out, int iterations) { chains<double>(out, iterations); }
"#;

fn main() {
    let context = CudaContext::new(0).expect("a CUDA device");
    let stream = context.default_stream();
    let ptx = compile_ptx_with_opts(
        SOURCE,
        CompileOptions {
            arch: Some("compute_90"),
            ..Default::default()
        },
    )
    .expect("the kernel compiles");
    let module = context.load_module(ptx).expect("the module loads");
    let blocks: u32 = 170 * 16;
    let threads: u32 = 256;
    let config = LaunchConfig {
        grid_dim: (blocks, 1, 1),
        block_dim: (threads, 1, 1),
        shared_mem_bytes: 0,
    };
    let count = (blocks * threads) as usize;
    for (name, bytes) in [("fma32", 4usize), ("fma64", 8usize)] {
        let function = module.load_function(name).expect("the kernel exists");
        let iterations: i32 = if bytes == 4 { 20_000 } else { 2_000 };
        let mut best = f64::INFINITY;
        for _ in 0..5 {
            let started = Instant::now();
            if bytes == 4 {
                let mut out = stream.alloc_zeros::<f32>(count).expect("memory");
                let mut launch = stream.launch_builder(&function);
                launch.arg(&mut out).arg(&iterations);
                // SAFETY: the kernel's arguments are a device array of
                // `count` floats, one per thread launched, and an int.
                unsafe { launch.launch(config) }.expect("the kernel runs");
            } else {
                let mut out = stream.alloc_zeros::<f64>(count).expect("memory");
                let mut launch = stream.launch_builder(&function);
                launch.arg(&mut out).arg(&iterations);
                // SAFETY: as above, with doubles.
                unsafe { launch.launch(config) }.expect("the kernel runs");
            }
            stream.synchronize().expect("the stream finishes");
            best = best.min(started.elapsed().as_secs_f64());
        }
        // Eight chains of one fused multiply-add (two operations) per
        // iteration per thread.
        let operations = count as f64 * iterations as f64 * 8.0 * 2.0;
        println!(
            "{name}: {:.0} GFLOP/s ({:.2} ms for {:.2e} operations)",
            operations / best * 1e-9,
            best * 1e3,
            operations
        );
    }
}
