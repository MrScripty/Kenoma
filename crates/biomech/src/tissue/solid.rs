//! A deformable body made of brick elements, and the search for its
//! equilibrium shape.
//!
//! The body's stored energy is the sum over its elements. Equilibrium under
//! held nodes and applied loads is the shape that minimises the total
//! potential `Π(x) = E(x) − Σ load·x`. It is found by Newton's method with a
//! line search ([`super::newton`]).
//!
//! When the fibre law depends on the rate of stretch, the same search finds
//! the shape at the end of a time step instead: the energy is then the
//! potential of the step ([`FibreLaw::response_over_step`]), which depends on
//! the shape the step began with through a [`FibreHistory`].

use nalgebra::{Matrix3, SMatrix, Vector3};

use super::element::{Brick, ElementError, ElementMaterial, ElementResponse, FibreStep};
use super::extension::Extension;
use super::material::{FibreLaw, MaterialError};
use super::newton::minimise;
use super::sparse::{BlockMatrix, Held};
use super::system::{EigenFilter, System};

/// Tissue properties shared by a group of elements.
pub struct Material {
    /// Shear modulus of the ground substance, in pascals.
    pub shear_modulus: f64,
    /// Bulk modulus, in pascals.
    pub bulk_modulus: f64,
    /// Fibre law, for tissues reinforced by fibres.
    pub fibre_law: Option<Box<dyn FibreLaw + Send + Sync>>,
}

/// One brick of a [`Solid`].
#[derive(Clone, Debug)]
pub struct Element {
    /// Corner node indices, ordered by the bits of the corner number (x, then y, then z).
    pub nodes: [usize; 8],
    /// Index into the solid's materials.
    pub material: usize,
    /// Unit fibre direction in the reference shape; ignored when the material has no fibre law.
    pub fibre: Vector3<f64>,
    /// Index into the activation list given when the solid is evaluated.
    pub activation_group: usize,
    /// Fraction of the brick's reference volume that lies inside the body,
    /// above 0 and at most 1. The element's energy, forces and stiffness are
    /// scaled by it (see [`Solid::weight`]), so a body with a curved boundary
    /// can be carried by a regular lattice of bricks without counting the
    /// empty part of each boundary brick as tissue.
    pub fill: f64,
}

/// Smallest weight an element is given, however little of it is filled.
///
/// A brick that is almost empty has almost no stiffness, and the stiffness
/// matrix of a body that contains one is badly conditioned: the ratio of its
/// largest to its smallest element stiffness, and with it the condition
/// number, grows as one over the smallest filled fraction. The rule used
/// here is to weight every element by `max(fill, minimum)`. That bounds the
/// ratio at one over the minimum, and it adds tissue only to bricks emptier
/// than the minimum. For a surface cutting a lattice of spacing `h` at
/// random the filled fraction of the cut bricks is spread evenly between 0
/// and 1, so the added volume is about `area × h × minimum² / 2`: with this
/// default, one part in 5,000 of a layer one brick thick over the surface,
/// far below the error of representing the surface on the lattice at all.
/// A larger minimum buys nothing the direct solver needs; a smaller one
/// leaves the unbalanced force on the outer nodes of nearly empty bricks,
/// which scales with the weight, too small for the convergence test to see.
pub const DEFAULT_MIN_FILL: f64 = 0.02;

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum SolidError {
    #[error("element {element} refers to node {node}, but the solid has {count} nodes")]
    UnknownNode {
        element: usize,
        node: usize,
        count: usize,
    },
    #[error("element {element} refers to material {material}, which does not exist")]
    UnknownMaterial { element: usize, material: usize },
    #[error("element {element}: fibre direction must have unit length")]
    FibreNotUnit { element: usize },
    #[error("element {element}: {source}")]
    Reference {
        element: usize,
        source: ElementError,
    },
    #[error("material {material}: moduli must be finite and positive")]
    InvalidModulus { material: usize },
    #[error("element {element}: the filled fraction must be above 0 and at most 1")]
    InvalidFill { element: usize },
    #[error("the minimum filled fraction must be above 0 and at most 1")]
    InvalidMinFill,
    #[error("element {element}: its Gauss points' shares must be finite and positive")]
    InvalidShares { element: usize },
    #[error("the time step must be finite and positive")]
    InvalidTimeStep,
    #[error("element {element}: its root {root} is not a brick of the solid that is its own root")]
    InvalidRoot { element: usize, root: usize },
    #[error("node {node} is held, but its position follows other nodes")]
    HeldTiedNode { node: usize },
    #[error("expected {expected} values but received {found}")]
    WrongLength { expected: usize, found: usize },
    #[error(
        "element {element} refers to activation group {group}, but {count} activations were given"
    )]
    UnknownActivation {
        element: usize,
        group: usize,
        count: usize,
    },
    #[error("element {element}: {source}")]
    Deformation {
        element: usize,
        source: MaterialError,
    },
}

/// A body made of bricks.
pub struct Solid {
    reference: Vec<Vector3<f64>>,
    elements: Vec<Element>,
    bricks: Vec<Brick>,
    materials: Vec<Material>,
    /// See [`DEFAULT_MIN_FILL`].
    min_fill: f64,
    /// Share of each element's volume each of its Gauss points stands for,
    /// over an even share; see [`Solid::with_point_shares`].
    shares: Vec<[f64; 8]>,
    /// Nodes whose positions follow others; see [`Solid::with_extension`].
    extension: Option<Extension>,
    /// Groups of bricks that share one volume law; see
    /// [`Solid::with_aggregates`].
    aggregates: Option<Aggregates>,
    /// A number no other solid of this process has had, renewed by every
    /// change to the solid ([`Self::identity`]).
    identity: u64,
}

/// The next solid's [`Solid::identity`].
fn next_identity() -> u64 {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
}

/// The bricks of a [`Solid`] that share one volume law
/// ([`Solid::with_aggregates`]).
#[derive(Clone, Debug)]
struct Aggregates {
    /// Index in `groups` of each brick's group, or `u32::MAX` for a brick
    /// with its own volume law.
    group_of: Vec<u32>,
    groups: Vec<VolumeGroup>,
}

/// One aggregate: a root brick and the cut bricks joined to it that have
/// its bulk modulus, with one mean volume ratio.
#[derive(Clone, Debug)]
struct VolumeGroup {
    /// The bricks, the root first, then in the order of the bricks.
    members: Vec<usize>,
    /// Every node of the members, sorted, each once.
    nodes: Vec<usize>,
    bulk_modulus: f64,
}

/// The curvature of an aggregate's volume law along its one direction, as
/// [`Solid::accumulate`] kept it in one shape: the stiffness has the part
/// `curvature g gᵀ`, `g` the derivative of the aggregate's tissue volume.
#[derive(Clone, Debug)]
pub(super) struct AggregateCurvature {
    /// `U''(θ_A) / V_A`, in pascals per cubic metre.
    curvature: f64,
    /// The aggregate's nodes and, at each, the derivative of its current
    /// tissue volume `Σ v_c`, in square metres.
    nodes: Vec<usize>,
    gradient: Vec<Vector3<f64>>,
}

