//! How accurately each Newton step's linear system is solved when the
//! solve is iterative: the forcing terms of an inexact Newton method.
//!
//! A step need only reduce the linear residual to `η_k ‖F_k‖`, `F_k` the
//! out-of-balance force; Newton's local convergence stays superlinear while
//! `η_k → 0` (Dembo, Eisenstat & Steihaug 1982,
//! `dembo-eisenstat-steihaug-1982`). Eisenstat & Walker (1996,
//! `eisenstat-walker-1996`, choice 2) take
//!
//! `η_k = γ (‖F_k‖ / ‖F_{k−1}‖)^α`, `γ = 0.9`, `α = 2`,
//!
//! kept from falling faster than the safeguard `γ η_{k−1}^α` while that is
//! above 0.1, and capped at `η_max`. Here the cap is 0.1, tighter than their
//! 0.9: a nearly incompressible body's residual is dominated by its stiff
//! volume-changing modes, and a loose step lets the line search work on
//! them (judgement; see the report). The tolerance is also never tighter than
//! needed to meet the search's own test: a linear residual of a tenth of
//! the force tolerance, whose largest component is then below a tenth of it
//! too.

/// `γ` of Eisenstat and Walker's choice 2.
const GAMMA: f64 = 0.9;
/// `α` of Eisenstat and Walker's choice 2.
const ALPHA: f64 = 2.0;
/// Largest forcing term.
pub const ETA_MAX: f64 = 0.1;
/// The safeguard applies while it is above this.
const SAFEGUARD: f64 = 0.1;
/// The linear residual need not fall below this fraction of the search's
/// force tolerance.
const FLOOR: f64 = 0.1;

/// The forcing terms of one Newton search.
#[derive(Clone, Copy, Debug, Default)]
pub struct Forcing {
    previous: Option<(f64, f64)>,
}

impl Forcing {
    /// The relative tolerance for the linear solve at an iteration whose
    /// out-of-balance force has Euclidean norm `norm`, for a search that
    /// stops when no component exceeds `force_tolerance`.
    pub fn tolerance(&mut self, norm: f64, force_tolerance: f64) -> f64 {
        let eta = match self.previous {
            None => ETA_MAX,
            Some((previous_norm, previous_eta)) => {
                let mut eta = GAMMA * (norm / previous_norm).powf(ALPHA);
                let guard = GAMMA * previous_eta.powf(ALPHA);
                if guard > SAFEGUARD {
                    eta = eta.max(guard);
                }
                eta.min(ETA_MAX)
            }
        };
        self.previous = Some((norm, eta));
        if norm > 0.0 {
            eta.max(FLOOR * force_tolerance / norm).min(ETA_MAX)
        } else {
            eta
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tolerance_tightens_as_the_residual_falls_quadratically() {
        let mut forcing = Forcing::default();
        assert_eq!(forcing.tolerance(1.0, 1e-9), ETA_MAX);
        // A quadratic fall from 1 to 1e-2: η = 0.9 × 1e-4.
        let eta = forcing.tolerance(1e-2, 1e-12);
        assert!((eta - 0.9e-4).abs() < 1e-12, "{eta}");
        // Never tighter than a tenth of the force tolerance.
        let eta = forcing.tolerance(1e-6, 1e-3);
        assert!((eta - ETA_MAX).abs() < 1e-12, "{eta}");
    }
}
