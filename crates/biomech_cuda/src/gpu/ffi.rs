//! The foreign functions of cuDSS (NVIDIA's direct sparse solver), loaded
//! from its shared library at run time, and safe owners of its objects.
//!
//! This is the crate's only unsafe code. Its invariants:
//!
//! - **The library outlives every object.** [`Cudss`] holds the loaded
//!   library and its function pointers. It lives in the process-wide
//!   [`super::Device`] (a `static`), so every wrapper below borrows it for
//!   `'static` and the library is never unloaded while one exists.
//! - **Each object is destroyed once, by its owner.** [`Handle`], [`Config`],
//!   [`Data`] and [`Matrix`] each own one cuDSS object, made by its `new` and
//!   destroyed by its `Drop`. A [`Data`] and a [`Matrix`] are destroyed
//!   before the [`Handle`] they were made with: they borrow it.
//! - **Device memory outlives the matrices that point at it.** A [`Matrix`]
//!   is made from [`CudaSlice`]s it takes ownership of, so the memory cuDSS
//!   reads and writes stays allocated until the matrix is destroyed.
//! - **One thread at a time.** cuDSS objects are not safe to use from two
//!   threads at once. The wrappers are `Send` (cuDSS allows use from any
//!   thread, one at a time) but not `Sync`; [`super::cholesky`] keeps them
//!   behind a mutex.
//! - **One stream.** Every call on a handle is ordered on the stream the
//!   handle was given; memory is written and read through the same stream,
//!   which orders the copies with cuDSS's work.

#![allow(unsafe_code)]

use std::ffi::{c_int, c_void};
use std::path::Path;
use std::sync::Arc;

use cudarc::driver::{sys::CUstream, CudaSlice, CudaStream, DevicePtrMut};
use libloading::Library;

use crate::CudaError;

type Status = c_int;
type RawHandle = *mut c_void;
type RawConfig = *mut c_void;
type RawData = *mut c_void;
type RawMatrix = *mut c_void;

/// `cudaDataType_t` values (`library_types.h`).
const CUDA_R_64F: c_int = 1;
const CUDA_R_32F: c_int = 0;
const CUDA_R_32I: c_int = 10;

/// `cudssMatrixType_t`: symmetric positive definite.
const MTYPE_SPD: c_int = 3;
/// `cudssMatrixViewType_t`: the upper triangle is given.
const MVIEW_UPPER: c_int = 2;
/// `cudssIndexBase_t`.
const BASE_ZERO: c_int = 0;
/// `cudssLayout_t`.
const LAYOUT_COL_MAJOR: c_int = 0;

/// `cudssPhase_t`.
pub(super) const PHASE_ANALYSIS: c_int = 0b11;
pub(super) const PHASE_FACTORIZATION: c_int = 1 << 2;
pub(super) const PHASE_SOLVE: c_int = 0b11_1111 << 4;

/// `cudssConfigParam_t`.
#[derive(Clone, Copy, Debug)]
#[repr(i32)]
pub(super) enum ConfigParam {
    DeterministicMode = 24,
}

/// `cudssDataParam_t`.
#[derive(Clone, Copy, Debug)]
#[repr(i32)]
pub(super) enum DataParam {
    Info = 0,
    LuNnz = 1,
    PermReorderRow = 4,
    UserPerm = 9,
}

type ConfigSet = unsafe extern "C" fn(RawConfig, c_int, *const c_void, usize) -> Status;
type DataSet = unsafe extern "C" fn(RawHandle, RawData, c_int, *const c_void, usize) -> Status;
type DataGet =
    unsafe extern "C" fn(RawHandle, RawData, c_int, *mut c_void, usize, *mut usize) -> Status;