/// The stiffness of a solid's bricks in one shape, as [`Solid::accumulate`]
/// kept it for [`Solid::accumulate_positive`]: each brick's own (a brick of
/// an aggregate with its share of the aggregate's pressure,
/// [`Solid::with_aggregates`]), and each aggregate's curvature, which
/// couples its bricks.
#[derive(Clone, Debug, Default)]
pub struct KeptBricks {
    pub(super) bricks: Vec<SMatrix<f64, 24, 24>>,
    pub(super) aggregates: Vec<AggregateCurvature>,
}

impl KeptBricks {
    /// Number of bricks kept.
    pub fn len(&self) -> usize {
        self.bricks.len()
    }

    /// Whether no brick is kept.
    pub fn is_empty(&self) -> bool {
        self.bricks.is_empty()
    }

    fn clear(&mut self) {
        self.bricks.clear();
        self.aggregates.clear();
    }
}

/// Which second derivative of the energy to assemble.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curvature {
    /// The second derivative itself.
    Exact,
    /// The second derivative with its negative curvature removed, element by
    /// element, so the assembled matrix is positive semi-definite and a
    /// Newton step computed with it always points downhill (the
    /// definiteness fix of Teran, Sifakis, Irving & Fedkiw 2005, *Robust
    /// quasistatic finite elements and flesh simulation*).
    Positive,
}

/// The state of a solid's fibres when a time step began: all that a
/// rate-dependent fibre law needs to know of the previous shape.
#[derive(Clone, Debug, PartialEq)]
pub struct FibreHistory {
    /// Isochoric fibre stretch at each Gauss point of each element.
    stretches: Vec<[f64; 8]>,
    time_step: f64,
}

impl FibreHistory {
    /// Length of the step, in seconds.
    pub fn time_step(&self) -> f64 {
        self.time_step
    }

    /// Isochoric fibre stretch at each Gauss point of each element when the
    /// step began (1 for elements without fibres).
    pub fn stretches(&self) -> &[[f64; 8]] {
        &self.stretches
    }
}

/// What assembling a solid reports besides its gradient.
pub(super) struct Measures {
    pub(super) energy: f64,
    pub(super) volume_ratio_range: (f64, f64),
    pub(super) total_volume_ratio: f64,
}

/// Energy, nodal gradient and deformation measures of a solid in one shape.
#[derive(Clone, Debug)]
pub struct Assembly {
    /// Stored energy, in joules.
    pub energy: f64,
    /// Derivative of the energy with respect to each node position, in newtons.
    pub gradient: Vec<Vector3<f64>>,
    /// Smallest and largest mean volume ratio over the elements.
    pub volume_ratio_range: (f64, f64),
    /// Current volume divided by reference volume for the whole solid, each
    /// element counted by its weight.
    pub total_volume_ratio: f64,
}

impl Solid {
    pub fn new(
        reference: Vec<Vector3<f64>>,
        elements: Vec<Element>,
        materials: Vec<Material>,
    ) -> Result<Self, SolidError> {
        for (index, material) in materials.iter().enumerate() {
            let valid = |value: f64| value.is_finite() && value > 0.0;
            if !valid(material.shear_modulus) || !valid(material.bulk_modulus) {
                return Err(SolidError::InvalidModulus { material: index });
            }
        }
        let mut bricks = Vec::with_capacity(elements.len());
        for (index, element) in elements.iter().enumerate() {
            let mut corners = [Vector3::zeros(); 8];
            for (corner, &node) in corners.iter_mut().zip(&element.nodes) {
                *corner = *reference.get(node).ok_or(SolidError::UnknownNode {
                    element: index,
                    node,
                    count: reference.len(),
                })?;
            }
            let material = materials
                .get(element.material)
                .ok_or(SolidError::UnknownMaterial {
                    element: index,
                    material: element.material,
                })?;
            if material.fibre_law.is_some() && (element.fibre.norm() - 1.0).abs() > 1e-9 {
                return Err(SolidError::FibreNotUnit { element: index });
            }
            if !(element.fill > 0.0 && element.fill <= 1.0) {
                return Err(SolidError::InvalidFill { element: index });
            }
            bricks.push(
                Brick::new(&corners).map_err(|source| SolidError::Reference {
                    element: index,
                    source,
                })?,
            );
        }
        Ok(Self {
            shares: vec![[1.0; 8]; elements.len()],
            reference,
            elements,
            bricks,
            materials,
            min_fill: DEFAULT_MIN_FILL,
            extension: None,
            aggregates: None,
            identity: next_identity(),
        })
    }

    /// The same solid with some of its nodes following others: the outer
    /// nodes of the cubes its surface cuts, tied to the whole cubes beside
    /// them ([`super::extension::Aggregation::of`]). Wherever the solid is
    /// solved for ([`super::system::System`], [`equilibrium`]) the tied
    /// nodes are not unknowns: they are put where their masters put them,
    /// and the forces on them are carried to their masters. Bound nodes must
    /// not be tied; holding one is an error ([`SolidError::HeldTiedNode`]).
    /// [`Self::assemble`] still reports the derivative with respect to every
    /// node; [`Self::carry`] turns it into forces on the unknowns.
    pub fn with_extension(mut self, extension: Extension) -> Result<Self, SolidError> {
        self.identity = next_identity();
        if extension.node_count() != self.reference.len() {
            return Err(SolidError::WrongLength {
                expected: self.reference.len(),
                found: extension.node_count(),
            });
        }
        self.extension = Some(extension);
        Ok(self)
    }

    /// The tied nodes given by [`Self::with_extension`], if any.
    pub fn extension(&self) -> Option<&Extension> {
        self.extension.as_ref()
    }

