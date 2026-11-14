//! Making the skeleton follow a wanted motion using only muscle excitations.
//!
//! Nothing but its muscles moves the model, so a task ("raise the hand to
//! here in one second") has to be turned into excitations. This is done in
//! three steps at every instant, following computed muscle control (Thelen,
//! Anderson & Delp 2003, *J. Biomech.* 36:321–328), which counts the
//! integration of the model under those excitations as a fourth step:
//!
//! 1. **Wanted acceleration.** The acceleration of the target motion, plus a
//!    correction proportional to how far the joints are from the target and
//!    how fast they are drifting away from it.
//! 2. **Wanted joint forces.** The joint forces that would produce that
//!    acceleration, from the skeleton's equations of motion (inverse dynamics).
//! 3. **Excitations.** The muscle activations of least total squared effort
//!    that give those joint forces ([`crate::control::share_load`]), and the
//!    excitations that bring each muscle's activation to that value within a
//!    short time.
//!
//! The force each muscle can give is evaluated with its tendon held at slack
//! length. When the model's tendons stretch, that is an approximation; the
//! correction in step 1 absorbs the difference.

use nalgebra::{DMatrix, DVector};

use crate::control::share_load;
use crate::model::{Model, ModelError, PathMemo, StateParts};
use crate::muscle::activation::activation_rate;
use crate::path::PathState;

/// Position, speed and acceleration of a move from 0 to 1 that starts and
/// ends at rest and is as smooth as possible (least integrated squared jerk),
/// at `fraction` (0–1) of its duration. Speed and acceleration are per unit
/// of that fraction. Unimpaired reaching movements follow this profile
/// closely (Flash & Hogan 1985, *J. Neurosci.* 5:1688–1703).
pub fn minimum_jerk(fraction: f64) -> (f64, f64, f64) {
    let s = fraction.clamp(0.0, 1.0);
    (
        s * s * s * (10.0 - 15.0 * s + 6.0 * s * s),
        30.0 * s * s * (1.0 - s) * (1.0 - s),
        60.0 * s * (1.0 - s) * (1.0 - 2.0 * s),
    )
}

/// Where the joints should be at one instant.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub q: DVector<f64>,
    pub qd: DVector<f64>,
    pub qdd: DVector<f64>,
}

impl Target {
    /// A pose to hold still.
    pub fn hold(q: DVector<f64>) -> Self {
        let n = q.len();
        Self {
            q,
            qd: DVector::zeros(n),
            qdd: DVector::zeros(n),
        }
    }

    /// The minimum-jerk move from `from` to `to` lasting `duration` seconds,
    /// at `time` seconds after its start. Before the start it is `from`,
    /// after the end `to`.
    pub fn minimum_jerk(from: &DVector<f64>, to: &DVector<f64>, duration: f64, time: f64) -> Self {
        let (position, speed, acceleration) = minimum_jerk(time / duration);
        let step = to - from;
        Self {
            q: from + &step * position,
            qd: &step * (speed / duration),
            qdd: &step * (acceleration / (duration * duration)),
        }
    }
}

/// How firmly the motion is held to its target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tracking {
    /// Corrective acceleration per unit of position error, in 1/s².
    pub stiffness: f64,
    /// Corrective acceleration per unit of speed error, in 1/s.
    pub damping: f64,
    /// Time allowed for each activation to reach its wanted value, in seconds.
    pub activation_horizon: f64,
    /// The lowest activation and excitation the controller asks for. A muscle
    /// model with a stretching tendon is undefined at zero activation, so
    /// musculoskeletal simulators keep a small floor; 0.01 is OpenSim's
    /// default minimum activation.
    pub minimum_activation: f64,
}

impl Tracking {
    /// Errors decay without overshoot at `rate` per second (critical damping).
    pub fn critically_damped(rate: f64, activation_horizon: f64) -> Self {
        Self {
            stiffness: rate * rate,
            damping: 2.0 * rate,
            activation_horizon,
            minimum_activation: 0.01,
        }
    }
}

