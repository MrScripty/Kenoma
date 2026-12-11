//! Which hardware factorises the tissue's stiffness: the CPU (`faer`, the
//! reference) or, in builds with the `cuda` feature, an NVIDIA GPU (cuDSS,
//! through the `biomech_cuda` crate).
//!
//! The choice is process-wide and is read when a pattern is analysed
//! ([`super::direct::DirectSolver`]): every search, whichever system it
//! solves, uses the back end selected when its stiffness's pattern was last
//! analysed. It starts as `KENOMA_SOLVER` says (`cpu`, the default, or
//! `cuda`) and can be changed by [`select`], as the desktop application's
//! selector does.
//!
//! The CPU back end is the reference, and is unchanged bit for bit by the
//! existence of the other. The GPU factorises in double precision too, and
//! decides positive definiteness the same way (the factorisation stops at a
//! pivot that is not positive), but it eliminates the unknowns in its own
//! order and sums in its own order, so its steps agree with the CPU's to
//! rounding (about 10⁻¹³ relative), not bit for bit. The tissue's searches
//! amplify any such difference into a different path to a balance of the
//! same test (issue I46; report P20), so a curl on the GPU is judged against
//! the CPU's reproducibility band, not frame by frame
//! (`docs/plans/accurate-arm-baseline/reports/gpu1-cuda-solver.md`).
//!
//! When the GPU back end is asked for and cannot run (a build without the
//! `cuda` feature, no device, no cuDSS library), the CPU is used and the
//! reason is printed once to standard error.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::OnceLock;

/// The environment variable that selects the back end at start.
pub const SOLVER_VARIABLE: &str = "KENOMA_SOLVER";

/// Where the tissue's sparse linear systems are factorised and solved.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SolverBackend {
    /// `faer`'s sparse Cholesky on one CPU thread: the reference.
    #[default]
    Cpu,
    /// cuDSS's sparse Cholesky on an NVIDIA GPU, in double precision.
    Cuda,
}

impl SolverBackend {
    /// Every back end, in the order a selector lists them.
    pub const ALL: [SolverBackend; 2] = [SolverBackend::Cpu, SolverBackend::Cuda];

    /// The name `KENOMA_SOLVER` takes.
    pub fn name(self) -> &'static str {
        match self {
            SolverBackend::Cpu => "cpu",
            SolverBackend::Cuda => "cuda",
        }
    }

    /// A short label for a user interface.
    pub fn label(self) -> &'static str {
        match self {
            SolverBackend::Cpu => "CPU (faer)",
            SolverBackend::Cuda => "GPU (CUDA, cuDSS)",
        }
    }

    /// The back end a name stands for, ignoring case; `None` for a name
    /// that is neither.
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "cpu" => Some(SolverBackend::Cpu),
            "cuda" | "gpu" => Some(SolverBackend::Cuda),
            _ => None,
        }
    }
}

/// The environment variable that sets [`cuda_min_unknowns`].
pub const MIN_UNKNOWNS_VARIABLE: &str = "KENOMA_CUDA_MIN_UNKNOWNS";

/// Patterns with fewer free coordinates than this are factorised on the
/// CPU even when the GPU is selected **(judgement)**: below it the GPU's
/// fixed costs (an analysis takes cuDSS 4–90 ms, a factorisation at least
/// about 0.3 ms) exceed the CPU's whole work (a few milliseconds on the
/// book's laboratories). The curl's tissue has about 12,000.
pub const DEFAULT_CUDA_MIN_UNKNOWNS: usize = 4_000;

/// The size from which the GPU factorises when selected:
/// `KENOMA_CUDA_MIN_UNKNOWNS` (0 sends every pattern to the GPU, as the
/// GPU's test runs do), else [`DEFAULT_CUDA_MIN_UNKNOWNS`].
pub fn cuda_min_unknowns() -> usize {
    static MINIMUM: OnceLock<usize> = OnceLock::new();
    *MINIMUM.get_or_init(|| {
        std::env::var(MIN_UNKNOWNS_VARIABLE)
            .ok()
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(DEFAULT_CUDA_MIN_UNKNOWNS)
    })
}

/// Why a back end cannot be selected.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum BackendError {
    /// The GPU back end cannot run here.
    #[error("the CUDA back end is unavailable: {0}")]
    Unavailable(String),
    /// `KENOMA_SOLVER` names no back end.
    #[error("{SOLVER_VARIABLE}={0} names no solver back end (cpu or cuda)")]
    Unknown(String),
}

