//! Several deformable bodies, and whatever else stores energy in their
//! nodes, as one function to be minimised.
//!
//! The nodes of the bodies are numbered one body after another. A term that
//! joins bodies, or ties nodes to something outside (a spring, an obstacle,
//! another body's surface), is an [`EnergyTerm`] over the same numbering.
//! [`super::newton::minimise`] finds the shape that minimises the sum.
//!
//! A body may have nodes that follow others ([`Solid::with_extension`]).
//! The system then minimises over its unknowns only: [`System::evaluate`]
//! carries the forces on tied nodes to the nodes they follow and gives the
//! stiffness of the unknowns, `Eᵀ K E` ([`super::extension`]), in a matrix
//! from [`System::stiffness_pattern`]. Every term still sees the position of
//! every node, so contact, ties and bindings need not know of the tied
//! nodes.

use std::sync::OnceLock;

use nalgebra::{Matrix3, Vector3};

use super::extension::{Extension, Reduction};
use super::solid::{Curvature, FibreHistory, Solid, SolidError};
use super::sparse::BlockMatrix;

/// Something that stores energy as a function of node positions. A term
/// must be shareable between threads (`Sync`), so that systems can be
/// solved side by side ([`super::newton::minimise_each`]).
pub trait EnergyTerm: Sync {
    /// Adds the derivative of the term's energy at `x` to `gradient` and,
    /// when a matrix is given, its second derivative to the matrix; returns
    /// the energy, in joules. `x` and `gradient` hold every node of the
    /// system.
    ///
    /// For [`Curvature::Positive`] the term must add a positive
    /// semi-definite approximation of its second derivative.
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError>;

    /// Groups of eight nodes the term can couple, so that the stiffness
    /// matrix has room for them from the start. Couplings that are not
    /// declared are still stored when they arise.
    fn couplings(&self) -> Vec<[usize; 8]> {
        Vec::new()
    }
}

/// One body of a [`System`].
struct Body<'a> {
    solid: &'a Solid,
    activations: &'a [f64],
    history: Option<&'a FibreHistory>,
    /// Index of the body's first node in the system's numbering.
    offset: usize,
}

/// Bodies and energy terms sharing one numbering of nodes.
#[derive(Default)]
pub struct System<'a> {
    node_count: usize,
    bodies: Vec<Body<'a>>,
    terms: Vec<&'a dyn EnergyTerm>,
    /// The tied nodes of every body, in the system's numbering.
    extension: Extension,
    /// The zero matrices of [`Self::full_pattern`] and
    /// [`Self::stiffness_pattern`], made on first use and copied after
    /// that: they depend only on the bodies and the terms, and a search asks
    /// for one with every evaluation of the stiffness. Adding a body or a
    /// term forgets them.
    full: OnceLock<BlockMatrix>,
    reduced: OnceLock<BlockMatrix>,
    /// How the first reduces into the second, made with them.
    reduction: OnceLock<Reduction>,
}

/// A system's energy and its derivative in one shape.
#[derive(Clone, Debug)]
pub struct Evaluation {
    /// Stored energy, in joules.
    pub energy: f64,
    /// Derivative of the energy with respect to each node position, in newtons.
    pub gradient: Vec<Vector3<f64>>,
}

impl<'a> System<'a> {
    /// A system with no bodies.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a body and returns the index of its first node in the system's
    /// numbering. With `history`, the body's fibre laws are evaluated over
    /// the time step it describes; without, with the fibres held still.
    pub fn add_body(
        &mut self,
        solid: &'a Solid,
        activations: &'a [f64],
        history: Option<&'a FibreHistory>,
    ) -> usize {
        self.forget_patterns();
        let offset = self.node_count;
        self.node_count += solid.node_count();
        match solid.extension() {
            Some(extension) => self.extension.append(extension),
            None => self.extension.append(&Extension::none(solid.node_count())),
        }
        self.bodies.push(Body {
            solid,
            activations,
            history,
            offset,
        });
        offset
    }

    /// Adds an energy term over the system's nodes.
    pub fn add_term(&mut self, term: &'a dyn EnergyTerm) {
        self.forget_patterns();
        self.terms.push(term);
    }

    fn forget_patterns(&mut self) {
        self.full = OnceLock::new();
        self.reduced = OnceLock::new();
        self.reduction = OnceLock::new();
    }

    pub fn node_count(&self) -> usize {
        self.node_count
    }

    /// The tied nodes of every body, in the system's numbering.
    pub fn extension(&self) -> &Extension {
        &self.extension
    }

    /// A zero matrix with a block wherever two unknowns share an element or
    /// a declared coupling, a tied node standing for the nodes it follows.
    pub fn stiffness_pattern(&self) -> BlockMatrix {
        if self.extension.is_empty() {
            return self.full_pattern();
        }
        self.reduced_pattern().clone()
    }

