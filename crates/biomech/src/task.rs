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
//! length unless [`Tracking::tendons_as_stretched`] is set. When the model's
//! tendons stretch, slack length is an approximation, and the correction in
//! step 1 absorbs the difference only in part: a joint held still is left
//! where that correction balances it, short of the target. In the whole arm
//! carrying a kilogram with stretching tendons, the shoulder's forces were
//! reckoned up to 0.32 N·m wrong in the held pose, and wrist flexion ended
//! 8.0° from its target. With the tendon held instead at the length its
//! present force stretches it to (a state of the model), the reckoning is
//! exact whenever the tendon's length is steady, as in a held pose: the
//! forces in the held pose were then reckoned to within 0.01 N·m, and every
//! joint ended within 0.6° of its target (0.2° when planned ahead, below).
//! Either way the tendon's length is held over
//! the instant, so each muscle's force stays linear in its activation, as
//! [`crate::control::share_load`] requires.
//!
//! With the tendon as stretched as it is, the tendon is also taken to go on
//! stretching at its present rate, so the fibres move at the path's speed
//! less the tendon's. Reckoned instead with the fibres moving at the whole
//! path's speed, as when the tendon is held still, the controller counted on
//! the force–velocity loss of fibres moving faster than they were, and so
//! undid more of the fibres' own damping than they have. The steeper the
//! force–velocity curve at rest, the more it undid: with the arm's curve
//! fitted to the measured curvature (`a/F₀` = 0.22, twice as steep at rest as
//! the published curve), the wrist of the whole arm carrying a kilogram
//! swung about a degree either way, 1.4 times a second, through a hold of
//! 0.5 s and of 2 s, where with the published curve it settled. A slower
//! correction (10 s⁻¹) made the swing grow, a faster one (30 s⁻¹) damped
//! it, and the activation dynamics played no part (a deactivation time of
//! 60 or 85 ms gave the same run to four figures). With the tendon's rate
//! kept, every joint settled within 0.11° of the target in the 0.5 s hold,
//! and within 0.003° in a hold of 2 s. With the tendon at its present rate
//! the reckoning stays exact in a held pose, where that rate is zero.
//!
//! When planning ahead (below), that present rate was found, until tissue
//! round 14, with the path's length in the pose predicted one horizon ahead, beside the
//! present speed, activation and tendon force: the fibre length it is
//! solved at is short or long by the path's travel over the horizon. In the
//! atlas arm's 2 kg curl with stretching tendons the muscles then delivered
//! up to 0.36 N·m less than reckoned in the fastest part of the lift, and
//! the elbow strayed 0.22° (0.10° and 0.50° with horizons of 10 and 40 ms).
//! [`Tracking::stretch_from_present_pose`] finds the rate in the present
//! pose, as the present state defines it: the same curl strays 0.040°
//! (report P21). It is on by default since tissue round 14;
//! [`Tracking::with_stretch_from_predicted_pose`] restores the old
//! reckoning.
//!
//! # Passive elements in step 2
//!
//! [`Model::track_coordinates`] counts the forces of every passive element
//! in its inverse dynamics. [`Model::track`] and [`Model::track_ahead`]
//! count only the elements that ask for it
//! ([`crate::joint::ForceElement::counted_by_controller`]); every element
//! did without until grasp round 2, so a model without one is reckoned
//! exactly as before. The handle of the lumped grasp asks: the fingers
//! must be pressed into it, and a controller blind to its push would ask
//! the finger flexors only for the fingers' weight, and the object would
//! slip at once (the line-model round wrist-hand found it so).
//!
//! # Planning for the end of the activation horizon
//!
//! Step 3 asks each activation `a` to change at `(a* − a)/T`, where `a*` is
//! its wanted value and `T` the activation horizon. Whenever the excitation
//! that does this is within 0 to 1, the activation dynamics are undone
//! exactly and what is left is a lag of the controller's own making: `a`
//! follows `a*` as a first-order lag with time constant `T`. A wanted
//! activation that changes steadily at rate `c` is followed `c T` behind, so
//! the muscles deliver at each instant the joint forces wanted `T` earlier.
//! [`Model::track`] keeps that lag. [`Model::track_ahead`] removes it for
//! whatever changes steadily over `T`: it asks for the activations wanted
//! at `t + T`. If `a*(t) = a₀ + c t`, then `ȧ = (a*(t + T) − a)/T` is
//! solved by `a = a*(t)`, with no lag left. [`Model::track_coordinates_ahead`]
//! does the same for [`Model::track_coordinates`].
//!
//! Every run of the one-dimensional arm and its laboratories plans ahead,
//! and so does the tissue elbow (`biomech_arm::tissue_elbow`). The forms
//! that do not, [`Model::track`] and [`Model::track_coordinates`] (and
//! their [`PathMemo`] forms), are kept for the tests that measure the lag.
//! On a target held still the two forms ask for the same.
//!
//! The joints' state at `t + T` is predicted by moving the present one on
//! with the target: each joint moves by what its target moves over the
//! horizon and its speed changes by what the target's speed changes, so its
//! error from the target is kept as it is. The correction of step 1 is then
//! the one asked for now, and the feedback on the error works as it does
//! without planning ahead. What is planned for `t + T` is what the target
//! motion itself needs: its acceleration then, and gravity and the muscles'
//! paths, lengths and speeds in the pose it moves to.
//!
//! Predicting the error as well, by holding the wanted acceleration over
//! the horizon, was tried and rejected. For a single joint whose forces
//! follow their wanted values a horizon late, the error `e` then obeys
//! `T e⃛ + ë − c₁ ė − c₀ e = 0` with `c₀ = −K(1 − ½ K T²) + D K T` and
//! `c₁ = −K(T − ½ D T²) − D(1 − D T)`, `K` and `D` being the stiffness and
//! damping of [`Tracking`]. With `K = 625 s⁻²`, `D = 50 s⁻¹` and
//! `T = 20 ms`, `c₀` is positive and the error grows: a loaded elbow
//! drifted 6.6° from its target and was still moving at the end, and the
//! whole arm with a horizon of 40 ms left the domain of its muscle paths.
//!
//! In the whole arm carrying a kilogram, with a horizon of 20 ms, the lag
//! of [`Model::track`] took every joint off its target motion by an amount
//! in proportion to the horizon (forearm rotation 2.9°, 5.8° and 11.6° for
//! horizons of 10, 20 and 40 ms). The joints that turn least mass strayed
//! furthest: the joint forces the shoulder and the elbow fell behind by
//! (up to 0.4 N·m) and their own (up to 0.03 N·m) accelerate them most.
//! With [`Model::track_ahead`] no joint strays more than 0.33°, and with a
//! horizon of 40 ms or a correction half as fast, no more than 1.4°.
//!
//! # The fibres' damping of the error
//!
//! A muscle's force falls as its fibres shorten faster (force–velocity),
//! so its fibres damp any motion of the joints, error included. The
//! controller reckons each muscle's force at the speed its fibres are
//! predicted to move, so it asks for the activation that cancels that
//! damping on the joints' present error speed. The activation arrives one
//! horizon `T` later, when the error speed has changed: the cancelled
//! damping `b` then acts on the change of the error speed over `T`, which
//! for slow motions is a force `−b T ë`, an inertia `b T` that the
//! controller does not see. Its corrections are shared over the joint's
//! own inertia and that one, so on a light joint held between strongly
//! co-contracting muscles the error decays far slower than the tracking
//! asks and swings. In the whole arm carrying a kilogram, since hand round
//! H2s's measured interossei lever (FDS and FDP carrying more of the
//! grasp, the wrist's extensors balancing them), wrist deviation (0.004
//! kg·m² with the kilogram) swung about 0.4° either way, 1.4 times a
//! second, to the end of the hold. The tracking's rate, 20 s⁻¹, divided by
//! the square root of about five gives that swing's 8.8 rad/s: an unseen
//! inertia about four times the joint's own (derived). Halving the horizon (10 ms) settled it and
//! doubling it (40 ms) sent the wrist 20° off (hand-h2t.md, section 1).
//!
//! [`Tracking::fibres_at_the_target_speed`] reckons each muscle's fibres
//! at the speed the target motion gives their path instead. The muscles'
//! damping of the error is then left to act, as a muscle's own viscosity
//! does, and adds to the tracking's damping. Along the target motion and
//! in a held pose the reckoning is the same. With it the same run settles:
//! every joint within 0.02° of the target with a horizon of 20 ms, and
//! within 0.04° with 40 ms. It is the default since tissue round 24 (the
//! lead's decision after tissue round 22): a controller standing in for a
//! person should not undo the fibres' own damping of its error.