const UNSET: u8 = 0;
const CPU: u8 = 1;
const CUDA: u8 = 2;

static SELECTED: AtomicU8 = AtomicU8::new(UNSET);

/// Whether the GPU back end can run here: the device's description, or why
/// not. Found once per process.
pub fn cuda_status() -> Result<String, BackendError> {
    static STATUS: OnceLock<Result<String, BackendError>> = OnceLock::new();
    STATUS.get_or_init(probe_cuda).clone()
}

#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
fn probe_cuda() -> Result<String, BackendError> {
    biomech_cuda::device()
        .map(|device| device.describe())
        .map_err(|error| BackendError::Unavailable(error.to_string()))
}

#[cfg(not(all(feature = "cuda", not(target_arch = "wasm32"))))]
fn probe_cuda() -> Result<String, BackendError> {
    Err(BackendError::Unavailable(
        "this build has no `cuda` feature".into(),
    ))
}

thread_local! {
    /// A back end fixed on this thread by [`on_this_thread`].
    static THIS_THREAD: std::cell::Cell<Option<SolverBackend>> = const { std::cell::Cell::new(None) };
}

/// Runs `work` with `backend` selected for the analyses made on this
/// thread, whatever the process-wide choice; for a check of one back end's
/// own arithmetic (a CPU factor compared bit for bit with `faer`'s) that
/// must not follow `KENOMA_SOLVER`.
pub fn on_this_thread<T>(backend: SolverBackend, work: impl FnOnce() -> T) -> T {
    let before = THIS_THREAD.with(|cell| cell.replace(Some(backend)));
    let value = work();
    THIS_THREAD.with(|cell| cell.set(before));
    value
}

/// The back end selected now. On first use it is the one `KENOMA_SOLVER`
/// names, or the CPU if it names none, or names the GPU and the GPU cannot
/// run (the reason is printed once to standard error).
pub fn selected() -> SolverBackend {
    if let Some(backend) = THIS_THREAD.with(std::cell::Cell::get) {
        return backend;
    }
    match SELECTED.load(Ordering::Relaxed) {
        CPU => SolverBackend::Cpu,
        CUDA => SolverBackend::Cuda,
        _ => {
            let backend = from_environment();
            // Another thread may have selected meanwhile; its choice stands.
            let _ = SELECTED.compare_exchange(
                UNSET,
                code(backend),
                Ordering::Relaxed,
                Ordering::Relaxed,
            );
            match SELECTED.load(Ordering::Relaxed) {
                CUDA => SolverBackend::Cuda,
                _ => SolverBackend::Cpu,
            }
        }
    }
}

fn code(backend: SolverBackend) -> u8 {
    match backend {
        SolverBackend::Cpu => CPU,
        SolverBackend::Cuda => CUDA,
    }
}

fn from_environment() -> SolverBackend {
    let Ok(name) = std::env::var(SOLVER_VARIABLE) else {
        return SolverBackend::Cpu;
    };
    let wanted = match SolverBackend::parse(&name) {
        Some(backend) => backend,
        None => {
            eprintln!("{}; solving on the CPU", BackendError::Unknown(name));
            return SolverBackend::Cpu;
        }
    };
    match check(wanted) {
        Ok(()) => {
            if wanted == SolverBackend::Cuda {
                if let Ok(device) = cuda_status() {
                    eprintln!(
                        "{SOLVER_VARIABLE}=cuda: the tissue's factorisations run on {device}"
                    );
                }
            }
            wanted
        }
        Err(error) => {
            eprintln!(
                "{SOLVER_VARIABLE}={}: {error}; solving on the CPU",
                wanted.name()
            );
            SolverBackend::Cpu
        }
    }
}

/// The GPU back end's work so far in this process (host layouts and
/// gathers; the device's analyses, factorisations and solves, with their
/// copies), or `None` in a build without the `cuda` feature.
pub fn cuda_work() -> Option<String> {
    #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
    {
        Some(format!(
            "{}; {}\n{}",
            super::direct::gpu_work(),
            super::system::device_work(),
            super::host_phases::describe_total()
        ))
    }
    #[cfg(not(all(feature = "cuda", not(target_arch = "wasm32"))))]
    {
        None
    }
}