    /// The same solid with one volume law per aggregate in place of one per
    /// brick (lane S1, after R34a: `reports/r34a-traction-recovery.md`,
    /// sections 2.2 and 6 step 3).
    ///
    /// `roots[e]` is the root of brick `e`'s aggregate, as
    /// [`super::extension::Aggregation::of`] joins them (`Some(e)` for a
    /// root, `None` for a brick no root reaches). Each root and the bricks
    /// joined to it that have its bulk modulus share one mean volume ratio
    /// `θ_A = Σ v_c / Σ V_c` (each brick's tissue volume, current and in the
    /// reference, with its weight [`Self::weight`]) and one volume energy
    /// `V_A U(θ_A)`, `V_A = Σ V_c`, in place of their own `V_c U(θ_c)`; a
    /// brick of another bulk modulus, an unreached brick and a root alone
    /// keep their own (judgement, R34a section 6). A group of one brick is
    /// the brick's own law exactly.
    ///
    /// **Why.** When an aggregate's outer nodes are tied
    /// ([`Self::with_extension`]) its cut bricks have no unknowns of their
    /// own, but each kept its own volume law: an aggregate of a root and
    /// `k` cut bricks had `k + 1` volume conditions to meet with the root's
    /// corners alone. In tissue whose bulk modulus is 10⁴ times its shear
    /// modulus, what the corners cannot meet sets the bricks' pressures (a
    /// failure of the discrete inf-sup condition at the surface), and the
    /// ties carry it as hidden reactions the balance and the energy ledger
    /// do not see (R34a section 2). One pressure per aggregate is the
    /// pairing `badia2018-mixed-aggregated` defines (its equation 8) for
    /// the aggregated method.
    ///
    /// The energy stays an elastic energy: its forces and stiffness are its
    /// exact derivatives, `U'(θ_A) Σ ∂v_c` and
    /// `(U''(θ_A) / V_A)(Σ ∂v_c)(Σ ∂v_c)ᵀ + U'(θ_A) Σ ∂²v_c`. The second
    /// couples the bricks of an aggregate; the coupling pattern grows by it
    /// ([`Self::volume_groups`]).
    pub fn with_aggregates(mut self, roots: &[Option<usize>]) -> Result<Self, SolidError> {
        self.identity = next_identity();
        let count = self.elements.len();
        if roots.len() != count {
            return Err(SolidError::WrongLength {
                expected: count,
                found: roots.len(),
            });
        }
        let bulk = |element: usize| self.materials[self.elements[element].material].bulk_modulus;
        let mut members: Vec<Vec<usize>> = vec![Vec::new(); count];
        for (element, root) in roots.iter().enumerate() {
            let Some(root) = *root else {
                continue;
            };
            if root >= count || roots[root] != Some(root) {
                return Err(SolidError::InvalidRoot { element, root });
            }
            if root != element && bulk(element) == bulk(root) {
                if members[root].is_empty() {
                    members[root].push(root);
                }
                members[root].push(element);
            }
        }
        let mut group_of = vec![u32::MAX; count];
        let mut groups = Vec::new();
        for (root, list) in members.into_iter().enumerate() {
            if list.len() < 2 {
                continue;
            }
            let mut nodes: Vec<usize> = list
                .iter()
                .flat_map(|&element| self.elements[element].nodes)
                .collect();
            nodes.sort_unstable();
            nodes.dedup();
            for &element in &list {
                group_of[element] = groups.len() as u32;
            }
            groups.push(VolumeGroup {
                members: list,
                nodes,
                bulk_modulus: bulk(root),
            });
        }
        self.aggregates = (!groups.is_empty()).then_some(Aggregates { group_of, groups });
        Ok(self)
    }

    /// A number that names this solid as it is now: no other solid of the
    /// process has it, and it changes with every change to the solid, so
    /// that what is made from a solid (the GPU's copy of its bricks) can be
    /// kept for as long as the solid is unchanged.
    pub fn identity(&self) -> u64 {
        self.identity
    }

    /// Whether some bricks share a volume law ([`Self::with_aggregates`]).
    pub fn has_aggregates(&self) -> bool {
        self.aggregates.is_some()
    }

    /// The groups of bricks that share one volume law
    /// ([`Self::with_aggregates`]), each as its bricks, the root first;
    /// empty when every brick has its own.
    pub fn volume_groups(&self) -> Vec<&[usize]> {
        self.aggregates
            .as_ref()
            .map_or_else(Vec::new, |aggregates| {
                aggregates
                    .groups
                    .iter()
                    .map(|group| &group.members[..])
                    .collect()
            })
    }

    /// Each aggregate's nodes, sorted ([`Self::with_aggregates`]): the
    /// couplings its volume law adds to the stiffness beside the bricks'.
    pub fn volume_group_nodes(&self) -> Vec<&[usize]> {
        self.aggregates
            .as_ref()
            .map_or_else(Vec::new, |aggregates| {
                aggregates
                    .groups
                    .iter()
                    .map(|group| &group.nodes[..])
                    .collect()
            })
    }

    /// The group of bricks whose volume law brick `element` shares, if it
    /// shares one ([`Self::with_aggregates`]).
    pub(super) fn volume_group_of(&self, element: usize) -> Option<&[usize]> {
        let aggregates = self.aggregates.as_ref()?;
        let group = *aggregates.group_of.get(element)?;
        (group != u32::MAX).then(|| &aggregates.groups[group as usize].members[..])
    }

    /// Brick `element`'s tissue volume in the reference, as its volume law
    /// counts it before its weight: its Gauss points' volumes times their
    /// shares, summed in the order [`super::element::Brick`] sums them.
    fn shared_volume(&self, element: usize) -> f64 {
        let volumes = self.bricks[element].point_volumes();
        let shares = &self.shares[element];
        let weights: [f64; 8] = std::array::from_fn(|g| volumes[g] * shares[g]);
        weights.iter().sum()
    }

    /// Carries the forces in `gradient` (one per node) from the tied nodes
    /// to the nodes they follow ([`Extension::carry`]); does nothing for a
    /// solid without tied nodes. At a node that is held, the result is the
    /// force that holds it.
    pub fn carry(&self, gradient: &mut [Vector3<f64>]) {
        if let Some(extension) = &self.extension {
            extension.carry(gradient);
        }
    }

    /// The same solid with a different smallest element weight; see
    /// [`DEFAULT_MIN_FILL`] for what the value trades.
    pub fn with_min_fill(mut self, min_fill: f64) -> Result<Self, SolidError> {
        self.identity = next_identity();
        if !(min_fill > 0.0 && min_fill <= 1.0) {
            return Err(SolidError::InvalidMinFill);
        }
        self.min_fill = min_fill;
        Ok(self)
    }

    /// The same solid with the volume each Gauss point of each element stands
    /// for multiplied by `shares[element][g]` (the Gauss point nearest
    /// corner `g`); shares that average one keep each element's volume. Give
    /// an element the surface cuts the share of its tissue that lies in each
    /// of its eighths ([`super::lattice::Lattice::material_shares`]): its
    /// energy is then that of the tissue it holds, and the part of it outside
    /// the body, whose outer corners nothing else holds, no longer carries
    /// fibres that can shorten freely ([`super::element::Brick::evaluate_shared`]).
    pub fn with_point_shares(mut self, shares: Vec<[f64; 8]>) -> Result<Self, SolidError> {
        self.identity = next_identity();
        if shares.len() != self.elements.len() {
            return Err(SolidError::WrongLength {
                expected: self.elements.len(),
                found: shares.len(),
            });
        }
        if let Some(element) = shares.iter().position(|list| {
            list.iter()
                .any(|share| !(share.is_finite() && *share > 0.0))
        }) {
            return Err(SolidError::InvalidShares { element });
        }
        self.shares = shares;
        Ok(self)
    }