use std::sync::Arc;

use nalgebra::{DMatrix, DVector, Vector6};

use crate::control::share_load;
use crate::joint::{element_forces, ForceElement, SkeletonState};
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
    /// The highest activation the controller asks for: 1 (full) by
    /// default. A person's maximal voluntary effort reaches less than full
    /// activation (voluntary activation, about 0.96 in young men's elbow
    /// flexors, `arney2025`), so a controller standing in for a person may
    /// be capped there.
    pub maximum_activation: f64,
    /// Whether, in a model whose tendons stretch, the force each muscle can
    /// give is evaluated with its tendon at the length its present force
    /// stretches it to and stretching at its present rate, rather than at
    /// slack length and still (see the module's notes). Ignored with rigid
    /// tendons.
    pub tendons_as_stretched: bool,
    /// Whether, when planning ahead with tendons reckoned as stretched,
    /// each tendon's present rate of stretch is found in the present pose
    /// (the path's present length and lengthening speed) rather than with
    /// the path's length in the pose predicted one horizon ahead. On by
    /// default since tissue round 14 (the owner's decision on P21: it
    /// corrects a reckoning); see the module's notes and
    /// `docs/plans/accurate-arm-baseline/reports/p21-two-failures.md`.
    pub stretch_from_present_pose: bool,
    /// Whether each muscle's fibres are reckoned to move at the speed the
    /// target motion gives their path, rather than at the speed the joints
    /// move (or are predicted to move) with their error from the target.
    /// The muscles' force–velocity damping then acts on the error, as a
    /// muscle's own viscosity does, instead of being undone by the
    /// controller one activation horizon late (see the module's notes on
    /// the fibres' damping). Built in hand round H2t for the whole arm
    /// carrying a kilogram; on by default since tissue round 24 (the lead's
    /// decision after tissue round 22).
    /// [`Tracking::with_fibres_at_the_joint_speed`] restores the earlier
    /// reckoning, to reproduce earlier runs.
    pub fibres_at_the_target_speed: bool,
}