/// What the muscles are asked to do at one instant.
#[derive(Clone, Debug)]
pub struct Command {
    /// One excitation per muscle, each between 0 and 1.
    pub excitations: Vec<f64>,
    /// The activations the excitations are steering towards.
    pub wanted_activations: Vec<f64>,
    /// The joint forces the muscles are asked for.
    pub wanted_joint_forces: DVector<f64>,
    /// The part of those joint forces that is beyond the muscles' strength.
    pub shortfall: DVector<f64>,
}

/// The excitation that changes activation `a` at `rate` per second, or the
/// nearest excitation between `floor` and 1 when that rate is out of reach.
fn excitation_for_rate(
    a: f64,
    rate: f64,
    floor: f64,
    (rise, fall, smoothing): (f64, f64, f64),
) -> f64 {
    let at = |e: f64| activation_rate(a, e, rise, fall, smoothing);
    let (mut low, mut high) = (floor, 1.0);
    if rate <= at(low) {
        return low;
    }
    if rate >= at(high) {
        return high;
    }
    for _ in 0..60 {
        let middle = 0.5 * (low + high);
        if at(middle) < rate {
            low = middle;
        } else {
            high = middle;
        }
    }
    0.5 * (low + high)
}

impl Model {
    /// Excitations that steer the model in `state` towards `target`.
    pub fn track(
        &self,
        state: &DVector<f64>,
        target: &Target,
        tracking: Tracking,
    ) -> Result<Command, ModelError> {
        self.track_with(state, target, tracking, None)
    }

    /// [`Model::track`], with the muscles' paths in the state's pose taken
    /// from `found` when given. `found` must hold the paths of exactly that
    /// pose, as [`PathMemo`] ensures.
    fn track_with(
        &self,
        state: &DVector<f64>,
        target: &Target,
        tracking: Tracking,
        found: Option<&[PathState]>,
    ) -> Result<Command, ModelError> {
        let StateParts {
            q, qd, activations, ..
        } = self.unpack(state)?;
        let skeleton = self.skeleton();
        let n = skeleton.coordinate_count();
        for found in [target.q.len(), target.qd.len(), target.qdd.len()] {
            if found != n {
                return Err(ModelError::WrongLength { expected: n, found });
            }
        }
        let wanted_acceleration = &target.qdd
            + (&target.qd - &qd) * tracking.damping
            + (&target.q - &q) * tracking.stiffness;
        let wanted = skeleton.inverse_dynamics(&q, &qd, &wanted_acceleration, &[])?
            + self.damping().component_mul(&qd);

        let floor = tracking.minimum_activation.clamp(0.0, 1.0);
        let paths = self.paths_in(&q, found)?;
        let muscles = self.muscles();
        let mut capacity = DMatrix::zeros(n, muscles.len());
        let mut passive = DVector::zeros(n);
        for (index, muscle) in muscles.iter().enumerate() {
            let path = self.path(&paths, index, &q)?;
            let velocity = -path.moment_arms.dot(&qd);
            let force = |activation: f64| {
                muscle
                    .parameters
                    .rigid_tendon(path.length, velocity, activation)
                    .map(|found| found.tendon_force)
                    .map_err(|source| ModelError::Muscle {
                        muscle: muscle.name.clone(),
                        source,
                    })
            };
            // Force is linear in activation, so the range from the floor to
            // full activation is described by its two ends.
            let (resting, full) = (force(floor)?, force(1.0)?);
            passive += &path.moment_arms * resting;
            capacity.set_column(index, &(&path.moment_arms * (full - resting)));
        }
        // `share_load` returns the fraction of each muscle's range above the floor.
        let shared = share_load(&capacity, &passive, &wanted);
        let wanted_activations: Vec<f64> = shared
            .activations
            .iter()
            .map(|fraction| floor + (1.0 - floor) * fraction)
            .collect();

        let excitations = muscles
            .iter()
            .zip(activations)
            .zip(&wanted_activations)
            .map(|((muscle, &now), &wanted)| {
                excitation_for_rate(
                    now,
                    (wanted - now) / tracking.activation_horizon,
                    floor,
                    (
                        muscle.activation_time,
                        muscle.deactivation_time,
                        muscle.activation_smoothing,
                    ),
                )
            })
            .collect();
        Ok(Command {
            excitations,
            wanted_activations,
            wanted_joint_forces: wanted,
            shortfall: shared.shortfall,
        })
    }