    /// The shares of element `element`'s volume its eight Gauss points stand
    /// for, over an even share (all ones unless [`Self::with_point_shares`]
    /// set them). Asking for an element the solid does not have is a
    /// programming error and panics.
    pub fn point_shares(&self, element: usize) -> &[f64; 8] {
        &self.shares[element]
    }

    /// The reference volume each Gauss point of element `element` stands for
    /// in the energy, in cubic metres: the brick's volume at the point, times
    /// its share ([`Self::with_point_shares`]) and the element's weight
    /// ([`Self::weight`]). Asking for an element the solid does not have is
    /// a programming error and panics.
    pub fn point_volumes(&self, element: usize) -> [f64; 8] {
        let weight = self.weight(element);
        let volumes = self.bricks[element].point_volumes();
        let shares = &self.shares[element];
        std::array::from_fn(|g| weight * volumes[g] * shares[g])
    }

    /// Brick `element`'s reference geometry and its material, for
    /// [`super::stress`]. Asking for an element the solid does not have is
    /// a programming error and panics.
    pub(super) fn brick_and_material(&self, element: usize) -> (&Brick, &Material) {
        (
            &self.bricks[element],
            &self.materials[self.elements[element].material],
        )
    }

    /// The material of element `element`, or `None` for an element the
    /// solid does not have.
    pub fn material_of(&self, element: usize) -> Option<&Material> {
        self.materials.get(self.elements.get(element)?.material)
    }

    /// Sets the ground substance's shear modulus of material `material` to
    /// `shear` (Pa), and returns the old value. Zero is allowed: the
    /// ground substance is then carried by another energy term (round P14,
    /// [`super::prony`]). `None` when there is no such material or the
    /// value is negative or not finite.
    pub fn set_shear_modulus(&mut self, material: usize, shear: f64) -> Option<f64> {
        self.identity = next_identity();
        if !(shear.is_finite() && shear >= 0.0) {
            return None;
        }
        let kept = self.materials.get_mut(material)?;
        Some(std::mem::replace(&mut kept.shear_modulus, shear))
    }

    /// The smallest weight an element is given.
    pub fn min_fill(&self) -> f64 {
        self.min_fill
    }

    /// The factor that scales the energy, forces and stiffness of element
    /// `element`: its filled fraction, or the minimum when it is emptier
    /// than that. Asking for an element the solid does not have is a
    /// programming error and panics.
    pub fn weight(&self, element: usize) -> f64 {
        self.elements[element].fill.max(self.min_fill)
    }

    /// A rectangular block divided into equal bricks, with one material and
    /// one fibre direction throughout. Node `(i, j, k)` has index
    /// `i + (nx + 1)(j + (ny + 1) k)`.
    pub fn block(
        origin: Vector3<f64>,
        size: Vector3<f64>,
        divisions: [usize; 3],
        material: Material,
        fibre: Vector3<f64>,
    ) -> Result<Self, SolidError> {
        let [nx, ny, nz] = divisions;
        let index = |i: usize, j: usize, k: usize| i + (nx + 1) * (j + (ny + 1) * k);
        let mut reference = Vec::with_capacity((nx + 1) * (ny + 1) * (nz + 1));
        for k in 0..=nz {
            for j in 0..=ny {
                for i in 0..=nx {
                    reference.push(
                        origin
                            + Vector3::new(
                                size.x * i as f64 / nx.max(1) as f64,
                                size.y * j as f64 / ny.max(1) as f64,
                                size.z * k as f64 / nz.max(1) as f64,
                            ),
                    );
                }
            }
        }
        let mut elements = Vec::with_capacity(nx * ny * nz);
        for k in 0..nz {
            for j in 0..ny {
                for i in 0..nx {
                    let mut nodes = [0; 8];
                    for (corner, node) in nodes.iter_mut().enumerate() {
                        *node = index(
                            i + (corner & 1),
                            j + ((corner >> 1) & 1),
                            k + ((corner >> 2) & 1),
                        );
                    }
                    elements.push(Element {
                        nodes,
                        material: 0,
                        fibre,
                        activation_group: 0,
                        fill: 1.0,
                    });
                }
            }
        }
        Self::new(reference, elements, vec![material])
    }

    pub fn node_count(&self) -> usize {
        self.reference.len()
    }

    /// Node positions in the reference (unstressed) shape.
    pub fn reference(&self) -> &[Vector3<f64>] {
        &self.reference
    }

    pub fn elements(&self) -> &[Element] {
        &self.elements
    }

    /// A zero matrix with the solid's coupling pattern: its bricks' and its
    /// aggregates' ([`Self::volume_group_nodes`]).
    pub fn stiffness_pattern(&self) -> BlockMatrix {
        let mut connectivity: Vec<&[usize]> = self.elements.iter().map(|e| &e.nodes[..]).collect();
        connectivity.extend(self.volume_group_nodes());
        BlockMatrix::for_elements(self.reference.len(), &connectivity)
    }

    /// Reference volume of the tissue the solver sees, in cubic metres: each
    /// brick's volume times its weight.
    pub fn reference_volume(&self) -> f64 {
        self.bricks
            .iter()
            .enumerate()
            .map(|(index, brick)| self.weight(index) * brick.reference_volume())
            .sum()
    }

    /// Each node's share of the reference volume the solver sees, in cubic
    /// metres: an eighth of each brick's weighted volume to each of its
    /// corners (a lumped, row-summed volume).
    pub fn lumped_volumes(&self) -> Vec<f64> {
        let mut volumes = vec![0.0; self.node_count()];
        for (index, (brick, element)) in self.bricks.iter().zip(&self.elements).enumerate() {
            let share = self.weight(index) * brick.reference_volume() / 8.0;
            for &node in &element.nodes {
                volumes[node] += share;
            }
        }
        volumes
    }

    /// Reference volume of the body the bricks represent, in cubic metres:
    /// each brick's volume times its filled fraction, without the minimum
    /// weight.
    pub fn filled_volume(&self) -> f64 {
        self.bricks
            .iter()
            .zip(&self.elements)
            .map(|(brick, element)| element.fill * brick.reference_volume())
            .sum()
    }

    /// Evaluates the solid in shape `x` with its fibres held still. When
    /// `stiffness` is given it is overwritten with the second derivative of
    /// the energy.
    pub fn assemble(
        &self,
        x: &[Vector3<f64>],
        activations: &[f64],
        stiffness: Option<&mut BlockMatrix>,
    ) -> Result<Assembly, SolidError> {
        self.assemble_as(x, activations, None, stiffness, Curvature::Exact)
    }

    /// As [`Self::assemble`], but with the stiffness of [`Curvature::Positive`].
    pub fn assemble_positive(
        &self,
        x: &[Vector3<f64>],
        activations: &[f64],
        stiffness: &mut BlockMatrix,
    ) -> Result<Assembly, SolidError> {
        self.assemble_as(x, activations, None, Some(stiffness), Curvature::Positive)
    }