    /// The pattern of the unknowns, when nodes are tied.
    fn reduced_pattern(&self) -> &BlockMatrix {
        self.reduced.get_or_init(|| {
            let groups = self.groups();
            let mapped: Vec<Vec<usize>> = self
                .extension
                .map_groups(groups.iter().map(|group| &group[..]))
                .collect();
            BlockMatrix::for_elements(self.node_count, &mapped)
        })
    }

    /// How a matrix over every node reduces to the unknowns.
    fn reduction(&self) -> &Reduction {
        self.reduction.get_or_init(|| {
            self.extension
                .reduction(self.full_pattern_ref(), self.reduced_pattern())
        })
    }

    fn groups(&self) -> Vec<[usize; 8]> {
        let mut groups: Vec<[usize; 8]> = Vec::new();
        for body in &self.bodies {
            groups.extend(
                body.solid
                    .elements()
                    .iter()
                    .map(|element| element.nodes.map(|node| node + body.offset)),
            );
        }
        for term in &self.terms {
            groups.extend(term.couplings());
        }
        groups
    }

    /// The pattern over every node, tied or not.
    fn full_pattern(&self) -> BlockMatrix {
        self.full_pattern_ref().clone()
    }

    fn full_pattern_ref(&self) -> &BlockMatrix {
        self.full
            .get_or_init(|| BlockMatrix::for_elements(self.node_count, &self.groups()))
    }

    /// The system's energy and gradient in shape `x`. When `stiffness` is
    /// given it is overwritten with the second derivative.
    pub fn evaluate(
        &self,
        x: &[Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<Evaluation, SolidError> {
        if x.len() != self.node_count {
            return Err(SolidError::WrongLength {
                expected: self.node_count,
                found: x.len(),
            });
        }
        if self.extension.is_empty() {
            return self.gather(x, stiffness, curvature);
        }
        // With tied nodes, the stiffness over every node is gathered first
        // and reduced to the unknowns.
        let Some(reduced) = stiffness else {
            let mut evaluation = self.gather(x, None, curvature)?;
            self.extension.carry(&mut evaluation.gradient);
            return Ok(evaluation);
        };
        let mut full = self.full_pattern();
        let mut evaluation = self.gather(x, Some(&mut full), curvature)?;
        self.extension.carry(&mut evaluation.gradient);
        self.reduction().reduce(&self.extension, &full, reduced);
        Ok(evaluation)
    }

    /// The energy, and its derivative and second derivative with respect to
    /// every node, tied or not.
    fn gather(
        &self,
        x: &[Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<Evaluation, SolidError> {
        if let Some(matrix) = stiffness.as_deref_mut() {
            matrix.clear();
        }
        let mut energy = 0.0;
        let mut gradient = vec![Vector3::zeros(); x.len()];
        for body in &self.bodies {
            let nodes = body.offset..body.offset + body.solid.node_count();
            energy += body
                .solid
                .accumulate(
                    &x[nodes.clone()],
                    body.activations,
                    body.history,
                    &mut gradient[nodes],
                    stiffness.as_deref_mut().map(|matrix| (matrix, body.offset)),
                    curvature,
                )?
                .energy;
        }
        for term in &self.terms {
            energy += term.accumulate(x, &mut gradient, stiffness.as_deref_mut(), curvature)?;
        }
        Ok(Evaluation { energy, gradient })
    }
}

/// A linear spring between a node and a fixed point, with its own stiffness
/// along each coordinate axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeSpring {
    /// Node index in the system's numbering.
    pub node: usize,
    /// Where the spring is unstretched, in metres.
    pub anchor: Vector3<f64>,
    /// Stiffness along x, y and z, in newtons per metre; none may be negative.
    pub stiffness: Vector3<f64>,
}

/// A set of [`NodeSpring`]s: energy `½ Σ k (x − anchor)²` per axis.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeSprings {
    pub springs: Vec<NodeSpring>,
}

impl EnergyTerm for NodeSprings {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let mut energy = 0.0;
        for spring in &self.springs {
            let position = x.get(spring.node).ok_or(SolidError::WrongLength {
                expected: spring.node + 1,
                found: x.len(),
            })?;
            let stretch = position - spring.anchor;
            let force = spring.stiffness.component_mul(&stretch);
            energy += 0.5 * force.dot(&stretch);
            gradient[spring.node] += force;
            if let Some(matrix) = stiffness.as_deref_mut() {
                matrix.add(
                    spring.node,
                    spring.node,
                    &Matrix3::from_diagonal(&spring.stiffness),
                );
            }
        }
        Ok(energy)
    }
}
