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

use nalgebra::{Matrix3, SMatrix, Vector3};

#[cfg(feature = "parallel")]
use super::element::ElementResponse;
use super::extension::{Extension, Reduction};
use super::semismooth::Complementarity;
#[cfg(feature = "parallel")]
use super::solid::BRICKS_PER_TASK;
use super::solid::{Curvature, FibreHistory, KeptBricks, Solid, SolidError};
use super::sparse::BlockMatrix;

#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
#[path = "system_device.rs"]
mod device;
/// The contact terms the GPU evaluates, as it evaluates them (lane GPU4).
#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
pub use device::DeviceContactParts;
#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
pub(super) use device::{evaluations as device_evaluations, work as device_work};
#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
#[path = "device_contact.rs"]
mod device_contact;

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

    /// The term as a contact whose pressures the search may change
    /// ([`super::semismooth`]); `None` for every other term.
    fn complementarity(&self) -> Option<&dyn Complementarity> {
        None
    }

    /// The term as the Prony laws' term ([`super::prony::Viscoelastic`]),
    /// whose bricks the CUDA back end evaluates on the GPU with the bodies'
    /// own (lane GPU2); `None` for every other term.
    fn viscoelastic(&self) -> Option<&super::prony::Viscoelastic<'_>> {
        None
    }

    /// The term as the Kelvin–Voigt viscosity of a step
    /// ([`super::viscosity::Voigt`]), whose bricks the CUDA back end
    /// evaluates on the GPU beside the bodies' own (lane GPU7); `None` for
    /// every other term.
    fn voigt(&self) -> Option<&super::viscosity::Voigt<'_>> {
        None
    }

    /// The term as a contact the CUDA back end can evaluate on the GPU
    /// (lane GPU4); `None` for every other term, which the host evaluates.
    fn device_contact(&self) -> Option<DeviceContact<'_>> {
        None
    }

    /// The term's kind, for the CUDA back end's profile of the terms it
    /// leaves on the host (`KENOMA_CUDA_TERM_PROFILE`, lane GPU4).
    fn kind(&self) -> &'static str {
        std::any::type_name::<Self>()
    }
}

/// A contact term as the CUDA back end evaluates it on the GPU (lane GPU4):
/// the same energy, forces and stiffness as its own
/// [`EnergyTerm::accumulate`], from the same data.
#[derive(Clone, Copy)]
pub enum DeviceContact<'a> {
    /// A body's surface points against a rigid obstacle's signed distance,
    /// read through the smooth interpolant
    /// ([`super::contact::smooth_interpolant`]), each with its pressure
    /// (none beyond the list's end).
    Obstacle {
        contact: &'a super::contact::ObstacleContact<'a>,
        multipliers: &'a [f64],
    },
    /// A body's points held against the planes of another body's
    /// triangles ([`super::mesh_contact::MeshContact::frozen`]).
    Mesh {
        contact: &'a super::mesh_contact::MeshContact<'a>,
        planes: &'a [super::mesh_contact::HeldPlane],
    },
    /// A tethered interface's points, each pulled towards its anchor on
    /// the other body by the saturating shear law with `stiffness` and
    /// `limit` ([`super::interface::InterfaceLaw::Tethered`]). Lane GPU6:
    /// also a bonded interface, a frictionless one on held pairings
    /// ([`super::interface::InterfaceLaw::Touching`]) and a sliding one on
    /// held pairings (`stiffness` and `limit` its shear's, zero when free);
    /// the interface's own law says which, and its settings give the
    /// penalty.
    Tether {
        interface: &'a super::interface::SharedInterface,
        stiffness: f64,
        limit: f64,
    },
}

/// One body of a [`System`].
struct Body<'a> {
    solid: &'a Solid,
    activations: &'a [f64],
    history: Option<&'a FibreHistory>,
    /// Index of the body's first node in the system's numbering.
    offset: usize,
}

/// [`System::term_forces`]: the whole system's force on every node, then
/// each named term's force on every node.
pub type TermForces = (Vec<Vector3<f64>>, Vec<(String, Vec<Vector3<f64>>)>);

/// Bodies and energy terms sharing one numbering of nodes.
#[derive(Default)]
pub struct System<'a> {
    node_count: usize,
    bodies: Vec<Body<'a>>,
    terms: Vec<&'a dyn EnergyTerm>,
    /// Names of the terms for [`Self::node_force_parts`], when the maker
    /// gave them ([`Self::name_last_term`]); empty otherwise.
    term_names: Vec<String>,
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
    /// The bricks on the GPU (feature `cuda`), made on first use when the
    /// CUDA back end is selected; `None` when they could not be.
    #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
    device: OnceLock<Option<std::sync::Mutex<device::DeviceSystem>>>,
}

/// One part of a system evaluated alone ([`System::parts_at`]).
pub(super) struct PartValue {
    pub name: String,
    pub energy: f64,
    pub gradient: Vec<Vector3<f64>>,
    /// The part's exact stiffness times the direction asked for.
    pub product: Option<Vec<Vector3<f64>>>,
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

    /// Names the term added last, for [`Self::node_force_parts`]. A
    /// diagnostic: a system whose terms are not named works the same.
    pub fn name_last_term(&mut self, name: impl Into<String>) {
        self.term_names
            .resize(self.terms.len().saturating_sub(1), String::new());
        self.term_names.push(name.into());
    }