    /// As [`Self::assemble`], at the end of the time step that `history`
    /// describes: fibre laws are evaluated over the step, so the energy is
    /// the step's potential and its gradient holds the rate-dependent
    /// forces.
    pub fn assemble_over_step(
        &self,
        x: &[Vector3<f64>],
        activations: &[f64],
        history: &FibreHistory,
        stiffness: Option<&mut BlockMatrix>,
    ) -> Result<Assembly, SolidError> {
        self.assemble_as(x, activations, Some(history), stiffness, Curvature::Exact)
    }

    /// The fibres' state in shape `previous`, for a time step of `time_step`
    /// seconds that begins there.
    pub fn fibre_history(
        &self,
        previous: &[Vector3<f64>],
        time_step: f64,
    ) -> Result<FibreHistory, SolidError> {
        if !time_step.is_finite() || time_step <= 0.0 {
            return Err(SolidError::InvalidTimeStep);
        }
        if previous.len() != self.reference.len() {
            return Err(SolidError::WrongLength {
                expected: self.reference.len(),
                found: previous.len(),
            });
        }
        let mut stretches = Vec::with_capacity(self.elements.len());
        for (index, (element, brick)) in self.elements.iter().zip(&self.bricks).enumerate() {
            if self.materials[element.material].fibre_law.is_none() {
                stretches.push([1.0; 8]);
                continue;
            }
            let corners = element.nodes.map(|node| previous[node]);
            stretches.push(
                brick
                    .fibre_stretches(&corners, &element.fibre)
                    .map_err(|source| SolidError::Deformation {
                        element: index,
                        source,
                    })?,
            );
        }
        Ok(FibreHistory {
            stretches,
            time_step,
        })
    }

    fn assemble_as(
        &self,
        x: &[Vector3<f64>],
        activations: &[f64],
        history: Option<&FibreHistory>,
        mut stiffness: Option<&mut BlockMatrix>,
        curvature: Curvature,
    ) -> Result<Assembly, SolidError> {
        if let Some(matrix) = stiffness.as_deref_mut() {
            matrix.clear();
        }
        let mut gradient = vec![Vector3::zeros(); self.reference.len()];
        let measures = self.accumulate(
            x,
            activations,
            history,
            &mut gradient,
            stiffness.map(|matrix| (matrix, 0)),
            curvature,
            None,
        )?;
        Ok(Assembly {
            energy: measures.energy,
            gradient,
            volume_ratio_range: measures.volume_ratio_range,
            total_volume_ratio: measures.total_volume_ratio,
        })
    }

    /// Adds the solid's gradient in shape `x` to `gradient` (both hold this
    /// solid's nodes only) and, when a matrix is given, its stiffness to the
    /// matrix's blocks, the solid's node `n` being the matrix's node
    /// `n + offset`. Nothing is cleared first. With `keep`,
    /// the stiffness is that of [`Curvature::Exact`], and each brick's
    /// stiffness as its law gives it (before its weight) is put there, in
    /// the order of the bricks, with the aggregates' curvatures
    /// ([`Self::with_aggregates`]), for [`Self::accumulate_positive`].
    #[allow(clippy::too_many_arguments)]
    pub(super) fn accumulate(
        &self,
        x: &[Vector3<f64>],
        activations: &[f64],
        history: Option<&FibreHistory>,
        gradient: &mut [Vector3<f64>],
        stiffness: Option<(&mut BlockMatrix, usize)>,
        curvature: Curvature,
        keep: Option<&mut KeptBricks>,
    ) -> Result<Measures, SolidError> {
        self.check(x, gradient.len(), history)?;
        let with_hessian = stiffness.is_some() || keep.is_some();
        let curvature = if keep.is_some() {
            Curvature::Exact
        } else {
            curvature
        };
        // Each brick's response is found apart from the others (on several
        // threads with the `parallel` feature) and the responses are added
        // in the order of the bricks, so the sums, and with them every
        // result, are the same bit for bit either way.
        let respond =
            |index: usize| self.respond(index, x, activations, history, with_hessian, curvature);
        #[cfg(feature = "parallel")]
        let responses: Vec<Result<ElementResponse, SolidError>> = {
            use rayon::prelude::*;
            (0..self.elements.len())
                .into_par_iter()
                .with_min_len(BRICKS_PER_TASK)
                .map(respond)
                .collect()
        };
        #[cfg(not(feature = "parallel"))]
        let responses = (0..self.elements.len()).map(respond);
        self.add_responses(responses, gradient, stiffness, keep, curvature)
    }

    /// Why [`Self::accumulate`] cannot evaluate the solid in shape `x` with
    /// a gradient of `gradient` entries over the step `history` describes,
    /// if it cannot.
    pub(super) fn check(
        &self,
        x: &[Vector3<f64>],
        gradient: usize,
        history: Option<&FibreHistory>,
    ) -> Result<(), SolidError> {
        for length in [x.len(), gradient] {
            if length != self.reference.len() {
                return Err(SolidError::WrongLength {
                    expected: self.reference.len(),
                    found: length,
                });
            }
        }
        if let Some(history) = history {
            if history.stretches.len() != self.elements.len() {
                return Err(SolidError::WrongLength {
                    expected: self.elements.len(),
                    found: history.stretches.len(),
                });
            }
        }
        Ok(())
    }