impl Tracking {
    /// Errors decay without overshoot at `rate` per second (critical damping).
    pub fn critically_damped(rate: f64, activation_horizon: f64) -> Self {
        Self {
            stiffness: rate * rate,
            damping: 2.0 * rate,
            activation_horizon,
            minimum_activation: 0.01,
            maximum_activation: 1.0,
            tendons_as_stretched: false,
            stretch_from_present_pose: true,
            fibres_at_the_target_speed: true,
        }
    }

    /// The same tracking, with each muscle's fibres reckoned to move at the
    /// speed the target motion gives their path (see
    /// [`Tracking::fibres_at_the_target_speed`]).
    pub fn with_fibres_at_the_target_speed(self) -> Self {
        Self {
            fibres_at_the_target_speed: true,
            ..self
        }
    }

    /// The same tracking, with each muscle's fibres reckoned to move at the
    /// speed the joints move (or are predicted to move) with their error
    /// from the target, as before tissue round 24 (see
    /// [`Tracking::fibres_at_the_target_speed`]); kept to reproduce earlier
    /// runs.
    pub fn with_fibres_at_the_joint_speed(self) -> Self {
        Self {
            fibres_at_the_target_speed: false,
            ..self
        }
    }

    /// The same tracking, with the muscles' forces evaluated with their
    /// tendons as stretched as they are (see
    /// [`Tracking::tendons_as_stretched`]).
    pub fn with_tendons_as_stretched(self) -> Self {
        Self {
            tendons_as_stretched: true,
            ..self
        }
    }

    /// The same tracking, asking no muscle for more than `ceiling` (see
    /// [`Tracking::maximum_activation`]).
    pub fn with_maximum_activation(self, ceiling: f64) -> Self {
        Self {
            maximum_activation: ceiling,
            ..self
        }
    }

