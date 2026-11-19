//! A skeleton driven by muscle–tendon units.
//!
//! The model's state is the joint coordinates and speeds, one activation per
//! muscle and, when tendons are stretchy, one normalised tendon force per
//! muscle. Nothing moves the skeleton except the tensions of its muscles,
//! gravity, optional viscous joint damping and any passive force elements
//! (ligaments, joint contact) added with [`Model::with_elements`].

use std::borrow::Cow;
use std::sync::Arc;

use nalgebra::{DVector, Vector6};

use crate::joint::{element_forces, ElementError, ElementKind, ForceElement, SkeletonState};
use crate::multibody::{Kinematics, Multibody, MultibodyError};
use crate::muscle::activation::activation_rate;
use crate::muscle::curves::{passive_energy, tendon_energy};
use crate::muscle::unit::{MuscleError, MuscleParameters, MuscleState};
use crate::path::{MusclePath, PathError, PathState};
use crate::sheath_friction::{SheathFriction, SheathFrictionError, SheathFrictionFailure};

/// How tendons are treated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tendon {
    /// Tendons keep their slack length; fibres take up all length change.
    Rigid,
    /// Tendons stretch under load; each adds a state (its normalised force).
    Stretchy,
}

/// One muscle–tendon unit of a [`Model`].
#[derive(Clone, Debug)]
pub struct Muscle {
    pub name: String,
    pub parameters: MuscleParameters,
    pub path: MusclePath,
    /// Activation time constant, in seconds.
    pub activation_time: f64,
    /// Deactivation time constant, in seconds.
    pub deactivation_time: f64,
    /// Sharpness of the blend between activation and deactivation.
    pub activation_smoothing: f64,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ModelError {
    #[error("expected {expected} values but received {found}")]
    WrongLength { expected: usize, found: usize },
    #[error("muscle `{muscle}`: {source}")]
    Muscle { muscle: String, source: MuscleError },
    #[error("muscle `{muscle}`: {source}")]
    Path { muscle: String, source: PathError },
    #[error(transparent)]
    Skeleton(#[from] MultibodyError),
    #[error(transparent)]
    Element(#[from] ElementError),
    #[error(transparent)]
    SheathFriction(#[from] SheathFrictionError),
}

/// What the passive force elements do in one state.
pub(crate) struct PassiveForces {
    /// Spatial force on every link, in link coordinates; empty when the
    /// model has no elements.
    pub(crate) on_links: Vec<Vector6<f64>>,
    /// Elastic energy stored in ligaments, in joules.
    pub(crate) ligament_energy: f64,
    /// Elastic energy stored in joint cartilage, in joules.
    pub(crate) contact_energy: f64,
    /// Power turned into heat, in watts.
    pub(crate) dissipation: f64,
}

/// A skeleton with its muscles.
#[derive(Clone, Debug)]
pub struct Model {
    skeleton: Multibody,
    muscles: Vec<Muscle>,
    tendon: Tendon,
    /// Viscous damping of each joint coordinate, in N·m·s/rad (or N·s/m).
    damping: DVector<f64>,
    /// Passive forces between bodies: ligaments and joint contact.
    elements: Vec<Arc<dyn ForceElement>>,
    /// Friction where tendons slide in their sheaths; none unless given
    /// ([`Model::with_sheath_friction`]).
    sheath_friction: Option<SheathFriction>,
}

/// Where a call finds the muscles' paths in its pose.
pub(crate) enum Paths<'a> {
    /// Each is found when it is needed, from the skeleton's kinematics in
    /// the pose.
    Find(Kinematics),
    /// All have been found already, in the order of the muscles.
    Found(&'a [PathState]),
}

/// Muscle paths remembered for the poses met most recently, so that calls
/// of one model's [`Model::evaluate`], [`Model::track`] and
/// [`Model::track_coordinates`] in the same pose find them only once.
///
/// With load sharing solved on the joint equations, finding the muscles'
/// paths is the largest part of what those calls cost, and each call finds
/// them afresh. Yet the derivative of a tracked model calls two of them in
/// one state, and the finite-difference Jacobian of an implicit integrator
/// calls them in states that differ only in joint speeds, activations or
/// tendon forces, which share one pose. The memo finds the paths once for
/// each pose and hands them to every call in it.
///
/// It borrows the one model it serves, so it can neither serve another
/// model nor outlive a change to this one. It reuses paths only for a pose
/// equal in every bit to the one they were found in: for any other pose,
/// even one differing in the last bit of a coordinate or by the sign of a
/// zero, they are found afresh. When the paths of a state cannot be found
/// (a state of the wrong length, a path that cannot be formed), the call is
/// left to the model's own method, which reports what is wrong. So every
/// call returns exactly what the model's method of the same name returns,
/// errors included. The memo is plain owned data with nothing shared or
/// hidden: each caller keeps its own.
#[derive(Clone, Debug)]
pub struct PathMemo<'a> {
    model: &'a Model,
    /// The poses remembered, the one used most recently last: the bits of
    /// each coordinate, with every muscle's path in that pose.
    poses: Vec<(Vec<u64>, Vec<PathState>)>,
    /// How many times paths have been found for a pose not remembered.
    found: usize,
}

impl<'a> PathMemo<'a> {
    /// A memo for `model`, remembering nothing yet.
    pub fn new(model: &'a Model) -> Self {
        Self {
            model,
            poses: Vec::new(),
            found: 0,
        }
    }

    /// The model served.
    pub fn model(&self) -> &'a Model {
        self.model
    }

    /// How many times paths have been found for a pose not remembered.
    pub fn poses_found(&self) -> usize {
        self.found
    }

    /// The paths in the pose of `state`, found unless that pose is
    /// remembered; nothing if they cannot be found.
    ///
    /// A Jacobian's columns meet the pose of the state it is taken at, then
    /// one shifted pose per coordinate, then that first pose again; one more
    /// pose than coordinates is remembered so that the first survives, and
    /// one more to spare.
    pub(crate) fn paths_of(&mut self, state: &DVector<f64>) -> Option<&[PathState]> {
        let model = self.model;
        if state.len() != model.state_len() {
            return None;
        }
        let coordinates = model.skeleton.coordinate_count();
        let q = state.rows(0, coordinates).into_owned();
        let bits: Vec<u64> = q.iter().map(|value| value.to_bits()).collect();
        match self.poses.iter().position(|(pose, _)| *pose == bits) {
            Some(at) => {
                let used = self.poses.remove(at);
                self.poses.push(used);
            }
            None => {
                let paths = model.muscle_paths(&q).ok()?;
                self.found += 1;
                if self.poses.len() > coordinates + 1 {
                    self.poses.remove(0);
                }
                self.poses.push((bits, paths));
            }
        }
        self.poses.last().map(|(_, paths)| paths.as_slice())
    }

    /// [`Model::evaluate`], with the paths of the state's pose found once.
    pub fn evaluate(
        &mut self,
        state: &DVector<f64>,
        excitations: &[f64],
    ) -> Result<Evaluation, ModelError> {
        let model = self.model;
        let found = self.paths_of(state);
        model.evaluate_with(state, excitations, found)
    }
}

/// What each muscle is doing in one state.
#[derive(Clone, Debug)]
pub struct MuscleReport {
    /// Path length, in metres.
    pub length: f64,
    /// Lengthening velocity of the whole unit, in metres per second.
    pub velocity: f64,
    /// Moment arm about each joint coordinate.
    pub moment_arms: DVector<f64>,
    pub state: MuscleState,
}

/// The parts of a state vector.
#[derive(Clone, Debug)]
pub struct StateParts<'a> {
    /// Joint coordinates.
    pub q: DVector<f64>,
    /// Joint speeds.
    pub qd: DVector<f64>,
    /// One activation per muscle.
    pub activations: &'a [f64],
    /// One normalised tendon force per muscle; empty with rigid tendons.
    pub tendon_forces: &'a [f64],
}

/// Time derivative of the state, with the quantities computed on the way.
#[derive(Clone, Debug)]
pub struct Evaluation {
    pub derivative: DVector<f64>,
    /// Joint forces from all muscles together.
    pub muscle_joint_forces: DVector<f64>,
    pub muscles: Vec<MuscleReport>,
    /// Power the active fibres deliver, in watts: active fibre force times
    /// shortening speed, summed over muscles. Negative when active fibres are
    /// being stretched and absorb energy.
    pub active_power: f64,
    /// Power removed by joint damping, in watts.
    pub damping_power: f64,
    /// Power turned into heat inside the passive force elements, in watts.
    pub element_dissipation: f64,
    /// Power turned into heat where tendons slide in their sheaths, in
    /// watts; zero without [`Model::with_sheath_friction`].
    pub friction_dissipation: f64,
}

/// Mechanical energy held by the model in one state, in joules.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Energy {
    /// Kinetic energy of the skeleton.
    pub kinetic: f64,
    /// Gravitational potential energy of the skeleton.
    pub gravitational: f64,
    /// Elastic energy stored in stretched tendons.
    pub tendon: f64,
    /// Elastic energy stored in passively stretched fibres.
    pub passive_fibre: f64,
    /// Elastic energy stored in stretched ligaments.
    pub ligament: f64,
    /// Elastic energy stored in compressed joint cartilage.
    pub contact: f64,
}

