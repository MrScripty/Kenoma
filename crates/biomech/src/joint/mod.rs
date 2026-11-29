//! Passive forces between the bodies of a skeleton: ligaments and the
//! contact of cartilage-covered joint surfaces.
//!
//! An ideal joint removes freedoms from the skeleton by construction. A real
//! joint does not: its bones are free relative to one another and are held
//! in place by forces. This module supplies those forces as **force
//! elements**. Each element looks at the pose (and speeds) of the skeleton
//! and returns the force it applies to every link, the elastic energy it
//! stores and the power it dissipates. A [`crate::model::Model`] adds the
//! forces of its elements to the equations of motion and their energies to
//! its energy account, so the energy balance of a simulation can still be
//! checked when ligaments and cartilage take part.
//!
//! - [`ligament::LigamentBundle`]: a band along a path between bone points.
//! - [`contact::ContactPair`]: a cartilage layer pressed between two smooth
//!   joint surfaces (elastic foundation).
//! - [`solid_ligament::SolidLigaments`]: ligaments as deformable bodies
//!   bound to the bones over their footprints.
//! - [`statics`]: the pose in which all forces balance.

pub mod contact;
pub mod flank;
pub mod layers;
pub mod ligament;
pub mod solid_ligament;
pub mod statics;

use std::fmt::Debug;
use std::sync::Arc;

use nalgebra::{DVector, Vector3, Vector6};

use nalgebra::Matrix3;

use crate::multibody::{Joint, Kinematics, LinkSpec, Multibody, MultibodyError, Velocities};
use crate::path::PathError;

/// The links of a body that is free in all six directions relative to its
/// parent: three massless links that slide along `translations`, two that
/// turn about the first two of `rotations`, and the body itself turning
/// about the third. The six coordinates are, in order, the three distances
/// and the three angles, applied from the parent outward.
///
/// `body` supplies the parent, the position of the joint's centre and the
/// mass properties; its own `joint` is ignored. Axes are unit vectors in the
/// body's frame at zero coordinates. `first_index` is the index the first
/// returned link will have in the model.
pub fn six_coordinate_joint(
    first_index: usize,
    body: &LinkSpec,
    translations: &[Vector3<f64>; 3],
    rotations: &[Vector3<f64>; 3],
) -> Vec<LinkSpec> {
    let joints = translations
        .iter()
        .map(|axis| Joint::Prismatic { axis: *axis })
        .chain(rotations.iter().map(|axis| Joint::Revolute { axis: *axis }));
    let mut links: Vec<LinkSpec> = Vec::with_capacity(6);
    for (step, joint) in joints.enumerate() {
        let first = step == 0;
        links.push(LinkSpec {
            name: format!("{}:{}", body.name, step + 1),
            parent: if first {
                body.parent
            } else {
                Some(first_index + step - 1)
            },
            joint,
            rotation_in_parent: if first {
                body.rotation_in_parent
            } else {
                Matrix3::identity()
            },
            origin_in_parent: if first {
                body.origin_in_parent
            } else {
                Vector3::zeros()
            },
            mass: 0.0,
            com: Vector3::zeros(),
            inertia_about_com: Matrix3::zeros(),
        });
    }
    if let Some(last) = links.last_mut() {
        last.name = body.name.clone();
        last.mass = body.mass;
        last.com = body.com;
        last.inertia_about_com = body.inertia_about_com;
    }
    links
}

/// What kind of tissue an element stands for; used to keep separate energy
/// accounts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElementKind {
    Ligament,
    Contact,
}

/// The skeleton in one state, as seen by a force element.
#[derive(Clone, Copy, Debug)]
pub struct SkeletonState<'a> {
    pub skeleton: &'a Multibody,
    pub q: &'a DVector<f64>,
    pub kinematics: &'a Kinematics,
    /// Joint speeds and link velocities; `None` when the skeleton is at rest
    /// (statics), in which case elements apply no rate-dependent force.
    pub motion: Option<(&'a DVector<f64>, &'a Velocities)>,
}