    /// The same tracking, with each tendon's present rate of stretch found
    /// in the present pose when planning ahead (see
    /// [`Tracking::stretch_from_present_pose`]).
    pub fn with_stretch_from_present_pose(self) -> Self {
        Self {
            stretch_from_present_pose: true,
            ..self
        }
    }

    /// The same tracking, with each tendon's present rate of stretch found
    /// with the path's length in the predicted pose, as before tissue round
    /// 14 (see [`Tracking::stretch_from_present_pose`]); kept to reproduce
    /// earlier runs.
    pub fn with_stretch_from_predicted_pose(self) -> Self {
        Self {
            stretch_from_present_pose: false,
            ..self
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

/// What a planned-ahead reckoning knows of the present instant: the joint
/// speeds now and, with [`Tracking::stretch_from_present_pose`], each
/// muscle's path length and lengthening speed in the present pose.
type Present<'a> = (&'a DVector<f64>, Option<&'a [(f64, f64)]>);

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
    /// The forces on every link of the elements that ask to be counted by
    /// the controller that tracks every coordinate
    /// ([`ForceElement::counted_by_controller`]), in state `(q, qd)`; empty,
    /// which inverse dynamics reads as no force, when no element asks. So a
    /// model without such an element is reckoned exactly as before.
    fn counted_element_forces(
        &self,
        q: &DVector<f64>,
        qd: &DVector<f64>,
    ) -> Result<Vec<Vector6<f64>>, ModelError> {
        let counted: Vec<Arc<dyn ForceElement>> = self
            .elements()
            .iter()
            .filter(|element| element.counted_by_controller())
            .cloned()
            .collect();
        if counted.is_empty() {
            return Ok(Vec::new());
        }
        let skeleton = self.skeleton();
        let velocities = skeleton.velocities(q, qd)?;
        let state = SkeletonState {
            skeleton,
            q,
            kinematics: velocities.kinematics(),
            motion: Some((qd, &velocities)),
        };
        Ok(element_forces(&counted, &state)?.0)
    }

    /// The speed at which the controller reckons the path of muscle `index`
    /// lengthens through its fibres, the path being `length` long and
    /// lengthening at `velocity`: all of it, or, when `tracking` reckons the
    /// tendons as stretched and they stretch, the path's speed less the
    /// tendon's present rate of stretch (see
    /// [`Tracking::tendons_as_stretched`]). `present` is the path's
    /// length, its lengthening speed and the muscle's activation now, from
    /// which that rate is found; a muscle whose state gives no fibre speed
    /// (no activation) is taken to hold its tendon still.
    fn reckoned_velocity(
        &self,
        index: usize,
        velocity: f64,
        tendon_forces: &[f64],
        tracking: Tracking,
        present: (f64, f64, f64),
    ) -> f64 {
        let (Some(muscle), Some(&force)) = (self.muscles().get(index), tendon_forces.get(index))
        else {
            return velocity;
        };
        if !tracking.tendons_as_stretched {
            return velocity;
        }
        let (length, present_velocity, present_activation) = present;
        // The tendon's lengthening speed now: the path's less the fibres'
        // along it.
        let stretching = muscle
            .parameters
            .tendon_force_rate(length, present_velocity, present_activation, force)
            .map_or(0.0, |(_, now)| {
                present_velocity - now.fiber_velocity / now.pennation_angle.cos()
            });
        velocity - stretching
    }

    /// The force along the tendon of muscle `index` at `activation`, with
    /// its path `length` long and lengthening through its fibres at
    /// `velocity` (see [`Model::reckoned_velocity`]), as the controller
    /// reckons it: with the tendon at slack length, or, when `tracking` asks
    /// for it and the tendons stretch, at the length its present normalised
    /// force in `tendon_forces` stretches it to. Either way the tendon's
    /// length and its rate of stretch are held over the instant, so the
    /// force is linear in activation.
    fn tracked_force(
        &self,
        index: usize,
        length: f64,
        velocity: f64,
        activation: f64,
        tendon_forces: &[f64],
        tracking: Tracking,
    ) -> Result<f64, ModelError> {
        let muscle = self.muscles().get(index).ok_or(ModelError::WrongLength {
            expected: self.muscles().len(),
            found: index + 1,
        })?;
        let parameters = &muscle.parameters;
        let found = match tendon_forces.get(index) {
            Some(&force) if tracking.tendons_as_stretched => parameters.held_tendon(
                length,
                velocity,
                parameters.tendon_length_at(force),
                activation,
            ),
            _ => parameters.rigid_tendon(length, velocity, activation),
        };
        found
            .map(|found| found.tendon_force)
            .map_err(|source| ModelError::Muscle {
                muscle: muscle.name.clone(),
                source,
            })
    }

    /// Excitations that steer the model in `state` towards `target`, asked
    /// for the activations wanted at the present instant. They arrive one
    /// activation horizon late (see the module's notes); every run uses
    /// [`Model::track_ahead`].
    pub fn track(
        &self,
        state: &DVector<f64>,
        target: &Target,
        tracking: Tracking,
    ) -> Result<Command, ModelError> {
        self.track_with(state, target, tracking, None, None)
    }

    /// Excitations that steer the model in `state` towards `target`,
    /// planned for the end of the activation horizon (see the module's
    /// notes): `ahead` is the target motion one activation horizon after
    /// `target`, and the activations asked for are those wanted then, in
    /// the state predicted for then.
    ///
    /// The returned joint forces and shortfall are those asked for at the
    /// end of the horizon.
    pub fn track_ahead(
        &self,
        state: &DVector<f64>,
        target: &Target,
        ahead: &Target,
        tracking: Tracking,
    ) -> Result<Command, ModelError> {
        let predicted = self.predicted(state, target, ahead)?;
        let present = self.unpack(state)?.qd;
        let paths_now = self.present_paths(state, tracking, None)?;
        self.track_with(
            &predicted,
            ahead,
            tracking,
            None,
            Some((&present, paths_now.as_deref())),
        )
    }

    /// Each muscle's path length and lengthening speed in the pose of
    /// `state`, when `tracking` asks for the tendons' present rates of
    /// stretch to be found there ([`Tracking::stretch_from_present_pose`])
    /// and the tendons stretch; `None` otherwise.
    fn present_paths(
        &self,
        state: &DVector<f64>,
        tracking: Tracking,
        found: Option<&[PathState]>,
    ) -> Result<Option<Vec<(f64, f64)>>, ModelError> {
        let StateParts {
            q,
            qd,
            tendon_forces,
            ..
        } = self.unpack(state)?;
        if !(tracking.stretch_from_present_pose
            && tracking.tendons_as_stretched
            && !tendon_forces.is_empty())
        {
            return Ok(None);
        }
        let paths = self.paths_in(&q, found)?;
        (0..self.muscles().len())
            .map(|index| {
                let path = self.path(&paths, index, &q)?;
                Ok((path.length, -path.moment_arms.dot(&qd)))
            })
            .collect::<Result<Vec<_>, ModelError>>()
            .map(Some)
    }

    /// `state` moved on with the target from `target` to `ahead`, keeping
    /// its error from the target: the joints are moved by what the target
    /// moves, and their speeds changed by what the target's speeds change.
    /// Activations and tendon forces are left as they are.
    fn predicted(
        &self,
        state: &DVector<f64>,
        target: &Target,
        ahead: &Target,
    ) -> Result<DVector<f64>, ModelError> {
        let all: Vec<usize> = (0..self.skeleton().coordinate_count()).collect();
        self.predicted_coordinates(state, &all, target, ahead)
    }

    /// [`Model::predicted`] for the coordinates `tracked` alone, `target`
    /// and `ahead` holding one value per tracked coordinate. The other
    /// coordinates, which the muscles are not asked to control, are left as
    /// they are.
    fn predicted_coordinates(
        &self,
        state: &DVector<f64>,
        tracked: &[usize],
        target: &Target,
        ahead: &Target,
    ) -> Result<DVector<f64>, ModelError> {
        let StateParts { q, qd, .. } = self.unpack(state)?;
        let (n, k) = (q.len(), tracked.len());
        for found in [
            target.q.len(),
            target.qd.len(),
            ahead.q.len(),
            ahead.qd.len(),
        ] {
            if found != k {
                return Err(ModelError::WrongLength { expected: k, found });
            }
        }
        let mut predicted = state.clone();
        for (row, &index) in tracked.iter().enumerate() {
            let (Some(&angle), Some(&speed)) = (q.get(index), qd.get(index)) else {
                return Err(ModelError::WrongLength {
                    expected: n,
                    found: index + 1,
                });
            };
            predicted[index] = angle + (ahead.q[row] - target.q[row]);
            predicted[n + index] = speed + (ahead.qd[row] - target.qd[row]);
        }
        Ok(predicted)
    }

    /// [`Model::track`], with the muscles' paths in the state's pose taken
    /// from `found` when given. `found` must hold the paths of exactly that
    /// pose, as [`PathMemo`] ensures. `present` holds the joint speeds now
    /// when `state` is a prediction (see [`Model::track_ahead`]); the
    /// tendons' present rates of stretch are found with them.
    fn track_with(
        &self,
        state: &DVector<f64>,
        target: &Target,
        tracking: Tracking,
        found: Option<&[PathState]>,
        present: Option<Present<'_>>,
    ) -> Result<Command, ModelError> {
        let StateParts {
            q,
            qd,
            activations,
            tendon_forces,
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
        let counted = self.counted_element_forces(&q, &qd)?;
        let wanted = skeleton.inverse_dynamics(&q, &qd, &wanted_acceleration, &counted)?
            + self.damping().component_mul(&qd);

        let floor = tracking.minimum_activation.clamp(0.0, 1.0);
        let ceiling = tracking.maximum_activation.clamp(floor, 1.0);
        let paths = self.paths_in(&q, found)?;
        let muscles = self.muscles();
        let (present, paths_now) = present.unwrap_or((&qd, None));
        let fibre_speeds = if tracking.fibres_at_the_target_speed {
            &target.qd
        } else {
            &qd
        };
        let mut capacity = DMatrix::zeros(n, muscles.len());
        let mut passive = DVector::zeros(n);
        for index in 0..muscles.len() {
            let path = self.path(&paths, index, &q)?;
            let velocity = -path.moment_arms.dot(fibre_speeds);
            let activation_now = activations.get(index).copied().unwrap_or(floor);
            let now = match paths_now.and_then(|paths| paths.get(index)) {
                Some(&(length, speed)) => (length, speed, activation_now),
                None => (path.length, -path.moment_arms.dot(present), activation_now),
            };
            let velocity = self.reckoned_velocity(index, velocity, tendon_forces, tracking, now);
            let force = |activation: f64| {
                self.tracked_force(
                    index,
                    path.length,
                    velocity,
                    activation,
                    tendon_forces,
                    tracking,
                )
            };
            // Force is linear in activation, so the range from the floor to
            // the ceiling is described by its two ends.
            let (resting, full) = (force(floor)?, force(ceiling)?);
            passive += &path.moment_arms * resting;
            capacity.set_column(index, &(&path.moment_arms * (full - resting)));
        }
        // `share_load` returns the fraction of each muscle's range above the floor.
        let shared = share_load(&capacity, &passive, &wanted);
        let wanted_activations: Vec<f64> = shared
            .activations
            .iter()
            .map(|fraction| floor + (ceiling - floor) * fraction)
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
    ///
    /// The activations asked for are those wanted at the present instant;
    /// [`Model::track_coordinates_ahead`] plans for the end of the
    /// activation horizon.
    pub fn track_coordinates(
        &self,
        state: &DVector<f64>,
        tracked: &[usize],
        target: &Target,
        tracking: Tracking,
    ) -> Result<Command, ModelError> {
        self.track_coordinates_with(state, tracked, target, tracking, None, None)
    }

    /// [`Model::track_coordinates`], planned for the end of the activation
    /// horizon as [`Model::track_ahead`] is: `ahead` is the target motion of
    /// the tracked coordinates one activation horizon after `target`, and
    /// the activations asked for are those wanted then, in the state
    /// predicted for then. Only the tracked coordinates are moved on with
    /// their target; the others are left where they are.
    ///
    /// The returned joint forces and shortfall are those asked for at the
    /// end of the horizon.
    pub fn track_coordinates_ahead(
        &self,
        state: &DVector<f64>,
        tracked: &[usize],
        target: &Target,
        ahead: &Target,
        tracking: Tracking,
    ) -> Result<Command, ModelError> {
        let predicted = self.predicted_coordinates(state, tracked, target, ahead)?;
        let present = self.unpack(state)?.qd;
        let paths_now = self.present_paths(state, tracking, None)?;
        self.track_coordinates_with(
            &predicted,
            tracked,
            ahead,
            tracking,
            None,
            Some((&present, paths_now.as_deref())),
        )
    }

    /// [`Model::track_coordinates`], with the muscles' paths in the state's
    /// pose taken from `found` when given and the joint speeds now in
    /// `present` when `state` is a prediction, as in [`Model::track`].
    fn track_coordinates_with(
        &self,
        state: &DVector<f64>,
        tracked: &[usize],
        target: &Target,
        tracking: Tracking,
        found: Option<&[PathState]>,
        present: Option<Present<'_>>,
    ) -> Result<Command, ModelError> {
        let StateParts {
            q,
            qd,
            activations,
            tendon_forces,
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
        let ceiling = tracking.maximum_activation.clamp(floor, 1.0);
        let paths = self.paths_in(&q, found)?;
        let muscles = self.muscles();
        let (present, paths_now) = present.unwrap_or((&qd, None));
        // The untracked coordinates keep their own speeds.
        let mut fibre_speeds = qd.clone();
        if tracking.fibres_at_the_target_speed {
            for (row, &index) in tracked.iter().enumerate() {
                fibre_speeds[index] = target.qd[row];
            }
        }
        let mut capacity = DMatrix::zeros(k, muscles.len());
        let mut passive = DVector::zeros(n);
        for index in 0..muscles.len() {
            let path = self.path(&paths, index, &q)?;
            let velocity = -path.moment_arms.dot(&fibre_speeds);
            let activation_now = activations.get(index).copied().unwrap_or(floor);
            let now = match paths_now.and_then(|paths| paths.get(index)) {
                Some(&(length, speed)) => (length, speed, activation_now),
                None => (path.length, -path.moment_arms.dot(present), activation_now),
            };
            let velocity = self.reckoned_velocity(index, velocity, tendon_forces, tracking, now);
            let force = |activation: f64| {
                self.tracked_force(
                    index,
                    path.length,
                    velocity,
                    activation,
                    tendon_forces,
                    tracking,
                )
            };
            let (resting, full) = (force(floor)?, force(ceiling)?);
            passive += &path.moment_arms * resting;
            capacity.set_column(index, &(&selection * &path.moment_arms * (full - resting)));
        }
        let shared = share_load(&capacity, &(&selection * passive), &wanted);
        let wanted_activations: Vec<f64> = shared
            .activations
            .iter()
            .map(|fraction| floor + (ceiling - floor) * fraction)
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
        model.track_with(state, target, tracking, found, None)
    }

    /// [`Model::track_ahead`], with the paths of the predicted pose found
    /// once.
    pub fn track_ahead(
        &mut self,
        state: &DVector<f64>,
        target: &Target,
        ahead: &Target,
        tracking: Tracking,
    ) -> Result<Command, ModelError> {
        let model = self.model();
        let predicted = model.predicted(state, target, ahead)?;
        let present = model.unpack(state)?.qd;
        let paths_now = model.present_paths(state, tracking, None)?;
        let found = self.paths_of(&predicted);
        model.track_with(
            &predicted,
            ahead,
            tracking,
            found,
            Some((&present, paths_now.as_deref())),
        )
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
        model.track_coordinates_with(state, tracked, target, tracking, found, None)
    }

    /// [`Model::track_coordinates_ahead`], with the paths of the predicted
    /// pose found once.
    pub fn track_coordinates_ahead(
        &mut self,
        state: &DVector<f64>,
        tracked: &[usize],
        target: &Target,
        ahead: &Target,
        tracking: Tracking,
    ) -> Result<Command, ModelError> {
        let model = self.model();
        let predicted = model.predicted_coordinates(state, tracked, target, ahead)?;
        let present = model.unpack(state)?.qd;
        let paths_now = model.present_paths(state, tracking, None)?;
        let found = self.paths_of(&predicted);
        model.track_coordinates_with(
            &predicted,
            tracked,
            ahead,
            tracking,
            found,
            Some((&present, paths_now.as_deref())),
        )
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
