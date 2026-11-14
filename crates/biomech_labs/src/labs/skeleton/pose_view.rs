//! Drawing and animation shared by the labs that pose the arm chain by hand.

use biomech::multibody::Kinematics;
use nalgebra::{Matrix3, Vector3};

use super::arm::{
    ArmChain, COORDINATES, ELBOW_BEND, FOREARM_TURN, RAISE_FORWARD, RAISE_SIDEWAYS, TWIST,
};
use super::draw::{arc, model_error};
use crate::view::Item;
use crate::LabError;

/// What each coordinate does, in the words used on screen.
pub(crate) const NAMES: [&str; COORDINATES] =
    ["raise forward", "raise sideways", "twist", "bend", "turn"];

/// Seconds one coordinate takes to swing out and back when a lab is played.
pub(crate) const SWEEP_SECONDS: f64 = 2.0;
/// How far a coordinate swings, in radians.
const SWEEP_REACH: f64 = 30.0 * std::f64::consts::PI / 180.0;

/// While a posing lab is played, each coordinate in `active` swings out and
/// back in turn. Returns the coordinate now moving and how far it has swung
/// from its set value; it swings toward the middle of its range so that it
/// stays inside it.
pub(crate) fn sweep(time: f64, active: &[usize], q: &[f64; COORDINATES]) -> Option<(usize, f64)> {
    if time <= 0.0 || active.is_empty() {
        return None;
    }
    let turn = time / SWEEP_SECONDS;
    let coordinate = *active.get(turn as usize % active.len())?;
    let part = 0.5 * (1.0 - (2.0 * std::f64::consts::PI * turn.fract()).cos());
    Some((coordinate, full_swing(coordinate, q) * part))
}

/// The furthest a coordinate swings from its set value, with its sign.
pub(crate) fn full_swing(coordinate: usize, q: &[f64; COORDINATES]) -> f64 {
    let middle = match coordinate {
        RAISE_FORWARD | RAISE_SIDEWAYS => 1.05,
        ELBOW_BEND | FOREARM_TURN => 1.3,
        _ => 0.0,
    };
    if q.get(coordinate).copied().unwrap_or(0.0) <= middle {
        SWEEP_REACH
    } else {
        -SWEEP_REACH
    }
}

/// An arc showing one coordinate's angle at its joint, from the direction the
/// moving bone has when that coordinate is zero. With `labelled`, the arc
/// carries the coordinate's name and value.
pub(crate) fn coordinate_arc(
    chain: &ArmChain,
    kinematics: &Kinematics,
    q: &[f64; COORDINATES],
    coordinate: usize,
    radius: f64,
    labelled: bool,
) -> Result<Option<Item>, LabError> {
    let angle = q.get(coordinate).copied().unwrap_or(0.0);
    if angle.abs() < 1e-9 {
        return Ok(None);
    }
    let axis = chain.axis(kinematics, coordinate)?;
    let centre = chain.centre(kinematics, coordinate)?;
    // The frame the joint is mounted on: the world for the first joint,
    // otherwise the link before it in the chain.
    let mount = match coordinate.checked_sub(1) {
        Some(parent) => *kinematics.rotation(parent).map_err(model_error)?,
        None => Matrix3::identity(),
    };
    let reference = match coordinate {
        TWIST => Vector3::x(),
        FOREARM_TURN => Vector3::z(),
        _ => -Vector3::y(),
    };
    let start = mount * reference;
    let across = start - axis * start.dot(&axis);
    let text = if labelled {
        let name = NAMES.get(coordinate).copied().unwrap_or("angle");
        format!("{name} {:.0}°", angle.to_degrees())
    } else {
        String::new()
    };
    Ok(Some(arc(&centre, &across, &axis, angle, radius, text)))
}

/// A horizontal and a vertical ruler with their zeros level with and below
/// the shoulder, which is at the world origin.
pub(crate) fn rulers(scene: &mut Vec<Item>) {
    scene.push(Item::Ruler {
        from: [-0.2, -0.8, 0.0],
        to: [0.6, -0.8, 0.0],
        ticks: 8,
        major: 2,
        value_from: -0.2,
        value_to: 0.6,
        unit: "m".into(),
    });
    scene.push(Item::Ruler {
        from: [-0.3, 0.2, 0.0],
        to: [-0.3, -0.8, 0.0],
        ticks: 10,
        major: 2,
        value_from: 0.2,
        value_to: -0.8,
        unit: "m".into(),
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sweep_takes_each_coordinate_out_and_back_in_turn() {
        let q = [0.0; COORDINATES];
        let active = [ELBOW_BEND, FOREARM_TURN];
        assert_eq!(sweep(0.0, &active, &q), None);
        // Halfway through the first turn the elbow is at full swing.
        let (coordinate, offset) = sweep(0.5 * SWEEP_SECONDS, &active, &q).unwrap_or((9, 0.0));
        assert_eq!(coordinate, ELBOW_BEND);
        assert!((offset - SWEEP_REACH).abs() < 1e-12);
        // Then the forearm takes its turn, and after that the elbow again.
        assert_eq!(
            sweep(1.25 * SWEEP_SECONDS, &active, &q).map(|s| s.0),
            Some(FOREARM_TURN)
        );
        assert_eq!(
            sweep(2.25 * SWEEP_SECONDS, &active, &q).map(|s| s.0),
            Some(ELBOW_BEND)
        );
        // A coordinate near the top of its range swings downward.
        let mut bent = q;
        bent[ELBOW_BEND] = 2.5;
        let (_, offset) = sweep(0.5 * SWEEP_SECONDS, &active, &bent).unwrap_or((9, 0.0));
        assert!((offset + SWEEP_REACH).abs() < 1e-12);
    }
}