type Execute = unsafe extern "C" fn(
    RawHandle,
    c_int,
    RawConfig,
    RawData,
    RawMatrix,
    RawMatrix,
    RawMatrix,
) -> Status;
type SetStream = unsafe extern "C" fn(RawHandle, CUstream) -> Status;
type ConfigCreate = unsafe extern "C" fn(*mut RawConfig) -> Status;
type ConfigDestroy = unsafe extern "C" fn(RawConfig) -> Status;
type DataCreate = unsafe extern "C" fn(RawHandle, *mut RawData) -> Status;
type DataDestroy = unsafe extern "C" fn(RawHandle, RawData) -> Status;
type Create = unsafe extern "C" fn(*mut RawHandle) -> Status;
type Destroy = unsafe extern "C" fn(RawHandle) -> Status;
type MatrixCreateDn =
    unsafe extern "C" fn(*mut RawMatrix, i64, i64, i64, *mut c_void, c_int, c_int) -> Status;
type MatrixCreateCsr = unsafe extern "C" fn(
    *mut RawMatrix,
    i64,
    i64,
    i64,
    *mut c_void,
    *mut c_void,
    *mut c_void,
    *mut c_void,
    c_int,
    c_int,
    c_int,
    c_int,
    c_int,
    c_int,
) -> Status;
type MatrixDestroy = unsafe extern "C" fn(RawMatrix) -> Status;

/// The loaded cuDSS library and the functions used from it.
pub(crate) struct Cudss {
    config_set: ConfigSet,
    data_set: DataSet,
    data_get: DataGet,
    execute: Execute,
    set_stream: SetStream,
    config_create: ConfigCreate,
    config_destroy: ConfigDestroy,
    data_create: DataCreate,
    data_destroy: DataDestroy,
    create: Create,
    destroy: Destroy,
    matrix_create_dn: MatrixCreateDn,
    matrix_create_csr: MatrixCreateCsr,
    matrix_destroy: MatrixDestroy,
    /// Kept loaded for as long as the function pointers above are used.
    _library: Library,
}

impl Cudss {
    /// Loads cuDSS from `path` (a file, or a bare name for the system's
    /// library search).
    pub(super) fn load(path: &Path) -> Result<Self, CudaError> {
        let failed = |reason: String| CudaError::Library {
            library: path.display().to_string(),
            reason,
        };
        // SAFETY: loading a shared library runs its initialisers. cuDSS's
        // are NVIDIA's own and have no preconditions on the caller; the
        // library is not unloaded while any function taken from it can be
        // called (it is kept in `_library`, see the module's invariants).
        let library = unsafe { Library::new(path) }.map_err(|error| failed(error.to_string()))?;
        macro_rules! symbol {
            ($name:literal, $type:ty) => {{
                // SAFETY: the symbol is looked up by its exported C name and
                // given the signature `cudss.h` (cuDSS 1.0) declares for it;
                // `CUDSSAPI` is the C calling convention on Linux.
                let symbol = unsafe { library.get::<$type>($name) }
                    .map_err(|error| failed(error.to_string()))?;
                *symbol
            }};
        }
        Ok(Self {
            config_set: symbol!(b"cudssConfigSet\0", ConfigSet),
            data_set: symbol!(b"cudssDataSet\0", DataSet),
            data_get: symbol!(b"cudssDataGet\0", DataGet),
            execute: symbol!(b"cudssExecute\0", Execute),
            set_stream: symbol!(b"cudssSetStream\0", SetStream),
            config_create: symbol!(b"cudssConfigCreate\0", ConfigCreate),
            config_destroy: symbol!(b"cudssConfigDestroy\0", ConfigDestroy),
            data_create: symbol!(b"cudssDataCreate\0", DataCreate),
            data_destroy: symbol!(b"cudssDataDestroy\0", DataDestroy),
            create: symbol!(b"cudssCreate\0", Create),
            destroy: symbol!(b"cudssDestroy\0", Destroy),
            matrix_create_dn: symbol!(b"cudssMatrixCreateDn\0", MatrixCreateDn),
            matrix_create_csr: symbol!(b"cudssMatrixCreateCsr\0", MatrixCreateCsr),
            matrix_destroy: symbol!(b"cudssMatrixDestroy\0", MatrixDestroy),
            _library: library,
        })
    }
}

