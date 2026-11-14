//! The search for the shape that minimises a system's total potential.
//!
//! The total potential is `Π(x) = E(x) − Σ load·x`, with `E` the energy of a
//! [`System`]. At each iteration the energy is replaced by its quadratic
//! approximation and a step is computed from it; a backtracking line search
//! then shortens the step until the potential decreases and no element
//! turns inside out (Nocedal & Wright, *Numerical Optimization*, 2nd ed.,
//! chapters 3 and 7).
//!
//! The step uses the exact second derivative when that is positive definite
//! on the free coordinates, which gives Newton's method its quadratic
//! convergence near the answer. Away from the answer it may not be; then the
//! step uses the positive stiffness ([`Curvature::Positive`]), which always
//! gives a downhill direction. Native builds solve by sparse Cholesky
//! factorisation, which also decides whether the matrix is positive
//! definite; the browser build has no direct solver and uses conjugate
//! gradients, truncated where they meet negative curvature.
//!
//! Close to the answer the decrease in potential that a step promises falls
//! below the rounding error of the potential itself, which is a sum of many
//! element energies of both signs. The potential can then no longer tell a
//! good step from a bad one, and a search that relies on it stalls with a
//! small unbalanced force left over (a few tenths of a micronewton in the
//! tests). Such a step is judged instead by the slope of the potential along
//! it, which is computed from the forces and keeps its relative accuracy: it
//! is accepted when the size of the slope has at least halved.

use nalgebra::Vector3;

use super::solid::{direct_step, Curvature, NewtonOptions, NewtonReport, SolidError};
use super::sparse::{conjugate_gradient, BlockMatrix, Held};
use super::system::System;

/// Diagonal added to the positive stiffness, as a fraction of its largest
/// diagonal entry: keeps the factorisation defined when the removal of
/// negative curvature leaves zero eigenvalues.
const POSITIVE_SHIFT: f64 = 1e-9;

/// Halvings of the step the line search tries before giving up.
const MAX_HALVINGS: usize = 40;

/// Fraction of the decrease predicted by the slope that a step must achieve
/// to be accepted (the Armijo condition).
const SUFFICIENT_DECREASE: f64 = 1e-4;

/// Rounding error allowed for in the potential, as a fraction of its size:
/// a few thousand units in the last place, for a sum over thousands of
/// element energies that largely cancel.
const POTENTIAL_RESOLUTION: f64 = 1e-12;

/// When the potential cannot resolve a step, the step is accepted if the
/// slope along it is at most this fraction of the slope at the start. A full
/// Newton step near the answer takes the slope to almost nothing.
const SLOPE_REDUCTION: f64 = 0.5;

fn free_residual(
    gradient: &[Vector3<f64>],
    loads: &[Vector3<f64>],
    held: &[Held],
) -> (Vec<Vector3<f64>>, f64) {
    let mut largest: f64 = 0.0;
    let residual = gradient
        .iter()
        .zip(loads)
        .zip(held)
        .map(|((g, load), flags)| {
            let mut r = g - load;
            for axis in 0..3 {
                if flags[axis] {
                    r[axis] = 0.0;
                } else {
                    largest = largest.max(r[axis].abs());
                }
            }
            r
        })
        .collect();
    (residual, largest)
}

/// The step from the exact stiffness by an iterative solve, when the build
/// has no direct solver. `None` when the stiffness has negative curvature.
#[cfg(target_arch = "wasm32")]
fn iterative_exact_step(
    stiffness: &BlockMatrix,
    downhill: &[Vector3<f64>],
    held: &[Held],
    options: &NewtonOptions,
    linear_iterations: &mut usize,
) -> Option<Vec<Vector3<f64>>> {
    let (step, report) = conjugate_gradient(
        stiffness,
        downhill,
        held,
        options.linear_tolerance,
        options.max_linear_iterations,
    );
    *linear_iterations += report.iterations;
    (!report.truncated).then_some(step)
}

/// Native builds reach this only after the factorisation has shown the
/// exact stiffness not to be positive definite, so there is nothing to try.
#[cfg(not(target_arch = "wasm32"))]
fn iterative_exact_step(
    _stiffness: &BlockMatrix,
    _downhill: &[Vector3<f64>],
    _held: &[Held],
    _options: &NewtonOptions,
    _linear_iterations: &mut usize,
) -> Option<Vec<Vector3<f64>>> {
    None
}