    /// Excitations that steer only the coordinates `tracked` towards
    /// `target`, which holds one value per tracked coordinate.
    ///
    /// This is for a skeleton with coordinates the muscles are not asked to
    /// control, such as the small sliding and tilting motions of a real
    /// joint, which contact and ligaments govern. Those coordinates are
    /// taken to be held: the joint forces wanted on the tracked coordinates
    /// are those of inverse dynamics with the wanted accelerations on the
    /// tracked coordinates and none on the others, the forces of the passive
    /// elements included, and the muscles are asked for them through their
    /// moment arms about the tracked coordinates alone. Whatever the muscles
    /// then do along the other coordinates is left to the passive elements
    /// to resist, as cartilage resists the pull of the muscles across a
    /// joint. In the returned [`Command`] the joint forces and the shortfall
    /// have one entry per tracked coordinate.
    pub fn track_coordinates(
        &self,
        state: &DVector<f64>,
        tracked: &[usize],
        target: &Target,
        tracking: Tracking,
    ) -> Result<Command, ModelError> {
        self.track_coordinates_with(state, tracked, target, tracking, None)
    }

    /// [`Model::track_coordinates`], with the muscles' paths in the state's
    /// pose taken from `found` when given, as in [`Model::track`].
    fn track_coordinates_with(
        &self,
        state: &DVector<f64>,
        tracked: &[usize],
        target: &Target,
        tracking: Tracking,
        found: Option<&[PathState]>,
    ) -> Result<Command, ModelError> {
        let StateParts {
            q, qd, activations, ..
        } = self.unpack(state)?;
        let skeleton = self.skeleton();
        let n = skeleton.coordinate_count();
        let k = tracked.len();
        for found in [target.q.len(), target.qd.len(), target.qdd.len()] {
            if found != k {
                return Err(ModelError::WrongLength { expected: k, found });
            }
        }
        if let Some(&index) = tracked.iter().find(|&&index| index >= n) {
            return Err(ModelError::WrongLength {
                expected: n,
                found: index + 1,
            });
        }
        let mut wanted_acceleration = DVector::zeros(n);
        // Picks the tracked coordinates out of a vector over all coordinates.
        let mut selection = DMatrix::zeros(k, n);
        for (row, &index) in tracked.iter().enumerate() {
            wanted_acceleration[index] = target.qdd[row]
                + (target.qd[row] - qd[index]) * tracking.damping
                + (target.q[row] - q[index]) * tracking.stiffness;
            selection[(row, index)] = 1.0;
        }
        let external = self.passive_forces(&q, &qd)?.on_links;
        let wanted = &selection
            * (skeleton.inverse_dynamics(&q, &qd, &wanted_acceleration, &external)?
                + self.damping().component_mul(&qd));

        let floor = tracking.minimum_activation.clamp(0.0, 1.0);
        let paths = self.paths_in(&q, found)?;
        let muscles = self.muscles();
        let mut capacity = DMatrix::zeros(k, muscles.len());
        let mut passive = DVector::zeros(n);
        for (index, muscle) in muscles.iter().enumerate() {
            let path = self.path(&paths, index, &q)?;
            let velocity = -path.moment_arms.dot(&qd);
            let force = |activation: f64| {
                muscle
                    .parameters
                    .rigid_tendon(path.length, velocity, activation)
                    .map(|found| found.tendon_force)
                    .map_err(|source| ModelError::Muscle {
                        muscle: muscle.name.clone(),
                        source,
                    })
            };
            let (resting, full) = (force(floor)?, force(1.0)?);
            passive += &path.moment_arms * resting;
            capacity.set_column(index, &(&selection * &path.moment_arms * (full - resting)));
        }
        let shared = share_load(&capacity, &(&selection * passive), &wanted);
        let wanted_activations: Vec<f64> = shared
            .activations
            .iter()
            .map(|fraction| floor + (1.0 - floor) * fraction)
            .collect();
        let excitations = muscles
            .iter()
            .zip(activations)
            .zip(&wanted_activations)
            .map(|((muscle, &now), &wanted)| {
                excitation_for_rate(
                    now,
                    (wanted - now) / tracking.activation_horizon,
                    floor,
                    (
                        muscle.activation_time,
                        muscle.deactivation_time,
                        muscle.activation_smoothing,
                    ),
                )
            })
            .collect();
        Ok(Command {
            excitations,
            wanted_activations,
            wanted_joint_forces: wanted,
            shortfall: shared.shortfall,
        })
    }
}