fn check(call: &'static str, status: Status) -> Result<(), CudaError> {
    if status == 0 {
        Ok(())
    } else {
        Err(CudaError::Cudss { call, status })
    }
}

/// A cuDSS library handle, its work ordered on one stream.
pub(super) struct Handle {
    cudss: &'static Cudss,
    raw: RawHandle,
    stream: Arc<CudaStream>,
}

// SAFETY: a cuDSS handle may be used from any thread, provided no two
// threads use it at once; `Handle` is not `Sync`, and its users keep it
// behind a mutex (module invariants).
unsafe impl Send for Handle {}

impl Handle {
    /// A handle whose work is ordered on `stream`.
    pub(super) fn new(cudss: &'static Cudss, stream: Arc<CudaStream>) -> Result<Self, CudaError> {
        let mut raw: RawHandle = std::ptr::null_mut();
        // SAFETY: `raw` is a valid place for the handle cuDSS writes.
        check("cudssCreate", unsafe { (cudss.create)(&mut raw) })?;
        let handle = Self { cudss, raw, stream };
        // SAFETY: `handle.raw` was just made by `cudssCreate`; the stream
        // belongs to the context current on this thread, which `stream`
        // keeps alive as long as the handle.
        check("cudssSetStream", unsafe {
            (cudss.set_stream)(handle.raw, handle.stream.cu_stream())
        })?;
        Ok(handle)
    }

    pub(super) fn stream(&self) -> &Arc<CudaStream> {
        &self.stream
    }

    /// Runs `phase` on `data` for `matrix`, with `solution` and `rhs`.
    pub(super) fn execute(
        &self,
        phase: c_int,
        config: &Config,
        data: &Data,
        matrix: &Matrix,
        solution: &Matrix,
        rhs: &Matrix,
    ) -> Result<(), CudaError> {
        // SAFETY: every object was made by this library and is alive
        // (borrowed here); `data` was made with this handle; the matrices'
        // device memory is owned by them (module invariants). The phase is
        // one of the `cudssPhase_t` values above.
        check("cudssExecute", unsafe {
            (self.cudss.execute)(
                self.raw,
                phase,
                config.raw,
                data.raw,
                matrix.raw,
                solution.raw,
                rhs.raw,
            )
        })
    }

    /// Reads an `i32` parameter of `data`, such as [`DataParam::Info`]
    /// (positive when a factorisation met a pivot that is not positive).
    pub(super) fn data_get_i32(&self, data: &Data, param: DataParam) -> Result<i32, CudaError> {
        let mut value: i32 = 0;
        let mut written: usize = 0;
        // SAFETY: `value` is a valid place of the size given; `data` was
        // made with this handle and is alive.
        check("cudssDataGet", unsafe {
            (self.cudss.data_get)(
                self.raw,
                data.raw,
                param as c_int,
                (&mut value as *mut i32).cast(),
                std::mem::size_of::<i32>(),
                &mut written,
            )
        })?;
        Ok(value)
    }

    /// Reads an `i64` parameter of `data`, such as [`DataParam::LuNnz`].
    pub(super) fn data_get_i64(&self, data: &Data, param: DataParam) -> Result<i64, CudaError> {
        let mut value: i64 = 0;
        let mut written: usize = 0;
        // SAFETY: as for `data_get_i32`, with an `i64` place.
        check("cudssDataGet", unsafe {
            (self.cudss.data_get)(
                self.raw,
                data.raw,
                param as c_int,
                (&mut value as *mut i64).cast(),
                std::mem::size_of::<i64>(),
                &mut written,
            )
        })?;
        Ok(value)
    }

