//! The crate without its `cuda` feature: every entry point reports
//! [`CudaError::NotBuilt`], so callers can fall back to the CPU.

use crate::{CudaError, LowerPattern, Precision};

/// The GPU; never made without the `cuda` feature.
#[derive(Debug)]
pub struct Device {
    _never: std::convert::Infallible,
}

impl Device {
    /// A one-line description of the device.
    pub fn describe(&self) -> String {
        match self._never {}
    }
}

/// The GPU, once found: never, without the `cuda` feature.
pub fn device() -> Result<&'static Device, CudaError> {
    Err(CudaError::NotBuilt)
}

/// A pattern analysed on the GPU; never made without the `cuda` feature.
#[derive(Debug)]
pub struct SparseCholesky {
    _never: std::convert::Infallible,
}

impl SparseCholesky {
    /// Always [`CudaError::NotBuilt`].
    pub fn analyse(
        _device: &'static Device,
        _pattern: LowerPattern<'_>,
        _permutation: Option<&[usize]>,
    ) -> Result<Self, CudaError> {
        Err(CudaError::NotBuilt)
    }

    /// Always [`CudaError::NotBuilt`].
    pub fn analyse_in(
        _device: &'static Device,
        _pattern: LowerPattern<'_>,
        _permutation: Option<&[usize]>,
        _precision: Precision,
    ) -> Result<Self, CudaError> {
        Err(CudaError::NotBuilt)
    }

    /// Never called: no value of this type exists.
    pub fn factorise(&self, _values: &[f64]) -> Result<Option<Factor>, CudaError> {
        match self._never {}
    }

    /// Never called: no value of this type exists.
    pub fn free(&self) -> usize {
        match self._never {}
    }

    /// Never called: no value of this type exists.
    pub fn permutation(&self) -> Vec<usize> {
        match self._never {}
    }

    /// Never called: no value of this type exists.
    pub fn factor_entries(&self) -> Result<i64, CudaError> {
        match self._never {}
    }

    /// Never called: no value of this type exists.
    pub fn shift_base(
        &self,
        _values: &[f64],
        _positions: &[u32],
        _weights: &[f64],
    ) -> Result<ShiftBase, CudaError> {
        match self._never {}
    }

    /// Never called: no value of this type exists.
    pub fn factorise_shifted(
        &self,
        _base: &ShiftBase,
        _size: f64,
    ) -> Result<Option<Factor>, CudaError> {
        match self._never {}
    }
}

/// A matrix kept on the GPU for shifted factorisations; never made without
/// the `cuda` feature.
#[derive(Debug)]
pub struct ShiftBase {
    _never: std::convert::Infallible,
}

/// A factor on the GPU; never made without the `cuda` feature.
#[derive(Debug)]
pub struct Factor {
    _never: std::convert::Infallible,
}

impl Factor {
    /// Never called: no value of this type exists.
    pub fn solve(&self, _rhs: &[f64]) -> Result<Vec<f64>, CudaError> {
        match self._never {}
    }
}

/// The work done by the GPU solver: none, without the `cuda` feature.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timings {
    pub analyses: u64,
    pub analysis_nanos: u64,
    pub factorisations: u64,
    pub factorisation_nanos: u64,
    pub solves: u64,
    pub solve_nanos: u64,
    pub shift_bases: u64,
    pub shift_base_nanos: u64,
    /// Factorisations that found a pivot not positive, and their time
    /// (lane GPU8; part of the counts and times above).
    pub failed_factorisations: u64,
    pub failed_factorisation_nanos: u64,
}

/// Always zero without the `cuda` feature.
pub fn timings() -> Timings {
    Timings::default()
}

/// Always zero without the `cuda` feature.
pub fn mixed_counts() -> crate::MixedCounts {
    crate::MixedCounts::default()
}

/// Nothing is copied without the `cuda` feature.
pub fn transfer_bytes() -> (u64, u64) {
    (0, 0)
}

/// Always empty without the `cuda` feature.
pub fn copy_sites() -> Vec<(String, bool, u64, u64)> {
    Vec::new()
}