/// Energy account of one element in one state.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ElementLoad {
    /// Elastic energy stored, in joules.
    pub energy: f64,
    /// Power turned into heat, in watts (never negative).
    pub dissipation: f64,
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum ElementError {
    #[error("element `{element}`: {source}")]
    Path { element: String, source: PathError },
    #[error("element `{element}`: link {link} does not exist in the skeleton")]
    UnknownLink { element: String, link: usize },
    #[error("element `{element}`: {message}")]
    Tissue { element: String, message: String },
    #[error(transparent)]
    Skeleton(#[from] MultibodyError),
}

/// A passive force between bodies of the skeleton.
pub trait ForceElement: Debug + Send + Sync {
    fn name(&self) -> &str;

    fn kind(&self) -> ElementKind;

    /// Adds the spatial force this element applies to every link (in link
    /// coordinates, see [`Kinematics::force_on_link`]) to `forces`, which
    /// has one entry per link, and returns the element's energy account.
    fn apply(
        &self,
        state: &SkeletonState<'_>,
        forces: &mut [Vector6<f64>],
    ) -> Result<ElementLoad, ElementError>;

    /// As [`ForceElement::apply`], for a pose a small step from the one the
    /// element was last applied in: what a finite difference needs to
    /// estimate the derivative of the forces. It must leave unchanged what
    /// later calls of `apply` give. Elements whose forces follow from the
    /// pose alone give exactly `apply`, the default; an element that
    /// balances a body of tissue in every pose may balance it from its last
    /// balance with the stiffness kept from there instead of searching anew.
    fn apply_linearised(
        &self,
        state: &SkeletonState<'_>,
        forces: &mut [Vector6<f64>],
    ) -> Result<ElementLoad, ElementError> {
        self.apply(state, forces)
    }

    /// Whether the task controller that tracks every coordinate
    /// ([`crate::model::Model::track_ahead`], [`crate::model::Model::track`])
    /// counts this element's forces when it reckons the joint forces the
    /// muscles must give. False unless an element says otherwise: those
    /// forms of the controller have always left the passive elements out,
    /// and every run that uses them is unchanged. An element the muscles
    /// must press against to do their task, such as a handle the fingers
    /// close on, says true. ([`crate::model::Model::track_coordinates`]
    /// counts every element.)
    fn counted_by_controller(&self) -> bool {
        false
    }
}

/// [`element_forces`], each element answering by
/// [`ForceElement::apply_linearised`].
pub fn element_forces_linearised(
    elements: &[Arc<dyn ForceElement>],
    state: &SkeletonState<'_>,
) -> Result<(Vec<Vector6<f64>>, Vec<ElementLoad>), ElementError> {
    let mut forces = vec![Vector6::zeros(); state.skeleton.link_count()];
    let mut loads = Vec::with_capacity(elements.len());
    for element in elements {
        loads.push(element.apply_linearised(state, &mut forces)?);
    }
    Ok((forces, loads))
}

/// The forces of a set of elements on every link, with each element's
/// energy account in the order of `elements`.
pub fn element_forces(
    elements: &[Arc<dyn ForceElement>],
    state: &SkeletonState<'_>,
) -> Result<(Vec<Vector6<f64>>, Vec<ElementLoad>), ElementError> {
    let mut forces = vec![Vector6::zeros(); state.skeleton.link_count()];
    let mut loads = Vec::with_capacity(elements.len());
    for element in elements {
        loads.push(element.apply(state, &mut forces)?);
    }
    Ok((forces, loads))
}

/// Adds to `forces` the spatial force on `link` of a world-frame force with
/// the given moment about the world origin.
pub(crate) fn add_wrench(
    kinematics: &Kinematics,
    link: usize,
    force: &Vector3<f64>,
    moment_about_world_origin: &Vector3<f64>,
    forces: &mut [Vector6<f64>],
) -> Result<(), MultibodyError> {
    let to_link = kinematics.rotation(link)?.transpose();
    let origin = kinematics.origin(link)?;
    let moment = to_link * (moment_about_world_origin - origin.cross(force));
    let force = to_link * force;
    let entry = forces
        .get_mut(link)
        .ok_or(MultibodyError::UnknownLink { link })?;
    *entry += Vector6::new(moment.x, moment.y, moment.z, force.x, force.y, force.z);
    Ok(())
}