impl Energy {
    pub fn total(&self) -> f64 {
        self.kinetic
            + self.gravitational
            + self.tendon
            + self.passive_fibre
            + self.ligament
            + self.contact
    }
}

impl Model {
    pub fn new(skeleton: Multibody, muscles: Vec<Muscle>, tendon: Tendon) -> Self {
        let damping = DVector::zeros(skeleton.coordinate_count());
        Self {
            skeleton,
            muscles,
            tendon,
            damping,
            elements: Vec::new(),
            sheath_friction: None,
        }
    }

    /// Sets friction where tendons slide in their sheaths (R18g; `None`,
    /// the default, is frictionless): the muscles' joint forces in
    /// [`Model::evaluate`] then depend on which way, and how fast, each
    /// tendon slides. The controllers and [`Model::energy`] are unchanged.
    pub fn with_sheath_friction(
        mut self,
        friction: Option<SheathFriction>,
    ) -> Result<Self, ModelError> {
        self.sheath_friction = friction
            .map(|friction| friction.validated(self.muscles.len()))
            .transpose()?;
        Ok(self)
    }

    /// The friction where tendons slide in their sheaths, if any.
    pub fn sheath_friction(&self) -> Option<&SheathFriction> {
        self.sheath_friction.as_ref()
    }

    /// Adds passive force elements (ligaments, joint contact) to the model.
    pub fn with_elements(mut self, elements: Vec<Arc<dyn ForceElement>>) -> Self {
        self.elements.extend(elements);
        self
    }