    /// Reads an `i32` array parameter of `data` into `values`, such as
    /// [`DataParam::PermReorderRow`] (the order of elimination cuDSS chose).
    pub(super) fn data_get_i32s(
        &self,
        data: &Data,
        param: DataParam,
        values: &mut [i32],
    ) -> Result<(), CudaError> {
        let mut written: usize = 0;
        // SAFETY: the pointer and size describe `values`, a live, writable
        // host array of `i32`; cuDSS writes at most that many bytes; `data`
        // was made with this handle and is alive.
        check("cudssDataGet", unsafe {
            (self.cudss.data_get)(
                self.raw,
                data.raw,
                param as c_int,
                values.as_mut_ptr().cast(),
                std::mem::size_of_val(values),
                &mut written,
            )
        })
    }

    /// Sets `data`'s error indicator ([`DataParam::Info`]) to zero. cuDSS
    /// keeps it set after a failed factorisation until it is reset.
    pub(super) fn reset_info(&self, data: &Data) -> Result<(), CudaError> {
        let zero: i32 = 0;
        // SAFETY: the pointer and size describe `zero`, a live `i32`, which
        // cuDSS copies; `data` was made with this handle and is alive.
        check("cudssDataSet", unsafe {
            (self.cudss.data_set)(
                self.raw,
                data.raw,
                DataParam::Info as c_int,
                (&zero as *const i32).cast(),
                std::mem::size_of::<i32>(),
            )
        })
    }

    /// Gives `data` the order of elimination `permutation` (cuDSS copies
    /// it): `permutation[k]` is the unknown eliminated `k`-th.
    pub(super) fn data_set_permutation(
        &self,
        data: &Data,
        permutation: &[i32],
    ) -> Result<(), CudaError> {
        // SAFETY: the pointer and size describe `permutation`, a live host
        // array of `i32`, which cuDSS copies before returning; `data` was
        // made with this handle and is alive.
        check("cudssDataSet", unsafe {
            (self.cudss.data_set)(
                self.raw,
                data.raw,
                DataParam::UserPerm as c_int,
                permutation.as_ptr().cast(),
                std::mem::size_of_val(permutation),
            )
        })
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: made by `cudssCreate`, destroyed once; every `Data` and
        // `Matrix` made with it borrows it, so they are gone.
        let _ = unsafe { (self.cudss.destroy)(self.raw) };
    }
}

/// The settings of a factorisation.
pub(super) struct Config {
    cudss: &'static Cudss,
    raw: RawConfig,
}

// SAFETY: as for `Handle`.
unsafe impl Send for Config {}

impl Config {
    pub(super) fn new(cudss: &'static Cudss) -> Result<Self, CudaError> {
        let mut raw: RawConfig = std::ptr::null_mut();
        // SAFETY: `raw` is a valid place for the object cuDSS writes.
        check("cudssConfigCreate", unsafe {
            (cudss.config_create)(&mut raw)
        })?;
        Ok(Self { cudss, raw })
    }

    /// Sets an `i32` (C `int` or enum) setting.
    pub(super) fn set_i32(&mut self, param: ConfigParam, value: i32) -> Result<(), CudaError> {
        // SAFETY: the pointer and size describe `value`, a live `i32`, which
        // cuDSS copies; the parameters set this way are `int` or enums.
        check("cudssConfigSet", unsafe {
            (self.cudss.config_set)(
                self.raw,
                param as c_int,
                (&value as *const i32).cast(),
                std::mem::size_of::<i32>(),
            )
        })
    }
}

impl Drop for Config {
    fn drop(&mut self) {
        // SAFETY: made by `cudssConfigCreate`, destroyed once.
        let _ = unsafe { (self.cudss.config_destroy)(self.raw) };
    }
}

/// What a factorisation keeps: its analysis and its factor.
pub(super) struct Data {
    cudss: &'static Cudss,
    handle: RawHandle,
    raw: RawData,
}

// SAFETY: as for `Handle`.
unsafe impl Send for Data {}

impl Data {
    /// Made with `handle`, which must outlive it (its owner drops the data
    /// first).
    pub(super) fn new(handle: &Handle) -> Result<Self, CudaError> {
        let mut raw: RawData = std::ptr::null_mut();
        // SAFETY: `handle` is alive; `raw` is a valid place for the object.
        check("cudssDataCreate", unsafe {
            (handle.cudss.data_create)(handle.raw, &mut raw)
        })?;
        Ok(Self {
            cudss: handle.cudss,
            handle: handle.raw,
            raw,
        })
    }
}

