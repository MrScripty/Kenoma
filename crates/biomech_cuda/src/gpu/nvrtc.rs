//! NVRTC (NVIDIA's run-time CUDA compiler), loaded by path from the
//! directory cuDSS was loaded from, to compile the back end's kernels to
//! machine code for the device.
//!
//! cudarc's own NVRTC binding looks the library up by its bare names, and
//! the first it tries (`libnvrtc.so`) can be an older system NVRTC that
//! does not know the device (CUDA 12.0's knows no compute capability
//! 12.0). The few functions needed are therefore loaded here from the
//! NVRTC that `tools/cuda/install.sh` puts beside cuDSS (13.2), whose
//! compiler targets `sm_120` directly: the kernels reach the device as
//! its own machine code (a cubin), not as PTX for the driver to translate.
//!
//! **Unsafe code.** Each call passes NVRTC a program handle this module
//! made and has not yet destroyed, and buffers of the lengths NVRTC
//! reported; the library is kept loaded while any function pointer from
//! it is in use (the functions are called only inside [`compile`], which
//! holds the [`Library`]). The program is destroyed on every path out of
//! [`compile`].
#![allow(unsafe_code)]

use std::ffi::{c_char, c_int, CString};
use std::path::Path;

use libloading::Library;

use crate::CudaError;

type Program = *mut std::ffi::c_void;
type Result_ = c_int;
type Create = unsafe extern "C" fn(
    *mut Program,
    *const c_char,
    *const c_char,
    c_int,
    *const *const c_char,
    *const *const c_char,
) -> Result_;
type Compile = unsafe extern "C" fn(Program, c_int, *const *const c_char) -> Result_;
type Size = unsafe extern "C" fn(Program, *mut usize) -> Result_;
type Get = unsafe extern "C" fn(Program, *mut c_char) -> Result_;
type Destroy = unsafe extern "C" fn(*mut Program) -> Result_;

/// The NVRTC library this back end compiles with.
pub(super) const LIBRARY: &str = "libnvrtc.so.13";

fn failed(reason: impl Into<String>) -> CudaError {
    CudaError::Library {
        library: LIBRARY.into(),
        reason: reason.into(),
    }
}

/// Compiles `source` (named `name` in messages) for `sm_{major}{minor}`
/// with `options`, with NVRTC from `directory` (or the system's library
/// search when it has none), and returns the machine code (a cubin).
pub(super) fn compile(
    directory: Option<&Path>,
    source: &str,
    name: &str,
    (major, minor): (i32, i32),
    options: &[&str],
) -> Result<Vec<u8>, CudaError> {
    let path = directory
        .map(|directory| directory.join(LIBRARY))
        .filter(|path| path.is_file())
        .map_or_else(|| LIBRARY.into(), |path| path.into_os_string());
    // SAFETY: loading NVRTC runs its initialisers, which have no
    // preconditions on this process.
    let library = unsafe { Library::new(&path) }.map_err(|error| failed(error.to_string()))?;
    let symbol = |name: &[u8]| -> Result<*const (), CudaError> {
        // SAFETY: the symbol is looked up by its exported name and only
        // cast below to the signature NVRTC's header (`nvrtc.h`, 13.2)
        // declares for it.
        unsafe { library.get::<*const ()>(name) }
            .map(|symbol| *symbol)
            .map_err(|error| failed(error.to_string()))
    };
    // SAFETY (each transmute): the pointer is the named NVRTC function, and
    // the type is its C signature in `nvrtc.h`.
    let create: Create = unsafe { std::mem::transmute(symbol(b"nvrtcCreateProgram\0")?) };
    let compile_program: Compile =
        unsafe { std::mem::transmute(symbol(b"nvrtcCompileProgram\0")?) };
    let log_size: Size = unsafe { std::mem::transmute(symbol(b"nvrtcGetProgramLogSize\0")?) };
    let log: Get = unsafe { std::mem::transmute(symbol(b"nvrtcGetProgramLog\0")?) };
    let cubin_size: Size = unsafe { std::mem::transmute(symbol(b"nvrtcGetCUBINSize\0")?) };
    let cubin: Get = unsafe { std::mem::transmute(symbol(b"nvrtcGetCUBIN\0")?) };
    let destroy: Destroy = unsafe { std::mem::transmute(symbol(b"nvrtcDestroyProgram\0")?) };

    let source = CString::new(source).map_err(|_| failed("the source holds a NUL"))?;
    let name = CString::new(name).map_err(|_| failed("the name holds a NUL"))?;
    let mut arguments = vec![format!("--gpu-architecture=sm_{major}{minor}")];
    arguments.extend(options.iter().map(|&option| option.to_owned()));
    let arguments = arguments
        .into_iter()
        .map(CString::new)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| failed("an option holds a NUL"))?;
    let pointers: Vec<*const c_char> = arguments.iter().map(|argument| argument.as_ptr()).collect();
    let count = c_int::try_from(pointers.len()).map_err(|_| failed("too many options"))?;

    let mut program: Program = std::ptr::null_mut();
    // SAFETY: `source` and `name` are NUL-terminated and live through the
    // call; no headers are given (count 0, null lists).
    let status = unsafe {
        create(
            &mut program,
            source.as_ptr(),
            name.as_ptr(),
            0,
            std::ptr::null(),
            std::ptr::null(),
        )
    };
    if status != 0 || program.is_null() {
        return Err(failed(format!("nvrtcCreateProgram failed with {status}")));
    }
    // From here the program is destroyed on every path.
    let result = (|| {
        // SAFETY: `program` was made above; `pointers` holds `count`
        // NUL-terminated options that live through the call.
        let status = unsafe { compile_program(program, count, pointers.as_ptr()) };
        if status != 0 {
            let mut size = 0_usize;
            // SAFETY: `program` is live; `size` is a valid out-pointer.
            unsafe { log_size(program, &mut size) };
            let mut text = vec![0 as c_char; size.max(1)];
            // SAFETY: `text` has the `size` bytes NVRTC asked for.
            unsafe { log(program, text.as_mut_ptr()) };
            let bytes: Vec<u8> = text
                .iter()
                .take_while(|&&byte| byte != 0)
                .map(|&byte| byte as u8)
                .collect();
            return Err(failed(format!(
                "the kernels did not compile ({status}): {}",
                String::from_utf8_lossy(&bytes)
            )));
        }
        let mut size = 0_usize;
        // SAFETY: `program` is live and compiled; `size` is an out-pointer.
        let status = unsafe { cubin_size(program, &mut size) };
        if status != 0 || size == 0 {
            return Err(failed(format!("nvrtcGetCUBINSize failed with {status}")));
        }
        let mut code = vec![0 as c_char; size];
        // SAFETY: `code` has the `size` bytes NVRTC reported.
        let status = unsafe { cubin(program, code.as_mut_ptr()) };
        if status != 0 {
            return Err(failed(format!("nvrtcGetCUBIN failed with {status}")));
        }
        Ok(code.into_iter().map(|byte| byte as u8).collect())
    })();
    // SAFETY: `program` was made by `create` and is destroyed once, here.
    unsafe { destroy(&mut program) };
    drop(library);
    result
}