    /// The model's passive force elements.
    pub fn elements(&self) -> &[Arc<dyn ForceElement>] {
        &self.elements
    }

    /// The forces of the passive elements in state `(q, qd)`, with the
    /// elastic energy they store and the power they dissipate.
    pub(crate) fn passive_forces(
        &self,
        q: &DVector<f64>,
        qd: &DVector<f64>,
    ) -> Result<PassiveForces, ModelError> {
        let mut found = PassiveForces {
            on_links: Vec::new(),
            ligament_energy: 0.0,
            contact_energy: 0.0,
            dissipation: 0.0,
        };
        if self.elements.is_empty() {
            return Ok(found);
        }
        let velocities = self.skeleton.velocities(q, qd)?;
        let state = SkeletonState {
            skeleton: &self.skeleton,
            q,
            kinematics: velocities.kinematics(),
            motion: Some((qd, &velocities)),
        };
        let (forces, loads) = element_forces(&self.elements, &state)?;
        found.on_links = forces;
        for (element, load) in self.elements.iter().zip(&loads) {
            match element.kind() {
                ElementKind::Ligament => found.ligament_energy += load.energy,
                ElementKind::Contact => found.contact_energy += load.energy,
            }
            found.dissipation += load.dissipation;
        }
        Ok(found)
    }

    /// Sets viscous joint damping, one value per coordinate.
    pub fn with_damping(mut self, damping: DVector<f64>) -> Result<Self, ModelError> {
        if damping.len() != self.skeleton.coordinate_count() {
            return Err(ModelError::WrongLength {
                expected: self.skeleton.coordinate_count(),
                found: damping.len(),
            });
        }
        self.damping = damping;
        Ok(self)
    }

    pub fn skeleton(&self) -> &Multibody {
        &self.skeleton
    }

