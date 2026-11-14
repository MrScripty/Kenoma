//! A deformable body attached to the skeleton.
//!
//! Some of the body's nodes are bound to links of the skeleton and move with
//! them; the rest take the shape that balances the tissue's internal forces.
//! The tissue's inertia is neglected, so its shape depends only on the
//! current pose and activations (the quasi-static assumption usual for
//! muscle tissue in finite-element musculoskeletal models, e.g. Blemker,
//! Pinsky & Delp 2005).
//!
//! Each bound node is held in place by its link. By Newton's third law the
//! tissue pulls on the link with minus the holding force, and those pulls,
//! mapped to the joints, are the tissue's contribution to the skeleton's
//! motion. Nothing else connects the two: the joint torque of a muscle is
//! whatever its attachments transmit.

use nalgebra::{DVector, Vector3, Vector6};

use super::solid::{equilibrium, NewtonOptions, NewtonReport, Solid, SolidError};
use super::sparse::Held;
use crate::multibody::{Multibody, MultibodyError};

/// A node of the solid bound to a link of the skeleton.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attachment {
    /// Node index in the solid.
    pub node: usize,
    /// Link the node moves with.
    pub link: usize,
    /// The node's position in the link's frame, in metres.
    pub location: Vector3<f64>,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum AttachedError {
    #[error("attachment refers to node {node}, but the solid has {count} nodes")]
    UnknownNode { node: usize, count: usize },
    #[error("node {node} is attached more than once")]
    DuplicateAttachment { node: usize },
    #[error("the tissue did not reach equilibrium: {iterations} iterations left {residual} N unbalanced")]
    NotConverged { iterations: usize, residual: f64 },
    #[error(transparent)]
    Solid(#[from] SolidError),
    #[error(transparent)]
    Skeleton(#[from] MultibodyError),
}

/// A solid whose attached nodes follow the skeleton.
pub struct AttachedSolid {
    solid: Solid,
    attachments: Vec<Attachment>,
    held: Vec<Held>,
    /// Current node positions (world frame).
    x: Vec<Vector3<f64>>,
    /// Activations of the last equilibrium found.
    activations: Vec<f64>,
    /// Sub-steps used to carry the attached nodes to a new pose.
    pub pose_steps: usize,
    pub options: NewtonOptions,
}

/// What the tissue does to the skeleton in one pose.
#[derive(Clone, Debug)]
pub struct TissueLoad {
    /// Joint forces the tissue applies to the skeleton, one per coordinate.
    pub joint_forces: DVector<f64>,
    /// Force the tissue applies to each link at each attachment, in world
    /// coordinates, in the order of the attachments.
    pub attachment_forces: Vec<Vector3<f64>>,
    pub solve: NewtonReport,
    /// Smallest and largest element volume ratio.
    pub volume_ratio_range: (f64, f64),
}

impl AttachedSolid {
    /// Binds `attachments` of `solid` to a skeleton. `start` is the shape the
    /// solid has in the pose from which the first equilibrium will be sought;
    /// usually its reference shape placed in the world.
    pub fn new(
        solid: Solid,
        attachments: Vec<Attachment>,
        start: Vec<Vector3<f64>>,
    ) -> Result<Self, AttachedError> {
        let count = solid.node_count();
        if start.len() != count {
            return Err(SolidError::WrongLength {
                expected: count,
                found: start.len(),
            }
            .into());
        }
        let mut held = vec![[false; 3]; count];
        for attachment in &attachments {
            let flags = held
                .get_mut(attachment.node)
                .ok_or(AttachedError::UnknownNode {
                    node: attachment.node,
                    count,
                })?;
            if flags[0] {
                return Err(AttachedError::DuplicateAttachment {
                    node: attachment.node,
                });
            }
            *flags = [true; 3];
        }
        Ok(Self {
            solid,
            attachments,
            held,
            x: start,
            activations: Vec::new(),
            pose_steps: 4,
            options: NewtonOptions {
                // A tenth of a millinewton: far below any muscle force of interest.
                force_tolerance: 1e-4,
                max_iterations: 60,
                linear_tolerance: 1e-9,
                max_linear_iterations: 20_000,
            },
        })
    }

    pub fn solid(&self) -> &Solid {
        &self.solid
    }

    /// Current node positions.
    pub fn positions(&self) -> &[Vector3<f64>] {
        &self.x
    }

    /// Finds the tissue's equilibrium shape in skeleton pose `q` with the
    /// given activations, starting from the shape of the previous call, and
    /// returns what it does to the skeleton.
    pub fn load(
        &mut self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        activations: &[f64],
    ) -> Result<TissueLoad, AttachedError> {
        let kinematics = skeleton.kinematics(q)?;
        let targets: Vec<Vector3<f64>> = self
            .attachments
            .iter()
            .map(|a| kinematics.point(a.link, &a.location))
            .collect::<Result<_, _>>()?;
        let starts: Vec<Vector3<f64>> = self.attachments.iter().map(|a| self.x[a.node]).collect();
        let loads = vec![Vector3::zeros(); self.x.len()];
        // Carry the attached nodes to their new places, and the activations to
        // their new values, in a few sub-steps, so that no element is turned
        // inside out on the way and each solve starts near its answer.
        let previous = if self.activations.len() == activations.len() {
            self.activations.clone()
        } else {
            activations.to_vec()
        };
        let mut report = None;
        for step in 1..=self.pose_steps.max(1) {
            let fraction = step as f64 / self.pose_steps.max(1) as f64;
            let blended: Vec<f64> = previous
                .iter()
                .zip(activations)
                .map(|(old, new)| old + (new - old) * fraction)
                .collect();
            for ((attachment, start), target) in self.attachments.iter().zip(&starts).zip(&targets)
            {
                self.x[attachment.node] = start + (target - start) * fraction;
            }
            report = Some(equilibrium(
                &self.solid,
                &mut self.x,
                &self.held,
                &loads,
                &blended,
                &self.options,
            )?);
        }
        let solve = report.ok_or(AttachedError::NotConverged {
            iterations: 0,
            residual: f64::NAN,
        })?;
        if !solve.converged {
            return Err(AttachedError::NotConverged {
                iterations: solve.iterations,
                residual: solve.residual,
            });
        }
        self.activations = activations.to_vec();
        let state = self.solid.assemble(&self.x, activations, None)?;
        let mut link_forces = vec![Vector6::zeros(); skeleton.link_count()];
        let mut attachment_forces = Vec::with_capacity(self.attachments.len());
        for attachment in &self.attachments {
            // The energy gradient at a held node is the force holding it; the
            // tissue pulls on the link with the opposite force.
            let force = -state.gradient[attachment.node];
            link_forces[attachment.link] +=
                kinematics.force_on_link(attachment.link, &force, &self.x[attachment.node])?;
            attachment_forces.push(force);
        }
        Ok(TissueLoad {
            joint_forces: skeleton.generalized_force(q, &link_forces)?,
            attachment_forces,
            solve,
            volume_ratio_range: state.volume_ratio_range,
        })
    }
}
