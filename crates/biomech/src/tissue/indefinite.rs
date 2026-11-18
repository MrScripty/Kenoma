//! Why the exact stiffness is not positive definite where a search falls
//! back on the positive stiffness, and what that fallback discards (round
//! P11, `docs/plans/accurate-arm-baseline/reports/p11-stiffness-fallback.md`).
//!
//! At every iteration whose exact stiffness `K` fails to factorise,
//! [`examine`] looks at every brick's own stiffness (the 24 × 24 matrix the
//! positive stiffness clamps): whether it has a negative eigenvalue, how
//! negative, and which of its three parts has one on its own. The parts
//! sum to the brick's stiffness: the ground substance's shear (`μ/2 (Ī₁ −
//! 3)`, indefinite under compression of the isochoric invariants), the
//! fibres (`w(λ̄)`, indefinite where the fibre force falls with stretch or
//! the fibre is compressed), and the volume (`κ/2 (ln θ)²`, whose
//! pressure's geometric term `p ∂²θ` is indefinite whenever the pressure is
//! not zero). The search itself is not changed. The records are kept by
//! [`take_records`].

use std::sync::Mutex;

use nalgebra::SMatrix;
use nalgebra::Vector3;

use super::solid::SolidError;
use super::sparse::BlockMatrix;
use super::system::{KeptStiffness, System};

/// A brick counts as indefinite when its smallest eigenvalue is below minus
/// this fraction of its mean diagonal (the rounding allowance of the
/// positive stiffness's own test, a little wider).
const INDEFINITE: f64 = 1e-9;

/// What one body's bricks showed at one failure.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BodyCurvature {
    /// The body's index in the system.
    pub body: usize,
    pub bricks: usize,
    /// Bricks with a negative eigenvalue.
    pub indefinite: usize,
    /// The most negative eigenvalue of any brick, N/m (zero if none).
    pub most_negative: f64,
    /// The sum of the negative eigenvalues over the bricks, N/m: the trace
    /// of what the positive stiffness discards.
    pub discarded: f64,
    /// The sum of the bricks' traces, N/m, for scale.
    pub trace: f64,
    /// Of the indefinite bricks, those whose shear, fibre or volume part
    /// alone has a negative eigenvalue (a brick may count in several).
    pub shear_negative: usize,
    pub fibre_negative: usize,
    pub volume_negative: usize,
    /// Of the indefinite bricks, which part has the most negative
    /// eigenvalue: shear, fibres, volume.
    pub dominant: [usize; 3],
    /// Of the indefinite bricks, those compressed in volume (θ < 1), those
    /// whose fibres are shortened (λ̄ < 1) and those active (activation
    /// above 1 %).
    pub compressed: usize,
    pub fibre_short: usize,
    pub active: usize,
    /// The strongly indefinite bricks, whose smallest eigenvalue is below
    /// minus a tenth of their mean diagonal (the first rung of
    /// [`super::fallback::PARTIAL_LADDER`]): how many, the sum of their
    /// negative eigenvalues (N/m), which part's eigenvalue is the most
    /// negative, how many are compressed, and the range of their volume
    /// ratios.
    pub strong: usize,
    pub strong_discarded: f64,
    pub strong_dominant: [usize; 3],
    pub strong_compressed: usize,
    pub strong_volume_ratio: (f64, f64),
}

/// One failure of the exact stiffness, examined.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FailureRecord {
    /// The largest unbalanced force there, N.
    pub residual: f64,
    pub bodies: Vec<BodyCurvature>,
    /// Whether the bricks' exact stiffness with the terms' positive part
    /// factorises (so that the terms' curvature alone breaks `K`), and
    /// whether the bricks' positive stiffness with the terms' exact part
    /// does (so that the bricks alone break it).
    pub without_term_curvature: Option<bool>,
    pub without_brick_curvature: Option<bool>,
    /// Along the step the positive stiffness gives, `d`: `dᵀ K d` and
    /// `dᵀ K₊ d`, J (twice the curvature energy of the step under each).
    pub step_exact: f64,
    pub step_positive: f64,
    /// `-gᵀ d`, J: the decrease the step promises to first order.
    pub step_slope: f64,
}

static RECORDS: Mutex<Vec<FailureRecord>> = Mutex::new(Vec::new());

/// Keeps a record.
pub(super) fn record(record: FailureRecord) {
    if let Ok(mut records) = RECORDS.lock() {
        records.push(record);
    }
}

/// The records made since the last call, which forgets them.
pub fn take_records() -> Vec<FailureRecord> {
    RECORDS
        .lock()
        .map(|mut records| std::mem::take(&mut *records))
        .unwrap_or_default()
}

