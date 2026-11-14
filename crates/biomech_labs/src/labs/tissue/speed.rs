//! What the two laboratories on speed-dependent fibres share: the example
//! block with fibres that feel their own speed, one time step of it, and
//! the one-dimensional muscle it is compared with.

use biomech::muscle::curves::{active_force_length, force_velocity, passive_force_length};
use biomech::tissue::rate::{step, RateMuscleFibre};
use biomech::tissue::solid::{Material, NewtonReport};
use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

use super::block::{model_error, Block};
use super::{
    block_size, cross_section, muscle_fibre, newton_options, BRICKS, MUSCLE_SHEAR_MODULUS,
    PASSIVE_STRAIN_AT_PEAK, PEAK_STRESS,
};
use crate::LabError;

/// Maximum shortening velocity of the fibres, in optimal lengths per second:
/// the value the one-dimensional model assumes (source `thelen2003`, Table 1).
pub(super) const MAX_SHORTENING_VELOCITY: f64 = 10.0;
/// Bulk modulus of the block, in pascals: ten times the published muscle
/// value, as in the laboratory of the chapter on fibres, because the
/// comparison with the one-dimensional model is only as close as the volume
/// is kept.
const BULK_MODULUS: f64 = 1.0e8;
/// Largest unbalanced force accepted on a node at the end of a time step,
/// in newtons.
const FORCE_TOLERANCE: f64 = 1e-6;
/// Most steps the search for the shape at the end of one time step may take.
const MOST_SEARCH_STEPS: usize = 80;

/// Muscle fibres whose active stress follows the force–velocity curve.
pub(super) fn rate_law() -> RateMuscleFibre {
    RateMuscleFibre {
        fibre: muscle_fibre(),
        max_shortening_velocity: MAX_SHORTENING_VELOCITY,
    }
}

fn rate_muscle() -> Material {
    Material {
        shear_modulus: MUSCLE_SHEAR_MODULUS,
        bulk_modulus: BULK_MODULUS,
        fibre_law: Some(Box::new(rate_law())),
    }
}

/// The example block, 40 mm long and 20 mm square, with fibres along its
/// length that feel their own speed.
pub(super) fn rate_block() -> Result<Block, LabError> {
    Block::new(block_size(), BRICKS, rate_muscle(), Vector3::x())
}

/// The same block with the bricks of its far half in a second activation
/// group, so that the two halves can be switched on unequally.
pub(super) fn rate_block_in_two_halves() -> Result<Block, LabError> {
    use biomech::tissue::solid::{Element, Solid};
    let mut block = rate_block()?;
    let [along, _, _] = BRICKS;
    let elements: Vec<Element> = block
        .solid
        .elements()
        .iter()
        .enumerate()
        .map(|(index, element)| Element {
            activation_group: usize::from(index % along >= along / 2),
            ..element.clone()
        })
        .collect();
    block.solid = Solid::new(
        block.solid.reference().to_vec(),
        elements,
        vec![rate_muscle()],
    )
    .map_err(model_error)?;
    Ok(block)
}

/// Supports of a block held between two plates: both end faces cannot move
/// along the block, and its axis stays on the x axis. The tissue between the
/// plates is free.
pub(super) fn between_plates(block: &Block) -> Vec<Held> {
    let mut held = block.centred();
    for node in block.end(false).into_iter().chain(block.end(true)) {
        if let Some(flags) = held.get_mut(node) {
            flags[0] = true;
        }
    }
    held
}

/// Moves `x` from the shape at the start of a time step of `time_step`
/// seconds to the shape at its end, with the held coordinates already where
/// they belong at the end. Returns how the search went, or says why no
/// balanced shape was found.
pub(super) fn advance_one_step(
    block: &Block,
    start: &[Vector3<f64>],
    x: &mut [Vector3<f64>],
    held: &[Held],
    activations: &[f64],
    time_step: f64,
) -> Result<NewtonReport, LabError> {
    let history = block
        .solid
        .fibre_history(start, time_step)
        .map_err(model_error)?;
    let loads = vec![Vector3::zeros(); block.node_count()];
    let report = step(
        &block.solid,
        &history,
        x,
        held,
        &loads,
        activations,
        &newton_options(FORCE_TOLERANCE, MOST_SEARCH_STEPS),
    )
    .map_err(model_error)?;
    if report.converged {
        Ok(report)
    } else {
        Err(LabError::Model(format!(
            "the search for the shape at the end of the time step stopped after {} steps with \
             {:.2e} N unbalanced",
            report.iterations, report.residual
        )))
    }
}

/// Pull of the block on its far plate at the end of a time step that began
/// in the shape `start`, in newtons.
pub(super) fn pull_over_step(
    block: &Block,
    start: &[Vector3<f64>],
    x: &[Vector3<f64>],
    activations: &[f64],
    time_step: f64,
) -> Result<f64, LabError> {
    let history = block
        .solid
        .fibre_history(start, time_step)
        .map_err(model_error)?;
    let state = block
        .solid
        .assemble_over_step(x, activations, &history, None)
        .map_err(model_error)?;
    Ok(block
        .end(true)
        .iter()
        .filter_map(|&node| state.gradient.get(node))
        .map(|force| force.x)
        .sum())
}

/// Mean fibre stretch of the bricks of the near half of the block and of
/// its far half, in the shape `x`.
pub(super) fn half_stretches(block: &Block, x: &[Vector3<f64>]) -> Result<(f64, f64), LabError> {
    // The time step plays no part in the stretches themselves.
    let history = block.solid.fibre_history(x, 1.0).map_err(model_error)?;
    let [along, _, _] = BRICKS;
    let (mut near, mut far) = ((0.0, 0_usize), (0.0, 0_usize));
    for (index, stretches) in history.stretches().iter().enumerate() {
        let mean = stretches.iter().sum::<f64>() / stretches.len() as f64;
        let half = if index % along >= along / 2 {
            &mut far
        } else {
            &mut near
        };
        half.0 += mean;
        half.1 += 1;
    }
    Ok((near.0 / near.1.max(1) as f64, far.0 / far.1.max(1) as f64))
}

/// Maximum isometric force of the block as a one-dimensional muscle, in newtons.
pub(super) fn strongest() -> f64 {
    PEAK_STRESS * cross_section()
}

/// Force of the one-dimensional muscle with the block's parameters at
/// normalised fibre length `stretch`, normalised fibre velocity `velocity`
/// (negative when shortening) and `activation`, plus the pull of the
/// block's ground substance at that length, in newtons.
pub(super) fn one_dimensional_pull(stretch: f64, velocity: f64, activation: f64) -> f64 {
    let fibres = activation * active_force_length(stretch).0 * force_velocity(velocity).0
        + passive_force_length(stretch, PASSIVE_STRAIN_AT_PEAK).0;
    strongest() * fibres + MUSCLE_SHEAR_MODULUS * cross_section() * (stretch - stretch.powi(-2))
}

/// Slope of the fibres' stress with stretch when they are held still, per
/// unit of peak stress: negative on the falling side of the force–length
/// curve.
pub(super) fn static_slope(stretch: f64, activation: f64) -> f64 {
    activation * active_force_length(stretch).1
        + passive_force_length(stretch, PASSIVE_STRAIN_AT_PEAK).1
}

/// Rise of the fibres' stress for each unit of stretch rate (per second),
/// per unit of peak stress, for fibres at rest: the resistance that the
/// speed dependence adds.
pub(super) fn speed_resistance(stretch: f64, activation: f64) -> f64 {
    activation * active_force_length(stretch).0 * force_velocity(0.0).1 / MAX_SHORTENING_VELOCITY
}
