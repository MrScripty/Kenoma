//! A tree of rigid links in joint coordinates.
//!
//! Each link is attached to its parent (or to the fixed world) by a joint with
//! zero or one degree of freedom. Joints with several degrees of freedom are
//! built from massless intermediate links. The algorithms are the recursive
//! Newton–Euler and composite-rigid-body algorithms of Featherstone, *Rigid
//! Body Dynamics Algorithms* (2008), tables 5.1 and 6.2, written in link
//! coordinates.

use nalgebra::{DMatrix, DVector, Matrix3, Matrix6, Vector3, Vector6};

use crate::spatial::{
    cross_force, cross_motion, force_at_point, motion, rotation_about, spatial_inertia, Xform,
};

/// Tolerance for unit axes and orthonormal frames supplied by a caller.
const FRAME_TOLERANCE: f64 = 1e-9;

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum MultibodyError {
    #[error("link {link}: parent {parent} is not an earlier link")]
    UnknownParent { link: usize, parent: usize },
    #[error("link {link}: joint axis must have unit length")]
    AxisNotUnit { link: usize },
    #[error("link {link}: frame rotation must be orthonormal with determinant +1")]
    FrameNotRotation { link: usize },
    #[error("link {link}: mass must be finite and non-negative")]
    InvalidMass { link: usize },
    #[error("link {link}: inertia about the centre of mass must be symmetric and finite")]
    InvalidInertia { link: usize },
    #[error("expected {expected} values but received {found}")]
    WrongLength { expected: usize, found: usize },
    #[error("the mass matrix is not positive definite in this configuration")]
    SingularMassMatrix,
    #[error("link {link} does not exist")]
    UnknownLink { link: usize },
}

/// How a link moves relative to its parent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Joint {
    /// No relative motion.
    Fixed,
    /// Rotation about a unit axis given in the link frame; the coordinate is an angle in radians.
    Revolute { axis: Vector3<f64> },
    /// Translation along a unit axis given in the link frame; the coordinate is a distance in metres.
    Prismatic { axis: Vector3<f64> },
}

impl Joint {
    fn subspace(&self) -> Option<Vector6<f64>> {
        match self {
            Joint::Fixed => None,
            Joint::Revolute { axis } => Some(motion(axis, &Vector3::zeros())),
            Joint::Prismatic { axis } => Some(motion(&Vector3::zeros(), axis)),
        }
    }

    fn transform(&self, coordinate: f64) -> Xform {
        match self {
            Joint::Fixed => Xform::identity(),
            Joint::Revolute { axis } => Xform {
                rotation: rotation_about(axis, coordinate).transpose(),
                origin: Vector3::zeros(),
            },
            Joint::Prismatic { axis } => Xform {
                rotation: Matrix3::identity(),
                origin: axis * coordinate,
            },
        }
    }
}

/// Description of one link, used to build a [`Multibody`].
#[derive(Clone, Debug)]
pub struct LinkSpec {
    pub name: String,
    /// Index of the parent link, or `None` when the link hangs from the world.
    pub parent: Option<usize>,
    pub joint: Joint,
    /// Columns are the link's axes, at zero joint coordinate, expressed in the parent frame.
    pub rotation_in_parent: Matrix3<f64>,
    /// Position of the link's origin (the joint) in the parent frame, in metres.
    pub origin_in_parent: Vector3<f64>,
    pub mass: f64,
    /// Centre of mass in the link frame, in metres.
    pub com: Vector3<f64>,
    /// Rotational inertia about the centre of mass in link axes, in kg·m².
    pub inertia_about_com: Matrix3<f64>,
}

#[derive(Clone, Debug)]
struct Link {
    name: String,
    parent: Option<usize>,
    joint: Joint,
    tree: Xform,
    coordinate: Option<usize>,
    mass: f64,
    com: Vector3<f64>,
    inertia: Matrix6<f64>,
}

/// World pose of every link for one configuration.
#[derive(Clone, Debug)]
pub struct Kinematics {
    rotations: Vec<Matrix3<f64>>,
    origins: Vec<Vector3<f64>>,
}

impl Kinematics {
    /// Rotation taking link coordinates to world coordinates.
    pub fn rotation(&self, link: usize) -> Result<&Matrix3<f64>, MultibodyError> {
        self.rotations
            .get(link)
            .ok_or(MultibodyError::UnknownLink { link })
    }