impl FailureRecord {
    /// Completes the record with the step `step` the positive stiffness
    /// `positive` gave against `downhill`, `exact` being the exact
    /// stiffness.
    pub(super) fn finish(
        &mut self,
        exact: &BlockMatrix,
        positive: &BlockMatrix,
        step: &[Vector3<f64>],
        downhill: &[Vector3<f64>],
    ) {
        let along = |matrix: &BlockMatrix| -> f64 {
            matrix
                .multiply(step)
                .iter()
                .zip(step)
                .map(|(a, b)| a.dot(b))
                .sum()
        };
        self.step_exact = along(exact);
        self.step_positive = along(positive);
        self.step_slope = downhill.iter().zip(step).map(|(a, b)| a.dot(b)).sum();
    }
}

/// The smallest eigenvalue of a symmetric 24 × 24 matrix.
fn smallest(matrix: &SMatrix<f64, 24, 24>) -> f64 {
    matrix.symmetric_eigen().eigenvalues.min()
}

/// One brick's findings: (smallest eigenvalue, sum of negative ones,
/// trace, [shear, fibre, volume] smallest eigenvalues, θ, λ̄, activation).
type BrickFinding = (f64, f64, f64, [f64; 3], f64, f64, f64);

/// Examines every brick of `system` in shape `x`, whose stiffnesses `kept`
/// holds ([`System::evaluate_keeping`]).
pub(super) fn examine(
    system: &System<'_>,
    x: &[Vector3<f64>],
    kept: &KeptStiffness,
) -> Result<Vec<BodyCurvature>, SolidError> {
    let mut found = Vec::new();
    for (index, (solid, activations, history, offset)) in
        system.body_parts().into_iter().enumerate()
    {
        let Some(bricks) = system.kept_bricks(kept, index) else {
            continue;
        };
        let nodes = &x[offset..offset + solid.node_count()];
        let look = |brick: usize| -> Result<Option<BrickFinding>, SolidError> {
            let hessian = &bricks[brick];
            let trace = hessian.trace();
            let eigenvalues = hessian.symmetric_eigen().eigenvalues;
            let low = eigenvalues.min();
            if low >= -INDEFINITE * trace.abs() / 24.0 {
                return Ok(Some((0.0, 0.0, trace, [0.0; 3], 1.0, 1.0, 0.0)));
            }
            let negative: f64 = eigenvalues.iter().filter(|&&v| v < 0.0).sum();
            let parts = solid.brick_parts(brick, nodes, activations, history)?;
            let fibre = parts.fibres.as_ref().map_or(0.0, smallest);
            Ok(Some((
                low,
                negative,
                trace,
                [smallest(&parts.shear), fibre, smallest(&parts.volume)],
                parts.volume_ratio,
                parts.fibre_stretch,
                parts.activation,
            )))
        };
        #[cfg(feature = "parallel")]
        let findings: Vec<Result<Option<BrickFinding>, SolidError>> = {
            use rayon::prelude::*;
            (0..bricks.len()).into_par_iter().map(look).collect()
        };
        #[cfg(not(feature = "parallel"))]
        let findings: Vec<Result<Option<BrickFinding>, SolidError>> =
            (0..bricks.len()).map(look).collect();
        let mut body = BodyCurvature {
            body: index,
            bricks: bricks.len(),
            ..BodyCurvature::default()
        };
        for finding in findings {
            let Some((low, negative, trace, parts, theta, stretch, activation)) = finding? else {
                continue;
            };
            body.trace += trace;
            if low >= 0.0 {
                continue;
            }
            body.indefinite += 1;
            body.most_negative = body.most_negative.min(low);
            body.discarded += negative;
            // A part counts as negative beyond the same rounding allowance.
            let allowance = INDEFINITE * trace.abs() / 24.0;
            body.shear_negative += usize::from(parts[0] < -allowance);
            body.fibre_negative += usize::from(parts[1] < -allowance);
            body.volume_negative += usize::from(parts[2] < -allowance);
            let dominant = (0..3)
                .min_by(|&a, &b| parts[a].total_cmp(&parts[b]))
                .unwrap_or(0);
            body.dominant[dominant] += 1;
            body.compressed += usize::from(theta < 1.0);
            body.fibre_short += usize::from(stretch < 1.0);
            body.active += usize::from(activation > 0.01);
            if low < -super::fallback::PARTIAL_LADDER[0] * trace.abs() / 24.0 {
                if body.strong == 0 {
                    body.strong_volume_ratio = (theta, theta);
                }
                body.strong += 1;
                body.strong_discarded += negative;
                body.strong_dominant[dominant] += 1;
                body.strong_compressed += usize::from(theta < 1.0);
                let (low_ratio, high_ratio) = body.strong_volume_ratio;
                body.strong_volume_ratio = (low_ratio.min(theta), high_ratio.max(theta));
            }
        }
        found.push(body);
    }
    Ok(found)
}
