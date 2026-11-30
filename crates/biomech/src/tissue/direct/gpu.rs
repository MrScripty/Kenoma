//! The direct solver's patterns factorised on the GPU (feature `cuda`,
//! [`super::super::backend::SolverBackend::Cuda`]).
//!
//! The GPU factorises the same lower triangle the CPU would, in double
//! precision, and reports a matrix that is not positive definite as the CPU
//! does. What differs is the order of elimination, which cuDSS chooses
//! (nested dissection), and the order of its sums.
//!
//! **Lent orders.** Choosing an order costs cuDSS about 80 ms on the curl's
//! tissue (12,000 unknowns), against about 4 ms to analyse a pattern in an
//! order given to it, and contact changes the stiffness's pattern every few
//! iterations of a search. A new pattern of a search therefore borrows the
//! order of the search's last one when they have the same unknowns: any order
//! factorises the matrix exactly, only the factor's fill depends on it. The
//! order is chosen afresh when the borrowed one fills the factor more than
//! [`REORDER_GROWTH`] times what it did on the pattern it was chosen for.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

use faer::sparse::{SparseColMat, SymbolicSparseColMat};

use super::super::counters::{self, Counter};

/// A lent order is kept while the factor it gives has at most this many
/// times the entries it had where the order was chosen.
const REORDER_GROWTH: f64 = 1.2;

/// Warnings printed before they are only counted.
const WARNINGS: u64 = 5;

/// Prints a failure of the GPU to standard error, the first few times.
pub(super) fn warn(message: &str) {
    static PRINTED: AtomicU64 = AtomicU64::new(0);
    if PRINTED.fetch_add(1, Ordering::Relaxed) < WARNINGS {
        eprintln!("CUDA back end: {message}; the CPU takes over");
    }
}

/// An order of elimination and the factor entries it gave where it was
/// chosen.
struct Order {
    permutation: Vec<usize>,
    entries: i64,
}

/// One pattern analysed on the GPU.
pub(super) struct Pattern {
    solver: biomech_cuda::SparseCholesky,
    order: Arc<Order>,
}

/// What a factorisation on the GPU found.
pub(super) enum Outcome {
    Factor(biomech_cuda::Factor),
    /// A pivot was not positive.
    NotPositiveDefinite,
    /// The GPU failed; the CPU should factorise instead.
    Failed,
}

impl Pattern {
    /// Analyses the lower triangle's pattern `structure` on the GPU: in the
    /// order `given` if there is one, else in the order of `lent` (the
    /// search's last pattern) when it has the same unknowns and does not
    /// fill the factor much more, else in an order cuDSS chooses. `None`,
    /// with a warning, when the GPU cannot.
    pub(super) fn analyse(
        structure: &SymbolicSparseColMat<usize>,
        given: Option<Vec<usize>>,
        lent: Option<&Pattern>,
    ) -> Option<Self> {
        let device = match biomech_cuda::device() {
            Ok(device) => device,
            Err(error) => {
                warn(&error.to_string());
                return None;
            }
        };
        let pattern = biomech_cuda::LowerPattern {
            n: structure.nrows(),
            column_start: structure.col_ptr(),
            row_index: structure.row_idx(),
        };
        let analysed = |order: Option<&[usize]>| {
            let solver = biomech_cuda::SparseCholesky::analyse(device, pattern, order)?;
            let entries = solver.factor_entries()?;
            Ok::<_, biomech_cuda::CudaError>((solver, entries))
        };
        let outcome = (|| {
            if let Some(permutation) = given {
                let (solver, entries) = analysed(Some(&permutation))?;
                let order = Arc::new(Order {
                    permutation,
                    entries,
                });
                return Ok(Self { solver, order });
            }
            if let Some(lent) = lent.filter(|lent| lent.order.permutation.len() == pattern.n) {
                let (solver, entries) = analysed(Some(&lent.order.permutation))?;
                if entries as f64 <= REORDER_GROWTH * lent.order.entries as f64 {
                    return Ok(Self {
                        solver,
                        order: Arc::clone(&lent.order),
                    });
                }
            }
            let (solver, entries) = analysed(None)?;
            let permutation = solver.permutation();
            Ok(Self {
                solver,
                order: Arc::new(Order {
                    permutation,
                    entries,
                }),
            })
        })();
        outcome
            .map_err(|error: biomech_cuda::CudaError| warn(&error.to_string()))
            .ok()
    }

    /// Factorises the lower triangle `lower`, of this pattern.
    pub(super) fn factorise(&self, lower: &SparseColMat<usize, f64>) -> Outcome {
        counters::count(Counter::Factorisations);
        let started = Instant::now();
        let outcome = self.solver.factorise(lower.val());
        counters::add(
            Counter::FactorisationNanos,
            started.elapsed().as_nanos() as u64,
        );
        match outcome {
            Ok(Some(factor)) => Outcome::Factor(factor),
            Ok(None) => Outcome::NotPositiveDefinite,
            Err(error) => {
                warn(&format!("a factorisation on the GPU failed ({error})"));
                Outcome::Failed
            }
        }
    }
}