    /// Viscous damping of each joint coordinate.
    pub fn damping(&self) -> &DVector<f64> {
        &self.damping
    }

    pub fn muscles(&self) -> &[Muscle] {
        &self.muscles
    }

    pub fn tendon(&self) -> Tendon {
        self.tendon
    }

    /// Number of values in the state vector.
    pub fn state_len(&self) -> usize {
        let per_muscle = if self.tendon == Tendon::Stretchy {
            2
        } else {
            1
        };
        2 * self.skeleton.coordinate_count() + per_muscle * self.muscles.len()
    }

    /// Builds a state vector. `tendon_forces` (normalised) is used only with stretchy tendons.
    pub fn pack(
        &self,
        q: &DVector<f64>,
        qd: &DVector<f64>,
        activations: &[f64],
        tendon_forces: &[f64],
    ) -> Result<DVector<f64>, ModelError> {
        let (n, m) = (self.skeleton.coordinate_count(), self.muscles.len());
        let stretchy = self.tendon == Tendon::Stretchy;
        let lengths = [
            (q.len(), n),
            (qd.len(), n),
            (activations.len(), m),
            (
                tendon_forces.len(),
                if stretchy { m } else { tendon_forces.len() },
            ),
        ];
        for (found, expected) in lengths {
            if found != expected {
                return Err(ModelError::WrongLength { expected, found });
            }
        }
        let mut state = DVector::zeros(self.state_len());
        state.rows_mut(0, n).copy_from(q);
        state.rows_mut(n, n).copy_from(qd);
        for (index, activation) in activations.iter().enumerate() {
            state[2 * n + index] = *activation;
        }
        if stretchy {
            for (index, force) in tendon_forces.iter().enumerate() {
                state[2 * n + m + index] = *force;
            }
        }
        Ok(state)
    }