    /// The second half of [`Self::accumulate`]: adds the bricks' responses,
    /// one per brick in the order of the bricks, as it does, with the
    /// volume laws of the aggregates ([`Self::with_aggregates`]), whose
    /// bricks' responses come without their own ([`Self::respond`]). The
    /// first failed response is returned as the error. `curvature` is the
    /// one the responses were asked for (exact when `keep` is given).
    pub(super) fn add_responses(
        &self,
        responses: impl IntoIterator<Item = Result<ElementResponse, SolidError>>,
        gradient: &mut [Vector3<f64>],
        stiffness: Option<(&mut BlockMatrix, usize)>,
        mut keep: Option<&mut KeptBricks>,
        curvature: Curvature,
    ) -> Result<Measures, SolidError> {
        if let Some(kept) = keep.as_deref_mut() {
            kept.clear();
        }
        let Some(aggregates) = &self.aggregates else {
            return self.add_brick_responses(responses.into_iter(), gradient, stiffness, keep);
        };
        let mut list = Vec::with_capacity(self.elements.len());
        for response in responses.into_iter().take(self.elements.len()) {
            list.push(response?);
        }
        if list.len() != self.elements.len() {
            // Fewer responses than bricks: the system found a brick of a
            // later body that fails and evaluated none (it returns that
            // error after this). The responses there are, if any, are added
            // as the plain sum does, so the error stays the one it reports.
            return self.add_brick_responses(list.into_iter().map(Ok), gradient, stiffness, keep);
        }
        let curvature = if keep.is_some() {
            Curvature::Exact
        } else {
            curvature
        };
        let with_hessian = stiffness.is_some() || keep.is_some();
        // Each aggregate's mean volume ratio, and from it its pressure
        // `U'(θ_A)`, its curvature `U''(θ_A) / V_A` and its energy.
        let mut states = Vec::with_capacity(aggregates.groups.len());
        let mut scale = vec![0.0; self.elements.len()];
        for group in &aggregates.groups {
            let (mut current, mut reference) = (0.0, 0.0);
            for &element in &group.members {
                let volume = self.weight(element) * self.shared_volume(element);
                reference += volume;
                current += volume * list[element].volume_ratio;
            }
            let theta = current / reference;
            let log_theta = theta.ln();
            let kappa = group.bulk_modulus;
            let pressure = kappa * log_theta / theta;
            let second = kappa * (1.0 - log_theta) / (theta * theta);
            for &element in &group.members {
                scale[element] = pressure * self.shared_volume(element);
            }
            states.push((
                reference * 0.5 * kappa * log_theta * log_theta,
                second / reference,
            ));
        }
        // Each brick of an aggregate takes its share of the aggregate's
        // pressure: `U'(θ_A) V_c ∇θ_c` in its forces and `U'(θ_A) V_c ∇²θ_c`
        // in its stiffness (before its weight), the latter with its
        // negative curvature removed for [`Curvature::Positive`].
        let combine = |(index, response): (usize, &mut ElementResponse)| {
            if aggregates.group_of[index] == u32::MAX {
                return;
            }
            let share = scale[index];
            response.gradient += response.dilatation_gradient * share;
            if let Some(second) = response.dilatation_hessian.take() {
                response.hessian += *second * share;
                if curvature == Curvature::Positive {
                    response.hessian = positive_part(&response.hessian);
                }
            }
        };
        #[cfg(feature = "parallel")]
        {
            use rayon::prelude::*;
            list.par_iter_mut()
                .enumerate()
                .with_min_len(BRICKS_PER_TASK)
                .for_each(combine);
        }
        #[cfg(not(feature = "parallel"))]
        list.iter_mut().enumerate().for_each(combine);
        // The derivative of each aggregate's tissue volume at its nodes.
        let curvatures: Vec<AggregateCurvature> = if with_hessian {
            aggregates
                .groups
                .iter()
                .zip(&states)
                .map(|(group, &(_, second))| {
                    let mut at = vec![Vector3::zeros(); group.nodes.len()];
                    for &element in &group.members {
                        let factor = self.weight(element) * self.shared_volume(element);
                        let derivative = &list[element].dilatation_gradient;
                        for (a, node) in self.elements[element].nodes.iter().enumerate() {
                            if let Ok(slot) = group.nodes.binary_search(node) {
                                at[slot] += derivative.fixed_rows::<3>(3 * a) * factor;
                            }
                        }
                    }
                    AggregateCurvature {
                        curvature: second,
                        nodes: group.nodes.clone(),
                        gradient: at,
                    }
                })
                .collect()
        } else {
            Vec::new()
        };
        let mut stiffness = stiffness;
        let mut measures = self.add_brick_responses(
            list.into_iter().map(Ok),
            gradient,
            stiffness
                .as_mut()
                .map(|(matrix, offset)| (&mut **matrix, *offset)),
            keep.as_deref_mut(),
        )?;
        for &(energy, _) in &states {
            measures.energy += energy;
        }
        if let Some((matrix, offset)) = stiffness {
            let filter = match curvature {
                Curvature::Exact => EigenFilter::Keep,
                Curvature::Positive => EigenFilter::Clamp,
            };
            for aggregate in &curvatures {
                aggregate.add_to(matrix, offset, filter);
            }
        }
        if let Some(kept) = keep {
            kept.aggregates = curvatures;
        }
        Ok(measures)
    }

    /// Adds the bricks' responses, one per brick in the order of the
    /// bricks, each with its own volume law or its share of its
    /// aggregate's already in it ([`Self::add_responses`]).
    fn add_brick_responses(
        &self,
        mut responses: impl Iterator<Item = Result<ElementResponse, SolidError>>,
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<(&mut BlockMatrix, usize)>,
        mut keep: Option<&mut KeptBricks>,
    ) -> Result<Measures, SolidError> {
        let mut energy = 0.0;
        let mut range = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut current_volume, mut reference_volume) = (0.0, 0.0);
        for (index, (element, brick)) in self.elements.iter().zip(&self.bricks).enumerate() {
            let Some(response) = responses.next() else {
                break;
            };
            let response = response?;
            let weight = self.weight(index);
            energy += weight * response.energy;
            range = (
                range.0.min(response.volume_ratio),
                range.1.max(response.volume_ratio),
            );
            reference_volume += weight * brick.reference_volume();
            current_volume += weight * brick.reference_volume() * response.volume_ratio;
            for (a, &node) in element.nodes.iter().enumerate() {
                gradient[node] += response.gradient.fixed_rows::<3>(3 * a) * weight;
            }
            if let Some((matrix, offset)) = stiffness.as_mut() {
                self.add_brick(index, &response.hessian, matrix, *offset);
            }
            if let Some(kept) = keep.as_deref_mut() {
                kept.bricks.push(response.hessian);
            }
        }
        Ok(Measures {
            energy,
            volume_ratio_range: range,
            total_volume_ratio: current_volume / reference_volume,
        })
    }
}

impl Solid {
    /// Adds brick `index`'s stiffness `hessian`, times its weight, to the
    /// matrix's blocks, the solid's node `n` being the matrix's node
    /// `n + offset`.
    fn add_brick(
        &self,
        index: usize,
        hessian: &SMatrix<f64, 24, 24>,
        matrix: &mut BlockMatrix,
        offset: usize,
    ) {
        let weight = self.weight(index);
        let nodes = &self.elements[index].nodes;
        for (a, &row) in nodes.iter().enumerate() {
            for (b, &column) in nodes.iter().enumerate() {
                let block: Matrix3<f64> =
                    hessian.fixed_view::<3, 3>(3 * a, 3 * b).into_owned() * weight;
                matrix.add(row + offset, column + offset, &block);
            }
        }
    }