    /// A diagnostic: the force on node `node` (in the system's numbering)
    /// in shape `x`, split into the bodies' material and each term, in the
    /// order the terms were added, with each term's name
    /// ([`Self::name_last_term`]; empty when not named). Each part is minus
    /// that part's derivative of the energy; the material's part is the
    /// rest of the system's (and so includes what the tied nodes carry).
    pub fn node_force_parts(
        &self,
        x: &[Vector3<f64>],
        node: usize,
    ) -> Result<Vec<(String, Vector3<f64>)>, SolidError> {
        let total = -self.evaluate(x, None, Curvature::Exact)?.gradient[node];
        let mut parts = Vec::with_capacity(self.terms.len() + 1);
        let mut terms_sum = Vector3::zeros();
        for (index, term) in self.terms.iter().enumerate() {
            let mut gradient = vec![Vector3::zeros(); x.len()];
            term.accumulate(x, &mut gradient, None, Curvature::Exact)?;
            let force = -gradient[node];
            terms_sum += force;
            let name = self.term_names.get(index).cloned().unwrap_or_default();
            parts.push((name, force));
        }
        parts.insert(0, ("material".to_owned(), total - terms_sum));
        Ok(parts)
    }

    /// A diagnostic (tissue round T29): the force each term applies to
    /// every node in shape `x`, with each term's name
    /// ([`Self::name_last_term`]), in the order the terms were added, and
    /// first the whole system's force on every node (minus its gradient).
    /// [`Self::node_force_parts`] for every node at once.
    pub fn term_forces(&self, x: &[Vector3<f64>]) -> Result<TermForces, SolidError> {
        let total: Vec<Vector3<f64>> = self
            .evaluate(x, None, Curvature::Exact)?
            .gradient
            .iter()
            .map(|g| -g)
            .collect();
        let mut parts = Vec::with_capacity(self.terms.len());
        for (index, term) in self.terms.iter().enumerate() {
            let mut gradient = vec![Vector3::zeros(); x.len()];
            term.accumulate(x, &mut gradient, None, Curvature::Exact)?;
            let name = self.term_names.get(index).cloned().unwrap_or_default();
            parts.push((name, gradient.iter().map(|g| -g).collect()));
        }
        Ok((total, parts))
    }

    fn forget_patterns(&mut self) {
        self.full = OnceLock::new();
        self.reduced = OnceLock::new();
        self.reduction = OnceLock::new();
        #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
        {
            self.device = OnceLock::new();
        }
    }

    pub fn node_count(&self) -> usize {
        self.node_count
    }

    /// The index of each body's first node, in the order the bodies were
    /// added.
    pub fn body_offsets(&self) -> Vec<usize> {
        self.bodies.iter().map(|body| body.offset).collect()
    }

    /// The terms whose contact pressures the search may change
    /// ([`EnergyTerm::complementarity`]), in the order they were added.
    pub fn complementarities(&self) -> Vec<&dyn Complementarity> {
        self.terms
            .iter()
            .filter_map(|term| term.complementarity())
            .collect()
    }

    /// The tied nodes of every body, in the system's numbering.
    pub fn extension(&self) -> &Extension {
        &self.extension
    }