    /// World position of the link origin.
    pub fn origin(&self, link: usize) -> Result<&Vector3<f64>, MultibodyError> {
        self.origins
            .get(link)
            .ok_or(MultibodyError::UnknownLink { link })
    }

    /// World position of a point given in link coordinates.
    pub fn point(&self, link: usize, local: &Vector3<f64>) -> Result<Vector3<f64>, MultibodyError> {
        Ok(self.origin(link)? + self.rotation(link)? * local)
    }

    /// The spatial force, in link coordinates, of a world-frame `force`
    /// applied to `link` at the world-frame `point`.
    pub fn force_on_link(
        &self,
        link: usize,
        force: &Vector3<f64>,
        point: &Vector3<f64>,
    ) -> Result<Vector6<f64>, MultibodyError> {
        let to_link = self.rotation(link)?.transpose();
        Ok(force_at_point(
            &(to_link * force),
            &(to_link * (point - self.origin(link)?)),
        ))
    }
}

/// World-frame velocity of every link for one state.
#[derive(Clone, Debug)]
pub struct Velocities {
    kinematics: Kinematics,
    /// Spatial velocity of each link, in that link's coordinates.
    spatial: Vec<Vector6<f64>>,
}

impl Velocities {
    fn spatial(&self, link: usize) -> Result<&Vector6<f64>, MultibodyError> {
        self.spatial
            .get(link)
            .ok_or(MultibodyError::UnknownLink { link })
    }

    /// The pose the velocities were computed for.
    pub fn kinematics(&self) -> &Kinematics {
        &self.kinematics
    }

    /// Angular velocity of the link in world coordinates, in radians per second.
    pub fn angular(&self, link: usize) -> Result<Vector3<f64>, MultibodyError> {
        let v = self.spatial(link)?;
        Ok(self.kinematics.rotation(link)? * v.fixed_rows::<3>(0))
    }

    /// Velocity, in world coordinates, of the body-fixed point given in link coordinates.
    pub fn point(&self, link: usize, local: &Vector3<f64>) -> Result<Vector3<f64>, MultibodyError> {
        let v = self.spatial(link)?;
        let (angular, linear) = (
            v.fixed_rows::<3>(0).into_owned(),
            v.fixed_rows::<3>(3).into_owned(),
        );
        Ok(self.kinematics.rotation(link)? * (linear + angular.cross(local)))
    }
}