impl Drop for Data {
    fn drop(&mut self) {
        // SAFETY: made by `cudssDataCreate` with `self.handle`, which its
        // owner keeps alive until after this (module invariants).
        let _ = unsafe { (self.cudss.data_destroy)(self.handle, self.raw) };
    }
}

/// A matrix's values on the device, in double or single precision.
pub(super) enum Values {
    Double(CudaSlice<f64>),
    Single(CudaSlice<f32>),
}

impl Values {
    /// `count` zeros, in double precision unless `single`.
    pub(super) fn zeros(
        stream: &Arc<CudaStream>,
        count: usize,
        single: bool,
    ) -> Result<Self, cudarc::driver::DriverError> {
        Ok(if single {
            Values::Single(stream.alloc_zeros(count)?)
        } else {
            Values::Double(stream.alloc_zeros(count)?)
        })
    }

    fn len(&self) -> usize {
        match self {
            Values::Double(values) => values.len(),
            Values::Single(values) => values.len(),
        }
    }

    /// The `cudaDataType_t` and the device address.
    fn describe(&mut self, stream: &Arc<CudaStream>) -> (c_int, u64) {
        match self {
            Values::Double(values) => (CUDA_R_64F, values.device_ptr_mut(stream).0),
            Values::Single(values) => (CUDA_R_32F, values.device_ptr_mut(stream).0),
        }
    }

    /// Copies `host` in, rounded to single precision when the values are.
    pub(super) fn upload(
        &mut self,
        stream: &Arc<CudaStream>,
        host: &[f64],
    ) -> Result<(), cudarc::driver::DriverError> {
        match self {
            Values::Double(values) => stream.memcpy_htod(host, values),
            Values::Single(values) => {
                let rounded: Vec<f32> = host.iter().map(|&value| value as f32).collect();
                stream.memcpy_htod(&rounded, values)
            }
        }
    }

    /// The values, when they are in double precision.
    pub(super) fn double_mut(&mut self) -> Option<&mut CudaSlice<f64>> {
        match self {
            Values::Double(values) => Some(values),
            Values::Single(_) => None,
        }
    }

    /// The values, when they are in single precision.
    pub(super) fn single_mut(&mut self) -> Option<&mut CudaSlice<f32>> {
        match self {
            Values::Double(_) => None,
            Values::Single(values) => Some(values),
        }
    }

    /// Copies the values out into `host`.
    pub(super) fn download(
        &self,
        stream: &Arc<CudaStream>,
        host: &mut [f64],
    ) -> Result<(), cudarc::driver::DriverError> {
        match self {
            Values::Double(values) => stream.memcpy_dtoh(values, host),
            Values::Single(values) => {
                let mut single = vec![0.0_f32; host.len()];
                stream.memcpy_dtoh(values, &mut single)?;
                for (out, value) in host.iter_mut().zip(single) {
                    *out = f64::from(value);
                }
                Ok(())
            }
        }
    }
}

/// The device memory a [`Matrix`] describes, owned by it.
enum Storage {
    Dense(Values),
    /// The row starts and columns are only read by cuDSS; they are owned
    /// here so that they live as long as the matrix.
    Csr {
        _row_start: CudaSlice<i32>,
        _columns: CudaSlice<i32>,
        values: Values,
    },
}

/// A matrix cuDSS reads or writes, with its device memory.
pub(super) struct Matrix {
    cudss: &'static Cudss,
    raw: RawMatrix,
    storage: Storage,
}

// SAFETY: as for `Handle`; the device memory is plain allocations.
unsafe impl Send for Matrix {}