impl PathMemo<'_> {
    /// [`Model::track`], with the paths of the state's pose found once.
    pub fn track(
        &mut self,
        state: &DVector<f64>,
        target: &Target,
        tracking: Tracking,
    ) -> Result<Command, ModelError> {
        let model = self.model();
        let found = self.paths_of(state);
        model.track_with(state, target, tracking, found)
    }

    /// [`Model::track_coordinates`], with the paths of the state's pose
    /// found once.
    pub fn track_coordinates(
        &mut self,
        state: &DVector<f64>,
        tracked: &[usize],
        target: &Target,
        tracking: Tracking,
    ) -> Result<Command, ModelError> {
        let model = self.model();
        let found = self.paths_of(state);
        model.track_coordinates_with(state, tracked, target, tracking, found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minimum_jerk_starts_and_ends_at_rest() {
        for (fraction, position) in [(0.0, 0.0), (1.0, 1.0), (-1.0, 0.0), (2.0, 1.0)] {
            assert_eq!(minimum_jerk(fraction), (position, 0.0, 0.0));
        }
        let (position, speed, acceleration) = minimum_jerk(0.5);
        assert!((position - 0.5).abs() < 1e-15);
        assert!((speed - 1.875).abs() < 1e-15); // peak speed is 15/8 of the mean
        assert!(acceleration.abs() < 1e-15);
    }

    #[test]
    fn minimum_jerk_speed_and_acceleration_are_the_derivatives_of_position() {
        let h = 1e-5;
        for fraction in [0.1, 0.37, 0.8] {
            let (_, speed, acceleration) = minimum_jerk(fraction);
            let (before, speed_before, _) = minimum_jerk(fraction - h);
            let (after, speed_after, _) = minimum_jerk(fraction + h);
            assert!(((after - before) / (2.0 * h) - speed).abs() < 1e-8);
            assert!(((speed_after - speed_before) / (2.0 * h) - acceleration).abs() < 1e-8);
        }
    }

    #[test]
    fn excitation_reproduces_the_wanted_activation_rate() {
        for (a, rate) in [(0.2, 5.0), (0.6, -3.0), (0.4, 0.0)] {
            let e = excitation_for_rate(a, rate, 0.0, (0.015, 0.06, 10.0));
            assert!((activation_rate(a, e, 0.015, 0.06, 10.0) - rate).abs() < 1e-9);
        }
        // Rates out of reach saturate the excitation.
        assert_eq!(
            excitation_for_rate(0.5, 1e6, 0.01, (0.015, 0.06, 10.0)),
            1.0
        );
        assert_eq!(
            excitation_for_rate(0.5, -1e6, 0.01, (0.015, 0.06, 10.0)),
            0.01
        );
    }
}