    /// Adds the stiffness of [`Curvature::Positive`] to the matrix's
    /// blocks, from the bricks' own stiffnesses `kept` as
    /// [`Self::accumulate`] kept them in some shape: the matrix that
    /// [`Self::accumulate`] adds in that shape with [`Curvature::Positive`],
    /// bit for bit, without evaluating the bricks again. The solid's node
    /// `n` is the matrix's node `n + offset`. The aggregates' curvatures
    /// ([`Self::with_aggregates`]) are added after the bricks, filtered the
    /// same way. `None`, and nothing added, when `kept` does not hold one
    /// stiffness per brick.
    pub(super) fn accumulate_positive(
        &self,
        kept: &KeptBricks,
        matrix: &mut BlockMatrix,
        offset: usize,
        filter: EigenFilter,
    ) -> Option<()> {
        let aggregates = kept.aggregates.as_slice();
        let kept = kept.bricks.as_slice();
        if kept.len() != self.elements.len() {
            return None;
        }
        let filtered = |hessian: &SMatrix<f64, 24, 24>| match filter {
            EigenFilter::Clamp => positive_part(hessian),
            EigenFilter::Absolute => absolute_part(hessian),
            EigenFilter::Keep => *hessian,
            EigenFilter::Partial(threshold) => partial_part(hessian, threshold),
        };
        #[cfg(feature = "parallel")]
        let positive: Vec<SMatrix<f64, 24, 24>> = {
            use rayon::prelude::*;
            kept.par_iter()
                .with_min_len(BRICKS_PER_TASK)
                .map(&filtered)
                .collect()
        };
        #[cfg(not(feature = "parallel"))]
        let positive: Vec<SMatrix<f64, 24, 24>> = kept.iter().map(&filtered).collect();
        for (index, hessian) in positive.iter().enumerate() {
            self.add_brick(index, hessian, matrix, offset);
        }
        for aggregate in aggregates {
            aggregate.add_to(matrix, offset, filter);
        }
        Some(())
    }

    /// The error [`Self::respond`] returns for brick `index` in shape `x`,
    /// if it fails, found without evaluating the brick's material (its
    /// activation is missing, or its deformation is not invertible at a
    /// Gauss point). The inputs must have passed [`Self::check`].
    #[cfg(feature = "parallel")]
    pub(super) fn failure(
        &self,
        index: usize,
        x: &[Vector3<f64>],
        activations: &[f64],
    ) -> Option<SolidError> {
        let element = &self.elements[index];
        let material = &self.materials[element.material];
        if material.fibre_law.is_some() && activations.get(element.activation_group).is_none() {
            return Some(SolidError::UnknownActivation {
                element: index,
                group: element.activation_group,
                count: activations.len(),
            });
        }
        let corners = element.nodes.map(|node| x[node]);
        self.bricks[index]
            .inversion(&corners)
            .map(|source| SolidError::Deformation {
                element: index,
                source,
            })
    }

    /// The bricks that are inside out in shape `x`, which must have a place
    /// for every node.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn inverted(&self, x: &[Vector3<f64>]) -> Vec<usize> {
        if x.len() != self.reference.len() {
            return Vec::new();
        }
        self.elements
            .iter()
            .zip(&self.bricks)
            .enumerate()
            .filter(|(_, (element, brick))| {
                brick
                    .inversion(&element.nodes.map(|node| x[node]))
                    .is_some()
            })
            .map(|(index, _)| index)
            .collect()
    }

    /// The response of brick `index` in shape `x`; with `with_hessian`, its
    /// stiffness as `curvature` asks (for [`Curvature::Positive`], with its
    /// negative curvature removed). The inputs must have passed
    /// [`Self::check`].
    pub(super) fn respond(
        &self,
        index: usize,
        x: &[Vector3<f64>],
        activations: &[f64],
        history: Option<&FibreHistory>,
        with_hessian: bool,
        curvature: Curvature,
    ) -> Result<ElementResponse, SolidError> {
        let element = &self.elements[index];
        let material = &self.materials[element.material];
        let fibre = match &material.fibre_law {
            Some(law) => {
                let activation = *activations.get(element.activation_group).ok_or(
                    SolidError::UnknownActivation {
                        element: index,
                        group: element.activation_group,
                        count: activations.len(),
                    },
                )?;
                Some((element.fibre, law.as_ref() as &dyn FibreLaw, activation))
            }
            None => None,
        };
        let properties = ElementMaterial {
            shear_modulus: material.shear_modulus,
            bulk_modulus: material.bulk_modulus,
            fibre,
        };
        let corners = element.nodes.map(|node| x[node]);
        let step = history.map(|history| FibreStep {
            previous_stretch: &history.stretches[index],
            time_step: history.time_step,
        });
        let brick = &self.bricks[index];
        let shared = self.volume_group_of(index).is_some();
        let evaluated = if shared {
            // Its volume law is its aggregate's, added with the others'
            // ([`Self::add_responses`]), and its negative curvature is
            // removed there, once its share of the pressure is in.
            brick.evaluate_volume_apart(
                &corners,
                &properties,
                step.as_ref(),
                &self.shares[index],
                with_hessian,
            )
        } else {
            brick.evaluate_part(
                &corners,
                &properties,
                step.as_ref(),
                &self.shares[index],
                with_hessian,
            )
        };
        let mut response = evaluated.map_err(|source| SolidError::Deformation {
            element: index,
            source,
        })?;
        if with_hessian && curvature == Curvature::Positive && !shared {
            response.hessian = positive_part(&response.hessian);
        }
        Ok(response)
    }

    /// The exact stiffness of brick `index` in shape `x` split into its
    /// three parts, which sum to it: the ground substance's shear, the
    /// fibres, and the volume (its curvature and its pressure's geometric
    /// term), each evaluated alone; with the brick's mean volume ratio and
    /// fibre stretch (round P11's diagnosis,
    /// [`super::newton::FallbackOptions::why`]). The inputs must have
    /// passed [`Self::check`].
    pub(super) fn brick_parts(
        &self,
        index: usize,
        x: &[Vector3<f64>],
        activations: &[f64],
        history: Option<&FibreHistory>,
    ) -> Result<BrickParts, SolidError> {
        let element = &self.elements[index];
        let material = &self.materials[element.material];
        let fibre = match &material.fibre_law {
            Some(law) => activations
                .get(element.activation_group)
                .map(|&activation| (element.fibre, law.as_ref() as &dyn FibreLaw, activation)),
            None => None,
        };
        let corners = element.nodes.map(|node| x[node]);
        let step = history.map(|history| FibreStep {
            previous_stretch: &history.stretches[index],
            time_step: history.time_step,
        });
        let part = |shear_modulus: f64, bulk_modulus: f64, with_fibre: bool| {
            let properties = ElementMaterial {
                shear_modulus,
                bulk_modulus,
                fibre: if with_fibre { fibre } else { None },
            };
            self.bricks[index]
                .evaluate_part(
                    &corners,
                    &properties,
                    step.as_ref(),
                    &self.shares[index],
                    true,
                )
                .map_err(|source| SolidError::Deformation {
                    element: index,
                    source,
                })
        };
        let shear = part(material.shear_modulus, 0.0, false)?;
        let fibres = part(0.0, 0.0, true)?;
        let volume = part(0.0, material.bulk_modulus, false)?;
        Ok(BrickParts {
            shear: shear.hessian,
            fibres: fibre.is_some().then_some(fibres.hessian),
            volume: volume.hessian,
            volume_ratio: volume.volume_ratio,
            fibre_stretch: fibres.fibre_stretch,
            activation: fibre.map_or(0.0, |(_, _, activation)| activation),
        })
    }
}