impl Matrix {
    /// A dense column of `values.len()` rows.
    pub(super) fn column(
        cudss: &'static Cudss,
        stream: &Arc<CudaStream>,
        mut values: Values,
    ) -> Result<Self, CudaError> {
        let rows = i64::try_from(values.len()).map_err(|_| CudaError::TooLarge {
            what: "rows",
            value: values.len(),
        })?;
        let (value_type, pointer) = values.describe(stream);
        let mut raw: RawMatrix = std::ptr::null_mut();
        // SAFETY: `pointer` is the start of `values`, `rows` numbers of the
        // type `value_type` names long, allocated on this context and owned
        // by the matrix made here (module invariants); the leading
        // dimension is the row count.
        check("cudssMatrixCreateDn", unsafe {
            (cudss.matrix_create_dn)(
                &mut raw,
                rows,
                1,
                rows,
                pointer as *mut c_void,
                value_type,
                LAYOUT_COL_MAJOR,
            )
        })?;
        Ok(Self {
            cudss,
            raw,
            storage: Storage::Dense(values),
        })
    }

    /// The upper triangle of a symmetric positive definite `n × n` matrix
    /// in compressed rows: row `i`'s columns are `columns[row_start[i] ..
    /// row_start[i + 1]]`, its values `values` at the same places. (The
    /// lower triangle in compressed columns is the same arrays.) The caller
    /// has checked the arrays: `n + 1` row starts from 0 to `nnz`, `nnz`
    /// columns and values, every column in `i..n` for row `i`.
    pub(super) fn upper_csr(
        cudss: &'static Cudss,
        stream: &Arc<CudaStream>,
        n: i64,
        mut row_start: CudaSlice<i32>,
        mut columns: CudaSlice<i32>,
        mut values: Values,
    ) -> Result<Self, CudaError> {
        let nnz = i64::try_from(values.len()).map_err(|_| CudaError::TooLarge {
            what: "entries",
            value: values.len(),
        })?;
        let rows_ok = i64::try_from(row_start.len()).ok() == n.checked_add(1);
        if !rows_ok || columns.len() != values.len() {
            return Err(CudaError::InvalidPattern(
                "row starts or columns do not fit the matrix".into(),
            ));
        }
        let (starts, cols) = {
            let (starts, _a) = row_start.device_ptr_mut(stream);
            let (cols, _b) = columns.device_ptr_mut(stream);
            (starts, cols)
        };
        let (value_type, vals) = values.describe(stream);
        let mut raw: RawMatrix = std::ptr::null_mut();
        // SAFETY: the three pointers are the starts of device arrays of
        // `n + 1` and `nnz` (twice) elements of the types named, on this
        // context, owned by the matrix made here (module invariants); a
        // null row end tells cuDSS to read each row's end from the next
        // row's start.
        check("cudssMatrixCreateCsr", unsafe {
            (cudss.matrix_create_csr)(
                &mut raw,
                n,
                n,
                nnz,
                starts as *mut c_void,
                std::ptr::null_mut(),
                cols as *mut c_void,
                vals as *mut c_void,
                CUDA_R_32I,
                CUDA_R_32I,
                value_type,
                MTYPE_SPD,
                MVIEW_UPPER,
                BASE_ZERO,
            )
        })?;
        Ok(Self {
            cudss,
            raw,
            storage: Storage::Csr {
                _row_start: row_start,
                _columns: columns,
                values,
            },
        })
    }

    /// The matrix's values (a dense column's entries, or a sparse matrix's
    /// stored values), to copy into or out of on the handle's stream.
    pub(super) fn values_mut(&mut self) -> &mut Values {
        match &mut self.storage {
            Storage::Dense(values) => values,
            Storage::Csr { values, .. } => values,
        }
    }

    pub(super) fn values(&self) -> &Values {
        match &self.storage {
            Storage::Dense(values) => values,
            Storage::Csr { values, .. } => values,
        }
    }
}

impl Drop for Matrix {
    fn drop(&mut self) {
        // SAFETY: made by a `cudssMatrixCreate*`, destroyed once, before
        // its device memory (`storage`, dropped after this).
        let _ = unsafe { (self.cudss.matrix_destroy)(self.raw) };
    }
}
