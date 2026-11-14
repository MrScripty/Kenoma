//! A skeleton driven by muscle–tendon units.
//!
//! The model's state is the joint coordinates and speeds, one activation per
//! muscle and, when tendons are stretchy, one normalised tendon force per
//! muscle. Nothing moves the skeleton except the tensions of its muscles,
//! gravity, optional viscous joint damping and any passive force elements
//! (ligaments, joint contact) added with [`Model::with_elements`].

use std::sync::Arc;

use nalgebra::{DVector, Vector6};

use crate::joint::{element_forces, ElementError, ElementKind, ForceElement, SkeletonState};
use crate::multibody::{Multibody, MultibodyError};
use crate::muscle::activation::activation_rate;
use crate::muscle::curves::{passive_energy, tendon_energy};
use crate::muscle::unit::{MuscleError, MuscleParameters, MuscleState};
use crate::path::{MusclePath, PathError};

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
        }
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

    /// Time derivative of `state` under the given muscle excitations (0–1).
    pub fn evaluate(
        &self,
        state: &DVector<f64>,
        excitations: &[f64],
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
        let kinematics = self.skeleton.kinematics(&q)?;
        let mut derivative = DVector::zeros(state.len());
        let mut joint_forces = DVector::zeros(n);
        let mut reports = Vec::with_capacity(m);
        for (index, muscle) in self.muscles.iter().enumerate() {
            let path = muscle
                .path
                .state_in(&self.skeleton, &q, &kinematics)
                .map_err(|source| ModelError::Path {
                    muscle: muscle.name.clone(),
                    source,
                })?;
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
            joint_forces += &path.moment_arms * muscle_state.tendon_force;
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
                moment_arms: path.moment_arms,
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