/// Moves the free coordinates of `x` to the shape that minimises the
/// system's energy less the work of the loads.
///
/// Coordinates flagged in `held` keep the values they have in `x` on entry.
/// `loads` are constant forces applied to the nodes, in newtons. The shape
/// given on entry must be valid (no element inside out).
pub fn minimise(
    system: &System<'_>,
    x: &mut [Vector3<f64>],
    held: &[Held],
    loads: &[Vector3<f64>],
    options: &NewtonOptions,
) -> Result<NewtonReport, SolidError> {
    let count = system.node_count();
    for length in [x.len(), held.len(), loads.len()] {
        if length != count {
            return Err(SolidError::WrongLength {
                expected: count,
                found: length,
            });
        }
    }
    let potential = |energy: f64, shape: &[Vector3<f64>]| -> f64 {
        energy
            - shape
                .iter()
                .zip(loads)
                .map(|(p, load)| p.dot(load))
                .sum::<f64>()
    };
    let mut stiffness = system.stiffness_pattern();
    let mut positive_stiffness = system.stiffness_pattern();
    let mut linear_iterations = 0;
    let mut positive_steps = 0;
    let mut state = system.evaluate(x, Some(&mut stiffness), Curvature::Exact)?;
    for iteration in 0..=options.max_iterations {
        let (residual, largest) = free_residual(&state.gradient, loads, held);
        if largest <= options.force_tolerance || iteration == options.max_iterations {
            return Ok(NewtonReport {
                converged: largest <= options.force_tolerance,
                iterations: iteration,
                residual: largest,
                energy: state.energy,
                linear_iterations,
                positive_steps,
            });
        }
        let downhill: Vec<Vector3<f64>> = residual.iter().map(|r| -r).collect();
        let exact = direct_step(&stiffness, &downhill, held).or_else(|| {
            iterative_exact_step(&stiffness, &downhill, held, options, &mut linear_iterations)
        });
        let mut step = match exact {
            Some(step) => step,
            None => {
                positive_steps += 1;
                system.evaluate(x, Some(&mut positive_stiffness), Curvature::Positive)?;
                positive_stiffness
                    .add_to_diagonal(POSITIVE_SHIFT * positive_stiffness.largest_diagonal());
                match direct_step(&positive_stiffness, &downhill, held) {
                    Some(step) => step,
                    None => {
                        let (step, report) = conjugate_gradient(
                            &positive_stiffness,
                            &downhill,
                            held,
                            options.linear_tolerance,
                            options.max_linear_iterations,
                        );
                        linear_iterations += report.iterations;
                        step
                    }
                }
            }
        };
        let mut slope: f64 = residual.iter().zip(&step).map(|(r, d)| r.dot(d)).sum();
        if slope.is_nan() || slope >= 0.0 {
            // Not a descent direction: fall back to steepest descent.
            step = downhill;
            slope = -residual.iter().map(Vector3::norm_squared).sum::<f64>();
        }
        // Backtracking line search on the total potential.
        let start = potential(state.energy, x);
        // Close to equilibrium the decrease in potential falls below what
        // floating-point arithmetic can resolve; allow for that rounding.
        let size = start.abs().max(state.energy.abs());
        let noise = 8.0 * f64::EPSILON * size;
        let resolution = POTENTIAL_RESOLUTION * size;
        let mut scale = 1.0;
        let mut accepted = None;
        for _ in 0..MAX_HALVINGS {
            let trial: Vec<Vector3<f64>> =
                x.iter().zip(&step).map(|(p, d)| p + d * scale).collect();
            match system.evaluate(&trial, None, Curvature::Exact) {
                Ok(candidate) => {
                    let value = potential(candidate.energy, &trial);
                    let required = SUFFICIENT_DECREASE * scale * slope;
                    let by_potential = value <= start + required + noise;
                    // Slope of the potential along the step at the trial
                    // shape; the step is zero on held coordinates.
                    let by_slope = required.abs() < resolution && value <= start + resolution && {
                        let trial_slope: f64 = candidate
                            .gradient
                            .iter()
                            .zip(loads)
                            .zip(&step)
                            .map(|((g, load), d)| (g - load).dot(d))
                            .sum();
                        trial_slope.abs() <= SLOPE_REDUCTION * slope.abs()
                    };
                    if by_potential || by_slope {
                        accepted = Some(trial);
                        break;
                    }
                    scale *= 0.5;
                }
                Err(SolidError::Deformation { .. }) => scale *= 0.5,
                Err(error) => return Err(error),
            }
        }
        let Some(next) = accepted else {
            // No acceptable step: report the current, unconverged state.
            return Ok(NewtonReport {
                converged: false,
                iterations: iteration,
                residual: largest,
                energy: state.energy,
                linear_iterations,
                positive_steps,
            });
        };
        x.copy_from_slice(&next);
        state = system.evaluate(x, Some(&mut stiffness), Curvature::Exact)?;
    }
    // The loop always returns from inside; this value is never produced.
    Ok(NewtonReport {
        converged: false,
        iterations: options.max_iterations,
        residual: f64::NAN,
        energy: state.energy,
        linear_iterations,
        positive_steps,
    })
}