/// Evaluations of a system's bricks made on the GPU so far in this process
/// (lane GPU2); zero without the `cuda` feature.
pub fn cuda_evaluations() -> u64 {
    #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
    {
        super::system::device_evaluations()
    }
    #[cfg(not(all(feature = "cuda", not(target_arch = "wasm32"))))]
    {
        0
    }
}

/// Whether `backend` can run here.
pub fn check(backend: SolverBackend) -> Result<(), BackendError> {
    match backend {
        SolverBackend::Cpu => Ok(()),
        SolverBackend::Cuda => cuda_status().map(|_| ()),
    }
}

/// The back ends that can run here, the CPU first.
pub fn available() -> Vec<SolverBackend> {
    SolverBackend::ALL
        .into_iter()
        .filter(|&backend| check(backend).is_ok())
        .collect()
}

/// Selects `backend` for every pattern analysed from now on; an error, and
/// the selection unchanged, when it cannot run here.
pub fn select(backend: SolverBackend) -> Result<(), BackendError> {
    check(backend)?;
    SELECTED.store(code(backend), Ordering::Relaxed);
    Ok(())
}

/// The environment variable that selects the GPU's factor precision at
/// start ([`GpuPrecision`]).
pub const PRECISION_VARIABLE: &str = "KENOMA_CUDA_PRECISION";

/// The precision of the GPU back end's factors (lane GPU3). The tissue's
/// matrices, residuals and forces are formed in double precision in
/// either; only the factor differs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GpuPrecision {
    /// Factors in double precision, as the CPU's: the reference.
    #[default]
    Double,
    /// Factors in single precision, each solve refined in double from the
    /// matrix in double, falling back on a factor in double when the
    /// refinement does not settle (`biomech_cuda`'s `mixed` module). Whether
    /// a matrix is positive definite is decided by the factor in single
    /// precision.
    Mixed,
}

impl GpuPrecision {
    /// Both, in the order a selector lists them.
    pub const ALL: [GpuPrecision; 2] = [GpuPrecision::Double, GpuPrecision::Mixed];

    /// The name `KENOMA_CUDA_PRECISION` takes.
    pub fn name(self) -> &'static str {
        match self {
            GpuPrecision::Double => "double",
            GpuPrecision::Mixed => "mixed",
        }
    }

    /// The precision a name stands for, ignoring case.
    pub fn parse(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "double" | "f64" => Some(GpuPrecision::Double),
            "mixed" | "single" | "f32" => Some(GpuPrecision::Mixed),
            _ => None,
        }
    }
}

static PRECISION: AtomicU8 = AtomicU8::new(UNSET);

/// The GPU factors' precision for patterns analysed from now on: as
/// [`select_precision`] set it, else as `KENOMA_CUDA_PRECISION` says, else
/// [`GpuPrecision::Double`].
pub fn gpu_precision() -> GpuPrecision {
    match PRECISION.load(Ordering::Relaxed) {
        1 => GpuPrecision::Double,
        2 => GpuPrecision::Mixed,
        _ => {
            let chosen = std::env::var(PRECISION_VARIABLE)
                .ok()
                .and_then(|name| GpuPrecision::parse(&name))
                .unwrap_or_default();
            let _ = PRECISION.compare_exchange(
                UNSET,
                precision_code(chosen),
                Ordering::Relaxed,
                Ordering::Relaxed,
            );
            chosen
        }
    }
}

fn precision_code(precision: GpuPrecision) -> u8 {
    match precision {
        GpuPrecision::Double => 1,
        GpuPrecision::Mixed => 2,
    }
}

/// Selects the GPU factors' precision for every pattern analysed from now
/// on.
pub fn select_precision(precision: GpuPrecision) {
    PRECISION.store(precision_code(precision), Ordering::Relaxed);
}