impl AggregateCurvature {
    /// Adds `c g gᵀ` to the matrix's blocks over the aggregate's nodes, the
    /// solid's node `n` being the matrix's node `n + offset`, with its one
    /// eigenvalue `c |g|²` filtered as a brick's are ([`EigenFilter`]).
    fn add_to(&self, matrix: &mut BlockMatrix, offset: usize, filter: EigenFilter) {
        let curvature = self.curvature;
        let size: f64 = self.gradient.iter().map(Vector3::norm_squared).sum();
        let curvature = match filter {
            EigenFilter::Keep => curvature,
            EigenFilter::Clamp => curvature.max(0.0),
            EigenFilter::Absolute => curvature.abs(),
            EigenFilter::Partial(threshold) => {
                if curvature * size < -threshold {
                    0.0
                } else {
                    curvature
                }
            }
        };
        if curvature == 0.0 {
            return;
        }
        for (&row, a) in self.nodes.iter().zip(&self.gradient) {
            for (&column, b) in self.nodes.iter().zip(&self.gradient) {
                matrix.add(
                    row + offset,
                    column + offset,
                    &(a * b.transpose() * curvature),
                );
            }
        }
    }
}

/// A brick's exact stiffness in parts ([`Solid::brick_parts`]).
pub(super) struct BrickParts {
    pub shear: SMatrix<f64, 24, 24>,
    /// `None` for a brick without fibres.
    pub fibres: Option<SMatrix<f64, 24, 24>>,
    pub volume: SMatrix<f64, 24, 24>,
    pub volume_ratio: f64,
    pub fibre_stretch: f64,
    pub activation: f64,
}

/// A brick's stiffness with its negative curvature removed, its negative
/// eigenvalues set to zero ([`Curvature::Positive`]). A stiffness that is
/// positive but for rounding (its rigid motions have none) is kept as it
/// is: the clipping is a symmetric eigensolution, most of the cost of the
/// positive stiffness, and would return the same matrix.
/// A brick's stiffness with each eigenvalue replaced by its absolute value
/// ([`EigenFilter::Absolute`], `chen2024-abs-eigen`); kept as it is when
/// positive but for rounding, as [`positive_part`] keeps it.
fn absolute_part(hessian: &SMatrix<f64, 24, 24>) -> SMatrix<f64, 24, 24> {
    if positive_but_for_rounding(hessian) {
        return *hessian;
    }
    let eigen = hessian.symmetric_eigen();
    let absolute = eigen.eigenvalues.map(f64::abs);
    eigen.eigenvectors
        * SMatrix::<f64, 24, 24>::from_diagonal(&absolute)
        * eigen.eigenvectors.transpose()
}

/// A brick's stiffness with its negative eigenvalues set to zero when one
/// is below `-threshold` (N/m), and as it is otherwise
/// ([`EigenFilter::Partial`]).
fn partial_part(hessian: &SMatrix<f64, 24, 24>, threshold: f64) -> SMatrix<f64, 24, 24> {
    if positive_but_for_rounding(hessian) {
        return *hessian;
    }
    let eigen = hessian.symmetric_eigen();
    if eigen.eigenvalues.min() >= -threshold {
        return *hessian;
    }
    let clamped = eigen.eigenvalues.map(|value| value.max(0.0));
    eigen.eigenvectors
        * SMatrix::<f64, 24, 24>::from_diagonal(&clamped)
        * eigen.eigenvectors.transpose()
}

fn positive_part(hessian: &SMatrix<f64, 24, 24>) -> SMatrix<f64, 24, 24> {
    if positive_but_for_rounding(hessian) {
        return *hessian;
    }
    let eigen = hessian.symmetric_eigen();
    let clamped = eigen.eigenvalues.map(|value| value.max(0.0));
    eigen.eigenvectors
        * SMatrix::<f64, 24, 24>::from_diagonal(&clamped)
        * eigen.eigenvectors.transpose()
}

/// Bricks given to one task when a body's bricks are evaluated on several
/// threads: enough that the cost of handing out a task (a few microseconds)
/// is small beside the work (a brick with its stiffness takes tens of
/// microseconds).
#[cfg(feature = "parallel")]
pub(super) const BRICKS_PER_TASK: usize = 16;

/// Whether an element's stiffness has no eigenvalue below minus a ten-
/// billionth of its mean diagonal: positive semi-definite but for rounding
/// (its rigid motions give eigenvalues of zero, so a plain Cholesky
/// factorisation would fail on every element).
fn positive_but_for_rounding(hessian: &nalgebra::SMatrix<f64, 24, 24>) -> bool {
    let shift = 1e-10 * hessian.trace().abs() / 24.0;
    if shift <= 0.0 {
        return false;
    }
    (hessian + nalgebra::SMatrix::<f64, 24, 24>::identity() * shift)
        .cholesky()
        .is_some()
}

/// The step that solves `K d = b` by direct factorisation, when the build has
/// a direct solver and `K` is positive definite on the free coordinates.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn direct_step(
    matrix: &BlockMatrix,
    rhs: &[Vector3<f64>],
    held: &[Held],
) -> Option<Vec<Vector3<f64>>> {
    super::direct::solve(matrix, rhs, held)
}

/// The browser build has no direct solver; conjugate gradients are used.
#[cfg(target_arch = "wasm32")]
pub(super) fn direct_step(
    _matrix: &BlockMatrix,
    _rhs: &[Vector3<f64>],
    _held: &[Held],
) -> Option<Vec<Vector3<f64>>> {
    None
}

/// Settings for [`equilibrium`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NewtonOptions {
    /// The search stops when no free coordinate has an unbalanced force above this, in newtons.
    pub force_tolerance: f64,
    pub max_iterations: usize,
    /// Relative residual at which each linear solve stops.
    pub linear_tolerance: f64,
    pub max_linear_iterations: usize,
}

/// Outcome of [`equilibrium`].
#[derive(Clone, Copy, Debug)]
pub struct NewtonReport {
    pub converged: bool,
    pub iterations: usize,
    /// Largest unbalanced force on a free coordinate, in newtons.
    pub residual: f64,
    /// Stored energy at the final shape, in joules.
    pub energy: f64,
    pub linear_iterations: usize,
    /// Iterations whose step had to be computed with the positive stiffness
    /// because the exact one had negative curvature.
    pub positive_steps: usize,
}

/// Moves the free coordinates of `x` to the equilibrium shape of one solid
/// with its fibres held still.
///
/// Coordinates flagged in `held` keep the values they have in `x` on entry.
/// `loads` are constant forces applied to the nodes, in newtons. The shape
/// given on entry must be valid (no element inside out).
pub fn equilibrium(
    solid: &Solid,
    x: &mut [Vector3<f64>],
    held: &[Held],
    loads: &[Vector3<f64>],
    activations: &[f64],
    options: &NewtonOptions,
) -> Result<NewtonReport, SolidError> {
    let mut system = System::new();
    system.add_body(solid, activations, None);
    minimise(&system, x, held, loads, options)
}