/// Replaces a joint that turns about several axes by a chain of one-axis
/// joints joined by massless links, which is how [`Multibody`] represents it.
///
/// `body` supplies the parent, the joint position and the mass properties; its
/// own `joint` is ignored. `axes` are unit vectors in the body's frame at zero
/// coordinates, in the order the turns are applied from the parent outward.
/// `first_index` is the index the first returned link will have in the model.
/// With no axes the body is returned welded to its parent.
pub fn compound_joint(first_index: usize, body: &LinkSpec, axes: &[Vector3<f64>]) -> Vec<LinkSpec> {
    let Some((last, carriers)) = axes.split_last() else {
        return vec![LinkSpec {
            joint: Joint::Fixed,
            ..body.clone()
        }];
    };
    let mut links = Vec::with_capacity(axes.len());
    for (step, axis) in carriers.iter().enumerate() {
        let first = step == 0;
        links.push(LinkSpec {
            name: format!("{}:{}", body.name, step + 1),
            parent: if first {
                body.parent
            } else {
                Some(first_index + step - 1)
            },
            joint: Joint::Revolute { axis: *axis },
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
    let mut end = body.clone();
    end.joint = Joint::Revolute { axis: *last };
    if !carriers.is_empty() {
        end.parent = Some(first_index + carriers.len() - 1);
        end.rotation_in_parent = Matrix3::identity();
        end.origin_in_parent = Vector3::zeros();
    }
    links.push(end);
    links
}

/// A validated tree of rigid links with uniform gravity.
#[derive(Clone, Debug)]
pub struct Multibody {
    links: Vec<Link>,
    coordinates: usize,
    gravity: Vector3<f64>,
}

impl Multibody {
    /// Builds a model. Links must be listed parents first.
    pub fn new(specs: &[LinkSpec], gravity: Vector3<f64>) -> Result<Self, MultibodyError> {
        let mut links = Vec::with_capacity(specs.len());
        let mut coordinates = 0;
        for (index, spec) in specs.iter().enumerate() {
            if let Some(parent) = spec.parent {
                if parent >= index {
                    return Err(MultibodyError::UnknownParent {
                        link: index,
                        parent,
                    });
                }
            }
            match spec.joint {
                Joint::Revolute { axis } | Joint::Prismatic { axis } => {
                    if (axis.norm() - 1.0).abs() > FRAME_TOLERANCE {
                        return Err(MultibodyError::AxisNotUnit { link: index });
                    }
                }
                Joint::Fixed => {}
            }
            let r = spec.rotation_in_parent;
            let orthonormal = (r.transpose() * r - Matrix3::identity()).norm() <= FRAME_TOLERANCE;
            if !orthonormal || (r.determinant() - 1.0).abs() > FRAME_TOLERANCE {
                return Err(MultibodyError::FrameNotRotation { link: index });
            }
            if !spec.mass.is_finite() || spec.mass < 0.0 {
                return Err(MultibodyError::InvalidMass { link: index });
            }
            let inertia = spec.inertia_about_com;
            let symmetric = (inertia - inertia.transpose()).norm() <= FRAME_TOLERANCE;
            if !symmetric || inertia.iter().any(|value| !value.is_finite()) {
                return Err(MultibodyError::InvalidInertia { link: index });
            }
            let coordinate = match spec.joint {
                Joint::Fixed => None,
                Joint::Revolute { .. } | Joint::Prismatic { .. } => {
                    coordinates += 1;
                    Some(coordinates - 1)
                }
            };
            links.push(Link {
                name: spec.name.clone(),
                parent: spec.parent,
                joint: spec.joint,
                tree: Xform {
                    rotation: r.transpose(),
                    origin: spec.origin_in_parent,
                },
                coordinate,
                mass: spec.mass,
                com: spec.com,
                inertia: spatial_inertia(spec.mass, &spec.com, &inertia),
            });
        }
        Ok(Self {
            links,
            coordinates,
            gravity,
        })
    }

    /// Number of joint coordinates.
    pub fn coordinate_count(&self) -> usize {
        self.coordinates
    }

    pub fn link_count(&self) -> usize {
        self.links.len()
    }

    /// Index of the link with this name, if any.
    pub fn link_index(&self, name: &str) -> Option<usize> {
        self.links.iter().position(|link| link.name == name)
    }

    /// The coordinate driven by this link's joint, if the joint moves.
    pub fn coordinate_of(&self, link: usize) -> Option<usize> {
        self.links.get(link).and_then(|l| l.coordinate)
    }

    pub fn gravity(&self) -> &Vector3<f64> {
        &self.gravity
    }

    fn check(&self, values: &DVector<f64>) -> Result<(), MultibodyError> {
        if values.len() == self.coordinates {
            Ok(())
        } else {
            Err(MultibodyError::WrongLength {
                expected: self.coordinates,
                found: values.len(),
            })
        }
    }

    fn check_external(&self, external: &[Vector6<f64>]) -> Result<(), MultibodyError> {
        if external.is_empty() || external.len() == self.links.len() {
            Ok(())
        } else {
            Err(MultibodyError::WrongLength {
                expected: self.links.len(),
                found: external.len(),
            })
        }
    }

    fn link_transform(link: &Link, q: &DVector<f64>) -> Xform {
        let coordinate = link.coordinate.map_or(0.0, |index| q[index]);
        link.tree.then(&link.joint.transform(coordinate))
    }

    /// World pose of every link.
    pub fn kinematics(&self, q: &DVector<f64>) -> Result<Kinematics, MultibodyError> {
        self.check(q)?;
        let mut rotations: Vec<Matrix3<f64>> = Vec::with_capacity(self.links.len());
        let mut origins: Vec<Vector3<f64>> = Vec::with_capacity(self.links.len());
        for link in &self.links {
            let x = Self::link_transform(link, q);
            let (parent_rotation, parent_origin) = match link.parent {
                Some(p) => (rotations[p], origins[p]),
                None => (Matrix3::identity(), Vector3::zeros()),
            };
            rotations.push(parent_rotation * x.rotation.transpose());
            origins.push(parent_origin + parent_rotation * x.origin);
        }
        Ok(Kinematics { rotations, origins })
    }

    /// Joint forces that produce the accelerations `qdd` at state `(q, qd)`.
    ///
    /// `external` is either empty or holds, for every link, the spatial force
    /// applied to it in link coordinates (see [`Kinematics::force_on_link`]).
    /// Gravity is included.
    pub fn inverse_dynamics(
        &self,
        q: &DVector<f64>,
        qd: &DVector<f64>,
        qdd: &DVector<f64>,
        external: &[Vector6<f64>],
    ) -> Result<DVector<f64>, MultibodyError> {
        self.check(q)?;
        self.check(qd)?;
        self.check(qdd)?;
        self.check_external(external)?;
        let count = self.links.len();
        let mut transforms = Vec::with_capacity(count);
        let mut velocity: Vec<Vector6<f64>> = Vec::with_capacity(count);
        let mut acceleration: Vec<Vector6<f64>> = Vec::with_capacity(count);
        let mut force: Vec<Vector6<f64>> = Vec::with_capacity(count);
        // Gravity enters as an upward acceleration of the fixed base.
        let base_acceleration = motion(&Vector3::zeros(), &(-self.gravity));
        for (index, link) in self.links.iter().enumerate() {
            let x = Self::link_transform(link, q);
            let (parent_velocity, parent_acceleration) = match link.parent {
                Some(p) => (velocity[p], acceleration[p]),
                None => (Vector6::zeros(), base_acceleration),
            };
            let (joint_velocity, joint_acceleration) =
                match (link.joint.subspace(), link.coordinate) {
                    (Some(s), Some(c)) => (s * qd[c], s * qdd[c]),
                    _ => (Vector6::zeros(), Vector6::zeros()),
                };
            let v = x.motion_to_child(&parent_velocity) + joint_velocity;
            let a = x.motion_to_child(&parent_acceleration)
                + joint_acceleration
                + cross_motion(&v, &joint_velocity);
            let mut f = link.inertia * a + cross_force(&v, &(link.inertia * v));
            if !external.is_empty() {
                f -= external[index];
            }
            transforms.push(x);
            velocity.push(v);
            acceleration.push(a);
            force.push(f);
        }
        let mut tau = DVector::zeros(self.coordinates);
        for index in (0..count).rev() {
            let link = &self.links[index];
            if let (Some(s), Some(c)) = (link.joint.subspace(), link.coordinate) {
                tau[c] = s.dot(&force[index]);
            }
            if let Some(p) = link.parent {
                let carried = transforms[index].force_to_parent(&force[index]);
                force[p] += carried;
            }
        }
        Ok(tau)
    }

    /// Joint forces equivalent to the `external` link forces alone (no gravity,
    /// no motion): the transpose of the links' motion Jacobian applied to them.
    ///
    /// `external` holds, for every link, the spatial force applied to it in
    /// link coordinates (see [`Kinematics::force_on_link`]).
    pub fn generalized_force(
        &self,
        q: &DVector<f64>,
        external: &[Vector6<f64>],
    ) -> Result<DVector<f64>, MultibodyError> {
        self.check(q)?;
        if external.len() != self.links.len() {
            return Err(MultibodyError::WrongLength {
                expected: self.links.len(),
                found: external.len(),
            });
        }
        let transforms: Vec<Xform> = self
            .links
            .iter()
            .map(|link| Self::link_transform(link, q))
            .collect();
        let mut force = external.to_vec();
        let mut tau = DVector::zeros(self.coordinates);
        for index in (0..self.links.len()).rev() {
            let link = &self.links[index];
            if let (Some(s), Some(c)) = (link.joint.subspace(), link.coordinate) {
                tau[c] = s.dot(&force[index]);
            }
            if let Some(p) = link.parent {
                let carried = transforms[index].force_to_parent(&force[index]);
                force[p] += carried;
            }
        }
        Ok(tau)
    }

    /// The joint-space mass matrix at configuration `q`.
    pub fn mass_matrix(&self, q: &DVector<f64>) -> Result<DMatrix<f64>, MultibodyError> {
        self.check(q)?;
        let count = self.links.len();
        let transforms: Vec<Xform> = self
            .links
            .iter()
            .map(|link| Self::link_transform(link, q))
            .collect();
        let mut composite: Vec<Matrix6<f64>> = self.links.iter().map(|link| link.inertia).collect();
        for index in (0..count).rev() {
            if let Some(p) = self.links[index].parent {
                let x = transforms[index].motion_matrix();
                let carried = x.transpose() * composite[index] * x;
                composite[p] += carried;
            }
        }
        let mut mass = DMatrix::zeros(self.coordinates, self.coordinates);
        for (index, link) in self.links.iter().enumerate() {
            let (Some(s), Some(c)) = (link.joint.subspace(), link.coordinate) else {
                continue;
            };
            let mut f = composite[index] * s;
            mass[(c, c)] = s.dot(&f);
            let mut current = index;
            while let Some(p) = self.links[current].parent {
                f = transforms[current].force_to_parent(&f);
                current = p;
                let ancestor = &self.links[current];
                if let (Some(sa), Some(ca)) = (ancestor.joint.subspace(), ancestor.coordinate) {
                    let value = f.dot(&sa);
                    mass[(c, ca)] = value;
                    mass[(ca, c)] = value;
                }
            }
        }
        Ok(mass)
    }

    /// Joint accelerations produced by joint forces `tau` and `external` link forces.
    pub fn forward_dynamics(
        &self,
        q: &DVector<f64>,
        qd: &DVector<f64>,
        tau: &DVector<f64>,
        external: &[Vector6<f64>],
    ) -> Result<DVector<f64>, MultibodyError> {
        self.check(tau)?;
        let zero = DVector::zeros(self.coordinates);
        let bias = self.inverse_dynamics(q, qd, &zero, external)?;
        let factor = self
            .mass_matrix(q)?
            .cholesky()
            .ok_or(MultibodyError::SingularMassMatrix)?;
        Ok(factor.solve(&(tau - bias)))
    }

    /// Kinetic energy, summed link by link (independent of [`Self::mass_matrix`]).
    pub fn kinetic_energy(
        &self,
        q: &DVector<f64>,
        qd: &DVector<f64>,
    ) -> Result<f64, MultibodyError> {
        self.check(q)?;
        self.check(qd)?;
        let mut velocity: Vec<Vector6<f64>> = Vec::with_capacity(self.links.len());
        let mut energy = 0.0;
        for link in &self.links {
            let x = Self::link_transform(link, q);
            let parent_velocity = link.parent.map_or_else(Vector6::zeros, |p| velocity[p]);
            let joint_velocity = match (link.joint.subspace(), link.coordinate) {
                (Some(s), Some(c)) => s * qd[c],
                _ => Vector6::zeros(),
            };
            let v = x.motion_to_child(&parent_velocity) + joint_velocity;
            energy += 0.5 * v.dot(&(link.inertia * v));
            velocity.push(v);
        }
        Ok(energy)
    }

    /// World-frame velocity of every link (the outward pass of the dynamics
    /// algorithms, kept for inspection).
    pub fn velocities(
        &self,
        q: &DVector<f64>,
        qd: &DVector<f64>,
    ) -> Result<Velocities, MultibodyError> {
        self.check(qd)?;
        let kinematics = self.kinematics(q)?;
        let mut spatial: Vec<Vector6<f64>> = Vec::with_capacity(self.links.len());
        for link in &self.links {
            let x = Self::link_transform(link, q);
            let parent_velocity = link.parent.map_or_else(Vector6::zeros, |p| spatial[p]);
            let joint_velocity = match (link.joint.subspace(), link.coordinate) {
                (Some(s), Some(c)) => s * qd[c],
                _ => Vector6::zeros(),
            };
            spatial.push(x.motion_to_child(&parent_velocity) + joint_velocity);
        }
        Ok(Velocities {
            kinematics,
            spatial,
        })
    }

    /// The 3×n matrix whose column `j` is the world velocity of a body-fixed
    /// point (given in link coordinates) per unit rate of coordinate `j`.
    pub fn point_jacobian(
        &self,
        q: &DVector<f64>,
        link: usize,
        local: &Vector3<f64>,
    ) -> Result<DMatrix<f64>, MultibodyError> {
        let mut jacobian = DMatrix::zeros(3, self.coordinates);
        let mut rate = DVector::zeros(self.coordinates);
        for column in 0..self.coordinates {
            rate[column] = 1.0;
            let velocity = self.velocities(q, &rate)?.point(link, local)?;
            jacobian
                .fixed_view_mut::<3, 1>(0, column)
                .copy_from(&velocity);
            rate[column] = 0.0;
        }
        Ok(jacobian)
    }

    /// The world direction of the axis of this link's joint, or `None` for a
    /// fixed joint.
    pub fn joint_axis(
        &self,
        kinematics: &Kinematics,
        link: usize,
    ) -> Result<Option<Vector3<f64>>, MultibodyError> {
        let rotation = kinematics.rotation(link)?;
        let joint = self
            .links
            .get(link)
            .ok_or(MultibodyError::UnknownLink { link })?
            .joint;
        Ok(match joint {
            Joint::Fixed => None,
            Joint::Revolute { axis } | Joint::Prismatic { axis } => Some(rotation * axis),
        })
    }

    /// Gravitational potential energy, zero when every centre of mass is at the world origin.
    pub fn potential_energy(&self, q: &DVector<f64>) -> Result<f64, MultibodyError> {
        let kinematics = self.kinematics(q)?;
        let mut energy = 0.0;
        for (index, link) in self.links.iter().enumerate() {
            energy -= link.mass * self.gravity.dot(&kinematics.point(index, &link.com)?);
        }
        Ok(energy)
    }

    /// The mass, centre of mass and rotational inertia of link `link`, in
    /// its own frame.
    pub fn mass_properties(&self, link: usize) -> Result<MassProperties, MultibodyError> {
        let found = self
            .links
            .get(link)
            .ok_or(MultibodyError::UnknownLink { link })?;
        let c = crate::spatial::skew(&found.com);
        let about_origin: Matrix3<f64> = found.inertia.fixed_view::<3, 3>(0, 0).into_owned();
        Ok(MassProperties {
            mass: found.mass,
            com: found.com,
            inertia_about_com: about_origin - c * c.transpose() * found.mass,
        })
    }

    /// The same skeleton with `part` taken off link `link`: the link's mass,
    /// first moment and rotational inertia about its origin each lose
    /// `part`'s, so that the link and `part` together are the link as it
    /// was. An error when what is left has negative mass or an inertia that
    /// is not positive semi-definite.
    pub fn with_mass_removed(
        &self,
        link: usize,
        part: &MassProperties,
    ) -> Result<Self, MultibodyError> {
        let mut result = self.clone();
        let found = result
            .links
            .get_mut(link)
            .ok_or(MultibodyError::UnknownLink { link })?;
        let mass = found.mass - part.mass;
        if !mass.is_finite() || mass < -1e-12 * found.mass.max(1.0) {
            return Err(MultibodyError::InvalidMass { link });
        }
        let mass = mass.max(0.0);
        let moment = found.com * found.mass - part.com * part.mass;
        let inertia =
            found.inertia - spatial_inertia(part.mass, &part.com, &part.inertia_about_com);
        let com = if mass > 0.0 {
            moment / mass
        } else {
            Vector3::zeros()
        };
        let c = crate::spatial::skew(&com);
        let about_com: Matrix3<f64> =
            inertia.fixed_view::<3, 3>(0, 0).into_owned() - c * c.transpose() * mass;
        let symmetric = 0.5 * (about_com + about_com.transpose());
        let smallest = symmetric.symmetric_eigenvalues().min();
        if !smallest.is_finite() || smallest < -1e-9 * symmetric.trace().abs().max(1e-12) {
            return Err(MultibodyError::InvalidInertia { link });
        }
        found.mass = mass;
        found.com = com;
        found.inertia = spatial_inertia(mass, &com, &symmetric);
        Ok(result)
    }

    /// The same skeleton with no mass on any link.
    pub fn massless(&self) -> Self {
        let mut result = self.clone();
        for link in &mut result.links {
            link.mass = 0.0;
            link.com = Vector3::zeros();
            link.inertia = Matrix6::zeros();
        }
        result
    }

    /// The same skeleton with `part` added to link `link`.
    pub fn with_mass_added(
        &self,
        link: usize,
        part: &MassProperties,
    ) -> Result<Self, MultibodyError> {
        let negative = MassProperties {
            mass: -part.mass,
            com: part.com,
            inertia_about_com: -part.inertia_about_com,
        };
        self.with_mass_removed(link, &negative)
    }
}

/// Mass, centre of mass and rotational inertia of a part of a link, in the
/// link's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MassProperties {
    /// In kilograms.
    pub mass: f64,
    /// In metres.
    pub com: Vector3<f64>,
    /// About the centre of mass, in kg·m².
    pub inertia_about_com: Matrix3<f64>,
}

impl MassProperties {
    /// Of point masses `(mass, position)`, positions in the link's frame.
    pub fn of_points(points: impl IntoIterator<Item = (f64, Vector3<f64>)>) -> Self {
        let (mut mass, mut moment, mut about_origin) = (0.0, Vector3::zeros(), Matrix3::zeros());
        for (m, p) in points {
            mass += m;
            moment += p * m;
            about_origin += (Matrix3::identity() * p.norm_squared() - p * p.transpose()) * m;
        }
        let com = if mass > 0.0 {
            moment / mass
        } else {
            Vector3::zeros()
        };
        let about_com = about_origin
            - (Matrix3::identity() * com.norm_squared() - com * com.transpose()) * mass;
        Self {
            mass,
            com,
            inertia_about_com: about_com,
        }
    }
}