    /// Each unknown node's lumped share of the bodies' reference volume, in
    /// cubic metres ([`Solid::lumped_volumes`]), with the share of each tied
    /// node carried to the nodes it follows in proportion to the sizes of
    /// its weights; zero on tied nodes.
    pub fn lumped_volumes(&self) -> Vec<f64> {
        let mut volumes = Vec::with_capacity(self.node_count);
        for body in &self.bodies {
            volumes.extend(body.solid.lumped_volumes());
        }
        for entry in self.extension.tied() {
            let volume = std::mem::take(&mut volumes[entry.node]);
            let total: f64 = entry.weights.iter().map(|w| w.abs()).sum();
            if total > 0.0 {
                for (master, weight) in entry.masters.iter().zip(&entry.weights) {
                    volumes[*master] += volume * weight.abs() / total;
                }
            }
        }
        volumes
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
            // Lane GPU9: on the CUDA back end, from a kept pattern of the
            // bodies with the terms' couplings added (the same pattern).
            #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
            if let Some(pattern) = device::kept_reduced_pattern(self) {
                return pattern;
            }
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

    /// The groups of nodes that can be coupled: every brick's, every
    /// aggregate's that shares a volume law ([`Solid::with_aggregates`]),
    /// and the terms' declared couplings.
    fn groups(&self) -> Vec<Vec<usize>> {
        let mut groups = self.body_groups();
        groups.extend(self.term_groups());
        groups
    }

    /// The bodies' groups of [`Self::groups`]: every brick's and every
    /// aggregate's.
    fn body_groups(&self) -> Vec<Vec<usize>> {
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for body in &self.bodies {
            groups.extend(body.solid.elements().iter().map(|element| {
                element
                    .nodes
                    .iter()
                    .map(|node| node + body.offset)
                    .collect()
            }));
            groups.extend(
                body.solid
                    .volume_group_nodes()
                    .into_iter()
                    .map(|nodes| nodes.iter().map(|node| node + body.offset).collect()),
            );
        }
        groups
    }

    /// The terms' declared couplings of [`Self::groups`].
    fn term_groups(&self) -> Vec<Vec<usize>> {
        let mut groups: Vec<Vec<usize>> = Vec::new();
        for term in &self.terms {
            groups.extend(term.couplings().into_iter().map(|group| group.to_vec()));
        }
        groups
    }

    /// The pattern over every node, tied or not.
    fn full_pattern(&self) -> BlockMatrix {
        self.full_pattern_ref().clone()
    }

    fn full_pattern_ref(&self) -> &BlockMatrix {
        self.full.get_or_init(|| {
            // Lane GPU9: on the CUDA back end, from a kept pattern of the
            // bodies with the terms' couplings added (the same pattern).
            #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
            if let Some(pattern) = device::kept_full_pattern(self) {
                return pattern;
            }
            BlockMatrix::for_elements(self.node_count, &self.groups())
        })
    }

    /// The system's energy and gradient in shape `x`. When `stiffness` is
    /// given it is overwritten with the second derivative.
    pub fn evaluate(
        &self,
        x: &[Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<Evaluation, SolidError> {
        self.evaluate_with(x, stiffness, curvature, None)
    }

    /// As [`Self::evaluate`] with the exact stiffness ([`Curvature::Exact`]),
    /// keeping in `kept` each brick's stiffness, so that the positive
    /// stiffness in the same shape can be formed from them
    /// ([`Self::positive_stiffness`]) without evaluating the bricks again.
    pub fn evaluate_keeping(
        &self,
        x: &[Vector3<f64>],
        stiffness: &mut BlockMatrix,
        kept: &mut KeptStiffness,
    ) -> Result<Evaluation, SolidError> {
        kept.x.clear();
        kept.bodies
            .resize_with(self.bodies.len(), KeptBricks::default);
        let evaluation =
            self.evaluate_with(x, Some(stiffness), Curvature::Exact, Some(&mut kept.bodies))?;
        kept.x.extend_from_slice(x);
        Ok(evaluation)
    }

    /// Overwrites `stiffness` with the system's positive stiffness
    /// ([`Curvature::Positive`]) in shape `x`: the matrix
    /// `self.evaluate(x, Some(stiffness), Curvature::Positive)` gives, bit
    /// for bit. When `kept` was kept by [`Self::evaluate_keeping`] in this
    /// same shape, the bricks' part is formed from it, removing each
    /// brick's negative curvature from the stiffness already evaluated
    /// (most iterations of the tissue's searches need both: the exact
    /// stiffness is tried first and is often not positive definite);
    /// otherwise the system is evaluated again.
    pub fn positive_stiffness(
        &self,
        x: &[Vector3<f64>],
        kept: &KeptStiffness,
        stiffness: &mut BlockMatrix,
    ) -> Result<(), SolidError> {
        self.positive_stiffness_filtered(x, kept, stiffness, EigenFilter::Clamp)
    }

    /// As [`Self::evaluate`] without the stiffness, keeping each brick's
    /// stiffness in `kept` for [`Self::positive_stiffness`] in the same
    /// shape, without assembling the exact stiffness.
    pub fn evaluate_kept_only(
        &self,
        x: &[Vector3<f64>],
        kept: &mut KeptStiffness,
    ) -> Result<Evaluation, SolidError> {
        kept.x.clear();
        kept.bodies
            .resize_with(self.bodies.len(), KeptBricks::default);
        let evaluation = self.evaluate_with(x, None, Curvature::Exact, Some(&mut kept.bodies))?;
        kept.x.extend_from_slice(x);
        Ok(evaluation)
    }

    /// [`Self::positive_stiffness`], each brick's negative curvature removed
    /// as `filter` says. [`EigenFilter::Clamp`] gives exactly
    /// [`Self::positive_stiffness`]; the terms add their own positive parts
    /// in either case.
    pub fn positive_stiffness_filtered(
        &self,
        x: &[Vector3<f64>],
        kept: &KeptStiffness,
        stiffness: &mut BlockMatrix,
        filter: EigenFilter,
    ) -> Result<(), SolidError> {
        let same_shape = kept.x.len() == x.len()
            && kept.x.iter().zip(x).all(|(a, b)| {
                a.iter()
                    .zip(b.iter())
                    .all(|(p, q)| p.to_bits() == q.to_bits())
            });
        let complete = kept.bodies.len() == self.bodies.len()
            && self
                .bodies
                .iter()
                .zip(&kept.bodies)
                .all(|(body, bricks)| bricks.len() == body.solid.elements().len());
        if !(same_shape && complete) {
            if filter == EigenFilter::Clamp {
                self.evaluate(x, Some(stiffness), Curvature::Positive)?;
                return Ok(());
            }
            let mut fresh = KeptStiffness::default();
            self.evaluate_kept_only(x, &mut fresh)?;
            return self.positive_stiffness_filtered(x, &fresh, stiffness, filter);
        }
        self.gather_filtered(x, kept, stiffness, filter, Curvature::Positive)
    }

    /// Overwrites `stiffness` with the system's stiffness in shape `x`, each
    /// brick's part from `kept` filtered as `filter` says and the terms'
    /// part as `terms` says (round P11: the parts of the exact stiffness
    /// tried one by one, [`super::newton::FallbackOptions`]). `kept` must
    /// have been kept in this same shape, or nothing is done and `false`
    /// returned. With [`EigenFilter::Clamp`] and [`Curvature::Positive`] it
    /// is [`Self::positive_stiffness`].
    pub fn stiffness_filtered(
        &self,
        x: &[Vector3<f64>],
        kept: &KeptStiffness,
        stiffness: &mut BlockMatrix,
        filter: EigenFilter,
        terms: Curvature,
    ) -> Result<bool, SolidError> {
        let same_shape = kept.x.len() == x.len()
            && kept.x.iter().zip(x).all(|(a, b)| {
                a.iter()
                    .zip(b.iter())
                    .all(|(p, q)| p.to_bits() == q.to_bits())
            });
        if !same_shape || kept.bodies.len() != self.bodies.len() {
            return Ok(false);
        }
        // The CUDA back end does not keep the bricks' stiffnesses on the
        // host (`device`): they are evaluated here, on the CPU, in the same
        // shape. On the CPU they are always complete.
        if !self.kept_complete(kept) {
            let mut fresh = KeptStiffness::default();
            self.evaluate_kept_only(x, &mut fresh)?;
            self.gather_filtered(x, &fresh, stiffness, filter, terms)?;
            return Ok(true);
        }
        self.gather_filtered(x, kept, stiffness, filter, terms)?;
        Ok(true)
    }

    /// [`Self::gather_positive`] into the unknowns' matrix, reduced when
    /// nodes are tied.
    fn gather_filtered(
        &self,
        x: &[Vector3<f64>],
        kept: &KeptStiffness,
        stiffness: &mut BlockMatrix,
        filter: EigenFilter,
        terms: Curvature,
    ) -> Result<(), SolidError> {
        if self.extension.is_empty() {
            return self.gather_positive(x, kept, stiffness, filter, terms);
        }
        let mut full = self.full_pattern();
        self.gather_positive(x, kept, &mut full, filter, terms)?;
        self.reduction().reduce(&self.extension, &full, stiffness);
        Ok(())
    }

    /// Each body's solid, activations, fibre history and first node, for
    /// the diagnosis of round P11 ([`super::indefinite`]).
    pub(super) fn body_parts(&self) -> Vec<(&Solid, &[f64], Option<&FibreHistory>, usize)> {
        self.bodies
            .iter()
            .map(|body| (body.solid, body.activations, body.history, body.offset))
            .collect()
    }

    /// The corner nodes, in the system's numbering, of every brick that is
    /// inside out in shape `x` (tied nodes placed).
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn inverted_bricks(&self, x: &[Vector3<f64>]) -> Vec<[usize; 8]> {
        let mut found = Vec::new();
        for body in &self.bodies {
            let nodes = body.offset..body.offset + body.solid.node_count();
            let Some(own) = x.get(nodes) else { continue };
            for index in body.solid.inverted(own) {
                if let Some(element) = body.solid.elements().get(index) {
                    found.push(element.nodes.map(|node| node + body.offset));
                }
            }
        }
        found
    }

    /// Round SOLVE3's consistency diagnostic
    /// ([`super::consistency`]): each part of the system (each body's
    /// bricks, then each term, in the order [`Self::evaluate`] adds them)
    /// evaluated alone at `x` on the CPU, over every node (tied nodes
    /// included, their forces not carried): its name, energy and gradient,
    /// and with `direction` its exact stiffness times `direction`.
    pub(super) fn parts_at(
        &self,
        x: &[Vector3<f64>],
        direction: Option<&[Vector3<f64>]>,
    ) -> Result<Vec<PartValue>, SolidError> {
        let mut parts = Vec::with_capacity(self.bodies.len() + self.terms.len());
        let mut matrix = direction.map(|_| self.full_pattern());
        let product = |matrix: &Option<BlockMatrix>| {
            matrix
                .as_ref()
                .zip(direction)
                .map(|(matrix, direction)| matrix.multiply(direction))
        };
        for (index, body) in self.bodies.iter().enumerate() {
            let nodes = body.offset..body.offset + body.solid.node_count();
            let mut gradient = vec![Vector3::zeros(); x.len()];
            if let Some(matrix) = matrix.as_mut() {
                matrix.clear();
            }
            let energy = body
                .solid
                .accumulate(
                    &x[nodes.clone()],
                    body.activations,
                    body.history,
                    &mut gradient[nodes],
                    matrix.as_mut().map(|matrix| (matrix, body.offset)),
                    Curvature::Exact,
                    None,
                )?
                .energy;
            parts.push(PartValue {
                name: format!("body {index}"),
                energy,
                gradient,
                product: product(&matrix),
            });
        }
        for term in &self.terms {
            let mut gradient = vec![Vector3::zeros(); x.len()];
            if let Some(matrix) = matrix.as_mut() {
                matrix.clear();
            }
            let energy = term.accumulate(x, &mut gradient, matrix.as_mut(), Curvature::Exact)?;
            let name = term.kind();
            parts.push(PartValue {
                name: name.rsplit("::").next().unwrap_or(name).to_string(),
                energy,
                gradient,
                product: product(&matrix),
            });
        }
        Ok(parts)
    }

    /// Each body as [`super::relax`] needs it: its first node in the
    /// system's numbering, its solid, its activations and its fibres' state
    /// at the step's start.
    pub(super) fn body_views(
        &self,
    ) -> impl Iterator<Item = (usize, &'a Solid, &'a [f64], Option<&'a FibreHistory>)> + '_ {
        self.bodies
            .iter()
            .map(|body| (body.offset, body.solid, body.activations, body.history))
    }

    /// Round SOLVE3's consistency diagnostic: for system node `node`, each
    /// brick of its body that holds it, as a line: the brick, its fill and
    /// weight, its mean and smallest volume ratio and fibre stretch at `x`,
    /// and its energy's slope along `direction` (placed) against the central
    /// difference over `±epsilon`.
    pub(super) fn bricks_at_node(
        &self,
        node: usize,
        x: &[Vector3<f64>],
        direction: &[Vector3<f64>],
        epsilon: f64,
    ) -> Vec<String> {
        let mut lines = Vec::new();
        let Some((index, body)) = self.bodies.iter().enumerate().rev().find(|(_, body)| {
            body.offset <= node && node < body.offset + body.solid.node_count()
        }) else {
            return lines;
        };
        let nodes = body.offset..body.offset + body.solid.node_count();
        let local = node - body.offset;
        let shifted = |sign: f64| -> Vec<Vector3<f64>> {
            x[nodes.clone()]
                .iter()
                .zip(&direction[nodes.clone()])
                .map(|(p, d)| p + d * (sign * epsilon))
                .collect()
        };
        let (here, plus, minus) = (x[nodes.clone()].to_vec(), shifted(1.0), shifted(-1.0));
        for (brick, element) in body.solid.elements().iter().enumerate() {
            if !element.nodes.contains(&local) {
                continue;
            }
            let respond = |shape: &[Vector3<f64>]| {
                body.solid.respond(
                    brick,
                    shape,
                    body.activations,
                    body.history,
                    false,
                    Curvature::Exact,
                )
            };
            let line = match (respond(&here), respond(&plus), respond(&minus)) {
                (Ok(at), Ok(up), Ok(down)) => {
                    let slope: f64 = element
                        .nodes
                        .iter()
                        .enumerate()
                        .map(|(corner, &n)| {
                            Vector3::new(
                                at.gradient[3 * corner],
                                at.gradient[3 * corner + 1],
                                at.gradient[3 * corner + 2],
                            )
                            .dot(&direction[body.offset + n])
                        })
                        .sum();
                    format!(
                        "body {index} node {local} brick {brick} fill {:e} weight {:e} theta {:e} \
                         min point theta {:e} fibre {:e} energy {:e} slope {:e} fd {:e}",
                        element.fill,
                        body.solid.weight(brick),
                        at.volume_ratio,
                        at.min_point_volume_ratio,
                        at.fibre_stretch,
                        at.energy,
                        slope,
                        (up.energy - down.energy) / (2.0 * epsilon)
                    )
                }
                _ => format!("body {index} node {local} brick {brick}: not evaluable"),
            };
            lines.push(line);
        }
        lines
    }

    /// Round SOLVE3's consistency diagnostic: the bricks of body `index`
    /// whose energy rises most beyond their own quadratic model (slope and
    /// exact curvature at `x`) between `x` and `y`, `count` of them, as
    /// lines: brick, excess, change, model, fill, weight, mean and smallest
    /// volume ratio, and each Gauss point's fibre stretch at the step's
    /// start, at `x` and at `y`. Shared bricks are without their
    /// aggregate's volume law; the body's total excess less theirs is the
    /// aggregates'.
    pub(super) fn brick_excess(
        &self,
        index: usize,
        x: &[Vector3<f64>],
        y: &[Vector3<f64>],
        count: usize,
    ) -> Vec<String> {
        let Some(body) = self.bodies.get(index) else {
            return Vec::new();
        };
        let nodes = body.offset..body.offset + body.solid.node_count();
        let (here, there) = (&x[nodes.clone()], &y[nodes.clone()]);
        let step: Vec<Vector3<f64>> = there.iter().zip(here).map(|(b, a)| b - a).collect();
        let mut rows = Vec::new();
        let mut total = 0.0;
        for (brick, element) in body.solid.elements().iter().enumerate() {
            let respond = |shape: &[Vector3<f64>], hessian: bool| {
                body.solid.respond(
                    brick,
                    shape,
                    body.activations,
                    body.history,
                    hessian,
                    Curvature::Exact,
                )
            };
            let (Ok(at), Ok(end)) = (respond(here, true), respond(there, false)) else {
                rows.push((f64::INFINITY, format!("brick {brick}: not evaluable")));
                continue;
            };
            let mut d = nalgebra::SVector::<f64, 24>::zeros();
            for (corner, &n) in element.nodes.iter().enumerate() {
                for axis in 0..3 {
                    d[3 * corner + axis] = step[n][axis];
                }
            }
            let model = at.gradient.dot(&d) + 0.5 * d.dot(&(at.hessian * d));
            let change = end.energy - at.energy;
            let excess = change - model;
            total += excess;
            let previous = body
                .history
                .map(|history| history.stretches()[brick])
                .unwrap_or([f64::NAN; 8]);
            rows.push((
                excess,
                format!(
                    "brick {brick} excess {excess:e} change {change:e} model {model:e} fill {:e} \
                     weight {:e} theta {:e} min point theta {:e} start {:?} here {:?} there {:?}",
                    element.fill,
                    body.solid.weight(brick),
                    at.volume_ratio,
                    at.min_point_volume_ratio,
                    previous.map(|s| (s * 1e4).round() / 1e4),
                    at.point_fibre_stretch.map(|s| (s * 1e4).round() / 1e4),
                    end.point_fibre_stretch.map(|s| (s * 1e4).round() / 1e4),
                ),
            ));
        }
        rows.sort_by(|a, b| b.0.total_cmp(&a.0));
        let worst = rows.first().and_then(|(_, line)| {
            line.strip_prefix("brick ")?
                .split(' ')
                .next()?
                .parse::<usize>()
                .ok()
        });
        let mut lines = vec![format!("body {index} bricks' total excess {total:e}")];
        lines.extend(rows.into_iter().take(count).map(|(_, line)| line));
        if let Some(brick) = worst {
            lines.extend(self.brick_report(index, brick, here, there));
        }
        lines
    }

    /// Round SOLVE3's diagnostic: for each body, how many of its nodes are
    /// held only by bricks filled less than each of a few fractions (and
    /// how many of those are tied), and for each system node in `nodes`, the
    /// fills of the bricks that hold it.
    pub(super) fn node_census(&self, nodes: &[usize]) -> Vec<String> {
        let mut lines = Vec::new();
        for (index, body) in self.bodies.iter().enumerate() {
            let solid = body.solid;
            let mut fullest = vec![0.0f64; solid.node_count()];
            let mut count = vec![0usize; solid.node_count()];
            for element in solid.elements() {
                for &node in &element.nodes {
                    fullest[node] = fullest[node].max(element.fill);
                    count[node] += 1;
                }
            }
            let tied = |node: usize| solid.extension().is_some_and(|e| e.is_tied(node));
            let mut text = format!("census body {index}: nodes {}", solid.node_count());
            for limit in [0.001, 0.02, 0.1, 0.3] {
                let below: Vec<usize> = (0..solid.node_count())
                    .filter(|&node| fullest[node] < limit)
                    .collect();
                let free = below.iter().filter(|&&node| !tied(node)).count();
                text.push_str(&format!(
                    "; fullest brick below {limit}: {} ({free} free)",
                    below.len()
                ));
            }
            lines.push(text);
            // The internal tendon's bricks: their reference stresses.
            let mut tendons: Vec<(f64, f64, usize)> = solid
                .elements()
                .iter()
                .enumerate()
                .filter_map(|(brick, element)| {
                    let (_, material) = solid.brick_and_material(brick);
                    match material.fibre_law.as_ref()?.device_law()? {
                        super::material::DeviceFibreLaw::Tendon([stress, _, _]) => {
                            Some((stress, element.fill, brick))
                        }
                        super::material::DeviceFibreLaw::Belly(_)
                        | super::material::DeviceFibreLaw::ToeLinearTendon(_) => None,
                    }
                })
                .collect();
            // Tissue round T27: bricks with the tendon tissue's own law,
            // whose stiffness is its modulus whatever the station carries.
            let mut moduli: Vec<f64> = solid
                .elements()
                .iter()
                .enumerate()
                .filter_map(|(brick, _)| {
                    let (_, material) = solid.brick_and_material(brick);
                    match material.fibre_law.as_ref()?.device_law()? {
                        super::material::DeviceFibreLaw::ToeLinearTendon([modulus, ..]) => {
                            Some(modulus)
                        }
                        _ => None,
                    }
                })
                .collect();
            if !moduli.is_empty() {
                moduli.sort_by(f64::total_cmp);
                lines.push(format!(
                    "census body {index} toe-linear tendon bricks {}: modulus {:e} to {:e} Pa",
                    moduli.len(),
                    moduli[0],
                    moduli[moduli.len() - 1]
                ));
            }
            if !tendons.is_empty() {
                tendons.sort_by(|a, b| a.0.total_cmp(&b.0));
                let median = tendons[tendons.len() / 2].0;
                let above = |limit: f64| tendons.iter().filter(|t| t.0 > limit).count();
                lines.push(format!(
                    "census body {index} tendon bricks {}: reference stress median {median:e} Pa, \
                     above 1 GPa {}, above 10 GPa {}; largest five (stress, fill, brick) {:?}",
                    tendons.len(),
                    above(1e9),
                    above(1e10),
                    tendons.iter().rev().take(5).collect::<Vec<_>>()
                ));
            }
            for &node in nodes {
                if node >= body.offset && node < body.offset + solid.node_count() {
                    let local = node - body.offset;
                    let fills: Vec<f64> = solid
                        .elements()
                        .iter()
                        .filter(|element| element.nodes.contains(&local))
                        .map(|element| (element.fill * 1e5).round() / 1e5)
                        .collect();
                    lines.push(format!(
                        "census node {node} (body {index} node {local}, tied {}): bricks' fills {fills:?}",
                        tied(local)
                    ));
                }
            }
        }
        lines
    }

    /// Round SOLVE3's diagnostic: brick `brick` of body `index` part by
    /// part (ground substance, fibres, volume) at the body's shapes `here`
    /// and `there`, with its reference corners, point volumes and shares,
    /// whether it shares an aggregate's volume law, and which corners are
    /// tied.
    fn brick_report(
        &self,
        index: usize,
        brick: usize,
        here: &[Vector3<f64>],
        there: &[Vector3<f64>],
    ) -> Vec<String> {
        use super::element::{ElementMaterial, FibreStep};
        let body = &self.bodies[index];
        let solid = body.solid;
        let element = &solid.elements()[brick];
        let (geometry, material) = solid.brick_and_material(brick);
        let activation = body
            .activations
            .get(element.activation_group)
            .copied()
            .unwrap_or(0.0);
        let previous = body.history.map(|history| history.stretches()[brick]);
        let step = previous.as_ref().zip(body.history).map(|(stretches, history)| FibreStep {
            previous_stretch: stretches,
            time_step: history.time_step(),
        });
        let shares = solid.point_shares(brick);
        let part = |shape: &[Vector3<f64>], shear: f64, bulk: f64, fibre: bool| {
            let corners = element.nodes.map(|node| shape[node]);
            let properties = ElementMaterial {
                shear_modulus: shear,
                bulk_modulus: bulk,
                fibre: match (&material.fibre_law, fibre) {
                    (Some(law), true) => Some((
                        element.fibre,
                        law.as_ref() as &dyn super::material::FibreLaw,
                        activation,
                    )),
                    _ => None,
                },
            };
            geometry
                .evaluate_part(&corners, &properties, step.as_ref(), shares, false)
                .map_or(f64::NAN, |response| response.energy)
        };
        let mut lines = vec![format!(
            "report body {index} brick {brick}: fill {:e} weight {:e} shear {:e} bulk {:e} \
             fibre law {:?} activation {activation:e} shared {} point volumes {:?} shares {:?} \
             tied corners {:?} nodes {:?}",
            element.fill,
            solid.weight(brick),
            material.shear_modulus,
            material.bulk_modulus,
            material.fibre_law.as_ref().map(|law| law.device_law()),
            solid.volume_group_of(brick).is_some(),
            geometry.point_volumes(),
            shares,
            element
                .nodes
                .map(|node| solid.extension().is_some_and(|e| e.is_tied(node))),
            element.nodes,
        )];
        lines.push(format!(
            "report reference corners {:?}",
            element.nodes.map(|node| solid.reference()[node])
        ));
        lines.push(format!(
            "report corners here {:?}",
            element.nodes.map(|node| here[node])
        ));
        for (name, shear, bulk, fibre) in [
            ("shear", material.shear_modulus, 0.0, false),
            ("fibre", 0.0, 0.0, true),
            ("volume", 0.0, material.bulk_modulus, false),
        ] {
            let (a, b) = (part(here, shear, bulk, fibre), part(there, shear, bulk, fibre));
            lines.push(format!(
                "report part {name}: here {a:e} there {b:e} change {:e}",
                b - a
            ));
        }
        lines
    }

    /// Whether `kept` holds every body's bricks' stiffnesses (the CUDA back
    /// end leaves them out, `device`; the CPU always keeps them).
    pub(super) fn kept_complete(&self, kept: &KeptStiffness) -> bool {
        kept.bodies.len() == self.bodies.len()
            && self
                .bodies
                .iter()
                .zip(&kept.bodies)
                .all(|(body, bricks)| bricks.len() == body.solid.elements().len())
    }

    /// The bricks' stiffnesses `kept` holds for body `body`, if any.
    pub(super) fn kept_bricks<'k>(
        &self,
        kept: &'k KeptStiffness,
        body: usize,
    ) -> Option<&'k [SMatrix<f64, 24, 24>]> {
        kept.bodies.get(body).map(|bricks| bricks.bricks.as_slice())
    }

    /// The positive stiffness over every node, the bricks' part from
    /// `kept`, in the order [`Self::gather`] adds it.
    fn gather_positive(
        &self,
        x: &[Vector3<f64>],
        kept: &KeptStiffness,
        matrix: &mut BlockMatrix,
        filter: EigenFilter,
        terms: Curvature,
    ) -> Result<(), SolidError> {
        matrix.clear();
        for (body, bricks) in self.bodies.iter().zip(&kept.bodies) {
            body.solid
                .accumulate_positive(bricks, matrix, body.offset, filter)
                .ok_or(SolidError::WrongLength {
                    expected: body.solid.elements().len(),
                    found: bricks.len(),
                })?;
        }
        // The terms' energies and forces are not wanted, only their part of
        // the matrix.
        let mut gradient = vec![Vector3::zeros(); x.len()];
        for term in &self.terms {
            term.accumulate(x, &mut gradient, Some(matrix), terms)?;
        }
        Ok(())
    }

    /// The energy and its derivative over the unknowns in shape `x`,
    /// always by the CPU's code, whichever back end is selected: what
    /// [`Self::evaluate`] gives without a stiffness on the CPU back end.
    /// Lane V1's audit of the CUDA back end ([`super::audit`]) evaluates a
    /// balance the card accepted with it.
    pub(crate) fn evaluate_on_cpu(&self, x: &[Vector3<f64>]) -> Result<Evaluation, SolidError> {
        if x.len() != self.node_count {
            return Err(SolidError::WrongLength {
                expected: self.node_count,
                found: x.len(),
            });
        }
        let mut evaluation = self.gather(x, None, Curvature::Exact, None)?;
        if !self.extension.is_empty() {
            self.extension.carry(&mut evaluation.gradient);
        }
        Ok(evaluation)
    }

    /// Whether the searches' evaluations of this system are made on the
    /// GPU (the CUDA back end selected and the system large enough).
    pub(crate) fn evaluated_on_device(&self) -> bool {
        #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
        {
            self.device_wanted(true, true)
        }
        #[cfg(not(all(feature = "cuda", not(target_arch = "wasm32"))))]
        {
            false
        }
    }

    fn evaluate_with(
        &self,
        x: &[Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
        keep: Option<&mut [KeptBricks]>,
    ) -> Result<Evaluation, SolidError> {
        if x.len() != self.node_count {
            return Err(SolidError::WrongLength {
                expected: self.node_count,
                found: x.len(),
            });
        }
        // The CUDA back end evaluates the bricks and assembles the matrix on
        // the GPU (lane GPU2, [`device`]); the CPU's path below is unchanged.
        #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
        let (mut stiffness, mut keep) = (stiffness, keep);
        #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
        if self.device_wanted(stiffness.is_some(), keep.is_some()) {
            if let Some(result) =
                self.evaluate_on_device(x, stiffness.as_deref_mut(), curvature, keep.as_deref_mut())
            {
                return result;
            }
        }
        if self.extension.is_empty() {
            return self.gather(x, stiffness, curvature, keep);
        }
        // With tied nodes, the stiffness over every node is gathered first
        // and reduced to the unknowns.
        let Some(reduced) = stiffness else {
            let mut evaluation = self.gather(x, None, curvature, keep)?;
            self.extension.carry(&mut evaluation.gradient);
            return Ok(evaluation);
        };
        let mut full = self.full_pattern();
        let mut evaluation = self.gather(x, Some(&mut full), curvature, keep)?;
        self.extension.carry(&mut evaluation.gradient);
        self.reduction().reduce(&self.extension, &full, reduced);
        Ok(evaluation)
    }

    /// The energy, and its derivative and second derivative with respect to
    /// every node, tied or not; with `keep`, each body's bricks'
    /// stiffnesses are kept there.
    fn gather(
        &self,
        x: &[Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
        mut keep: Option<&mut [KeptBricks]>,
    ) -> Result<Evaluation, SolidError> {
        // Round SOLVE2's profile of the parts (`KENOMA_TERM_PROFILE`).
        let profiling = super::counters::profiling_terms();
        let with_stiffness = stiffness.is_some() || keep.is_some();
        let mut part_started = profiling.then(std::time::Instant::now);
        let lap = |kind: &'static str, started: &mut Option<std::time::Instant>| {
            if let Some(time) = started.as_mut() {
                let now = std::time::Instant::now();
                super::counters::add_term_time(
                    kind,
                    with_stiffness,
                    now.duration_since(*time).as_nanos() as u64,
                );
                *time = now;
            }
        };
        if let Some(matrix) = stiffness.as_deref_mut() {
            matrix.clear();
        }
        lap("clearing the matrix", &mut part_started);
        let mut energy = 0.0;
        let mut gradient = vec![Vector3::zeros(); x.len()];
        #[cfg(feature = "parallel")]
        {
            let curvature = if keep.is_some() {
                Curvature::Exact
            } else {
                curvature
            };
            let (mut responses, mut unusable) =
                self.respond_bodies(x, stiffness.is_some() || keep.is_some(), curvature);
            for (index, body) in self.bodies.iter().enumerate() {
                if unusable.as_ref().is_some_and(|(first, _)| *first == index) {
                    if let Some((_, error)) = unusable.take() {
                        return Err(error);
                    }
                }
                let nodes = body.offset..body.offset + body.solid.node_count();
                let count = body.solid.elements().len();
                energy += body
                    .solid
                    .add_responses(
                        responses.by_ref().take(count),
                        &mut gradient[nodes],
                        stiffness.as_deref_mut().map(|matrix| (matrix, body.offset)),
                        keep.as_deref_mut().and_then(|kept| kept.get_mut(index)),
                        curvature,
                    )?
                    .energy;
            }
        }
        #[cfg(not(feature = "parallel"))]
        for (index, body) in self.bodies.iter().enumerate() {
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
                    keep.as_deref_mut().and_then(|kept| kept.get_mut(index)),
                )?
                .energy;
        }
        lap("bricks", &mut part_started);
        for term in &self.terms {
            energy += term.accumulate(x, &mut gradient, stiffness.as_deref_mut(), curvature)?;
            lap(term.kind(), &mut part_started);
        }
        Ok(Evaluation { energy, gradient })
    }
}

/// Bricks checked for a failure by one task: a check takes about a
/// microsecond.
#[cfg(feature = "parallel")]
const CHECKS_PER_TASK: usize = 128;

#[cfg(feature = "parallel")]
impl System<'_> {
    /// The response of every brick of every body in shape `x`, in the order
    /// of the bodies and their bricks, found on several threads as one
    /// task: a body of a few hundred bricks alone leaves most threads idle
    /// at its end. Only the bodies before the first whose inputs are
    /// unusable are evaluated; that body and its error are returned too, as
    /// is the first brick that would fail, without the responses, when the
    /// stiffness is not wanted.
    /// Adding the responses body by body in this order
    /// ([`Solid::add_responses`]) gives every sum of [`Solid::accumulate`]
    /// in its order, so the result is the same bit for bit.
    #[allow(clippy::type_complexity)]
    fn respond_bodies(
        &self,
        x: &[Vector3<f64>],
        with_hessian: bool,
        curvature: Curvature,
    ) -> (
        std::vec::IntoIter<Result<ElementResponse, SolidError>>,
        Option<(usize, SolidError)>,
    ) {
        use rayon::prelude::*;
        let mut unusable = None;
        let mut starts = vec![0];
        for (index, body) in self.bodies.iter().enumerate() {
            let nodes = body.offset..body.offset + body.solid.node_count();
            if let Err(error) = x
                .get(nodes)
                .ok_or(SolidError::WrongLength {
                    expected: body.offset + body.solid.node_count(),
                    found: x.len(),
                })
                .and_then(|part| {
                    body.solid
                        .check(part, body.solid.node_count(), body.history)
                })
            {
                unusable = Some((index, error));
                break;
            }
            starts.push(starts[index] + body.solid.elements().len());
        }
        let total = starts.last().copied().unwrap_or(0);
        let place = |brick: usize| {
            // The body the brick belongs to: the last whose first brick is
            // at or before it.
            let index = starts.partition_point(|&start| start <= brick) - 1;
            (index, brick - starts[index])
        };
        // Without the stiffness, a brick turned inside out (a step of a line
        // search taken too far) is the common failure, and the bricks'
        // evaluation the larger cost: the first brick in order that would
        // fail is found first, cheaply, and the error it would give is
        // returned without evaluating the others. With the stiffness the
        // shape has been accepted, and nothing is expected to fail.
        if !with_hessian {
            let first = (0..total)
                .into_par_iter()
                .with_min_len(CHECKS_PER_TASK)
                .find_map_first(|brick| {
                    let (index, brick) = place(brick);
                    let body = &self.bodies[index];
                    let nodes = body.offset..body.offset + body.solid.node_count();
                    body.solid
                        .failure(brick, &x[nodes], body.activations)
                        .map(|error| (index, error))
                });
            if let Some((index, error)) = first {
                return (Vec::new().into_iter(), Some((index, error)));
            }
        }
        let respond = |brick: usize| {
            let (index, brick) = place(brick);
            let body = &self.bodies[index];
            let nodes = body.offset..body.offset + body.solid.node_count();
            body.solid.respond(
                brick,
                &x[nodes],
                body.activations,
                body.history,
                with_hessian,
                curvature,
            )
        };
        let responses: Vec<Result<ElementResponse, SolidError>> = (0..total)
            .into_par_iter()
            .with_min_len(BRICKS_PER_TASK)
            .map(respond)
            .collect();
        (responses.into_iter(), unusable)
    }
}

/// How a brick's negative curvature is removed for the positive stiffness.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum EigenFilter {
    /// Negative eigenvalues set to zero ([`Curvature::Positive`]).
    #[default]
    Clamp,
    /// Every eigenvalue replaced by its absolute value
    /// (`chen2024-abs-eigen`): a path-changing prototype
    /// ([`super::newton::PathOptions::absolute_eigenvalues`]).
    Absolute,
    /// Round P11: every brick's exact stiffness, unfiltered (the
    /// diagnosis's parts of the exact stiffness).
    Keep,
    /// Round P11: negative eigenvalues set to zero only in the bricks with
    /// an eigenvalue below minus this stiffness, in N/m; the other bricks
    /// kept exact ([`super::newton::FallbackOptions::partial`]).
    Partial(f64),
}

/// Each brick's stiffness in one shape, as [`System::evaluate_keeping`]
/// kept it, for [`System::positive_stiffness`] in the same shape.
#[derive(Clone, Debug, Default)]
pub struct KeptStiffness {
    /// The shape the stiffnesses were kept in; empty when none are kept.
    x: Vec<Vector3<f64>>,
    /// Each body's bricks' stiffnesses, in the order of the bricks, with its
    /// aggregates' curvatures.
    bodies: Vec<KeptBricks>,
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
