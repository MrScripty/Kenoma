//! The tissue solver's optional CUDA back end.
//!
//! The tissue's Newton searches spend about a third of their time factorising
//! the stiffness by sparse Cholesky (`biomech::tissue::direct`, `faer` on one
//! CPU thread) and about as much assembling it. This crate moves the
//! factorisation and the triangular solves to an NVIDIA GPU, through NVIDIA's
//! direct sparse solver cuDSS, in double precision like the CPU path. Like
//! the CPU factorisation it also decides whether the matrix is positive
//! definite, which the search's Levenberg–Marquardt shifts rely on.
//!
//! It also evaluates the tissue's eight-node brick elements (`Bricks`, lane
//! GPU2): their deformation, their ground substance's and fibres' stress and
//! stiffness from fibre laws the caller evaluates, their mean-dilatation
//! volume law and the Prony series laws of a step, and assembles their
//! stiffness into a block sparse matrix and reduces it to the unknowns of
//! tied nodes, all on the GPU in double precision, with kernels compiled at
//! run time for the device (`gpu/kernels/*.cu`, NVRTC). Between the stages
//! the caller supplies what varies (the fibre laws' values, the volume laws'
//! coefficients, blocks of its own).
//!
//! The factorisation knows nothing of the tissue: it takes the lower triangle of a
//! symmetric matrix in compressed columns and right-hand sides as plain
//! numbers. `biomech` (feature `cuda`) adapts its block matrices to it.
//!
//! Without the `cuda` feature every entry point reports
//! [`CudaError::NotBuilt`], so the crate costs nothing to the workspace, the
//! WebAssembly build or CI. With it, nothing is linked at build time: the
//! driver (`libcuda.so`) and cuDSS (`libcudss.so.1`, with the cuBLAS it
//! needs) are loaded when [`device`] is first called. cuDSS is looked for in
//! the directory `KENOMA_CUDA_LIB` names, then in `.tools/cuda-13.2/lib` of
//! the checkout (`tools/cuda/install.sh` puts it there), then on the system's
//! library path.

mod error;

pub use error::CudaError;

#[cfg(feature = "cuda")]
mod gpu;
#[cfg(feature = "cuda")]
pub use gpu::contact_timings;
/// The device's own time in each kernel (lane GPU7), when
/// `KENOMA_CUDA_KERNEL_PROFILE=1`; only with the `cuda` feature.
#[cfg(feature = "cuda")]
pub use gpu::kernel_timings;
/// Which kernel forms the bricks' responses (lane GPU7; only with the
/// `cuda` feature).
#[cfg(feature = "cuda")]
pub use gpu::{brick_form, set_brick_form, BrickForm, Viscous, BRICK_FORM_VARIABLE};
/// The brick element evaluated, assembled and reduced on the GPU (only with
/// the `cuda` feature: its callers are themselves behind it).
#[cfg(feature = "cuda")]
pub use gpu::{
    brick_timings, BlockPlan, BrickMesh, Bricks, Points, Responses, SummedTerm, FIBRE_PARAMETERS,
};
#[cfg(feature = "cuda")]
pub use gpu::{
    copy_sites, device, timings, transfer_bytes, Device, Factor, ShiftBase, SparseCholesky, Timings,
};
/// A matrix kept on the device between its assembly and its factorisations
/// (lane GPU3; only with the `cuda` feature).
#[cfg(feature = "cuda")]
pub use gpu::{mixed_counts, DeviceBlocks, Gather, GatherMap, RowPlan, UNFILLED};
/// The tissue's contact terms on the GPU (lane GPU4; only with the `cuda`
/// feature).
#[cfg(feature = "cuda")]
pub use gpu::{
    AnchorLaw, CarriedPoint, ContactActivity, ContactNear, ContactPlan, ContactSet, GridShape,
    MeshTerm, ObstacleTerm, OutsideBlocks, OutsideMerge, Plane, Tether, TetherTerm,
};
/// The blocks outside a resident matrix's pattern kept on the device (lane
/// GPU5; only with the `cuda` feature).
#[cfg(feature = "cuda")]
pub use gpu::{DeviceOutside, OutsidePlaces, OutsidePlan};

#[cfg(not(feature = "cuda"))]
mod stub;
#[cfg(not(feature = "cuda"))]
pub use stub::{
    copy_sites, device, mixed_counts, timings, transfer_bytes, Device, Factor, ShiftBase,
    SparseCholesky, Timings,
};

/// What the mixed-precision refinement did so far in this process (lane
/// GPU3; all zero without the `cuda` feature): solves refined, their
/// steps, solves that fell back on a factor in double precision, and those
/// whose matrix the factor in double then found not positive definite.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MixedCounts {
    pub refined: u64,
    pub steps: u64,
    pub fallbacks: u64,
    pub indefinite: u64,
    /// Seconds in the refinement's products, in the fallbacks (the
    /// factor in double made and solved with), and in making the
    /// products' listings.
    pub product_seconds: f64,
    pub fallback_seconds: f64,
    pub setup_seconds: f64,
}

/// The precision a factor is computed and stored in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Precision {
    /// 64-bit, as the CPU's factorisation: the tissue solver's.
    #[default]
    Double,
    /// 32-bit, for measurements of what single precision would give.
    Single,
}

/// The lower triangle of a symmetric `n × n` matrix's pattern in compressed
/// columns: the rows of column `j` are `row_index[column_start[j] ..
/// column_start[j + 1]]`, increasing, each at least `j`.
#[derive(Clone, Copy, Debug)]
pub struct LowerPattern<'a> {
    pub n: usize,
    pub column_start: &'a [usize],
    pub row_index: &'a [usize],
}

impl LowerPattern<'_> {
    /// Number of stored entries.
    pub fn entries(&self) -> usize {
        self.row_index.len()
    }

    /// Checks the pattern's shape: `n + 1` column starts from 0 to the
    /// number of entries, non-decreasing, and every row in `j..n` for its
    /// column `j`, increasing within the column.
    pub fn check(&self) -> Result<(), CudaError> {
        let invalid = |what: &str| Err(CudaError::InvalidPattern(what.to_owned()));
        if self.column_start.len() != self.n + 1 {
            return invalid("column starts are not n + 1");
        }
        if self.column_start.first() != Some(&0)
            || self.column_start.last() != Some(&self.row_index.len())
        {
            return invalid("column starts do not run from 0 to the entries");
        }
        for (column, bounds) in self.column_start.windows(2).enumerate() {
            let &[start, end] = bounds else {
                return invalid("column starts are not in pairs");
            };
            if end < start {
                return invalid("column starts decrease");
            }
            let Some(rows) = self.row_index.get(start..end) else {
                return invalid("a column runs past the entries");
            };
            if rows.iter().any(|&row| row < column || row >= self.n) {
                return invalid("a row is outside the lower triangle");
            }
            if rows
                .windows(2)
                .any(|pair| matches!(pair, &[above, below] if above >= below))
            {
                return invalid("rows do not increase within a column");
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pattern_outside_the_lower_triangle_is_refused() {
        let good = LowerPattern {
            n: 2,
            column_start: &[0, 2, 3],
            row_index: &[0, 1, 1],
        };
        assert!(good.check().is_ok());
        let upper = LowerPattern {
            n: 2,
            column_start: &[0, 1, 3],
            row_index: &[0, 0, 1],
        };
        assert!(matches!(upper.check(), Err(CudaError::InvalidPattern(_))));
        let short = LowerPattern {
            n: 2,
            column_start: &[0, 2],
            row_index: &[0, 1],
        };
        assert!(matches!(short.check(), Err(CudaError::InvalidPattern(_))));
    }
}
