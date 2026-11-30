//! What can go wrong in the CUDA back end.

/// Why the GPU could not do what was asked.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum CudaError {
    /// The crate was built without its `cuda` feature.
    #[error("built without the `cuda` feature")]
    NotBuilt,
    /// No usable NVIDIA driver or device.
    #[error("no CUDA device: {0}")]
    NoDevice(String),
    /// A library the back end needs could not be loaded.
    #[error("could not load {library}: {reason}")]
    Library { library: String, reason: String },
    /// A size does not fit the library's index type.
    #[error("{what} ({value}) is too large for the GPU solver")]
    TooLarge { what: &'static str, value: usize },
    /// The matrix pattern given is malformed.
    #[error("invalid matrix pattern: {0}")]
    InvalidPattern(String),
    /// A slice has the wrong length.
    #[error("{what} has {found} entries, {expected} expected")]
    WrongLength {
        what: &'static str,
        expected: usize,
        found: usize,
    },
    /// The driver reported an error.
    #[error("CUDA driver: {0}")]
    Driver(String),
    /// cuDSS reported an error status.
    #[error("cuDSS {call} failed with status {status}")]
    Cudss { call: &'static str, status: i32 },
}