/// Lane GPU9: which of the CUDA back end's transfer-saving paths an
/// evaluation on the device takes. Each keeps on the device what would
/// otherwise be copied back or up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DevicePaths {
    /// The Prony laws' and the viscosity's forces added to the nodes on the
    /// device, in the host's order (each brick's 24 forces no longer
    /// copied back): the host's sums bit for bit. `KENOMA_CUDA_NODE_SUMS=host`
    /// turns it off; on by default.
    pub node_sums: bool,
    /// The aggregates' node vectors made on the device from each brick's
    /// volume derivative (neither copied): the host's sums bit for bit.
    /// `KENOMA_CUDA_VECTORS=host` turns it off; on by default.
    pub vectors: bool,
    /// The Prony term's scaled fibre laws evaluated on the device (not
    /// copied up, and the fibre stretches not copied back): the device's
    /// `exp` may differ from the host's by an ulp, so the path is not the
    /// host's to the bit. `KENOMA_CUDA_PRONY_FIBRES=device` turns it on;
    /// off by default.
    pub prony_fibres: bool,
    /// Each brick's volume ratio formed on the device (its Gauss points'
    /// volume ratios no longer copied back): the host's sums bit for bit.
    /// `KENOMA_CUDA_VOLUME_RATIOS=host` turns it off; on by default.
    pub volume_ratios: bool,
}

/// The variables [`device_paths`] reads.
pub const NODE_SUMS_VARIABLE: &str = "KENOMA_CUDA_NODE_SUMS";
/// See [`DevicePaths::vectors`].
pub const VECTORS_VARIABLE: &str = "KENOMA_CUDA_VECTORS";
/// See [`DevicePaths::prony_fibres`].
pub const PRONY_FIBRES_VARIABLE: &str = "KENOMA_CUDA_PRONY_FIBRES";
/// See [`DevicePaths::volume_ratios`].
pub const VOLUME_RATIOS_VARIABLE: &str = "KENOMA_CUDA_VOLUME_RATIOS";

impl DevicePaths {
    /// The paths the variables ask for (each its default when unset).
    pub fn from_environment() -> Self {
        let read = |name: &str| {
            std::env::var(name)
                .map(|value| value.trim().to_ascii_lowercase())
                .unwrap_or_default()
        };
        let host = |name: &str| matches!(read(name).as_str(), "host" | "off" | "0" | "no");
        Self {
            node_sums: !host(NODE_SUMS_VARIABLE),
            vectors: !host(VECTORS_VARIABLE),
            prony_fibres: matches!(
                read(PRONY_FIBRES_VARIABLE).as_str(),
                "device" | "on" | "1" | "yes"
            ),
            volume_ratios: !host(VOLUME_RATIOS_VARIABLE),
        }
    }

    fn code(self) -> u8 {
        0x80 | u8::from(self.node_sums)
            | (u8::from(self.vectors) << 1)
            | (u8::from(self.prony_fibres) << 2)
            | (u8::from(self.volume_ratios) << 3)
    }

    fn from_code(code: u8) -> Self {
        Self {
            node_sums: code & 1 != 0,
            vectors: code & 2 != 0,
            prony_fibres: code & 4 != 0,
            volume_ratios: code & 8 != 0,
        }
    }
}

static PATHS: AtomicU8 = AtomicU8::new(UNSET);

/// The device paths in use: as [`select_device_paths`] set them, else as
/// the variables say ([`DevicePaths::from_environment`]).
pub fn device_paths() -> DevicePaths {
    match PATHS.load(Ordering::Relaxed) {
        UNSET => {
            let chosen = DevicePaths::from_environment();
            let _ =
                PATHS.compare_exchange(UNSET, chosen.code(), Ordering::Relaxed, Ordering::Relaxed);
            chosen
        }
        code => DevicePaths::from_code(code),
    }
}

/// Sets the device paths for every evaluation from now on (`None`: as the
/// variables say). For comparing the paths in one process.
pub fn select_device_paths(paths: Option<DevicePaths>) {
    let code = paths.unwrap_or_else(DevicePaths::from_environment).code();
    PATHS.store(code, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_parse_back_to_their_back_end() {
        for backend in SolverBackend::ALL {
            assert_eq!(SolverBackend::parse(backend.name()), Some(backend));
        }
        assert_eq!(SolverBackend::parse(" GPU "), Some(SolverBackend::Cuda));
        assert_eq!(SolverBackend::parse("metal"), None);
    }

    #[test]
    fn the_cpu_is_always_available() {
        assert!(check(SolverBackend::Cpu).is_ok());
        assert_eq!(available().first(), Some(&SolverBackend::Cpu));
    }

    #[cfg(not(feature = "cuda"))]
    #[test]
    fn without_the_feature_the_gpu_is_refused_with_its_reason() {
        let Err(BackendError::Unavailable(reason)) = select(SolverBackend::Cuda) else {
            panic!("the GPU back end is refused without the feature");
        };
        assert!(reason.contains("cuda"));
    }
}