    /// Splits a state vector into its parts.
    pub fn unpack<'a>(&self, state: &'a DVector<f64>) -> Result<StateParts<'a>, ModelError> {
        if state.len() != self.state_len() {
            return Err(ModelError::WrongLength {
                expected: self.state_len(),
                found: state.len(),
            });
        }
        let (n, m) = (self.skeleton.coordinate_count(), self.muscles.len());
        let values = state.as_slice();
        let tendon_forces = if self.tendon == Tendon::Stretchy {
            &values[2 * n + m..]
        } else {
            &values[..0]
        };
        Ok(StateParts {
            q: state.rows(0, n).into_owned(),
            qd: state.rows(n, n).into_owned(),
            activations: &values[2 * n..2 * n + m],
            tendon_forces,
        })
    }

    /// Normalised tendon forces that put every muscle in equilibrium at rest
    /// in pose `q` with the given activations.
    pub fn tendon_equilibrium(
        &self,
        q: &DVector<f64>,
        activations: &[f64],
    ) -> Result<Vec<f64>, ModelError> {
        if activations.len() != self.muscles.len() {
            return Err(ModelError::WrongLength {
                expected: self.muscles.len(),
                found: activations.len(),
            });
        }
        let kinematics = self.skeleton.kinematics(q)?;
        self.muscles
            .iter()
            .zip(activations)
            .map(|(muscle, &activation)| {
                let path = muscle
                    .path
                    .state_in(&self.skeleton, q, &kinematics)
                    .map_err(|source| ModelError::Path {
                        muscle: muscle.name.clone(),
                        source,
                    })?;
                let state = muscle
                    .parameters
                    .equilibrium(path.length, 0.0, activation)
                    .map_err(|source| ModelError::Muscle {
                        muscle: muscle.name.clone(),
                        source,
                    })?;
                Ok(state.tendon_force / muscle.parameters.max_isometric_force)
            })
            .collect()
    }

    /// Every muscle's path in pose `q`, in the order of the muscles.
    pub(crate) fn muscle_paths(&self, q: &DVector<f64>) -> Result<Vec<PathState>, ModelError> {
        let paths = self.paths_in(q, None)?;
        (0..self.muscles.len())
            .map(|index| self.path(&paths, index, q).map(Cow::into_owned))
            .collect()
    }

    /// Where the muscles' paths in pose `q` are to come from: `found`, when
    /// they have been found for exactly this pose already, or otherwise the
    /// skeleton's kinematics in the pose, from which each is found when it
    /// is needed.
    pub(crate) fn paths_in<'a>(
        &self,
        q: &DVector<f64>,
        found: Option<&'a [PathState]>,
    ) -> Result<Paths<'a>, ModelError> {
        Ok(match found {
            Some(found) => Paths::Found(found),
            None => Paths::Find(self.skeleton.kinematics(q)?),
        })
    }

    /// The path of muscle `index` in pose `q`, from `paths`.
    pub(crate) fn path<'a>(
        &self,
        paths: &'a Paths<'_>,
        index: usize,
        q: &DVector<f64>,
    ) -> Result<Cow<'a, PathState>, ModelError> {
        let muscle = self.muscles.get(index).ok_or(ModelError::WrongLength {
            expected: self.muscles.len(),
            found: index + 1,
        })?;
        match paths {
            Paths::Find(kinematics) => muscle
                .path
                .state_in(&self.skeleton, q, kinematics)
                .map(Cow::Owned)
                .map_err(|source| ModelError::Path {
                    muscle: muscle.name.clone(),
                    source,
                }),
            Paths::Found(found) => {
                found
                    .get(index)
                    .map(Cow::Borrowed)
                    .ok_or(ModelError::WrongLength {
                        expected: self.muscles.len(),
                        found: found.len(),
                    })
            }
        }
    }

    /// Time derivative of `state` under the given muscle excitations (0–1).
    pub fn evaluate(
        &self,
        state: &DVector<f64>,
        excitations: &[f64],
    ) -> Result<Evaluation, ModelError> {
        self.evaluate_with(state, excitations, None)
    }

    /// [`Model::evaluate`], with the muscles' paths in the state's pose
    /// taken from `found` when given. `found` must hold the paths of
    /// exactly that pose, as [`PathMemo`] ensures.
    pub(crate) fn evaluate_with(
        &self,
        state: &DVector<f64>,
        excitations: &[f64],
        found: Option<&[PathState]>,
    ) -> Result<Evaluation, ModelError> {
        let (n, m) = (self.skeleton.coordinate_count(), self.muscles.len());
        if excitations.len() != m {
            return Err(ModelError::WrongLength {
                expected: m,
                found: excitations.len(),
            });
        }
        let StateParts {
            q,
            qd,
            activations,
            tendon_forces,
        } = self.unpack(state)?;
        let paths = self.paths_in(&q, found)?;
        let mut derivative = DVector::zeros(state.len());
        let mut joint_forces = DVector::zeros(n);
        let mut reports = Vec::with_capacity(m);
        // Friction needs the skeleton's kinematics in the pose, found once
        // and only when some muscle has a sheath.
        let mut friction_kinematics: Option<Kinematics> = None;
        let mut friction_dissipation = 0.0;
        for (index, muscle) in self.muscles.iter().enumerate() {
            let path = self.path(&paths, index, &q)?;
            // Tension does positive work as the path shortens: dL/dt = −r·q̇.
            let velocity = -path.moment_arms.dot(&qd);
            let activation = activations[index];
            let wrap = |source| ModelError::Muscle {
                muscle: muscle.name.clone(),
                source,
            };
            let muscle_state = match self.tendon {
                Tendon::Rigid => muscle
                    .parameters
                    .rigid_tendon(path.length, velocity, activation)
                    .map_err(wrap)?,
                Tendon::Stretchy => {
                    let (rate, muscle_state) = muscle
                        .parameters
                        .tendon_force_rate(path.length, velocity, activation, tendon_forces[index])
                        .map_err(wrap)?;
                    derivative[2 * n + m + index] = rate;
                    muscle_state
                }
            };
            match self.friction_forces(index, &q, &paths, &mut friction_kinematics, velocity)? {
                None => joint_forces += &path.moment_arms * muscle_state.tendon_force,
                Some(sliding) => {
                    friction_dissipation += SheathFriction::dissipation(
                        muscle_state.tendon_force,
                        &path.moment_arms,
                        &sliding,
                        &qd,
                    );
                    joint_forces += sliding * muscle_state.tendon_force;
                }
            }
            derivative[2 * n + index] = activation_rate(
                activation,
                excitations[index],
                muscle.activation_time,
                muscle.deactivation_time,
                muscle.activation_smoothing,
            );
            reports.push(MuscleReport {
                length: path.length,
                velocity,
                moment_arms: match path {
                    Cow::Owned(path) => path.moment_arms,
                    Cow::Borrowed(path) => path.moment_arms.clone(),
                },
                state: muscle_state,
            });
        }
        let active_power: f64 = reports
            .iter()
            .map(|report| -report.state.active_fiber_force * report.state.fiber_velocity)
            .sum();
        let damping_power = self.damping.component_mul(&qd).dot(&qd);
        let applied = &joint_forces - self.damping.component_mul(&qd);
        let passive = self.passive_forces(&q, &qd)?;
        let qdd = self
            .skeleton
            .forward_dynamics(&q, &qd, &applied, &passive.on_links)?;
        derivative.rows_mut(0, n).copy_from(&qd);
        derivative.rows_mut(n, n).copy_from(&qdd);
        Ok(Evaluation {
            derivative,
            muscle_joint_forces: joint_forces,
            muscles: reports,
            active_power,
            damping_power,
            element_dissipation: passive.dissipation,
            friction_dissipation,
        })
    }

    /// The joint forces of unit tension in muscle `index` with friction in
    /// its sheaths, lengthening at `velocity`; `None` without friction or
    /// without a sheathed wrap, when its moment arms are its joint forces.
    fn friction_forces(
        &self,
        index: usize,
        q: &DVector<f64>,
        paths: &Paths<'_>,
        found: &mut Option<Kinematics>,
        velocity: f64,
    ) -> Result<Option<DVector<f64>>, ModelError> {
        let Some(friction) = &self.sheath_friction else {
            return Ok(None);
        };
        if !friction.acts_on(index) {
            return Ok(None);
        }
        let kinematics = match paths {
            Paths::Find(kinematics) => kinematics,
            Paths::Found(_) => match found {
                Some(kinematics) => &*kinematics,
                slot @ None => &*slot.insert(self.skeleton.kinematics(q)?),
            },
        };
        let muscle = &self.muscles[index];
        friction
            .joint_forces(index, &muscle.path, &self.skeleton, q, kinematics, velocity)
            .map_err(|failure| match failure {
                SheathFrictionFailure::Path(source) => ModelError::Path {
                    muscle: muscle.name.clone(),
                    source,
                },
                SheathFrictionFailure::Skeleton(source) => ModelError::Skeleton(source),
            })
    }

    /// Mechanical energy of the model in `state`.
    pub fn energy(&self, state: &DVector<f64>) -> Result<Energy, ModelError> {
        let StateParts {
            q,
            qd,
            activations,
            tendon_forces,
        } = self.unpack(state)?;
        let kinematics = self.skeleton.kinematics(&q)?;
        let (mut tendon, mut passive_fibre) = (0.0, 0.0);
        for (index, muscle) in self.muscles.iter().enumerate() {
            let path = muscle
                .path
                .state_in(&self.skeleton, &q, &kinematics)
                .map_err(|source| ModelError::Path {
                    muscle: muscle.name.clone(),
                    source,
                })?;
            let wrap = |source| ModelError::Muscle {
                muscle: muscle.name.clone(),
                source,
            };
            let p = &muscle.parameters;
            let state = match self.tendon {
                Tendon::Rigid => p
                    .rigid_tendon(path.length, 0.0, activations[index])
                    .map_err(wrap)?,
                Tendon::Stretchy => {
                    p.tendon_force_rate(path.length, 0.0, activations[index], tendon_forces[index])
                        .map_err(wrap)?
                        .1
                }
            };
            tendon += p.max_isometric_force
                * p.tendon_slack_length
                * tendon_energy(1.0 + state.tendon_strain, p.tendon_strain_at_one_norm_force);
            passive_fibre += p.max_isometric_force
                * p.optimal_fiber_length
                * passive_energy(state.norm_fiber_length, p.passive_strain_at_one_norm_force);
        }
        let passive = self.passive_forces(&q, &qd)?;
        Ok(Energy {
            kinetic: self.skeleton.kinetic_energy(&q, &qd)?,
            gravitational: self.skeleton.potential_energy(&q)?,
            tendon,
            passive_fibre,
            ligament: passive.ligament_energy,
            contact: passive.contact_energy,
        })
    }
}
