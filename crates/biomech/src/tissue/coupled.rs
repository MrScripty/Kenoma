//! Deformable bodies attached to a moving skeleton, advanced in time, with
//! contact against the skeleton's bones and against each other.
//!
//! [`super::attached`] finds the static shape of one body in one pose. This
//! module does the same for several bodies at once and adds what a moving arm
//! needs:
//!
//! - **Speed.** [`CoupledTissue::step`] advances the bodies through a time
//!   step with the rate-dependent fibre laws of [`super::rate`]: the stretch
//!   rate of every fibre is its change over the step, taken from the shape
//!   the step began with.
//! - **Bones.** A [`LinkObstacle`] is a signed distance carried by a link of
//!   the skeleton; the bodies' surface points are kept out of it by the
//!   penalty of [`super::contact::ObstacleContact`].
//! - **Other bodies.** Each listed pair of bodies is kept apart by
//!   [`super::contact::BodyContact`], one term each way. Both kinds of
//!   contact read their distances smoothly ([`super::contact::Smooth`]),
//!   because muscles lie deep against bone under load.
//! - **Ties.** A [`BodyTie`] holds part of one body's surface to the material
//!   of another ([`super::tie`]), for a muscle that ends on another muscle.
//! - **Reactions.** Whatever holds the tissue is pushed back by it: each
//!   bound node pulls on its link with minus the force that holds it, and
//!   each obstacle receives minus the contact force on the tissue. Mapped to
//!   the joints, these are the tissue's joint forces. By default the tissue
//!   has no mass of its own (it is counted in the skeleton's segments), so
//!   the forces and moments it applies to the skeleton add up to nothing:
//!   action equals reaction. Given a mass ([`CoupledTissue::set_densities`])
//!   it can carry its own weight and inertia ([`CoupledTissue::dynamics`],
//!   [`super::dynamics`]); the forces on the skeleton then add up to the
//!   tissue's weight less the rate of change of its momentum.
//!
//! The joint forces are minus the derivative of the tissue's stored energy
//! with respect to the joint coordinates, at fixed activations. For a time
//! step the same holds with the step's potential in place of the stored
//! energy. Both statements are virtual work: turning a joint by `δq` moves
//! the bound nodes and the obstacles, the free nodes rearrange at no cost
//! (their forces balance), and the energy changes by minus the work of the
//! joint force. They are checked in `tests/tissue_skeleton.rs`.
//!
//! Bodies joined by a contact pair or a tie are solved together as one
//! system; bodies that share neither are solved separately, side by side when the crate's
//! `parallel` feature is on ([`super::newton::minimise_each`]).
//!
//! # Carrying the tissue to a new pose
//!
//! The equilibrium search must start from a valid shape (no brick inside
//! out). Moving the bound nodes of a body by a good part of a brick while
//! the rest stays put can turn the bricks next to them inside out. Two
//! things prevent that. The search starts from the shape extrapolated from
//! the last two steps, so in a steady motion the free nodes are already
//! carried along; and if a search fails or cannot start, the bound nodes are
//! carried in two halves, each half again if need be
//! ([`CouplingSettings::max_halvings`]). The intermediate shapes only lead
//! the search; the answer is the equilibrium at the end of the step.
//!
//! # Overlap in the starting shape
//!
//! An atlas draws neighbouring structures overlapping. [`CoupledTissue::settle`]
//! measures the deepest overlap of every body with every obstacle and with
//! every paired body, tolerates exactly that much at first, and reduces the
//! tolerance to zero over a stated number of equilibrium solves, as described
//! in [`super::contact`]. That push apart is a path of its own, and its end
//! depends on how the search goes (two ways of choosing Newton steps settled
//! the arm's bodies up to 35 mm apart). Where the bodies' shapes can be made
//! free of overlap before they are built, as the arm's are
//! (`crates/arm_builder`), no settling is needed: a start from that shape is
//! one balance with nothing to push apart, and
//! [`CoupledTissue::deepest_overlap`] says how much, if anything, is left.

use std::sync::{Mutex, MutexGuard, PoisonError};

use nalgebra::{DVector, Vector3, Vector6};

use super::attached::Attachment;
use super::contact::{
    contact_pressure, Augmented, BodyContact, BodyObstacle, ContactSettings, ContactSurface,
    ObstacleContact, RigidObstacle, Smooth,
};
use super::dynamics::Integrator;
use super::dynamics::{
    BodyMass, GroupMass, Inertia, MassError, NodeMotion, Prediction, TissueDynamics, Weight,
};
use super::economy;
use super::host_phases::{self, Phase};
use super::interface::{InterfaceTraction, SharedInterface, SharedInterfaces};
use super::lattice::{EmbeddedPoint, EmbeddedSurface, Lattice};
use super::mesh_contact::{CarriedMesh, HeldPlane, MeshContact, SampleSurface};
use super::near_balance::{self, SearchOrigin};
use super::newton::{minimise_each_reusing, minimise_with, Factorisation, PathOptions, Problem};
use super::semismooth::{ContactLabel, LiveMesh, LiveObstacle, Multipliers, Observer};
use super::solid::{Curvature, FibreHistory, NewtonOptions, NewtonReport, Solid, SolidError};
use super::sparse::Held;
use super::surface_contact::{CarriedSurface, SurfaceContact};
use super::system::{EnergyTerm, System};
use super::tie::{Tie, TiedPoint};
use super::viscosity::{
    advance_rates, DampingOptions, RateRule, StrainMotion, ViscousBody, ViscousStep, Voigt,
};
use crate::geometry::sdf::SignedDistanceGrid;
use crate::multibody::{Kinematics, Multibody, MultibodyError};

mod anchors;
mod depths;
pub use depths::PairDepth;
mod channels;
mod in_time;
mod layers;
pub use layers::LayerGuard;
mod ledger;
mod membranes;
mod pair_laws;
mod tendon_lines;
mod viscoelastic;
pub use channels::{ChannelForce, ChannelLaw, ChannelReading, WallChannel, WallFace};
pub use in_time::{ContactInTime, LaggedUpdate, LIMITED_SHARES};
pub use ledger::{EnergyStep, LEDGER_CSV_HEADER};
pub use pair_laws::{PairZone, ZonePoints};

/// The surface of a body that can touch bones and other bodies.
pub struct TouchSurface {
    /// The lattice the body's solid was built on.
    pub lattice: Lattice,
    /// The body's surface tied to that lattice.
    pub surface: EmbeddedSurface,
    /// Whether each point of `surface` takes part in contact. Points where
    /// the body is bound to a bone are usually left out
    /// ([`points_away_from_nodes`]).
    pub active: Vec<bool>,
    /// The surface's triangles, by the indices of their vertices in
    /// `surface`. When given, the centre of every triangle whose three
    /// vertices take part in contact does so too
    /// ([`ContactSurface::with_triangle_centres`]); leave empty for contact
    /// at the vertices alone.
    pub triangles: Vec<[u32; 3]>,
    /// Signed distance to the body's surface in its reference shape, in the
    /// lattice's coordinates, padded by at least one lattice spacing. Needed
    /// only by bodies named in a contact pair.
    pub distance: Option<SignedDistanceGrid>,
}

/// One deformable body and how it is bound to the skeleton.
pub struct TissueBody {
    pub solid: Solid,
    /// Nodes that move with links of the skeleton.
    pub attachments: Vec<Attachment>,
    /// The body's surface, when it takes part in contact.
    pub touch: Option<TouchSurface>,
    /// Node positions from which the first equilibrium is sought: usually
    /// the reference shape, placed where the skeleton's first pose puts it.
    pub start: Vec<Vector3<f64>>,
}

/// Part of the surface of one body held to the material of another.
pub struct BodyTie {
    /// The body whose surface points are tied.
    pub from: usize,
    /// The body they are tied into.
    pub into: usize,
    /// For each tied point: its place in `from`'s lattice, the place of the
    /// same reference position in `into`'s lattice, and the reference area
    /// of surface it stands for, in square metres.
    pub points: Vec<(EmbeddedPoint, EmbeddedPoint, f64)>,
}

/// A rigid obstacle carried by a link of the skeleton.
pub struct LinkObstacle {
    /// The link the obstacle moves with.
    pub link: usize,
    /// Signed distance to the obstacle's surface, in the link's coordinates.
    pub distance: SignedDistanceGrid,
}

/// How the bodies are solved and how hard contact pushes back.
#[derive(Clone, Copy, Debug)]
pub struct CouplingSettings {
    pub newton: NewtonOptions,
    /// Penalty between tissue and bone, in pascals per metre of penetration.
    pub obstacle_stiffness: f64,
    /// Penalty between two bodies, in pascals per metre of penetration.
    pub body_stiffness: f64,
    /// Stiffness of ties between bodies, in pascals per metre of separation.
    pub tie_stiffness: f64,
    /// How many times the motion of the bound nodes may be halved when a
    /// search fails; see the module description.
    pub max_halvings: usize,
}

impl CouplingSettings {
    /// Settings for bodies that touch nothing (no obstacles, pairs or
    /// ties): the penalties are zero, and [`CoupledTissue::new`] refuses
    /// them if anything is given for them to act on.
    pub fn without_contact(newton: NewtonOptions, max_halvings: usize) -> Self {
        Self {
            newton,
            obstacle_stiffness: 0.0,
            body_stiffness: 0.0,
            tie_stiffness: 0.0,
            max_halvings,
        }
    }
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum CoupledError {
    #[error("body {body}: an attachment refers to node {node}, but the solid has {count} nodes")]
    UnknownNode {
        body: usize,
        node: usize,
        count: usize,
    },
    #[error("body {body}: node {node} is attached more than once")]
    DuplicateAttachment { body: usize, node: usize },
    #[error("body {body}: {found} contact flags were given for {expected} surface points")]
    WrongFlagCount {
        body: usize,
        expected: usize,
        found: usize,
    },
    #[error("a contact pair names body {body}, but there are {count} bodies")]
    UnknownBody { body: usize, count: usize },
    #[error("body {body} is in a contact pair but has no surface with a distance grid")]
    NoContactSurface { body: usize },
    #[error("body {body} is tied to another but has no lattice (no surface was given)")]
    NoLattice { body: usize },
    #[error("a tie places a point in cube {cell} of body {body}, which has {count} cubes")]
    UnknownCube {
        body: usize,
        cell: usize,
        count: usize,
    },
    #[error("activations were given for {found} bodies; there are {expected}")]
    WrongBodyCount { expected: usize, found: usize },
    #[error("the time step must be finite and positive")]
    InvalidTimeStep,
    #[error(
        "{what} were given, but their stiffness is {stiffness}; it must be finite and positive"
    )]
    NoStiffness { what: &'static str, stiffness: f64 },
    #[error("at least one stage is needed to remove the starting overlap")]
    NoStages,
    #[error("body {body}: a viscosity must be finite and not negative")]
    InvalidViscosity { body: usize },
    #[error(
        "a membrane must be added before the first balance and before the bodies are given mass"
    )]
    MembraneTooLate,
    #[error(
        "the bodies {bodies:?} did not reach equilibrium: {iterations} iterations left {residual} N unbalanced, most at ({}, {}, {}) m", at[0], at[1], at[2]
    )]
    NotConverged {
        bodies: Vec<usize>,
        iterations: usize,
        residual: f64,
        /// Where the node with the most unbalanced force is, in the world.
        at: [f64; 3],
    },
    #[error("a pair's own interface law must be set before the first balance")]
    PairLawTooLate,
    #[error("bodies {a} and {b} are not kept apart, so their pair has no interface to give a law")]
    NoPair { a: usize, b: usize },
    #[error("a channel's wall lies on bodies {bodies:?}, which are not in one group")]
    ChannelAcrossGroups { bodies: Vec<usize> },
    #[error(transparent)]
    TendonLine(#[from] super::tendon_line::TendonLineError),
    #[error(transparent)]
    Solid(#[from] SolidError),
    #[error(transparent)]
    Skeleton(#[from] MultibodyError),
    #[error(transparent)]
    Mass(#[from] MassError),
}

/// What one body does to one link through its attachments.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttachmentLoad {
    pub link: usize,
    /// Total force the body applies to the link, in world coordinates.
    pub force: Vector3<f64>,
    /// Moment of those forces about the link's origin, in world coordinates.
    pub moment: Vector3<f64>,
    /// Number of the body's nodes bound to the link. The force and moment
    /// include the pull of the body's anchors on the link
    /// ([`CoupledTissue::add_anchor`]), which bind no node.
    pub nodes: usize,
}

/// What one body does to one obstacle it may touch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObstacleReaction {
    /// Index of the obstacle.
    pub obstacle: usize,
    /// Total force the body applies to the obstacle, in world coordinates.
    pub force: Vector3<f64>,
    /// Moment of those forces about the origin of the obstacle's link.
    pub moment: Vector3<f64>,
    /// Deepest penetration of a contact point beyond the tolerated overlap,
    /// in metres.
    pub deepest: f64,
    /// Number of contact points that penetrate.
    pub touching: usize,
}

/// What one body does to another body it is paired with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyReaction {
    /// The body pressed on.
    pub other: usize,
    /// Total force this body's surface points apply to the other body.
    pub force: Vector3<f64>,
    /// Deepest penetration beyond the tolerated overlap, measured in the
    /// other body's reference shape, in metres.
    pub deepest: f64,
    pub touching: usize,
}

/// What one body does to another body it is tied into.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TieReaction {
    /// The body tied into.
    pub into: usize,
    /// Total force this body applies to the other through the tie.
    pub force: Vector3<f64>,
    /// Largest separation of a tied point, in metres.
    pub largest_separation: f64,
}

/// One term's force on one node ([`CoupledTissue::term_node_forces`]).
#[derive(Clone, Debug, PartialEq)]
pub struct TermNodeForce {
    pub term: String,
    pub body: usize,
    /// The node, in the body's own numbering.
    pub node: usize,
    pub position: Vector3<f64>,
    pub force: Vector3<f64>,
    pub bound: bool,
}

/// One term's share of what turns a body about an axis
/// ([`CoupledTissue::term_moments`]).
#[derive(Clone, Debug, PartialEq)]
pub struct TermMoment {
    /// The term's name, as the tissue's system names it.
    pub term: String,
    /// Moment of its forces on the body's nodes about the axis, in N·m.
    pub moment: f64,
    /// Net force of its forces on the body's nodes, in newtons.
    pub force: Vector3<f64>,
}

/// One body's share of a [`TissueLoad`].
#[derive(Clone, Debug)]
pub struct BodyLoad {
    /// One entry per link the body is bound to, in order of link index.
    pub attachments: Vec<AttachmentLoad>,
    /// One entry per obstacle.
    pub obstacles: Vec<ObstacleReaction>,
    /// One entry per body it is paired with.
    pub bodies: Vec<BodyReaction>,
    /// One entry per body it is tied into.
    pub ties: Vec<TieReaction>,
    /// Lane T, stage F0: each tendon that runs on from this body as a line
    /// ([`CoupledTissue::add_tendon_line`]), in the order added.
    pub tendons: Vec<super::tendon_line::TendonState>,
    /// Tissue round 25: the total spatial force this body applies to each
    /// link, in link coordinates: through its attachments, its contact with
    /// the obstacles and the tendons that run on from it as lines. Summed
    /// over the bodies it is [`TissueLoad::link_forces`]; through
    /// [`Multibody::generalized_force`] it is the body's own share of
    /// [`TissueLoad::joint_forces`], about every coordinate.
    pub link_forces: Vec<Vector6<f64>>,
    /// The search that found the shape (shared by the bodies solved with it).
    pub solve: NewtonReport,
    /// How many times the motion of the bound nodes was halved.
    pub halvings: usize,
}

/// What the tissue does to the skeleton in one pose.
#[derive(Clone, Debug)]
pub struct TissueLoad {
    /// Joint forces the tissue applies to the skeleton, one per coordinate.
    pub joint_forces: DVector<f64>,
    /// Total spatial force the tissue applies to each link, in link
    /// coordinates (see [`Kinematics::force_on_link`]).
    pub link_forces: Vec<Vector6<f64>>,
    /// The part of the joint forces that comes from contact with obstacles.
    pub contact_joint_forces: DVector<f64>,
    /// In the order of the bodies.
    pub bodies: Vec<BodyLoad>,
    /// Sum of the energies minimised: the stored energy of the tissue and its
    /// contacts after [`CoupledTissue::hold`], the potential of the step
    /// after [`CoupledTissue::step`], in joules.
    pub energy: f64,
    /// Deepest penetration of any contact point into an obstacle beyond the
    /// tolerated overlap, in metres.
    pub deepest_in_obstacle: f64,
    /// Deepest penetration of any contact point into another body beyond the
    /// tolerated overlap, in metres. It also takes each shared interface's
    /// `largest_gap`, which for a sliding interface is `|g − g₀|` both ways
    /// (an opening as well as a press); the two lines below keep them apart.
    pub deepest_in_body: f64,
    /// Tissue round T30: the deepest press of one body into another, in
    /// metres: a contact's penetration, or a sliding or touching
    /// interface's press beyond its rest gap.
    pub deepest_press_in_body: f64,
    /// Tissue round T30: the largest displacement from rest of a shared
    /// interface's tie (bonded, sliding), both ways, in metres.
    pub widest_tie_displacement: f64,
}

/// The forces on every node of one body in its current shape, split by what
/// applies them; see [`CoupledTissue::node_forces`]. Each list has one entry
/// per node of the body, in world coordinates, in newtons.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeForces {
    /// Derivative of the body's stored energy with respect to each node's
    /// position, its fibres held still: minus the force the body's own
    /// material exerts on the node. Where the node is in balance this is the
    /// external force on it.
    pub solid: Vec<Vector3<f64>>,
    /// Force each obstacle's contact applies to each node, by obstacle.
    pub obstacles: Vec<Vec<Vector3<f64>>>,
    /// Force applied by contact with the other bodies (both ways: as the
    /// body pressing on others and as the body pressed on).
    pub bodies: Vec<Vector3<f64>>,
    /// Force applied by ties to other bodies.
    pub ties: Vec<Vector3<f64>>,
    /// Force applied by the body's anchors to bones
    /// ([`CoupledTissue::add_anchor`]); zero without one.
    pub anchors: Vec<Vector3<f64>>,
    /// The tissue's weight on each node ([`CoupledTissue::dynamics`]);
    /// zero while the tissue is weightless.
    pub weight: Vec<Vector3<f64>>,
    /// Whether each node is bound to a link; at a bound node the binding
    /// applies `solid − (the sum of the others)`. For a body with tied nodes
    /// ([`Solid::with_extension`]) that holds once each list has been carried
    /// to the nodes the tied ones follow ([`Solid::carry`]); the lists here
    /// are not carried, so that summed over one side of a cut they still give
    /// what the material carries across it.
    pub bound: Vec<bool>,
}

/// Volume measures of one body in its current shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolumeMeasure {
    /// Smallest and largest mean volume ratio over the elements.
    pub element_range: (f64, f64),
    /// Current volume of the whole body divided by its reference volume.
    pub total: f64,
}

/// The contact pressures on one body's surface vertices, in pascals
/// ([`CoupledTissue::contact_pressures`]).
#[derive(Clone, Debug, PartialEq)]
pub struct SurfacePressures {
    /// Against bone: the largest over the obstacles.
    pub bone: Vec<f64>,
    /// Against the other bodies this body is kept apart from.
    pub muscle: Vec<f64>,
}

/// The shape of every body of a [`CoupledTissue`] at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct TissueShape {
    /// For each group of bodies: its node positions, and the positions one
    /// step earlier with the length of that step.
    #[allow(clippy::type_complexity)]
    groups: Vec<(Vec<Vector3<f64>>, Option<(Vec<Vector3<f64>>, f64)>)>,
    /// The contact pressures of the augmented Lagrangian, which are part of
    /// the state: against the obstacles, and between paired bodies.
    multipliers: Vec<Vec<Vec<f64>>>,
    pair_multipliers: Vec<Vec<f64>>,
    pair_planes: Vec<Vec<HeldPlane>>,
    /// The nodes' velocities of each group, when its inertia is modelled.
    motions: Vec<Option<NodeMotion>>,
    /// The Prony branches' state of each body that has them (round P14).
    viscoelastic: Vec<Option<super::prony::BodyState>>,
}

/// Bodies solved together, and their shape.
struct Group {
    /// The mass of the group's bodies ([`CoupledTissue::set_densities`]);
    /// `None` while every one is massless.
    mass: Option<GroupMass>,
    /// The nodes' velocities and accelerations, when the last change was a
    /// step with inertia ([`TissueDynamics::inertia`]); `None` at rest.
    motion: Option<NodeMotion>,
    /// The inertia term of the step being taken; `None` between steps.
    prediction: Option<Prediction>,
    /// The shape the step being taken began with and its length, for the
    /// viscous term ([`CoupledTissue::set_viscosities`]); `None` between
    /// steps and while no body of the group is damped.
    viscous_start: Option<ViscousStep>,
    /// The Prony laws' step of each body of the group, while a step or
    /// balance is being taken and a body has them
    /// ([`CoupledTissue::set_viscoelastic`]; round P14); `None` otherwise.
    viscoelastic_step: Option<Vec<Option<super::prony::BodyStep>>>,
    /// Indices of the bodies, in the order of the group's node numbering.
    bodies: Vec<usize>,
    /// Index of each body's first node in the group's numbering.
    offsets: Vec<usize>,
    x: Vec<Vector3<f64>>,
    /// The shape one step earlier and the length of the step since, when the
    /// last change was a time step.
    earlier: Option<(Vec<Vector3<f64>>, f64)>,
    held: Vec<Held>,
    /// Contact points of each body, numbered for the group.
    surfaces: Vec<Option<ContactSurface>>,
    /// The surface of each body as other bodies press on it, when contact
    /// between bodies is against reconstructed surfaces
    /// ([`CoupledTissue::with_surface_pairs`]).
    carried: Vec<Option<Carried>>,
    /// The surface of each body as other bodies press on it, with the reach
    /// of the contact, when contact between bodies is against the deformed
    /// triangles themselves ([`CoupledTissue::with_mesh_pairs`]).
    meshes: Vec<Option<(CarriedMesh, f64)>>,
    /// The points of each body that press on others against their
    /// triangles: its vertices and the chord centres of its triangles
    /// ([`SampleSurface::with_chord_centres`]).
    samples: Vec<Option<SampleSurface>>,
    /// Ties between bodies of the group: the tied body, the body tied into,
    /// and the tie numbered for the group.
    ties: Vec<(usize, usize, Tie)>,
}

/// The first and second body of a permanent interface, and the rest gap
/// (metres) and area (square metres) of each of its points
/// ([`CoupledTissue::interface_rest_gaps`]).
pub type InterfaceRestGaps = (usize, usize, Vec<(f64, f64)>);

/// Several deformable bodies bound to one skeleton.
pub struct CoupledTissue {
    bodies: Vec<TissueBody>,
    obstacles: Vec<LinkObstacle>,
    /// Ordered pairs `(a, b)`: the surface points of `a` are kept out of `b`.
    directed_pairs: Vec<(usize, usize)>,
    groups: Vec<Group>,
    /// Group and position within it of each body.
    place: Vec<(usize, usize)>,
    /// Overlap tolerated between each body and each obstacle, in metres.
    obstacle_offsets: Vec<Vec<f64>>,
    /// Overlap tolerated for each directed pair, in metres.
    pair_offsets: Vec<f64>,
    /// Contact pressure carried by each contact point of each body against
    /// each obstacle, in pascals: the multipliers of the augmented
    /// Lagrangian ([`Augmentation`]); empty while there are none.
    multipliers: Vec<Vec<Vec<f64>>>,
    /// Contact pressure carried by each contact point of the first body of
    /// each directed pair against the second, in pascals, when paired bodies
    /// are kept apart against each other's triangles
    /// ([`Self::with_mesh_pairs`]); empty while there are none.
    pair_multipliers: Vec<Vec<f64>>,
    /// The plane each contact point of the first body of each directed pair
    /// is held against ([`Self::pair_planes`]); empty until first taken.
    pair_frozen: Vec<Vec<HeldPlane>>,
    /// Whether paired bodies kept apart against each other's triangles are
    /// held against planes taken at the start of each solve and taken again
    /// at each update of the pressures ([`MeshContact::frozen`]), instead of
    /// against the triangles themselves. Off unless set.
    pub pair_planes: bool,
    /// Called with a line of text after each search of the tissue and each
    /// update of the contact pressures, for a measurement that wants to see
    /// how a solve proceeds; nothing is reported when unset.
    pub trace: Option<fn(&str)>,
    /// Change of the stored energy each update of the multipliers made, in
    /// the shape where it was made, summed: see [`Self::augmentation_energy`].
    augmentation_energy: f64,
    pub settings: CouplingSettings,
    /// How the contact with obstacles is enforced beyond the penalty; off
    /// unless set.
    pub augmentation: Augmentation,
    /// The direct solver's symbolic analysis of each group, kept from one
    /// search to the next: it is used again only for a matrix with the same
    /// pattern and held coordinates (contact changes the pattern), so every
    /// result is what a fresh analysis gives.
    factorisations: Vec<Mutex<Factorisation>>,
    /// How the searches choose their steps, and when the updates of the
    /// contact pressures stop: ways that change the path to a balance,
    /// prototyped in round P2 and off by default ([`TissuePath`]).
    pub path: TissuePath,
    /// Whether the tissue has weight and inertia ([`super::dynamics`]); off
    /// unless set, and then the tissue is massless as described above. Both
    /// need the bodies' masses ([`Self::set_densities`]).
    pub dynamics: TissueDynamics,
    /// The mass of each body, once given.
    masses: Vec<Option<BodyMass>>,
    /// The Kelvin–Voigt viscosity of each brick of each body, once given
    /// ([`Self::set_viscosities`]; round P9): off unless set.
    viscosities: Vec<Option<Vec<f64>>>,
    /// How the viscous term is stepped ([`DampingOptions`]); the law as
    /// first built unless set.
    pub damping: DampingOptions,
    /// The Prony laws of each body and their branches' state, once given
    /// ([`Self::set_viscoelastic`]; round P14): off unless set.
    viscoelastic: Vec<Option<viscoelastic::BodyViscoelastic>>,
    /// The thin sheets each body carries, once given ([`Self::add_sheet`];
    /// tissue round 11): none unless given.
    sheets: Vec<Vec<super::embedded_sheet::EmbeddedSheet>>,
    /// The energy ledger ([`EnergyStep`]): when `Some`, every balance and
    /// step that succeeds appends its line. A diagnostic: it changes no
    /// result. Off (`None`) unless set.
    pub ledger: Option<Vec<EnergyStep>>,
    /// What the ledger keeps of the end of the last balance: the skeleton's
    /// pose and the forces of each term ([`ledger::Start`]).
    ledger_start: Option<ledger::Start>,
    /// The permanent interface of each directed pair, when
    /// [`TissuePath::interfaces`] is set: made at the start of the first
    /// balance (`None` for the second direction of a pair, which the
    /// interface of the first covers); empty until then.
    shared: Vec<Option<SharedInterface>>,
    /// Tissue round 18: the interfaces of membranes carried on nodes of
    /// their own ([`Self::add_membrane`], [`super::membrane_body`]) with
    /// the bodies they lie on ([`Self::add_slide`]); none unless given.
    slides: Vec<super::membrane_body::Slide>,
    /// Lane T, stage F0: tendons that run on from bodies as lines
    /// ([`Self::add_tendon_line`]), each with the share of each of its
    /// body's nodes in its end's place; none unless given.
    tendon_lines: Vec<(super::tendon_line::TendonLine, Vec<(usize, f64)>)>,
    /// Tissue round T30: parts of bodies' surfaces held to links over their
    /// area ([`Self::add_anchor`]), each with the corners of the cube that
    /// holds each of its points, in its body's numbering; none unless given.
    anchors: Vec<(super::anchor::BoneAnchor, Vec<[usize; 8]>)>,
    /// Lane T, stage F0: the pairs given an interface law of their own
    /// ([`Self::set_pair_law`]), by directed pair, with their zones; none
    /// unless given.
    pair_laws: Vec<(usize, Vec<PairZone>)>,
    /// The interfaces made from [`Self::pair_laws`] at the first balance:
    /// the directed pair and the interface of each zone.
    zoned: Vec<(usize, SharedInterface)>,
    /// Whether each directed pair is held by its own interface law (both
    /// directions of a pair given one) instead of contact; empty unless a
    /// law was given.
    covered: Vec<bool>,
    /// The pose and activations the last balance ended with, kept while
    /// [`TissuePath::contact_in_time`] or [`TissuePath::consistent_start`]
    /// needs them for the next step's start ([`in_time`]).
    last_balance: Option<in_time::LastBalance>,
    /// The contact updates made between steps ([`Self::lagged_updates`]).
    lagged_updates: Vec<LaggedUpdate>,
    /// The tissue's kinetic energy at the start of the step being taken,
    /// for [`ContactInTime::LaggedRelaxed`]; zero otherwise.
    step_kinetic: f64,
    /// Neurovascular round 2: channels whose contents press on their walls
    /// ([`Self::set_channels`]); none unless given.
    channels: Vec<WallChannel>,
    /// Soft-tissue rounds ST2/ST3: the parts each layer body carries, by
    /// body index ([`Self::add_layer_body`]); none unless given.
    layers: Vec<(usize, Vec<super::layer::LayerPart>)>,
}

/// Ways of reaching the tissue's balance that change its path, not the
/// equations solved: prototypes of round P2
/// (`docs/plans/accurate-arm-baseline/reports/p1-solver-performance.md`,
/// section P2), all off by default. Adopting one waits for the reference
/// state of issue I46.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TissuePath {
    /// How each search chooses its steps.
    pub newton: PathOptions,
    /// When set, the updates of the contact pressures ([`Augmentation`])
    /// also stop once an update would change them by less than this
    /// fraction (the root of the summed squares of the changes over that of
    /// the new pressures), as FEBio's augmented Lagrangian does
    /// (`febio-sliding-elastic`), so that the balance is not sought again
    /// for a change that small.
    pub pressure_change: Option<f64>,
    /// Round P10. Pairs of bodies kept apart against each other's
    /// triangles ([`CoupledTissue::with_mesh_pairs`]) are held instead by
    /// one permanent interface each ([`super::interface`]), paired in the
    /// shape of the first balance; `None` keeps the contact.
    pub interfaces: Option<SharedInterfaces>,
    /// Round P15. Whether the contact state is updated within each solve or
    /// once between time steps ([`ContactInTime`], [`in_time`]).
    pub contact_in_time: ContactInTime,
    /// Round P15. A time step from rest begins with the acceleration that
    /// balances the forces at its start instead of none ([`in_time`]).
    pub consistent_start: bool,
}

/// Updates of the contact pressures in one solve that may fail to lower
/// the deepest penetration below the least found so far before the
/// updates stop (a construction: two, so that one update that makes it
/// worse may be followed by one that makes it better).
const STALLED_UPDATES: usize = 2;

/// The augmented Lagrangian treatment of contact with obstacles, and
/// between paired bodies kept apart against each other's triangles
/// ([`CoupledTissue::with_mesh_pairs`]; `nike3d-manual-1995`, p. 2-8) (Simo and
/// Laursen 1992, `simo-laursen-1992`; the method of multipliers of
/// Nocedal and Wright 2006, chapter 17, `nocedal-wright-2006`; neither was
/// re-read for this code, which is held by its own tests in
/// `tests/tissue_contact.rs`). Each contact point carries a pressure `λ`; with
/// `λ` fixed the contact is a penalty that pushes with `max(0, λ + k d)`
/// for a penetration `d`, and after a balance is found every `λ` is set to
/// the pressure it pushed with. The penetration that a pressure needs then
/// falls with each update instead of being `p / k`, so the penalty can stay
/// soft enough for the search while the points come as close to the bone
/// as asked. The pressures are kept from one solve to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Augmentation {
    /// After a balance is found, the pressures are updated and the balance
    /// sought again while any contact point penetrates an obstacle by more
    /// than this, in metres.
    pub tolerance: f64,
    /// Most updates in one solve; zero turns the method off and contact is
    /// the plain penalty.
    pub max_updates: usize,
}

impl Augmentation {
    /// The plain penalty: no multipliers.
    pub fn off() -> Self {
        Self {
            tolerance: f64::INFINITY,
            max_updates: 0,
        }
    }
}

/// The contact flags that leave out every surface point lying in a cube
/// within `layers` cubes of one of `nodes` (0: only the cubes that have one
/// of the nodes as a corner; 1: those and the cubes sharing a corner with
/// them; and so on). Give the nodes where the body is bound: where a muscle
/// is bound to a bone it is meant to lie on the bone, and an atlas may draw
/// it inside; contact there would fight the binding.
pub fn points_away_from_nodes(
    lattice: &Lattice,
    surface: &EmbeddedSurface,
    nodes: impl IntoIterator<Item = usize>,
    layers: usize,
) -> Vec<bool> {
    let mut marked_node = vec![false; lattice.nodes().len()];
    for node in nodes {
        if let Some(flag) = marked_node.get_mut(node) {
            *flag = true;
        }
    }
    let mut marked_cell = vec![false; lattice.cells().len()];
    for layer in 0..=layers {
        for (cell, flag) in lattice.cells().iter().zip(marked_cell.iter_mut()) {
            if cell.nodes.iter().any(|&node| marked_node[node]) {
                *flag = true;
            }
        }
        if layer < layers {
            for (cell, &flag) in lattice.cells().iter().zip(&marked_cell) {
                if flag {
                    for &node in &cell.nodes {
                        marked_node[node] = true;
                    }
                }
            }
        }
    }
    surface
        .points
        .iter()
        .map(|point| !marked_cell[point.cell])
        .collect()
}

/// The largest distance of a bound node from where it starts to its target,
/// over the groups (round P19's record, [`near_balance::set_bound_move`]).
fn largest_move(starts: &[Vec<Vector3<f64>>], targets: &[Vec<(usize, Vector3<f64>)>]) -> f64 {
    starts
        .iter()
        .zip(targets)
        .flat_map(|(start, targets)| {
            targets
                .iter()
                .filter_map(|(node, target)| start.get(*node).map(|p| (p - target).norm()))
        })
        .fold(0.0, f64::max)
}

/// A group's kept analysis. A search that panicked while holding it left
/// it as it was or half replaced; either way it is used again only for a
/// matrix it was made for, so the poisoning is ignored.
fn lock(kept: &Mutex<Factorisation>) -> MutexGuard<'_, Factorisation> {
    kept.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Lane GPU8: whether a pressure update or new held planes measure the
/// energy they change on the contact terms alone, the only terms they
/// change, rather than on the whole system. The difference is the same but
/// for rounding (the whole system's energy, about 10 J on the curl, cancels
/// to about 10⁻¹⁵ J in the subtraction; the contact terms' own is more
/// exact). On the CUDA back end it is the default: the whole system's
/// energy there needs a new device system for each evaluation, about
/// 86 ms each. `KENOMA_UPDATE_ENERGY=whole` keeps the whole system's; the
/// CPU back end always does, so that its path and ledger stay those
/// recorded.
#[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
pub(crate) const UPDATE_ENERGY_VARIABLE: &str = "KENOMA_UPDATE_ENERGY";

/// `work` done on each of `items` apart from the others (on several threads
/// with the `parallel` feature), the results in the items' order (lane
/// GPU8: the contact pairs' surfaces read in the pressure updates and for
/// new held planes).
fn each_apart<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync + Send) -> Vec<R> {
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        items.par_iter().map(work).collect()
    }
    #[cfg(not(feature = "parallel"))]
    {
        items.iter().map(work).collect()
    }
}

fn update_energy_of_contact_alone() -> bool {
    #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
    {
        static ALONE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        super::backend::selected() == super::backend::SolverBackend::Cuda
            && *ALONE.get_or_init(|| {
                std::env::var(UPDATE_ENERGY_VARIABLE).map_or(true, |value| {
                    !matches!(value.trim().to_ascii_lowercase().as_str(), "whole" | "full")
                })
            })
    }
    #[cfg(not(all(feature = "cuda", not(target_arch = "wasm32"))))]
    {
        false
    }
}

/// The contact terms of one group, built for one pose.
struct GroupTerms<'a> {
    obstacle: Vec<(usize, usize, Augmented<'a, Smooth<ObstacleContact<'a>>>)>,
    body: Vec<(usize, usize, PairTerm<'a>)>,
    /// The tissue's weight, when it has one.
    weight: Option<Weight<'a>>,
    /// The inertia of the step being taken, when there is one.
    inertia: Option<Inertia<'a>>,
    /// The viscous damping of the step being taken, when there is one.
    viscous: Option<Voigt<'a>>,
    /// The Prony laws of the step or balance being taken, when a body has
    /// them.
    viscoelastic: Option<super::prony::Viscoelastic<'a>>,
    /// The sheets the group's bodies carry ([`CoupledTissue::set_sheet`]).
    sheets: Vec<super::embedded_sheet::SheetTerm<'a>>,
    /// The interfaces of the group's membranes with the bodies they lie on
    /// ([`CoupledTissue::add_slide`]); empty unless given.
    slides: Vec<&'a SharedInterface>,
    /// The tendons that run on from the group's bodies as lines
    /// ([`CoupledTissue::add_tendon_line`]), in the pose of the terms, each
    /// with its index among the tendon lines; empty unless given.
    tendons: Vec<(usize, super::tendon_line::TendonTerm)>,
    /// The anchors of the group's bodies ([`CoupledTissue::add_anchor`]),
    /// in the pose of the terms, each with its body and link; empty unless
    /// given.
    anchors: Vec<(usize, usize, super::anchor::AnchorTerm)>,
    /// The channels whose walls lie on the group's bodies
    /// ([`CoupledTissue::set_channels`]; neurovascular round 2); empty unless
    /// given.
    channels: Vec<channels::ChannelTerm<'a>>,
    /// The parts of the group's layer bodies ([`CoupledTissue::add_layer_body`]);
    /// empty unless given.
    layers: Vec<super::layer::LayerTerm<'a>>,
}

/// The contact of one body's points with another body: cube by cube
/// ([`BodyContact`]) or against the other's reconstructed surface
/// ([`SurfaceContact`]), as [`CoupledTissue::pair_surface`] chooses.
enum PairTerm<'a> {
    Cubes(Smooth<BodyContact<'a>>),
    Surface(SurfaceContact<'a>),
    Mesh(MeshContact<'a>),
    Shared(&'a SharedInterface),
}

impl PairTerm<'_> {
    fn load(&self, x: &[Vector3<f64>]) -> Result<super::contact::BodyLoad, SolidError> {
        match self {
            Self::Cubes(term) => term.load(x),
            Self::Surface(term) => term.load(x).map(|found| super::contact::BodyLoad {
                force: found.force,
                deepest: found.deepest,
                touching: found.touching,
            }),
            Self::Mesh(term) => term.load(x).map(|found| super::contact::BodyLoad {
                force: found.force,
                deepest: found.deepest,
                touching: found.touching,
            }),
            Self::Shared(term) => term.load(x).map(|found| super::contact::BodyLoad {
                force: found.force,
                deepest: found.largest_gap,
                touching: term.points.len() - found.unpaired,
            }),
        }
    }

    fn deepest_penetration(&self, x: &[Vector3<f64>]) -> Result<f64, SolidError> {
        match self {
            Self::Cubes(term) => term.deepest_penetration(x),
            Self::Surface(term) => term.deepest_penetration(x),
            Self::Mesh(term) => term.deepest_penetration(x),
            Self::Shared(term) => term.load(x).map(|found| found.largest_gap),
        }
    }

    /// Tissue round T30: the term's press (a contact's penetration, or an
    /// interface's press beyond its rest gap) and its tie's displacement
    /// from rest (both ways; zero for a contact), in metres.
    fn press_and_tie(&self, x: &[Vector3<f64>]) -> Result<(f64, f64), SolidError> {
        match self {
            Self::Shared(term) => term
                .load(x)
                .map(|found| (found.largest_press, found.tie_displacement(term.settings.law))),
            _ => self.load(x).map(|found| (found.deepest, 0.0)),
        }
    }
}

impl super::system::EnergyTerm for PairTerm<'_> {
    fn device_contact(&self) -> Option<super::system::DeviceContact<'_>> {
        match self {
            Self::Mesh(term) => term.device_contact(),
            Self::Shared(term) => term.device_contact(),
            _ => None,
        }
    }

    fn kind(&self) -> &'static str {
        match self {
            Self::Cubes(term) => term.kind(),
            Self::Surface(term) => term.kind(),
            Self::Mesh(term) => term.kind(),
            Self::Shared(term) => term.kind(),
        }
    }

    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        stiffness: Option<&mut super::sparse::BlockMatrix>,
        curvature: Curvature,
    ) -> Result<f64, SolidError> {
        match self {
            Self::Cubes(term) => term.accumulate(x, gradient, stiffness, curvature),
            Self::Surface(term) => term.accumulate(x, gradient, stiffness, curvature),
            Self::Mesh(term) => term.accumulate(x, gradient, stiffness, curvature),
            Self::Shared(term) => term.accumulate(x, gradient, stiffness, curvature),
        }
    }
}

/// The contact pressures of one group's terms while a search may change
/// them ([`PathOptions::semismooth`]), in the order of [`GroupTerms`]: one
/// list for each obstacle term, and one for each pair kept apart against
/// the other body's triangles, with the pair's index.
struct LiveStores {
    obstacle: Vec<Multipliers>,
    body: Vec<Option<(usize, Multipliers)>>,
}

impl LiveStores {
    /// The pressures `terms` carry now; `pairs` are the directed pairs.
    fn new(terms: &GroupTerms<'_>, pairs: &[(usize, usize)]) -> Self {
        let mut stores = Self {
            obstacle: Vec::new(),
            body: Vec::new(),
        };
        for (_, _, term) in &terms.obstacle {
            let count = term.contact.0.surface.points.len();
            stores
                .obstacle
                .push(Multipliers::new(term.multipliers, count));
        }
        for (a, b, term) in &terms.body {
            let pair = pairs.iter().position(|pair| pair == &(*a, *b));
            stores.body.push(match (term, pair) {
                (PairTerm::Mesh(term), Some(pair)) => {
                    let count = term
                        .frozen
                        .map_or(term.surface.points.len(), |planes| planes.len());
                    Some((pair, Multipliers::new(term.multipliers, count)))
                }
                _ => None,
            });
        }
        stores
    }

    /// Puts back the pressures `terms` carry.
    fn reset(&self, terms: &GroupTerms<'_>) {
        for ((_, _, term), store) in terms.obstacle.iter().zip(&self.obstacle) {
            for index in 0..store.len() {
                store.set(index, term.multipliers.get(index).copied().unwrap_or(0.0));
            }
        }
        for ((_, _, term), store) in terms.body.iter().zip(&self.body) {
            if let (PairTerm::Mesh(term), Some((_, store))) = (term, store) {
                for index in 0..store.len() {
                    store.set(index, term.multipliers.get(index).copied().unwrap_or(0.0));
                }
            }
        }
    }

    /// The contact terms of `terms` that read these pressures.
    fn terms<'a>(&'a self, terms: &GroupTerms<'a>) -> LiveTerms<'a> {
        LiveTerms {
            obstacle: terms
                .obstacle
                .iter()
                .zip(&self.obstacle)
                .map(|((body, obstacle, term), multipliers)| LiveObstacle {
                    contact: term.contact.clone(),
                    multipliers,
                    observer: Observer::new(ContactLabel {
                        body: *body,
                        other: *obstacle,
                        bone: true,
                    }),
                })
                .collect(),
            body: terms
                .body
                .iter()
                .zip(&self.body)
                .map(|((a, b, term), store)| match (term, store) {
                    (PairTerm::Mesh(term), Some((_, multipliers))) => Some(LiveMesh {
                        contact: *term,
                        multipliers,
                        observer: Observer::new(ContactLabel {
                            body: *a,
                            other: *b,
                            bone: false,
                        }),
                    }),
                    _ => None,
                })
                .collect(),
        }
    }
}

/// The contact terms of a group that read [`LiveStores`].
struct LiveTerms<'a> {
    obstacle: Vec<LiveObstacle<'a>>,
    body: Vec<Option<LiveMesh<'a>>>,
}

/// The pressures a semismooth search ended with: of body `.0` against
/// obstacle `.1`, or (`Pair`) of a directed pair's held planes or points.
enum SolvedPressures {
    Obstacle(usize, usize, Vec<f64>),
    Pair(usize, Vec<f64>),
}

/// What [`CoupledTissue::solve_groups`] finds: each group's shape, its
/// search's report and halvings, and the pressures its searches solved for
/// (none unless [`PathOptions::semismooth`]).
type Solved = (
    Vec<Vec<Vector3<f64>>>,
    Vec<(NewtonReport, usize)>,
    Vec<SolvedPressures>,
);

/// The surface of one body of a group as the group's nodes carry it, for
/// [`SurfaceContact`]: its vertices, the triangles whose three vertices take
/// part in contact, their reference areas, and the radius of the weights.
struct Carried {
    vertices: Vec<super::contact::ContactPoint>,
    triangles: Vec<[u32; 3]>,
    areas: Vec<f64>,
    radius: f64,
}

impl CoupledTissue {
    /// Binds `bodies` to a skeleton that carries `obstacles`. Each pair in
    /// `pairs` names two bodies that are kept out of each other, and each of
    /// `ties` holds part of one body to another; bodies joined by pairs or
    /// ties, directly or through other bodies, are solved together.
    pub fn new(
        bodies: Vec<TissueBody>,
        obstacles: Vec<LinkObstacle>,
        pairs: &[(usize, usize)],
        ties: &[BodyTie],
        settings: CouplingSettings,
    ) -> Result<Self, CoupledError> {
        let count = bodies.len();
        // A penalty of zero would let through what it is meant to keep out.
        for (given, what, stiffness) in [
            (
                !obstacles.is_empty(),
                "obstacles",
                settings.obstacle_stiffness,
            ),
            (!pairs.is_empty(), "contact pairs", settings.body_stiffness),
            (!ties.is_empty(), "ties", settings.tie_stiffness),
        ] {
            if given && !(stiffness.is_finite() && stiffness > 0.0) {
                return Err(CoupledError::NoStiffness { what, stiffness });
            }
        }
        for (index, body) in bodies.iter().enumerate() {
            let nodes = body.solid.node_count();
            if body.start.len() != nodes {
                return Err(SolidError::WrongLength {
                    expected: nodes,
                    found: body.start.len(),
                }
                .into());
            }
            let mut seen = vec![false; nodes];
            for attachment in &body.attachments {
                let flag = seen
                    .get_mut(attachment.node)
                    .ok_or(CoupledError::UnknownNode {
                        body: index,
                        node: attachment.node,
                        count: nodes,
                    })?;
                if *flag {
                    return Err(CoupledError::DuplicateAttachment {
                        body: index,
                        node: attachment.node,
                    });
                }
                *flag = true;
            }
            if let Some(touch) = &body.touch {
                if touch.active.len() != touch.surface.points.len() {
                    return Err(CoupledError::WrongFlagCount {
                        body: index,
                        expected: touch.surface.points.len(),
                        found: touch.active.len(),
                    });
                }
            }
        }
        // Bodies joined by pairs form groups (union–find).
        let mut root: Vec<usize> = (0..count).collect();
        fn find(root: &mut [usize], mut index: usize) -> usize {
            while root[index] != index {
                root[index] = root[root[index]];
                index = root[index];
            }
            index
        }
        let mut directed_pairs = Vec::with_capacity(2 * pairs.len());
        for &(a, b) in pairs {
            for body in [a, b] {
                if body >= count {
                    return Err(CoupledError::UnknownBody { body, count });
                }
                let has_distance = bodies[body]
                    .touch
                    .as_ref()
                    .is_some_and(|touch| touch.distance.is_some());
                if !has_distance {
                    return Err(CoupledError::NoContactSurface { body });
                }
            }
            if a == b {
                continue;
            }
            let (ra, rb) = (find(&mut root, a), find(&mut root, b));
            root[ra.max(rb)] = ra.min(rb);
            for pair in [(a, b), (b, a)] {
                if !directed_pairs.contains(&pair) {
                    directed_pairs.push(pair);
                }
            }
        }
        for tie in ties {
            for body in [tie.from, tie.into] {
                if body >= count {
                    return Err(CoupledError::UnknownBody { body, count });
                }
                if bodies[body].touch.is_none() {
                    return Err(CoupledError::NoLattice { body });
                }
            }
            let (ra, rb) = (find(&mut root, tie.from), find(&mut root, tie.into));
            root[ra.max(rb)] = ra.min(rb);
        }
        let mut groups: Vec<Group> = Vec::new();
        let mut group_of_root = vec![usize::MAX; count];
        let mut place = Vec::with_capacity(count);
        for (index, body) in bodies.iter().enumerate() {
            let leader = find(&mut root, index);
            if group_of_root[leader] == usize::MAX {
                group_of_root[leader] = groups.len();
                groups.push(Group {
                    mass: None,
                    motion: None,
                    prediction: None,
                    viscous_start: None,
                    viscoelastic_step: None,
                    bodies: Vec::new(),
                    offsets: Vec::new(),
                    x: Vec::new(),
                    earlier: None,
                    held: Vec::new(),
                    surfaces: Vec::new(),
                    carried: Vec::new(),
                    meshes: Vec::new(),
                    samples: Vec::new(),
                    ties: Vec::new(),
                });
            }
            let group = &mut groups[group_of_root[leader]];
            let offset = group.x.len();
            place.push((group_of_root[leader], group.bodies.len()));
            group.bodies.push(index);
            group.offsets.push(offset);
            group.x.extend_from_slice(&body.start);
            let mut held = vec![[false; 3]; body.start.len()];
            for attachment in &body.attachments {
                held[attachment.node] = [true; 3];
            }
            group.held.extend(held);
            group.carried.push(None);
            group.meshes.push(None);
            group.samples.push(None);
            group.surfaces.push(body.touch.as_ref().map(|touch| {
                let (mut surface, owners) = ContactSurface::with_triangle_centres(
                    &touch.lattice,
                    &touch.surface,
                    &touch.triangles,
                    offset,
                );
                // A vertex takes part as its flag says; a triangle's centre
                // when all three of its vertices do.
                let active = |vertex: u32| touch.active.get(vertex as usize).copied() == Some(true);
                let mut keep = touch.active.iter().copied().chain(
                    owners
                        .iter()
                        .map(|corners| corners.iter().all(|&corner| active(corner))),
                );
                surface.points.retain(|_| keep.next().unwrap_or(false));
                surface
            }));
        }
        for tie in ties {
            let (Some(first), Some(second)) = (&bodies[tie.from].touch, &bodies[tie.into].touch)
            else {
                continue;
            };
            let (group, from_slot) = place[tie.from];
            let (_, into_slot) = place[tie.into];
            let group = &mut groups[group];
            let mut points = Vec::with_capacity(tie.points.len());
            for (in_first, in_second, area) in &tie.points {
                for (body, lattice, point) in [
                    (tie.from, &first.lattice, in_first),
                    (tie.into, &second.lattice, in_second),
                ] {
                    if point.cell >= lattice.cells().len() {
                        return Err(CoupledError::UnknownCube {
                            body,
                            cell: point.cell,
                            count: lattice.cells().len(),
                        });
                    }
                }
                points.push(TiedPoint::new(
                    (&first.lattice, group.offsets[from_slot], in_first),
                    (&second.lattice, group.offsets[into_slot], in_second),
                    *area,
                ));
            }
            group.ties.push((
                tie.from,
                tie.into,
                Tie {
                    points,
                    stiffness: settings.tie_stiffness,
                },
            ));
        }
        Ok(Self {
            obstacle_offsets: vec![vec![0.0; obstacles.len()]; count],
            pair_offsets: vec![0.0; directed_pairs.len()],
            multipliers: vec![vec![Vec::new(); obstacles.len()]; count],
            pair_multipliers: vec![Vec::new(); directed_pairs.len()],
            pair_frozen: vec![Vec::new(); directed_pairs.len()],
            pair_planes: false,
            trace: None,
            augmentation_energy: 0.0,
            augmentation: Augmentation::off(),
            bodies,
            obstacles,
            directed_pairs,
            factorisations: groups
                .iter()
                .map(|_| Mutex::new(Factorisation::default()))
                .collect(),
            groups,
            place,
            settings,
            path: TissuePath::default(),
            dynamics: TissueDynamics::default(),
            masses: (0..count).map(|_| None).collect(),
            viscosities: (0..count).map(|_| None).collect(),
            damping: DampingOptions::default(),
            viscoelastic: (0..count).map(|_| None).collect(),
            sheets: (0..count).map(|_| Vec::new()).collect(),
            ledger: None,
            ledger_start: None,
            shared: Vec::new(),
            slides: Vec::new(),
            tendon_lines: Vec::new(),
            anchors: Vec::new(),
            pair_laws: Vec::new(),
            zoned: Vec::new(),
            covered: Vec::new(),
            last_balance: None,
            lagged_updates: Vec::new(),
            step_kinetic: 0.0,
            channels: Vec::new(),
            layers: Vec::new(),
        })
    }

    pub fn body_count(&self) -> usize {
        self.bodies.len()
    }

    /// Gives body `body` its mass: brick `e` of its solid has density
    /// `densities[e]`, in kg/m³ ([`BodyMass::new`]). The mass is used only
    /// when [`Self::dynamics`] asks for weight or inertia.
    pub fn set_densities(&mut self, body: usize, densities: &[f64]) -> Result<(), CoupledError> {
        let count = self.bodies.len();
        let solid = &self
            .bodies
            .get(body)
            .ok_or(CoupledError::UnknownBody { body, count })?
            .solid;
        self.masses[body] = Some(BodyMass::new(solid, densities)?);
        let (index, _) = self.place[body];
        let group = &mut self.groups[index];
        let parts: Vec<(Option<&BodyMass>, usize)> = group
            .bodies
            .iter()
            .zip(&group.offsets)
            .map(|(&member, &offset)| (self.masses[member].as_ref(), offset))
            .collect();
        group.mass = Some(GroupMass::new(&parts, group.x.len()));
        Ok(())
    }

    /// Gives body `body` a thin sheet embedded in its cubes
    /// ([`super::embedded_sheet`]), numbered in the body's own nodes, beside
    /// any it has. Its energy joins every balance and step of the body's
    /// group. None until given.
    pub fn add_sheet(
        &mut self,
        body: usize,
        sheet: super::embedded_sheet::EmbeddedSheet,
    ) -> Result<(), CoupledError> {
        let count = self.bodies.len();
        let nodes = self
            .bodies
            .get(body)
            .ok_or(CoupledError::UnknownBody { body, count })?
            .solid
            .node_count();
        if let Some(&node) = sheet
            .triangles
            .iter()
            .flat_map(|t| t.nodes.iter().flatten())
            .find(|&&node| node >= nodes)
        {
            return Err(SolidError::WrongLength {
                expected: node + 1,
                found: nodes,
            }
            .into());
        }
        self.sheets[body].push(sheet);
        Ok(())
    }

    /// The sheets body `body` carries ([`Self::add_sheet`]).
    pub fn sheets(&self, body: usize) -> &[super::embedded_sheet::EmbeddedSheet] {
        self.sheets.get(body).map_or(&[], Vec::as_slice)
    }

    /// Gives body `body` a Kelvin–Voigt damping of its shape changes
    /// ([`super::viscosity`]): brick `e` of its solid has shear viscosity
    /// `viscosities[e]`, in Pa·s (zero: undamped). The damping acts in time
    /// steps ([`Self::step`]) only; a balance without a step has no rate.
    /// Off until given; `None` takes it off again.
    pub fn set_viscosities(
        &mut self,
        body: usize,
        viscosities: Option<&[f64]>,
    ) -> Result<(), CoupledError> {
        let count = self.bodies.len();
        let solid = &self
            .bodies
            .get(body)
            .ok_or(CoupledError::UnknownBody { body, count })?
            .solid;
        if let Some(list) = viscosities {
            if list.len() != solid.elements().len() {
                return Err(SolidError::WrongLength {
                    expected: solid.elements().len(),
                    found: list.len(),
                }
                .into());
            }
            if list
                .iter()
                .any(|value| !(value.is_finite() && *value >= 0.0))
            {
                return Err(CoupledError::InvalidViscosity { body });
            }
        }
        self.viscosities[body] = viscosities.map(<[f64]>::to_vec);
        Ok(())
    }

    /// The mass of body `index`, once given ([`Self::set_densities`]).
    pub fn body_mass(&self, index: usize) -> Option<&BodyMass> {
        self.masses.get(index)?.as_ref()
    }

    /// Kinetic energy of the tissue's nodes, in joules: zero at rest and
    /// whenever its inertia is not modelled.
    pub fn kinetic_energy(&self) -> f64 {
        let Some(inertia) = self.dynamics.inertia else {
            return 0.0;
        };
        self.groups
            .iter()
            .filter_map(|group| {
                let (mass, motion) = (group.mass.as_ref()?, group.motion.as_ref()?);
                Some(mass.kinetic_energy(inertia.mass, &motion.velocities))
            })
            .sum()
    }

    /// Momentum of the tissue's nodes, in kg·m/s: zero at rest and whenever
    /// its inertia is not modelled.
    pub fn momentum(&self) -> Vector3<f64> {
        self.groups
            .iter()
            .filter_map(|group| {
                let (mass, motion) = (group.mass.as_ref()?, group.motion.as_ref()?);
                Some(mass.momentum(&motion.velocities))
            })
            .sum()
    }

    /// Sets the tissue at rest: every node's velocity and acceleration zero.
    pub fn stop(&mut self) {
        for group in &mut self.groups {
            group.motion = None;
        }
    }

    pub fn body(&self, index: usize) -> Option<&TissueBody> {
        self.bodies.get(index)
    }

    pub fn obstacles(&self) -> &[LinkObstacle] {
        &self.obstacles
    }

    /// Number of groups of bodies solved together.
    pub fn group_count(&self) -> usize {
        self.groups.len()
    }

    /// Current node positions of body `index` (world frame); empty for a
    /// body that does not exist.
    pub fn positions(&self, index: usize) -> &[Vector3<f64>] {
        let Some(&(group, slot)) = self.place.get(index) else {
            return &[];
        };
        let group = &self.groups[group];
        let from = group.offsets[slot];
        &group.x[from..from + self.bodies[index].solid.node_count()]
    }

    /// Where the points of body `index`'s embedded surface are now; empty
    /// for a body without a surface.
    pub fn surface_positions(&self, index: usize) -> Vec<Vector3<f64>> {
        let x = self.positions(index);
        self.bodies
            .get(index)
            .and_then(|body| body.touch.as_ref())
            .map(|touch| {
                touch
                    .surface
                    .points
                    .iter()
                    .map(|point| touch.lattice.position(point, x))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Where body `index`'s nodes were when the last time step began, and
    /// the length of that step, in seconds; `None` when the last change was
    /// not a time step (or for a body that does not exist). With
    /// [`Solid::fibre_history`] it gives the fibres' state the solver
    /// evaluated the current shape over.
    pub fn earlier_positions(&self, index: usize) -> Option<(&[Vector3<f64>], f64)> {
        let &(group, slot) = self.place.get(index)?;
        let group = &self.groups[group];
        let (earlier, step) = group.earlier.as_ref()?;
        let from = group.offsets[slot];
        let nodes = earlier.get(from..from + self.bodies[index].solid.node_count())?;
        Some((nodes, *step))
    }

    /// The contact pressures on every body's surface in the current shape
    /// with the skeleton in pose `q`, in pascals, as the solver has them:
    /// `max(0, λ − k g)` at each contact point, with the multiplier `λ` of
    /// the augmented Lagrangian, the penalty `k` and the gap `g`. For each
    /// body, one value per vertex of its surface ([`TouchSurface::surface`]):
    /// against bone (the largest over the obstacles) and against other
    /// bodies (the pairs kept apart against each other's triangles, where
    /// this body's points press). Zero at vertices that take no part in
    /// contact; empty lists for a body without a surface.
    pub fn contact_pressures(
        &self,
        skeleton: &Multibody,
        q: &DVector<f64>,
    ) -> Result<Vec<SurfacePressures>, CoupledError> {
        let kinematics = skeleton.kinematics(q)?;
        let mut found: Vec<SurfacePressures> = self
            .bodies
            .iter()
            .map(|body| {
                let count = body.touch.as_ref().map_or(0, |t| t.surface.points.len());
                SurfacePressures {
                    bone: vec![0.0; count],
                    muscle: vec![0.0; count],
                }
            })
            .collect();
        // The contact points of a body are its active vertices, in order,
        // then the centres of its triangles.
        let active_vertices = |body: usize| -> Vec<usize> {
            self.bodies[body]
                .touch
                .as_ref()
                .map(|touch| {
                    touch
                        .active
                        .iter()
                        .enumerate()
                        .filter(|(_, &on)| on)
                        .map(|(vertex, _)| vertex)
                        .collect()
                })
                .unwrap_or_default()
        };
        for group in &self.groups {
            let terms = self.terms(group, &kinematics)?;
            for (body, _, term) in &terms.obstacle {
                let vertices = active_vertices(*body);
                let k = term.stiffness();
                for (point, gap) in term.gaps(&group.x).iter().enumerate() {
                    let (Some(&vertex), Some(gap)) = (vertices.get(point), gap) else {
                        continue;
                    };
                    let multiplier = term.multipliers.get(point).copied().unwrap_or(0.0);
                    let pressure = contact_pressure(multiplier, k, *gap);
                    let slot = &mut found[*body].bone[vertex];
                    *slot = slot.max(pressure);
                }
            }
            for (a, _, term) in &terms.body {
                let PairTerm::Mesh(term) = term else {
                    continue;
                };
                let vertices = active_vertices(*a);
                let k = term.stiffness();
                // One reading per held plane when planes are held (a point
                // by an edge of the other body may have two: the larger
                // pressure is kept), else one per point.
                for (reading, gap) in term.held_gaps(&group.x)?.iter().enumerate() {
                    let point = term
                        .frozen
                        .map_or(Some(reading), |planes| planes.get(reading).map(|p| p.point));
                    let (Some(&vertex), Some(gap)) =
                        (point.and_then(|point| vertices.get(point)), gap)
                    else {
                        continue;
                    };
                    let multiplier = term.multipliers.get(reading).copied().unwrap_or(0.0);
                    let pressure = contact_pressure(multiplier, k, *gap);
                    let slot = &mut found[*a].muscle[vertex];
                    *slot = slot.max(pressure);
                }
            }
        }
        Ok(found)
    }

    /// The current shape of every body, to return to with
    /// [`Self::set_shape`].
    pub fn shape(&self) -> TissueShape {
        TissueShape {
            groups: self
                .groups
                .iter()
                .map(|group| (group.x.clone(), group.earlier.clone()))
                .collect(),
            multipliers: self.multipliers.clone(),
            pair_multipliers: self.pair_multipliers.clone(),
            pair_planes: self.pair_frozen.clone(),
            motions: self
                .groups
                .iter()
                .map(|group| group.motion.clone())
                .collect(),
            viscoelastic: self.viscoelastic_states(),
        }
    }

    /// Puts every body back in a shape taken from this tissue with
    /// [`Self::shape`].
    pub fn set_shape(&mut self, shape: &TissueShape) -> Result<(), CoupledError> {
        if shape.groups.len() != self.groups.len() {
            return Err(SolidError::WrongLength {
                expected: self.groups.len(),
                found: shape.groups.len(),
            }
            .into());
        }
        for (group, (x, _)) in self.groups.iter().zip(&shape.groups) {
            if x.len() != group.x.len() {
                return Err(SolidError::WrongLength {
                    expected: group.x.len(),
                    found: x.len(),
                }
                .into());
            }
        }
        for (index, (group, (x, earlier))) in self.groups.iter_mut().zip(&shape.groups).enumerate()
        {
            group.x.clone_from(x);
            group.earlier.clone_from(earlier);
            group.motion = shape.motions.get(index).cloned().flatten();
        }
        self.set_viscoelastic_states(&shape.viscoelastic);
        // The ledger's forces at the end of the last balance no longer
        // belong to this shape.
        self.ledger_start = None;
        if shape.multipliers.len() == self.multipliers.len() {
            self.multipliers.clone_from(&shape.multipliers);
        }
        if shape.pair_multipliers.len() == self.pair_multipliers.len() {
            self.pair_multipliers.clone_from(&shape.pair_multipliers);
        }
        if shape.pair_planes.len() == self.pair_frozen.len() {
            self.pair_frozen.clone_from(&shape.pair_planes);
        }
        Ok(())
    }

    /// Volume measures of every body in its current shape.
    pub fn volumes(&self, activations: &[Vec<f64>]) -> Result<Vec<VolumeMeasure>, CoupledError> {
        self.check_activations(activations)?;
        self.bodies
            .iter()
            .enumerate()
            .map(|(index, body)| {
                let state =
                    body.solid
                        .assemble(self.positions(index), &activations[index], None)?;
                Ok(VolumeMeasure {
                    element_range: state.volume_ratio_range,
                    total: state.total_volume_ratio,
                })
            })
            .collect()
    }

    /// The forces on every node of every body in the current shape with the
    /// skeleton in pose `q`, split into the body's own material, contact with
    /// each obstacle, contact with other bodies and ties, with the fibres
    /// held still (no speed). A diagnostic: it says where a body's force goes.
    /// Summed over the nodes on one side of a cut through the body, the
    /// `solid` entries give the force the material carries across the cut
    /// (the elements cut by it are the only ones whose forces do not cancel
    /// within that side), and wherever the nodes are in balance that equals
    /// the sum of the external forces on that side.
    pub fn node_forces(
        &self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        activations: &[Vec<f64>],
    ) -> Result<Vec<NodeForces>, CoupledError> {
        self.check_activations(activations)?;
        let kinematics = skeleton.kinematics(q)?;
        let mut found: Vec<Option<NodeForces>> = (0..self.bodies.len()).map(|_| None).collect();
        for group in &self.groups {
            let terms = self.terms(group, &kinematics)?;
            let size = group.x.len();
            // Force a term applies to every node of the group.
            let force_of = |term: &dyn super::system::EnergyTerm| {
                let mut gradient = vec![Vector3::zeros(); size];
                term.accumulate(&group.x, &mut gradient, None, Curvature::Exact)
                    .map(|_| gradient.iter().map(|g| -g).collect::<Vec<_>>())
            };
            let mut obstacle_forces = Vec::with_capacity(terms.obstacle.len());
            for (owner, obstacle, term) in &terms.obstacle {
                obstacle_forces.push((*owner, *obstacle, force_of(term)?));
            }
            let mut body_forces = vec![Vector3::zeros(); size];
            for (_, _, term) in &terms.body {
                for (sum, force) in body_forces.iter_mut().zip(force_of(term)?) {
                    *sum += force;
                }
            }
            let mut tie_forces = vec![Vector3::zeros(); size];
            for (_, _, tie) in &group.ties {
                for (sum, force) in tie_forces.iter_mut().zip(force_of(tie)?) {
                    *sum += force;
                }
            }
            let weight_forces = match &terms.weight {
                Some(weight) => force_of(weight)?,
                None => vec![Vector3::zeros(); size],
            };
            let mut anchor_forces = vec![Vector3::zeros(); size];
            for (_, _, anchor) in &terms.anchors {
                for (sum, force) in anchor_forces.iter_mut().zip(force_of(anchor)?) {
                    *sum += force;
                }
            }
            for (slot, &body) in group.bodies.iter().enumerate() {
                let solid = &self.bodies[body].solid;
                let nodes = group.offsets[slot]..group.offsets[slot] + solid.node_count();
                let mut own = solid.assemble(&group.x[nodes.clone()], &activations[body], None)?;
                // A sheet the body carries counts as part of its solid.
                for sheet in &self.sheets[body] {
                    let mut gradient = vec![Vector3::zeros(); solid.node_count()];
                    super::system::EnergyTerm::accumulate(
                        &sheet.term(0),
                        &group.x[nodes.clone()],
                        &mut gradient,
                        None,
                        Curvature::Exact,
                    )?;
                    for (sum, extra) in own.gradient.iter_mut().zip(gradient) {
                        *sum += extra;
                    }
                }
                // So do a layer body's parts (soft-tissue rounds ST2/ST3).
                self.add_layer_gradient(body, &group.x[nodes.clone()], &mut own.gradient)?;
                let mut obstacles = vec![vec![Vector3::zeros(); nodes.len()]; self.obstacles.len()];
                for (owner, obstacle, forces) in &obstacle_forces {
                    if *owner == body {
                        obstacles[*obstacle].copy_from_slice(&forces[nodes.clone()]);
                    }
                }
                let mut bound = vec![false; nodes.len()];
                for attachment in &self.bodies[body].attachments {
                    bound[attachment.node] = true;
                }
                found[body] = Some(NodeForces {
                    solid: own.gradient,
                    obstacles,
                    bodies: body_forces[nodes.clone()].to_vec(),
                    ties: tie_forces[nodes.clone()].to_vec(),
                    anchors: anchor_forces[nodes.clone()].to_vec(),
                    weight: weight_forces[nodes].to_vec(),
                    bound,
                });
            }
        }
        Ok(found.into_iter().flatten().collect())
    }

    /// A diagnostic (tissue round T29): what turns each body about an axis.
    /// For every body, in the current shape with the skeleton in pose `q`
    /// and the fibres held still, the moment about the axis through `point`
    /// along the unit vector `axis` (world coordinates, newton metres) and
    /// the net force (newtons) of each named term's forces on the body's
    /// own nodes: each obstacle, each pair term (contact, and a pair law's
    /// tethers apart), each tie, each membrane's slide, the weight, the
    /// tendon lines; then `bindings to link L`, the reaction of the body's
    /// bound nodes on each link (minus the system's force there), and
    /// `material`, what the body's own material and the sheets it carries
    /// apply (zero net moment for a body whose energy does not change as
    /// it turns). Over a body in balance the entries sum to zero.
    pub fn term_moments(
        &self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        activations: &[Vec<f64>],
        point: &Vector3<f64>,
        axis: &Vector3<f64>,
    ) -> Result<Vec<Vec<TermMoment>>, CoupledError> {
        self.term_moments_inner(skeleton, q, activations, point, axis)
    }

    /// A diagnostic (tissue round T29): the contact pressures (the
    /// augmented Lagrangian's multipliers, pascals) that body `a`'s points
    /// carry against body `b`'s triangles, with the reference area each
    /// point stands for (square metres), for every held plane or point that
    /// carries one; empty for a pair not kept apart against triangles.
    pub fn pair_pressures(
        &self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        a: usize,
        b: usize,
    ) -> Result<Vec<(f64, f64)>, CoupledError> {
        let kinematics = skeleton.kinematics(q)?;
        let mut found = Vec::new();
        for group in &self.groups {
            let terms = self.terms(group, &kinematics)?;
            for (first, second, term) in &terms.body {
                let (PairTerm::Mesh(term), true) = (term, (*first, *second) == (a, b)) else {
                    continue;
                };
                for (index, &pressure) in term.multipliers.iter().enumerate() {
                    if pressure <= 0.0 {
                        continue;
                    }
                    let point = term.frozen.map_or(Some(index), |held| {
                        held.get(index).map(|plane| plane.point)
                    });
                    let area = point
                        .and_then(|point| term.surface.points.get(point))
                        .map_or(f64::NAN, |point| point.area);
                    found.push((pressure, area));
                }
            }
        }
        Ok(found)
    }

    /// A diagnostic (tissue round T29): the force each term whose name
    /// contains `wanted` ([`Self::term_moments`]'s names) applies to each
    /// node it reaches, in the current shape with the skeleton in pose `q`
    /// and the fibres held still, with the node's place and whether it is
    /// bound.
    pub fn term_node_forces(
        &self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        activations: &[Vec<f64>],
        wanted: &str,
    ) -> Result<Vec<TermNodeForce>, CoupledError> {
        self.check_activations(activations)?;
        let kinematics = skeleton.kinematics(q)?;
        let mut found = Vec::new();
        for group in &self.groups {
            let terms = self.terms(group, &kinematics)?;
            let system = self.system_named(group, &terms, None, activations, None, true);
            let (_, parts) = system.term_forces(&group.x)?;
            for (name, forces) in parts.iter().filter(|(name, _)| name.contains(wanted)) {
                for (slot, &body) in group.bodies.iter().enumerate() {
                    let from = group.offsets[slot];
                    for node in 0..self.bodies[body].solid.node_count() {
                        let force = forces[from + node];
                        if force.norm() > 0.0 {
                            found.push(TermNodeForce {
                                term: name.clone(),
                                body,
                                node,
                                position: group.x[from + node],
                                force,
                                bound: self.bodies[body]
                                    .attachments
                                    .iter()
                                    .any(|a| a.node == node),
                            });
                        }
                    }
                }
            }
        }
        Ok(found)
    }

    fn term_moments_inner(
        &self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        activations: &[Vec<f64>],
        point: &Vector3<f64>,
        axis: &Vector3<f64>,
    ) -> Result<Vec<Vec<TermMoment>>, CoupledError> {
        self.check_activations(activations)?;
        let kinematics = skeleton.kinematics(q)?;
        let mut found: Vec<Vec<TermMoment>> = vec![Vec::new(); self.bodies.len()];
        for group in &self.groups {
            let terms = self.terms(group, &kinematics)?;
            let system = self.system_named(group, &terms, None, activations, None, true);
            let (total, parts) = system.term_forces(&group.x)?;
            // The slides in the order the system names them.
            let mut slides = self
                .slides
                .iter()
                .filter(|slide| group.bodies.contains(&slide.membrane))
                .map(|slide| (slide.membrane, slide.onto));
            let mut named = Vec::with_capacity(parts.len());
            for (name, forces) in parts {
                let name = if name == "slide" {
                    slides.next().map_or(name, |(membrane, onto)| {
                        format!("membrane {membrane} sliding on body {onto}")
                    })
                } else {
                    name
                };
                named.push((name, forces));
            }
            for (slot, &body) in group.bodies.iter().enumerate() {
                let from = group.offsets[slot];
                let nodes = from..from + self.bodies[body].solid.node_count();
                let sum = |forces: &[Vector3<f64>], only: &dyn Fn(usize) -> bool| {
                    let mut moment = 0.0;
                    let mut net = Vector3::zeros();
                    for node in nodes.clone().filter(|&node| only(node - from)) {
                        let force = forces[node];
                        moment += (group.x[node] - point).cross(&force).dot(axis);
                        net += force;
                    }
                    (moment, net)
                };
                let everywhere = |_: usize| true;
                let mut list = Vec::new();
                let mut terms_total = vec![Vector3::zeros(); group.x.len()];
                for (name, forces) in &named {
                    for node in nodes.clone() {
                        terms_total[node] += forces[node];
                    }
                    let (moment, net) = sum(forces, &everywhere);
                    if net.norm() > 0.0 || moment != 0.0 {
                        list.push(TermMoment {
                            term: name.clone(),
                            moment,
                            force: net,
                        });
                    }
                }
                let reaction: Vec<Vector3<f64>> = total.iter().map(|f| -f).collect();
                let mut links: Vec<usize> = self.bodies[body]
                    .attachments
                    .iter()
                    .map(|a| a.link)
                    .collect();
                links.sort_unstable();
                links.dedup();
                for link in links {
                    let on_link = |node: usize| {
                        self.bodies[body]
                            .attachments
                            .iter()
                            .any(|a| a.node == node && a.link == link)
                    };
                    let (moment, net) = sum(&reaction, &on_link);
                    list.push(TermMoment {
                        term: format!("bindings to link {link}"),
                        moment,
                        force: net,
                    });
                }
                let material: Vec<Vector3<f64>> =
                    total.iter().zip(&terms_total).map(|(t, s)| t - s).collect();
                let (moment, net) = sum(&material, &everywhere);
                list.push(TermMoment {
                    term: "material".into(),
                    moment,
                    force: net,
                });
                found[body] = list;
            }
        }
        Ok(found)
    }

    /// Energy stored in the tissue's passive structures and in its contacts
    /// in the current shape, in joules: the energy of [`Self::hold`] with
    /// every activation at zero, without solving for anything.
    pub fn passive_energy(
        &self,
        skeleton: &Multibody,
        q: &DVector<f64>,
    ) -> Result<f64, CoupledError> {
        let kinematics = skeleton.kinematics(q)?;
        let relaxed: Vec<Vec<f64>> = self
            .bodies
            .iter()
            .map(|body| {
                let groups = body
                    .solid
                    .elements()
                    .iter()
                    .map(|element| element.activation_group + 1)
                    .max()
                    .unwrap_or(0);
                vec![0.0; groups]
            })
            .collect();
        let mut energy = 0.0;
        for group in &self.groups {
            let terms = self.terms(group, &kinematics)?;
            let system = self.system(group, &terms, &relaxed, None);
            energy += system.evaluate(&group.x, None, Curvature::Exact)?.energy;
        }
        Ok(energy)
    }

    fn check_activations(&self, activations: &[Vec<f64>]) -> Result<(), CoupledError> {
        if activations.len() != self.bodies.len() {
            return Err(CoupledError::WrongBodyCount {
                expected: self.bodies.len(),
                found: activations.len(),
            });
        }
        Ok(())
    }

    /// The contact terms of `group` with the skeleton in pose `kinematics`.
    fn terms<'a>(
        &'a self,
        group: &'a Group,
        kinematics: &Kinematics,
    ) -> Result<GroupTerms<'a>, CoupledError> {
        let mut obstacle = Vec::new();
        for (slot, &body) in group.bodies.iter().enumerate() {
            let Some(surface) = &group.surfaces[slot] else {
                continue;
            };
            for (index, carried) in self.obstacles.iter().enumerate() {
                obstacle.push((
                    body,
                    index,
                    Augmented {
                        contact: Smooth(ObstacleContact {
                            surface,
                            obstacle: RigidObstacle {
                                distance: &carried.distance,
                                rotation: *kinematics.rotation(carried.link)?,
                                translation: *kinematics.origin(carried.link)?,
                            },
                            settings: ContactSettings {
                                stiffness: self.settings.obstacle_stiffness,
                                offset: self.obstacle_offsets[body][index],
                            },
                        }),
                        multipliers: &self.multipliers[body][index],
                    },
                ));
            }
        }
        let mut body_terms = Vec::new();
        for (pair, &(a, b)) in self.directed_pairs.iter().enumerate() {
            let (Some(slot_a), Some(slot_b)) = (
                group.bodies.iter().position(|&body| body == a),
                group.bodies.iter().position(|&body| body == b),
            ) else {
                continue;
            };
            let (Some(surface), Some(touch)) = (&group.surfaces[slot_a], &self.bodies[b].touch)
            else {
                continue;
            };
            // Lane T, stage F0: a pair held by its own interface law. Its
            // tethers (soft-tissue round ST1) come beside its contact.
            for (_, interface) in self.zoned.iter().filter(|(p, _)| *p == pair) {
                body_terms.push((a, b, PairTerm::Shared(interface)));
            }
            if self.covered.get(pair).copied().unwrap_or(false) {
                continue;
            }
            if let Some(interface) = self.shared.get(pair) {
                if let Some(interface) = interface {
                    body_terms.push((a, b, PairTerm::Shared(interface)));
                }
                continue;
            }
            let settings = ContactSettings {
                stiffness: self.settings.body_stiffness,
                offset: self.pair_offsets[pair],
            };
            if let (Some((mesh, reach)), Some(Some(samples))) =
                (&group.meshes[slot_b], group.samples.get(slot_a))
            {
                body_terms.push((
                    a,
                    b,
                    PairTerm::Mesh(MeshContact {
                        surface: samples,
                        other: mesh,
                        settings,
                        reach: *reach,
                        multipliers: &self.pair_multipliers[pair],
                        frozen: self.pair_planes.then_some(&self.pair_frozen[pair][..]),
                    }),
                ));
                continue;
            }
            if let Some(carried) = &group.carried[slot_b] {
                body_terms.push((
                    a,
                    b,
                    PairTerm::Surface(SurfaceContact {
                        surface,
                        other: CarriedSurface {
                            vertices: &carried.vertices,
                            triangles: &carried.triangles,
                            areas: &carried.areas,
                            radius: carried.radius,
                        },
                        settings,
                    }),
                ));
                continue;
            }
            let Some(distance) = &touch.distance else {
                continue;
            };
            body_terms.push((
                a,
                b,
                PairTerm::Cubes(Smooth(BodyContact {
                    surface,
                    other: BodyObstacle {
                        lattice: &touch.lattice,
                        node_offset: group.offsets[slot_b],
                        distance,
                    },
                    settings,
                })),
            ));
        }
        let weight = self
            .dynamics
            .gravity
            .zip(group.mass.as_ref())
            .map(|(gravity, mass)| Weight {
                masses: mass.lumped(),
                gravity,
            });
        let inertia = match (&group.mass, &group.prediction, self.dynamics.inertia) {
            (Some(mass), Some(prediction), Some(options)) => Some(Inertia {
                mass,
                kind: options.mass,
                prediction,
            }),
            _ => None,
        };
        let viscous = group.viscous_start.as_ref().map(|step| Voigt {
            bodies: group
                .bodies
                .iter()
                .zip(&group.offsets)
                .enumerate()
                .filter_map(|(slot, (&body, &offset))| {
                    Some(ViscousBody {
                        solid: &self.bodies[body].solid,
                        offset,
                        viscosities: self.viscosities[body].as_deref()?,
                        rates: step
                            .rates
                            .as_ref()
                            .and_then(|rates| rates.bodies.get(slot))
                            .filter(|list| !list.is_empty())
                            .map(Vec::as_slice),
                    })
                })
                .collect(),
            start: &step.start,
            time_step: step.time_step,
            rule: step.rule,
            geometric: self.damping.geometric_stiffness,
        });
        let sheets = group
            .bodies
            .iter()
            .zip(&group.offsets)
            .flat_map(|(&body, &offset)| self.sheets[body].iter().map(move |s| s.term(offset)))
            .collect();
        Ok(GroupTerms {
            obstacle,
            body: body_terms,
            weight,
            inertia,
            viscous,
            viscoelastic: self.viscoelastic_term(group),
            sheets,
            slides: self.group_slides(group),
            tendons: self.group_tendons(group, kinematics)?,
            anchors: self.group_anchors(group, kinematics)?,
            channels: self.group_channels(group, kinematics)?,
            layers: self.group_layers(group),
        })
    }

    /// The stored energy of `group` in `shape` as a pressure update or new
    /// held planes measure it ([`Self::augmentation_energy`] adds the change
    /// they make): the whole system's, or on the CUDA back end
    /// ([`update_energy_of_contact_alone`]) its contact terms' alone, the
    /// only terms the update changes.
    fn update_energy(
        &self,
        group: &Group,
        terms: &GroupTerms<'_>,
        activations: &[Vec<f64>],
        histories: Option<&[FibreHistory]>,
        shape: &[Vector3<f64>],
    ) -> Result<f64, CoupledError> {
        if update_energy_of_contact_alone() {
            let mut gradient = vec![Vector3::zeros(); shape.len()];
            let mut energy = 0.0;
            for (_, _, term) in &terms.obstacle {
                energy += term.accumulate(shape, &mut gradient, None, Curvature::Exact)?;
            }
            for (_, _, term) in &terms.body {
                energy += term.accumulate(shape, &mut gradient, None, Curvature::Exact)?;
            }
            return Ok(energy);
        }
        let system = self.system(group, terms, activations, histories);
        Ok(system.evaluate(shape, None, Curvature::Exact)?.energy)
    }

    /// The system of `group`: its bodies, each over its own fibre history
    /// when a time step is being taken, and its contact terms.
    fn system<'a>(
        &'a self,
        group: &'a Group,
        terms: &'a GroupTerms<'a>,
        activations: &'a [Vec<f64>],
        histories: Option<&'a [FibreHistory]>,
    ) -> System<'a> {
        self.system_with(group, terms, None, activations, histories)
    }

    /// [`Self::system`], the contact terms that `live` holds reading its
    /// pressures ([`PathOptions::semismooth`]).
    fn system_with<'a>(
        &'a self,
        group: &'a Group,
        terms: &'a GroupTerms<'a>,
        live: Option<&'a LiveTerms<'a>>,
        activations: &'a [Vec<f64>],
        histories: Option<&'a [FibreHistory]>,
    ) -> System<'a> {
        self.system_named(
            group,
            terms,
            live,
            activations,
            histories,
            self.trace.is_some(),
        )
    }

    /// [`Self::system_with`], its terms named for
    /// [`System::node_force_parts`] when `named`.
    fn system_named<'a>(
        &'a self,
        group: &'a Group,
        terms: &'a GroupTerms<'a>,
        live: Option<&'a LiveTerms<'a>>,
        activations: &'a [Vec<f64>],
        histories: Option<&'a [FibreHistory]>,
        named: bool,
    ) -> System<'a> {
        let mut system = System::new();
        for &body in &group.bodies {
            system.add_body(
                &self.bodies[body].solid,
                &activations[body],
                histories.map(|list| &list[body]),
            );
        }
        for (index, (owner, obstacle, term)) in terms.obstacle.iter().enumerate() {
            match live.and_then(|live| live.obstacle.get(index)) {
                Some(term) => system.add_term(term),
                None => system.add_term(term),
            }
            if named {
                system.name_last_term(format!("body {owner} on obstacle {obstacle}"));
            }
        }
        for (index, (a, b, term)) in terms.body.iter().enumerate() {
            match live
                .and_then(|live| live.body.get(index))
                .and_then(Option::as_ref)
            {
                Some(term) => system.add_term(term),
                None => system.add_term(term),
            }
            if named {
                system.name_last_term(format!("body {a} against body {b} ({})", term.kind()));
            }
        }
        for (from, into, tie) in &group.ties {
            system.add_term(tie);
            if named {
                system.name_last_term(format!("tie {from} to {into}"));
            }
        }
        if let Some(weight) = &terms.weight {
            system.add_term(weight);
            if named {
                system.name_last_term("weight");
            }
        }
        if let Some(inertia) = &terms.inertia {
            system.add_term(inertia);
            if named {
                system.name_last_term("inertia");
            }
        }
        if let Some(viscous) = &terms.viscous {
            system.add_term(viscous);
            if named {
                system.name_last_term("viscous (Voigt)");
            }
        }
        if let Some(term) = &terms.viscoelastic {
            system.add_term(term);
            if named {
                system.name_last_term("viscoelastic (Prony)");
            }
        }
        for sheet in &terms.sheets {
            system.add_term(sheet);
            if named {
                system.name_last_term("sheet");
            }
        }
        for slide in &terms.slides {
            system.add_term(*slide);
            if named {
                system.name_last_term("slide");
            }
        }
        for (body, tendon) in &terms.tendons {
            system.add_term(tendon);
            if named {
                system.name_last_term(format!("tendon line of body {body}"));
            }
        }
        for (body, link, anchor) in &terms.anchors {
            system.add_term(anchor);
            if named {
                system.name_last_term(format!("anchor of body {body} to link {link}"));
            }
        }
        for channel in &terms.channels {
            system.add_term(channel);
            if named {
                system.name_last_term("channel");
            }
        }
        for layer in &terms.layers {
            system.add_term(layer);
            if named {
                system.name_last_term("layer");
            }
        }
        system
    }

    /// Where the bound nodes of `group` are in pose `kinematics`, by their
    /// index in the group's numbering.
    fn targets(
        &self,
        group: &Group,
        kinematics: &Kinematics,
    ) -> Result<Vec<(usize, Vector3<f64>)>, CoupledError> {
        let mut targets = Vec::new();
        for (slot, &body) in group.bodies.iter().enumerate() {
            for attachment in &self.bodies[body].attachments {
                targets.push((
                    group.offsets[slot] + attachment.node,
                    kinematics.point(attachment.link, &attachment.location)?,
                ));
            }
        }
        Ok(targets)
    }

    /// Finds the shape in which the tissue's forces balance with the
    /// skeleton in pose `q`, the fibres held still (no speed), starting from
    /// the current shape; and returns what the tissue does to the skeleton.
    pub fn hold(
        &mut self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        activations: &[Vec<f64>],
    ) -> Result<TissueLoad, CoupledError> {
        self.advance(skeleton, q, activations, None)
    }

    /// What [`Self::hold`] would return, without keeping the shape it finds:
    /// the tissue is left in the shape it had, ready to go on from there. A
    /// measurement of the tissue held still in the middle of a run needs
    /// this, or it must save the shape and put it back.
    pub fn hold_and_return(
        &mut self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        activations: &[Vec<f64>],
    ) -> Result<TissueLoad, CoupledError> {
        let shape = self.shape();
        let (lines, kept) = (
            self.ledger.as_ref().map(Vec::len),
            self.ledger_start.clone(),
        );
        let last_balance = self.last_balance.clone();
        let outcome = self.advance(skeleton, q, activations, None);
        self.set_shape(&shape)?;
        self.last_balance = last_balance;
        // Nothing happened: the ledger forgets the balance.
        if let (Some(ledger), Some(lines)) = (self.ledger.as_mut(), lines) {
            ledger.truncate(lines);
        }
        self.ledger_start = kept;
        outcome
    }

    /// Advances the tissue through a time step of `time_step` seconds that
    /// ends with the skeleton in pose `q` and the given activations. Fibre
    /// stretch rates are taken from the shape the tissue has on entry.
    pub fn step(
        &mut self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        activations: &[Vec<f64>],
        time_step: f64,
    ) -> Result<TissueLoad, CoupledError> {
        if !time_step.is_finite() || time_step <= 0.0 {
            return Err(CoupledError::InvalidTimeStep);
        }
        self.advance(skeleton, q, activations, Some(time_step))
    }

    /// How deep the contact points of the present shape lie, with the
    /// skeleton in pose `q` and no tolerance: in each obstacle, body by
    /// body, and in each paired body, pair by pair (in the order of the
    /// directed pairs), in metres.
    #[allow(clippy::type_complexity)]
    fn overlaps(
        &self,
        skeleton: &Multibody,
        q: &DVector<f64>,
    ) -> Result<(Vec<Vec<f64>>, Vec<f64>), CoupledError> {
        let kinematics = skeleton.kinematics(q)?;
        let mut in_obstacles = vec![vec![0.0; self.obstacles.len()]; self.bodies.len()];
        let mut in_pairs = vec![0.0; self.directed_pairs.len()];
        for group in &self.groups {
            let terms = self.terms(group, &kinematics)?;
            for (body, obstacle, term) in &terms.obstacle {
                in_obstacles[*body][*obstacle] = term.deepest_penetration(&group.x);
            }
            for (a, b, term) in &terms.body {
                if let Some(pair) = self
                    .directed_pairs
                    .iter()
                    .position(|pair| pair == &(*a, *b))
                {
                    in_pairs[pair] = term.deepest_penetration(&group.x)?;
                }
            }
        }
        Ok((in_obstacles, in_pairs))
    }

    /// The deepest contact point of the present shape, with the skeleton in
    /// pose `q`, in any obstacle and in any paired body, in metres: the
    /// overlap a start from this shape would have to remove
    /// ([`Self::settle`]). Measured as the contacts measure it, with no
    /// tolerance; zero where nothing overlaps.
    pub fn deepest_overlap(
        &self,
        skeleton: &Multibody,
        q: &DVector<f64>,
    ) -> Result<(f64, f64), CoupledError> {
        let (in_obstacles, in_pairs) = self.overlaps(skeleton, q)?;
        let deepest = |list: &mut dyn Iterator<Item = f64>| list.fold(0.0, f64::max);
        Ok((
            deepest(&mut in_obstacles.iter().flatten().copied()),
            deepest(&mut in_pairs.iter().copied()),
        ))
    }

    /// Removes the overlap of the current shape with the obstacles and
    /// between paired bodies: tolerates the deepest overlap of each body
    /// with each obstacle and with each paired body, then reduces every
    /// tolerance to zero over `stages` solves with the fibres held still.
    /// Returns the deepest overlap found at the start with any obstacle and
    /// with any body, in metres, and the load after the last stage.
    pub fn settle(
        &mut self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        activations: &[Vec<f64>],
        stages: usize,
    ) -> Result<(f64, f64, TissueLoad), CoupledError> {
        if stages == 0 {
            return Err(CoupledError::NoStages);
        }
        self.check_activations(activations)?;
        let (obstacle_start, pair_start) = self.overlaps(skeleton, q)?;
        let deepest = |list: &mut dyn Iterator<Item = f64>| list.fold(0.0, f64::max);
        let in_obstacle = deepest(&mut obstacle_start.iter().flatten().copied());
        let in_body = deepest(&mut pair_start.iter().copied());
        let mut load = None;
        for stage in 1..=stages {
            let left = 1.0 - stage as f64 / stages as f64;
            for (offsets, start) in self.obstacle_offsets.iter_mut().zip(&obstacle_start) {
                for (offset, depth) in offsets.iter_mut().zip(start) {
                    *offset = depth * left;
                }
            }
            for (offset, depth) in self.pair_offsets.iter_mut().zip(&pair_start) {
                *offset = depth * left;
            }
            load = Some(self.advance(skeleton, q, activations, None)?);
        }
        let load = load.ok_or(CoupledError::NoStages)?;
        Ok((in_obstacle, in_body, load))
    }

    fn advance(
        &mut self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        activations: &[Vec<f64>],
        time_step: Option<f64>,
    ) -> Result<TissueLoad, CoupledError> {
        self.check_activations(activations)?;
        self.make_interfaces()?;
        self.make_pair_laws()?;
        let kinematics = skeleton.kinematics(q)?;
        // Fibre state at the start of the step, body by body.
        let histories = match time_step {
            Some(step) => Some(
                self.bodies
                    .iter()
                    .enumerate()
                    .map(|(index, body)| body.solid.fibre_history(self.positions(index), step))
                    .collect::<Result<Vec<_>, _>>()?,
            ),
            None => None,
        };

        // The tissue's inertia over the step, when it is modelled: each
        // group's motion at the start, and the inertia term of the step
        // ([`super::dynamics`]). A balance without a step leaves the tissue
        // at rest, as does a step without inertia.
        let inertia = time_step.zip(self.dynamics.inertia);
        // Where the last balance ended: the pose a lagged contact update and
        // a consistent start are taken in ([`in_time`]).
        let last_kinematics = match &self.last_balance {
            Some(last) if last.pose.len() == q.len() => skeleton.kinematics(&last.pose)?,
            _ => kinematics.clone(),
        };
        let mut at_rest: Vec<Option<NodeMotion>> = match inertia {
            Some(_) if self.path.consistent_start => {
                let last_activations = self
                    .last_balance
                    .as_ref()
                    .map(|last| &last.activations[..])
                    .filter(|list| list.len() == activations.len())
                    .unwrap_or(activations);
                self.consistent_starts(&last_kinematics, last_activations)?
            }
            _ => vec![None; self.groups.len()],
        };
        let motions: Vec<Option<NodeMotion>> = self
            .groups
            .iter_mut()
            .zip(at_rest.iter_mut())
            .map(|(group, at_rest)| {
                let motion = group.motion.take();
                let (Some((step, options)), Some(_)) = (inertia, &group.mass) else {
                    return None;
                };
                let motion = motion
                    .or_else(|| at_rest.take())
                    .unwrap_or_else(|| NodeMotion::at_rest(group.x.len()));
                group.prediction = Some(options.integrator.predict(step, &group.x, &motion));
                Some(motion)
            })
            .collect();
        // The viscous damping over the step, for each group with a damped
        // body ([`Self::set_viscosities`]): the strain rate follows the
        // Newmark rule of the inertia's integrator, or is a backward
        // difference ([`RateRule`]).
        let rule = match self.dynamics.inertia.map(|options| options.integrator) {
            Some(Integrator::Newmark { beta, gamma, .. }) if !self.damping.backward_rate => {
                RateRule::Newmark { beta, gamma }
            }
            _ => RateRule::Backward,
        };
        for (group, motion) in self.groups.iter_mut().zip(&motions) {
            let damped = group
                .bodies
                .iter()
                .any(|&body| self.viscosities[body].is_some());
            group.viscous_start = time_step.filter(|_| damped).map(|step| ViscousStep {
                start: group.x.clone(),
                time_step: step,
                rule,
                rates: motion.as_ref().and_then(|motion| motion.strain.clone()),
            });
        }
        // The Prony laws' step (round P14).
        self.begin_viscoelastic(time_step)?;
        // What the ledger needs of the start ([`EnergyStep`]).
        let kinetic_before = self.ledger.is_some().then(|| self.kinetic_of(&motions));

        // Take the shapes out so they can be changed while the bodies are read.
        let starts: Vec<Vec<Vector3<f64>>> = self
            .groups
            .iter_mut()
            .map(|group| std::mem::take(&mut group.x))
            .collect();
        let multipliers = self.multipliers.clone();
        let pair_multipliers = self.pair_multipliers.clone();
        let pair_frozen = self.pair_frozen.clone();
        let energy_before = self.augmentation_energy;
        let lagged = (time_step.is_some() && self.path.contact_in_time.is_lagged())
            .then_some(&last_kinematics);
        let updates_before = self.lagged_updates.len();
        if let ContactInTime::LaggedRelaxed { .. } = self.path.contact_in_time {
            self.step_kinetic = self.kinetic_of(&motions);
        }
        let outcome = self.solve_augmented(
            &kinematics,
            activations,
            histories.as_deref(),
            &starts,
            lagged,
        );
        let (shapes, reports) = match outcome {
            Ok(solved) => solved,
            Err(error) => {
                // Leave the tissue as it was.
                for ((group, start), motion) in self.groups.iter_mut().zip(starts).zip(motions) {
                    group.x = start;
                    group.motion = motion;
                    group.prediction = None;
                    group.viscous_start = None;
                    group.viscoelastic_step = None;
                }
                self.multipliers = multipliers;
                self.pair_multipliers = pair_multipliers;
                self.pair_frozen = pair_frozen;
                self.augmentation_energy = energy_before;
                self.lagged_updates.truncate(updates_before);
                return Err(error);
            }
        };
        // The motion at the end of the step, from where each group started.
        let ends: Vec<Option<NodeMotion>> = match inertia {
            Some((step, options)) => motions
                .iter()
                .zip(&starts)
                .zip(&shapes)
                .map(|((motion, start), end)| {
                    motion
                        .as_ref()
                        .map(|motion| options.integrator.advance(step, start, end, motion))
                })
                .collect(),
            None => vec![None; self.groups.len()],
        };
        // The damped bodies' strain rates at the end, carried with the
        // motion under the Newmark rule.
        let mut ends = ends;
        if let RateRule::Newmark { .. } = rule {
            for (index, end_motion) in ends.iter_mut().enumerate() {
                let (Some(end_motion), Some(step)) = (
                    end_motion.as_mut(),
                    self.groups[index].viscous_start.as_ref(),
                ) else {
                    continue;
                };
                let group = &self.groups[index];
                let bodies = group
                    .bodies
                    .iter()
                    .enumerate()
                    .map(|(slot, &body)| {
                        if self.viscosities[body].is_none() {
                            return Vec::new();
                        }
                        let solid = &self.bodies[body].solid;
                        let nodes = group.offsets[slot]..group.offsets[slot] + solid.node_count();
                        let previous = step
                            .rates
                            .as_ref()
                            .and_then(|rates| rates.bodies.get(slot))
                            .filter(|list| !list.is_empty())
                            .map(Vec::as_slice);
                        advance_rates(
                            solid,
                            &starts[index][nodes.clone()],
                            &shapes[index][nodes],
                            rule,
                            step.time_step,
                            previous,
                        )
                    })
                    .collect();
                end_motion.strain = Some(StrainMotion { bodies });
            }
        }
        // The Prony branches at the end of the step (round P14), kept once
        // the step is done.
        let viscoelastic_ends = match self.viscoelastic_ends(&starts, &shapes) {
            Ok(ends) => ends,
            Err(error) => {
                for ((group, start), motion) in self.groups.iter_mut().zip(starts).zip(motions) {
                    group.x = start;
                    group.motion = motion;
                    group.prediction = None;
                    group.viscous_start = None;
                    group.viscoelastic_step = None;
                }
                self.multipliers = multipliers;
                self.pair_multipliers = pair_multipliers;
                self.pair_frozen = pair_frozen;
                self.augmentation_energy = energy_before;
                return Err(error);
            }
        };
        // A ledger that cannot be made (a shape it cannot evaluate) is a
        // line of NaN: the diagnostic never fails the step.
        let line = match kinetic_before {
            Some(kinetic_before) => Some(self.ledger_step(
                skeleton,
                q,
                activations,
                histories.as_deref(),
                ledger::Before {
                    shapes: &starts,
                    multipliers: &multipliers,
                    pair_multipliers: &pair_multipliers,
                    pair_frozen: &pair_frozen,
                    kinetic: kinetic_before,
                    contact_update_in_solve: self.augmentation_energy - energy_before,
                },
                &shapes,
                self.kinetic_of(&ends),
                time_step,
            )),
            None => None,
        };
        for ((group, shape), start) in self.groups.iter_mut().zip(shapes).zip(starts) {
            group.x = shape;
            group.earlier = time_step.map(|step| (start, step));
        }
        // The load includes the inertia of the step, so it is found before
        // the inertia term is let go.
        let load = self.load(
            skeleton,
            q,
            &kinematics,
            activations,
            histories.as_deref(),
            &reports,
        );
        for ((group, end), start) in self.groups.iter_mut().zip(ends).zip(motions) {
            group.prediction = None;
            group.viscous_start = None;
            group.viscoelastic_step = None;
            group.motion = if load.is_ok() { end } else { start };
        }
        if load.is_ok() {
            self.finish_viscoelastic(viscoelastic_ends);
        }
        if let (Some((line, start)), Some(ledger), true) =
            (line, self.ledger.as_mut(), load.is_ok())
        {
            ledger.push(line);
            self.ledger_start = start;
        }
        if load.is_ok() && (self.path.contact_in_time.is_lagged() || self.path.consistent_start) {
            self.last_balance = Some(in_time::LastBalance {
                pose: q.clone(),
                activations: activations.to_vec(),
            });
        }
        load
    }

    /// [`Self::solve_groups`], then, while a contact point is deeper in an
    /// obstacle than [`Augmentation::tolerance`], the multipliers updated
    /// and the balance sought again from the shapes found
    /// ([`Augmentation`]). Each report counts the iterations of every
    /// search.
    #[allow(clippy::type_complexity)]
    fn solve_augmented(
        &mut self,
        kinematics: &Kinematics,
        activations: &[Vec<f64>],
        histories: Option<&[FibreHistory]>,
        starts: &[Vec<Vector3<f64>>],
        lagged: Option<&Kinematics>,
    ) -> Result<(Vec<Vec<Vector3<f64>>>, Vec<(NewtonReport, usize)>), CoupledError> {
        // Round P16 ([`super::near_balance::NearBalanceOptions::loose_updates`]):
        // the searches to a loose tolerance, then one to the tolerance.
        let Some(loose) = self.path.newton.near.loose_updates else {
            return self.solve_augmented_to(kinematics, activations, histories, starts, lagged);
        };
        let tight = self.settings.newton.force_tolerance;
        self.settings.newton.force_tolerance = loose.max(tight);
        let outcome = self.solve_augmented_to(kinematics, activations, histories, starts, lagged);
        self.settings.newton.force_tolerance = tight;
        let (shapes, reports) = outcome?;
        near_balance::set_origin(SearchOrigin::Polish);
        let (next, next_reports, pressures) =
            self.solve_groups(kinematics, activations, histories, &shapes, false)?;
        self.keep_pressures(pressures);
        self.report(&next_reports, None);
        let reports = next_reports
            .into_iter()
            .zip(&reports)
            .map(|((mut report, halvings), (earlier, earlier_halvings))| {
                report.iterations += earlier.iterations;
                report.positive_steps += earlier.positive_steps;
                report.linear_iterations += earlier.linear_iterations;
                (report, halvings + earlier_halvings)
            })
            .collect();
        Ok((next, reports))
    }

    /// [`Self::solve_augmented`] with the searches to the settings' tolerance.
    #[allow(clippy::type_complexity)]
    fn solve_augmented_to(
        &mut self,
        kinematics: &Kinematics,
        activations: &[Vec<f64>],
        histories: Option<&[FibreHistory]>,
        starts: &[Vec<Vector3<f64>>],
        lagged: Option<&Kinematics>,
    ) -> Result<(Vec<Vec<Vector3<f64>>>, Vec<(NewtonReport, usize)>), CoupledError> {
        // Lagged ([`TissuePath::contact_in_time`]): the contact state is
        // updated once, where the last step ended, and held through the
        // step's one solve.
        host_phases::timed(Phase::Planes, || match lagged {
            Some(last) => self.lagged_update(last, starts),
            None => self.take_planes(kinematics, activations, histories, starts),
        })?;
        let (moved, stale) = host_phases::timed(Phase::Holds, || {
            let held = self.hold_interfaces(starts)?;
            self.hold_slides(starts)?;
            self.hold_pair_laws(starts)?;
            Ok::<_, CoupledError>(held)
        })?;
        if let (Some(trace), true) = (self.trace, self.shared.iter().any(Option::is_some)) {
            trace(&format!(
                "interfaces at the start: {moved} points paired on another triangle, {stale} with another gap"
            ));
        }
        near_balance::set_origin(SearchOrigin::SolveStart);
        let (mut shapes, mut reports, pressures) =
            self.solve_groups(kinematics, activations, histories, starts, true)?;
        self.keep_pressures(pressures);
        self.report(&reports, None);
        // Held interfaces are paired again where the balance found has
        // carried their points to other triangles, and the balance sought
        // again ([`SharedInterfaces::held`]).
        let repairings = self.path.interfaces.map_or(0, |choice| choice.repairings);
        for repairing in 0..repairings {
            near_balance::set_origin(SearchOrigin::InterfaceRepair((repairing + 1).min(255) as u8));
            let (moved, stale) = self.hold_interfaces(&shapes)?;
            if let Some(trace) = self.trace {
                trace(&format!(
                    "interfaces: {moved} points paired on another triangle, {stale} with another gap"
                ));
            }
            if stale == 0 {
                break;
            }
            let (next, next_reports, pressures) =
                self.solve_groups(kinematics, activations, histories, &shapes, false)?;
            self.keep_pressures(pressures);
            self.report(&next_reports, None);
            reports = next_reports
                .into_iter()
                .zip(&reports)
                .map(|((mut report, halvings), (earlier, earlier_halvings))| {
                    report.iterations += earlier.iterations;
                    report.positive_steps += earlier.positive_steps;
                    report.linear_iterations += earlier.linear_iterations;
                    (report, halvings + earlier_halvings)
                })
                .collect();
            shapes = next;
        }
        if lagged.is_some() {
            return Ok((shapes, reports));
        }
        // With the pressures solved for in the searches
        // ([`PathOptions::semismooth`]) they are not updated between them:
        // only the held planes are taken again.
        let solved = self
            .path
            .newton
            .semismooth
            .is_some_and(|options| !options.observe_only);
        // The least depth found so far, and how many updates since it fell.
        let (mut least, mut stalled) = (f64::INFINITY, 0);
        for update in 0..self.augmentation.max_updates {
            near_balance::set_origin(SearchOrigin::PressureUpdate((update + 1).min(255) as u8));
            #[cfg(not(target_arch = "wasm32"))]
            let update_started = std::time::Instant::now();
            // Each point's new pressure in the shapes found, the deepest
            // penetration, and the energy there before the update.
            let mut updates = Vec::new();
            let mut pair_updates = Vec::new();
            let mut plane_updates = Vec::new();
            let mut deepest = 0.0_f64;
            // Where the deepest point is, for the trace: the body it
            // belongs to, what it is in, and its place.
            let mut deepest_at = String::new();
            // How much the update would change the pressures, and their
            // size after it, as sums of squares ([`TissuePath::pressure_change`]).
            let (mut change, mut size) = (0.0, 0.0);
            let mut measure = |old: &[f64], new: &[f64]| {
                for (index, value) in new.iter().enumerate() {
                    let before = old.get(index).copied().unwrap_or(0.0);
                    change += (value - before) * (value - before);
                    size += value * value;
                }
            };
            let mut before = 0.0;
            for (group, shape) in self.groups.iter().zip(&shapes) {
                let terms =
                    host_phases::timed(Phase::UpdateTerms, || self.terms(group, kinematics))?;
                before += host_phases::timed(Phase::UpdateEnergies, || {
                    self.update_energy(group, &terms, activations, histories, shape)
                })?;
                for (body, obstacle, term) in &terms.obstacle {
                    let gaps = host_phases::timed(Phase::UpdateGaps, || term.gaps(shape));
                    let k = term.stiffness();
                    let new: Vec<f64> = gaps
                        .iter()
                        .enumerate()
                        .map(|(point, gap)| {
                            let multiplier = term.multipliers.get(point).copied().unwrap_or(0.0);
                            if solved {
                                return multiplier;
                            }
                            gap.map_or(0.0, |gap| contact_pressure(multiplier, k, gap))
                        })
                        .collect();
                    measure(term.multipliers, &new);
                    for (point, gap) in gaps.iter().enumerate() {
                        if let Some(gap) = gap.filter(|gap| -gap > deepest) {
                            deepest = -gap;
                            if self.trace.is_some() {
                                let at = term.contact.0.surface.points[point].position(shape);
                                deepest_at = format!(
                                    "body {body} in obstacle {obstacle} at ({:.1}, {:.1}, {:.1}) mm",
                                    at.x * 1e3,
                                    at.y * 1e3,
                                    at.z * 1e3
                                );
                            }
                        }
                    }
                    updates.push((*body, *obstacle, new));
                }
                // Paired bodies kept apart against each other's triangles
                // carry pressures in the same way.
                // Lane GPU8: each pair's surface read apart from the others
                // (on several threads with the `parallel` feature), once for
                // the gaps and the planes frozen below; the same values.
                let pairs = &self.directed_pairs;
                let read = host_phases::timed(Phase::UpdateGaps, || {
                    each_apart(&terms.body, |(a, b, term)| {
                        let PairTerm::Mesh(term) = term else {
                            return None;
                        };
                        if !pairs.contains(&(*a, *b)) {
                            return None;
                        }
                        Some(term.gaps_read(shape).and_then(|(gaps, readings)| {
                            Ok((gaps, readings, term.held_gaps(shape)?))
                        }))
                    })
                });
                for ((a, b, term), read) in terms.body.iter().zip(read) {
                    let PairTerm::Mesh(term) = term else {
                        continue;
                    };
                    let Some(pair) = self
                        .directed_pairs
                        .iter()
                        .position(|pair| pair == &(*a, *b))
                    else {
                        continue;
                    };
                    let Some(read) = read else {
                        continue;
                    };
                    // Each point's new pressure is the one it pushed with in
                    // the balance found, against the plane it was held by;
                    // how deep it lies is read against the triangles.
                    let (gaps, readings, held) = read?;
                    let k = term.stiffness();
                    let new: Vec<f64> = held
                        .iter()
                        .enumerate()
                        .map(|(point, gap)| {
                            let multiplier = term.multipliers.get(point).copied().unwrap_or(0.0);
                            if solved {
                                return multiplier;
                            }
                            gap.map_or(0.0, |gap| contact_pressure(multiplier, k, gap))
                        })
                        .collect();
                    measure(term.multipliers, &new);
                    for (point, gap) in gaps.iter().enumerate() {
                        if let Some(gap) = gap.filter(|gap| -gap > deepest) {
                            deepest = -gap;
                            if self.trace.is_some() {
                                let at = term.surface.points[point].position(shape);
                                deepest_at = format!(
                                    "body {a} in body {b} (point {point}) at ({:.1}, {:.1}, {:.1}) mm",
                                    at.x * 1e3,
                                    at.y * 1e3,
                                    at.z * 1e3
                                );
                            }
                        }
                    }
                    if self.pair_planes {
                        let (planes, carried) = host_phases::timed(Phase::UpdateGaps, || {
                            term.freeze_read(&readings, &new)
                        });
                        plane_updates.push((pair, planes));
                        pair_updates.push((pair, carried));
                    } else {
                        pair_updates.push((pair, new));
                    }
                }
            }
            self.report(&[], Some((deepest, deepest_at)));
            #[cfg(not(target_arch = "wasm32"))]
            host_phases::add(Phase::PressureUpdates, update_started);
            if deepest <= self.augmentation.tolerance || (solved && !self.pair_planes) {
                break;
            }
            if let Some(tolerance) = self.path.pressure_change {
                if size > 0.0 && (change / size).sqrt() < tolerance {
                    break;
                }
            }
            // Updates that no longer bring the deepest point nearer the
            // surface are stopped after `STALLED_UPDATES` of them: where a
            // point is held against one face of the other body's edge and
            // then the other, alternately, the depth goes back and forth
            // (0.76 and 0.50 mm for one point of the long head of biceps
            // in brachialis on 8 mm cubes) and more updates change nothing.
            if deepest < least {
                (least, stalled) = (deepest, 0);
            } else {
                stalled += 1;
                if stalled >= STALLED_UPDATES {
                    break;
                }
            }
            for (body, obstacle, new) in updates {
                self.multipliers[body][obstacle] = new;
            }
            for (pair, new) in pair_updates {
                self.pair_multipliers[pair] = new;
            }
            for (pair, planes) in plane_updates {
                self.pair_frozen[pair] = planes;
            }
            let after = host_phases::timed(Phase::PressureUpdates, || {
                let mut after = 0.0;
                for (group, shape) in self.groups.iter().zip(&shapes) {
                    let terms =
                        host_phases::timed(Phase::UpdateTerms, || self.terms(group, kinematics))?;
                    after += host_phases::timed(Phase::UpdateEnergies, || {
                        self.update_energy(group, &terms, activations, histories, shape)
                    })?;
                }
                Ok::<f64, CoupledError>(after)
            })?;
            self.augmentation_energy += after - before;
            let (next, next_reports, pressures) =
                self.solve_groups(kinematics, activations, histories, &shapes, false)?;
            self.keep_pressures(pressures);
            self.report(&next_reports, None);
            reports = next_reports
                .into_iter()
                .zip(&reports)
                .map(|((mut report, halvings), (earlier, earlier_halvings))| {
                    report.iterations += earlier.iterations;
                    report.positive_steps += earlier.positive_steps;
                    report.linear_iterations += earlier.linear_iterations;
                    (report, halvings + earlier_halvings)
                })
                .collect();
            shapes = next;
        }
        Ok((shapes, reports))
    }

    /// A diagnostic for [`Self::trace`] when a search stalls: the eight free
    /// nodes of `group` with the most unbalanced force in shape `x`
    /// (`gradient`, the system's there), each with its body, its index in
    /// the body, its place, and the parts of the force on it above 0.1 N
    /// ([`System::node_force_parts`]).
    fn trace_stalled_nodes(
        &self,
        trace: fn(&str),
        group: &Group,
        system: &System<'_>,
        x: &[Vector3<f64>],
        gradient: &[Vector3<f64>],
    ) {
        let free = |node: usize| {
            let held = group.held[node];
            Vector3::new(
                if held[0] { 0.0 } else { gradient[node].x },
                if held[1] { 0.0 } else { gradient[node].y },
                if held[2] { 0.0 } else { gradient[node].z },
            )
        };
        let mut nodes: Vec<usize> = (0..gradient.len()).collect();
        nodes.sort_by(|a, b| free(*b).norm().total_cmp(&free(*a).norm()));
        for &node in nodes.iter().take(8) {
            let slot = group
                .offsets
                .iter()
                .rposition(|&offset| offset <= node)
                .unwrap_or(0);
            let body = group.bodies.get(slot).copied().unwrap_or(usize::MAX);
            let local = node - group.offsets.get(slot).copied().unwrap_or(0);
            let mut line = format!(
                "stalled node: body {body} node {local}, unbalanced {:.3} N, at ({:.5}, {:.5}, {:.5}) m;",
                free(node).norm(),
                x[node].x,
                x[node].y,
                x[node].z
            );
            match system.node_force_parts(x, node) {
                Ok(parts) => {
                    for (name, force) in parts.iter().filter(|(_, f)| f.norm() > 0.1) {
                        line.push_str(&format!(
                            " {name} ({:+.2}, {:+.2}, {:+.2}) N;",
                            force.x, force.y, force.z
                        ));
                    }
                }
                Err(error) => line.push_str(&format!(" parts not found: {error}")),
            }
            trace(&line);
        }
    }

    /// Passes a line about a search (`reports`, one for each group) or an
    /// update of the pressures (`deepest` penetration found) to
    /// [`Self::trace`].
    fn report(&self, reports: &[(NewtonReport, usize)], deepest: Option<(f64, String)>) {
        let Some(trace) = self.trace else {
            return;
        };
        if let Some((deepest, at)) = deepest {
            trace(&format!(
                "contact pressures: deepest point {:.3} mm in, {at}",
                deepest * 1e3
            ));
        }
        for (group, (report, halvings)) in reports.iter().enumerate() {
            trace(&format!(
                "group {group} ({} bodies): {} iterations ({} with the positive stiffness), \
                 residual {:.2e} N, {}, {halvings} halvings",
                self.groups.get(group).map_or(0, |g| g.bodies.len()),
                report.iterations,
                report.positive_steps,
                report.residual,
                if report.converged {
                    "balanced"
                } else {
                    "not balanced"
                }
            ));
        }
    }

    /// Takes the planes of the paired bodies' contact points
    /// ([`Self::pair_planes`]) in the shapes `shapes`, and adds the change
    /// this makes to the stored energy there to
    /// [`Self::augmentation_energy`].
    fn take_planes(
        &mut self,
        kinematics: &Kinematics,
        activations: &[Vec<f64>],
        histories: Option<&[FibreHistory]>,
        shapes: &[Vec<Vector3<f64>>],
    ) -> Result<(), CoupledError> {
        if !self.pair_planes {
            return Ok(());
        }
        let mut before = 0.0;
        let mut planes = Vec::new();
        for (group, shape) in self.groups.iter().zip(shapes) {
            let terms = host_phases::timed(Phase::UpdateTerms, || self.terms(group, kinematics))?;
            before += host_phases::timed(Phase::UpdateEnergies, || {
                self.update_energy(group, &terms, activations, histories, shape)
            })?;
            // Lane GPU8: each pair's planes made apart from the others (on
            // several threads with the `parallel` feature), kept in order.
            let pairs = &self.directed_pairs;
            let frozen = host_phases::timed(Phase::UpdateGaps, || {
                each_apart(&terms.body, |(a, b, term)| {
                    let PairTerm::Mesh(term) = term else {
                        return None;
                    };
                    let pair = pairs.iter().position(|pair| pair == &(*a, *b))?;
                    Some((pair, term.freeze(shape, term.multipliers)))
                })
            });
            for (pair, made) in frozen.into_iter().flatten() {
                planes.push((pair, made?));
            }
        }
        for (pair, (list, carried)) in planes {
            self.pair_frozen[pair] = list;
            self.pair_multipliers[pair] = carried;
        }
        let mut after = 0.0;
        for (group, shape) in self.groups.iter().zip(shapes) {
            let terms = host_phases::timed(Phase::UpdateTerms, || self.terms(group, kinematics))?;
            after += host_phases::timed(Phase::UpdateEnergies, || {
                self.update_energy(group, &terms, activations, histories, shape)
            })?;
        }
        self.augmentation_energy += after - before;
        Ok(())
    }

    /// The change of the stored energy made by every update of the
    /// multipliers so far, each measured in the shape where it was made, in
    /// joules. Updating the multipliers changes the contact's energy
    /// function, not the shape; a work account over a run that compares
    /// stored energies must take this off.
    pub fn augmentation_energy(&self) -> f64 {
        self.augmentation_energy
    }

    /// Makes the permanent interfaces of [`TissuePath::interfaces`] in the
    /// present shapes, once: one for each pair kept apart against each
    /// other's triangles, the first body's contact points against the
    /// second's surface ([`SharedInterface::pair`]); the second direction
    /// of the pair gets none. Nothing is done when the option is off.
    fn make_interfaces(&mut self) -> Result<(), CoupledError> {
        let Some(choice) = self.path.interfaces else {
            return Ok(());
        };
        if !self.shared.is_empty() {
            return Ok(());
        }
        let mut shared = Vec::with_capacity(self.directed_pairs.len());
        for (pair, &(a, b)) in self.directed_pairs.iter().enumerate() {
            let earlier = self.directed_pairs[..pair].contains(&(b, a));
            let group = &self.groups[self.place[a].0];
            let (slot_a, slot_b) = (self.place[a].1, self.place[b].1);
            let made = match (earlier, group.samples.get(slot_a), group.meshes.get(slot_b)) {
                (false, Some(Some(samples)), Some(Some((mesh, _)))) => Some(SharedInterface::pair(
                    &samples.points,
                    super::interface::InterfacePatch {
                        vertices: mesh.vertices.clone(),
                        triangles: mesh.triangles.clone(),
                        closed: true,
                    },
                    &group.x,
                    super::interface::InterfaceSettings {
                        law: choice.law,
                        stiffness: self.settings.body_stiffness,
                        reach: choice.reach,
                    },
                )?),
                _ => None,
            };
            shared.push(made);
        }
        self.shared = shared;
        Ok(())
    }

    /// Holds each permanent interface's points where the closest-point
    /// search pairs them in `shapes` (one shape per group), when
    /// [`SharedInterfaces::held`] is set, and adds the change this makes to
    /// the interfaces' energy there to [`Self::augmentation_energy`].
    /// Returns how many points changed triangle and how many of them read
    /// another gap ([`SharedInterface::renew`]).
    fn hold_interfaces(
        &mut self,
        shapes: &[Vec<Vector3<f64>>],
    ) -> Result<(usize, usize), CoupledError> {
        if !self.path.interfaces.is_some_and(|choice| choice.held) {
            return Ok((0, 0));
        }
        let (mut moved, mut stale) = (0, 0);
        for (pair, &(a, _)) in self.directed_pairs.iter().enumerate() {
            let Some(Some(interface)) = self.shared.get(pair) else {
                continue;
            };
            let Some(shape) = shapes.get(self.place[a].0) else {
                continue;
            };
            let energy = |interface: &SharedInterface| -> Result<f64, SolidError> {
                let mut gradient = vec![Vector3::zeros(); shape.len()];
                super::system::EnergyTerm::accumulate(
                    interface,
                    shape,
                    &mut gradient,
                    None,
                    Curvature::Exact,
                )
            };
            let before = energy(interface)?;
            let mut renewed = interface.clone();
            let (changed, read) = renewed.renew(shape)?;
            moved += changed;
            stale += read;
            self.augmentation_energy += energy(&renewed)? - before;
            self.shared[pair] = Some(renewed);
        }
        Ok((moved, stale))
    }

    /// The rest gap `g₀` and area of each point of each permanent interface
    /// (the first and second body of the pair), as paired; empty while
    /// there are none (round P13: on shared surfaces the gaps are zero).
    pub fn interface_rest_gaps(&self) -> Vec<InterfaceRestGaps> {
        self.shared
            .iter()
            .zip(&self.directed_pairs)
            .filter_map(|(interface, &(a, b))| {
                interface.as_ref().map(|interface| {
                    let gaps = interface
                        .points
                        .iter()
                        .map(|p| (p.rest_gap, p.area))
                        .collect();
                    (a, b, gaps)
                })
            })
            .collect()
    }

    /// The traction across each permanent interface in the present shape
    /// ([`TissuePath::interfaces`]): the first and second body of the pair
    /// and the traction at each of the first body's points on it. Empty
    /// while there are none.
    pub fn interface_tractions(
        &self,
    ) -> Result<Vec<(usize, usize, Vec<InterfaceTraction>)>, CoupledError> {
        let mut found = Vec::new();
        for (interface, &(a, b)) in self.shared.iter().zip(&self.directed_pairs) {
            let Some(interface) = interface else {
                continue;
            };
            let group = &self.groups[self.place[a].0];
            found.push((a, b, interface.tractions(&group.x)?));
        }
        Ok(found)
    }

    /// Keeps paired bodies apart against each other's reconstructed
    /// surfaces ([`SurfaceContact`]) instead of cube by cube
    /// ([`BodyContact`]). The radius of the weights of a body's surface is
    /// `radius_factor` times the square root of the mean reference area of
    /// its triangles: the same number of triangle
    /// centres within the radius on a fine surface as on a coarse one. A
    /// body that no pair presses on is left as it is.
    pub fn with_surface_pairs(mut self, radius_factor: f64) -> Self {
        let pressed: Vec<usize> = self.directed_pairs.iter().map(|&(_, b)| b).collect();
        for group in &mut self.groups {
            for (slot, &body) in group.bodies.iter().enumerate() {
                if !pressed.contains(&body) {
                    continue;
                }
                let Some(touch) = &self.bodies[body].touch else {
                    continue;
                };
                let vertices =
                    ContactSurface::new(&touch.lattice, &touch.surface, group.offsets[slot]).points;
                let reference: Vec<Vector3<f64>> = touch
                    .surface
                    .points
                    .iter()
                    .map(|point| touch.lattice.position(point, touch.lattice.nodes()))
                    .collect();
                // Every triangle, those near the body's bindings too: a
                // surface with holes where it is bound would be extended
                // past the edge of each hole by the plane of the triangles
                // beside it, and read points outside the body as inside.
                let triangles: Vec<[u32; 3]> = touch.triangles.clone();
                let areas: Vec<f64> = triangles
                    .iter()
                    .map(|corners| {
                        let [a, b, c] = corners.map(|v| reference[v as usize]);
                        0.5 * (b - a).cross(&(c - a)).norm()
                    })
                    .collect();
                let mean = areas.iter().sum::<f64>() / areas.len().max(1) as f64;
                if let Some(entry) = group.carried.get_mut(slot) {
                    *entry = Some(Carried {
                        vertices,
                        triangles,
                        areas,
                        radius: radius_factor * mean.sqrt(),
                    });
                }
            }
        }
        self
    }

    /// Keeps paired bodies apart against each other's deformed triangles
    /// ([`MeshContact`]), looking at points within `reach` (metres) of the
    /// surface pressed on. Takes the place of [`Self::with_surface_pairs`].
    pub fn with_mesh_pairs(mut self, reach: f64) -> Self {
        let pressed: Vec<usize> = self.directed_pairs.iter().map(|&(_, b)| b).collect();
        let pressing: Vec<usize> = self.directed_pairs.iter().map(|&(a, _)| a).collect();
        for group in &mut self.groups {
            for (slot, &body) in group.bodies.iter().enumerate() {
                if !pressing.contains(&body) {
                    continue;
                }
                let Some(touch) = &self.bodies[body].touch else {
                    continue;
                };
                let vertices =
                    ContactSurface::new(&touch.lattice, &touch.surface, group.offsets[slot]);
                let reference: Vec<Vector3<f64>> = touch
                    .surface
                    .points
                    .iter()
                    .map(|point| touch.lattice.position(point, touch.lattice.nodes()))
                    .collect();
                if let Some(entry) = group.samples.get_mut(slot) {
                    *entry = Some(SampleSurface::with_chord_centres(
                        &vertices,
                        &reference,
                        &touch.triangles,
                        &touch.active,
                    ));
                }
            }
            for (slot, &body) in group.bodies.iter().enumerate() {
                if !pressed.contains(&body) {
                    continue;
                }
                let Some(touch) = &self.bodies[body].touch else {
                    continue;
                };
                // Every triangle, as for the reconstructed surfaces: a
                // surface with holes where it is bound would not be closed.
                let vertices =
                    ContactSurface::new(&touch.lattice, &touch.surface, group.offsets[slot]).points;
                if let Some(entry) = group.meshes.get_mut(slot) {
                    *entry = Some((CarriedMesh::new(vertices, touch.triangles.clone()), reach));
                }
                if let Some(entry) = group.carried.get_mut(slot) {
                    *entry = None;
                }
            }
        }
        self
    }

    /// The radius of the weights of body `index`'s reconstructed surface,
    /// when other bodies press on it against that surface.
    pub fn surface_radius(&self, index: usize) -> Option<f64> {
        let &(group, slot) = self.place.get(index)?;
        self.groups[group]
            .carried
            .get(slot)?
            .as_ref()
            .map(|c| c.radius)
    }

    /// Brings every group to equilibrium from `starts`; returns the shapes
    /// and, for each group, its report and the number of halvings used.
    /// With `extrapolate`, each group starts from the shape extrapolated
    /// from its last time step.
    #[allow(clippy::type_complexity)]
    fn solve_groups(
        &self,
        kinematics: &Kinematics,
        activations: &[Vec<f64>],
        histories: Option<&[FibreHistory]>,
        starts: &[Vec<Vector3<f64>>],
        extrapolate: bool,
    ) -> Result<Solved, CoupledError> {
        #[cfg(not(target_arch = "wasm32"))]
        let setup_started = std::time::Instant::now();
        let terms: Vec<GroupTerms<'_>> = self
            .groups
            .iter()
            .map(|group| self.terms(group, kinematics))
            .collect::<Result<_, _>>()?;
        // The pressures the searches may change ([`PathOptions::semismooth`]).
        let stores: Vec<LiveStores> = match self.path.newton.semismooth {
            Some(_) => terms
                .iter()
                .map(|terms| LiveStores::new(terms, &self.directed_pairs))
                .collect(),
            None => Vec::new(),
        };
        let live: Vec<LiveTerms<'_>> = stores
            .iter()
            .zip(&terms)
            .map(|(stores, terms)| stores.terms(terms))
            .collect();
        let systems: Vec<System<'_>> = self
            .groups
            .iter()
            .zip(&terms)
            .enumerate()
            .map(|(index, (group, terms))| {
                self.system_with(group, terms, live.get(index), activations, histories)
            })
            .collect();
        let targets: Vec<Vec<(usize, Vector3<f64>)>> = self
            .groups
            .iter()
            .map(|group| self.targets(group, kinematics))
            .collect::<Result<_, _>>()?;
        let loads: Vec<Vec<Vector3<f64>>> = starts
            .iter()
            .map(|start| vec![Vector3::zeros(); start.len()])
            .collect();

        // First try every group at once, each from the shape extrapolated
        // from its last step.
        let mut shapes: Vec<Vec<Vector3<f64>>> = self
            .groups
            .iter()
            .zip(starts)
            .zip(&targets)
            .enumerate()
            .map(|(index, ((group, start), targets))| {
                let mut guess = match (&group.earlier, histories) {
                    (Some((earlier, last_step)), Some(histories))
                        if extrapolate && *last_step > 0.0 =>
                    {
                        let ratio = histories
                            .first()
                            .map_or(0.0, |history| history.time_step() / last_step);
                        start
                            .iter()
                            .zip(earlier)
                            .map(|(now, before)| now + (now - before) * ratio)
                            .collect()
                    }
                    _ => start.clone(),
                };
                // Round P19 ([`EconomyOptions::predict_start`]): the
                // tangent prediction of the bound nodes' move from there.
                if self.path.newton.economy.predict_start && extrapolate {
                    if let Some(predicted) = economy::bound_predictor(
                        &systems[index],
                        &guess,
                        targets,
                        &group.held,
                        &loads[index],
                        self.path.newton.economy.mend_start,
                    ) {
                        return predicted;
                    }
                }
                for (node, target) in targets {
                    guess[*node] = *target;
                }
                guess
            })
            .collect();
        if self.path.newton.near.observe {
            near_balance::set_bound_move(largest_move(starts, &targets));
        }
        #[cfg(not(target_arch = "wasm32"))]
        host_phases::add(Phase::Setup, setup_started);
        let first: Vec<Result<NewtonReport, SolidError>> =
            host_phases::timed(Phase::Searches, || {
                let mut problems: Vec<Problem<'_>> = systems
                    .iter()
                    .zip(shapes.iter_mut())
                    .zip(&self.groups)
                    .zip(&loads)
                    .map(|(((system, x), group), loads)| Problem {
                        system,
                        x,
                        held: &group.held,
                        loads,
                        options: self.settings.newton,
                    })
                    .collect();
                let mut guards: Vec<MutexGuard<'_, Factorisation>> =
                    self.factorisations.iter().map(lock).collect();
                let mut kept: Vec<&mut Factorisation> =
                    guards.iter_mut().map(|g| &mut **g).collect();
                minimise_each_reusing(&mut problems, &mut kept, &self.path.newton)
            });
        let mut reports = Vec::with_capacity(first.len());
        for (index, attempt) in first.into_iter().enumerate() {
            match attempt {
                Ok(report) if report.converged => reports.push((report, 0)),
                Ok(_) | Err(SolidError::Deformation { .. }) => {
                    // Start again from the shape the step began with and
                    // carry the bound nodes in halves as far as is needed,
                    // with the pressures the step began with.
                    shapes[index].clone_from(&starts[index]);
                    if let Some(stores) = stores.get(index) {
                        stores.reset(&terms[index]);
                    }
                    let mut halvings = 0;
                    let report = host_phases::timed(Phase::Searches, || {
                        self.carry(
                            index,
                            &systems[index],
                            &mut shapes[index],
                            &targets[index],
                            &loads[index],
                            self.settings.max_halvings,
                            &mut halvings,
                            true,
                        )
                    })?;
                    reports.push((report, halvings));
                }
                Err(error) => return Err(error.into()),
            }
        }
        let mut pressures = Vec::new();
        for (stores, terms) in stores.iter().zip(&terms) {
            for ((body, obstacle, _), store) in terms.obstacle.iter().zip(&stores.obstacle) {
                pressures.push(SolvedPressures::Obstacle(*body, *obstacle, store.values()));
            }
            for (pair, store) in stores.body.iter().flatten() {
                pressures.push(SolvedPressures::Pair(*pair, store.values()));
            }
        }
        Ok((shapes, reports, pressures))
    }

    /// Keeps the pressures a semismooth search ended with
    /// ([`PathOptions::semismooth`]).
    fn keep_pressures(&mut self, pressures: Vec<SolvedPressures>) {
        for solved in pressures {
            match solved {
                SolvedPressures::Obstacle(body, obstacle, values) => {
                    self.multipliers[body][obstacle] = values
                }
                SolvedPressures::Pair(pair, values) => self.pair_multipliers[pair] = values,
            }
        }
    }

    /// Moves the bound nodes of group `index` to `targets` and finds the
    /// equilibrium there, in halves when the whole move fails. `last` is
    /// false for an intermediate shape of a halved move, whose search only
    /// leads to the next ([`economy::EconomyOptions::carry_loose`]).
    #[allow(clippy::too_many_arguments)]
    fn carry(
        &self,
        index: usize,
        system: &System<'_>,
        x: &mut Vec<Vector3<f64>>,
        targets: &[(usize, Vector3<f64>)],
        loads: &[Vector3<f64>],
        halvings_left: usize,
        halvings: &mut usize,
        last: bool,
    ) -> Result<NewtonReport, CoupledError> {
        let group = &self.groups[index];
        // Round SOLVE1 ([`EconomyOptions::carry_loose`]): an intermediate
        // shape's search stops at the loose force.
        let mut options = self.settings.newton;
        if let (false, Some(loose)) = (last, self.path.newton.economy.carry_loose) {
            options.force_tolerance = options.force_tolerance.max(loose);
        }
        let before = x.clone();
        for (node, target) in targets {
            x[*node] = *target;
        }
        // Round P19 ([`EconomyOptions::predict_carry`]): from the tangent
        // prediction of the move instead.
        if self.path.newton.economy.predict_carry {
            if let Some(predicted) = economy::bound_predictor(
                system,
                &before,
                targets,
                &group.held,
                loads,
                self.path.newton.economy.mend_start,
            ) {
                *x = predicted;
            }
        }
        let depth = self.settings.max_halvings.saturating_sub(halvings_left);
        near_balance::set_origin(SearchOrigin::Halving(depth.min(255) as u8));
        if self.path.newton.near.observe {
            near_balance::set_bound_move(
                targets
                    .iter()
                    .map(|(node, target)| (before[*node] - target).norm())
                    .fold(0.0, f64::max),
            );
        }
        let outcome = match self.factorisations.get(index) {
            Some(kept) => minimise_with(
                system,
                x,
                &group.held,
                loads,
                &options,
                &self.path.newton,
                &mut lock(kept),
            ),
            None => minimise_with(
                system,
                x,
                &group.held,
                loads,
                &options,
                &self.path.newton,
                &mut Factorisation::default(),
            ),
        };
        let failure = match outcome {
            Ok(report) if report.converged => return Ok(report),
            Ok(report) => Some(report),
            Err(SolidError::Deformation { .. }) => None,
            Err(error) => return Err(error.into()),
        };
        // Halving helps only when the bound nodes have somewhere to go.
        let moved = targets
            .iter()
            .any(|(node, target)| (before[*node] - target).norm() > 0.0);
        if halvings_left == 0 || !moved {
            // Say where the search is stuck: the free node with the most
            // unbalanced force.
            let mut at = [f64::NAN; 3];
            if let Ok(state) = system.evaluate(x, None, Curvature::Exact) {
                let mut worst = 0.0;
                for (node, force) in state.gradient.iter().enumerate() {
                    for axis in 0..3 {
                        if !group.held[node][axis] && force[axis].abs() > worst {
                            worst = force[axis].abs();
                            at = [x[node].x, x[node].y, x[node].z];
                        }
                    }
                }
                // With a trace, say also what pulls on the free nodes with
                // the most unbalanced force, part by part.
                if let Some(trace) = self.trace {
                    self.trace_stalled_nodes(trace, group, system, x, &state.gradient);
                }
            }
            return Err(CoupledError::NotConverged {
                bodies: group.bodies.clone(),
                iterations: failure.map_or(0, |report| report.iterations),
                residual: failure.map_or(f64::NAN, |report| report.residual),
                at,
            });
        }
        *halvings += 1;
        let halfway: Vec<(usize, Vector3<f64>)> = targets
            .iter()
            .map(|(node, target)| (*node, (before[*node] + target) * 0.5))
            .collect();
        x.clone_from(&before);
        self.carry(
            index,
            system,
            x,
            &halfway,
            loads,
            halvings_left - 1,
            halvings,
            false,
        )?;
        self.carry(
            index,
            system,
            x,
            targets,
            loads,
            halvings_left - 1,
            halvings,
            last,
        )
    }

    /// What the tissue, in its current shape, does to the skeleton.
    fn load(
        &self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        kinematics: &Kinematics,
        activations: &[Vec<f64>],
        histories: Option<&[FibreHistory]>,
        reports: &[(NewtonReport, usize)],
    ) -> Result<TissueLoad, CoupledError> {
        let links = skeleton.link_count();
        let mut link_forces = vec![Vector6::zeros(); links];
        let mut contact_forces = vec![Vector6::zeros(); links];
        let mut bodies: Vec<Option<BodyLoad>> = (0..self.bodies.len()).map(|_| None).collect();
        let mut energy = 0.0;
        let (mut deepest_in_obstacle, mut deepest_in_body) = (0.0_f64, 0.0_f64);
        let (mut deepest_press_in_body, mut widest_tie_displacement) = (0.0_f64, 0.0_f64);
        for (index, group) in self.groups.iter().enumerate() {
            let terms = self.terms(group, kinematics)?;
            let system = self.system(group, &terms, activations, histories);
            let state = system.evaluate(&group.x, None, Curvature::Exact)?;
            energy += state.energy;
            let (solve, halvings) = reports[index];
            for (slot, &body) in group.bodies.iter().enumerate() {
                let offset = group.offsets[slot];
                // Attachments: the energy gradient at a bound node is the
                // force holding it; the tissue pulls on the link with the
                // opposite force.
                let mut attachments: Vec<AttachmentLoad> = Vec::new();
                let mut own = vec![Vector6::zeros(); links];
                for attachment in &self.bodies[body].attachments {
                    let node = offset + attachment.node;
                    let force = -state.gradient[node];
                    let at = group.x[node];
                    let spatial = kinematics.force_on_link(attachment.link, &force, &at)?;
                    link_forces[attachment.link] += spatial;
                    own[attachment.link] += spatial;
                    let arm = at - kinematics.origin(attachment.link)?;
                    let entry = match attachments
                        .iter_mut()
                        .find(|entry| entry.link == attachment.link)
                    {
                        Some(entry) => entry,
                        None => {
                            attachments.push(AttachmentLoad {
                                link: attachment.link,
                                force: Vector3::zeros(),
                                moment: Vector3::zeros(),
                                nodes: 0,
                            });
                            let last = attachments.len() - 1;
                            &mut attachments[last]
                        }
                    };
                    entry.force += force;
                    entry.moment += arm.cross(&force);
                    entry.nodes += 1;
                }
                // Tissue round T30: an anchor pulls its link at its
                // points' places; it counts with the body's attachments to
                // that link (with no bound node of its own).
                for (owner, link, term) in &terms.anchors {
                    if *owner != body {
                        continue;
                    }
                    let origin = kinematics.origin(*link)?;
                    let (mut force, mut moment) = (Vector3::zeros(), Vector3::zeros());
                    for (pull, at) in term.pulls(&group.x) {
                        let spatial = kinematics.force_on_link(*link, &pull, &at)?;
                        link_forces[*link] += spatial;
                        own[*link] += spatial;
                        force += pull;
                        moment += (at - origin).cross(&pull);
                    }
                    match attachments.iter_mut().find(|entry| entry.link == *link) {
                        Some(entry) => {
                            entry.force += force;
                            entry.moment += moment;
                        }
                        None => attachments.push(AttachmentLoad {
                            link: *link,
                            force,
                            moment,
                            nodes: 0,
                        }),
                    }
                }
                attachments.sort_by_key(|entry| entry.link);
                let mut obstacles = Vec::new();
                for (owner, obstacle, term) in &terms.obstacle {
                    if *owner != body {
                        continue;
                    }
                    let found = term.load(&group.x);
                    let link = self.obstacles[*obstacle].link;
                    // The moment is about the link's origin, so the spatial
                    // force in link coordinates is the pair turned into the
                    // link's axes.
                    let to_link = kinematics.rotation(link)?.transpose();
                    let (moment, force) = (to_link * found.moment, to_link * found.force);
                    let spatial =
                        Vector6::new(moment.x, moment.y, moment.z, force.x, force.y, force.z);
                    link_forces[link] += spatial;
                    contact_forces[link] += spatial;
                    own[link] += spatial;
                    deepest_in_obstacle = deepest_in_obstacle.max(found.deepest);
                    obstacles.push(ObstacleReaction {
                        obstacle: *obstacle,
                        force: found.force,
                        moment: found.moment,
                        deepest: found.deepest,
                        touching: found.touching,
                    });
                }
                let mut others = Vec::new();
                for (owner, other, term) in &terms.body {
                    if *owner != body {
                        continue;
                    }
                    let found = term.load(&group.x)?;
                    deepest_in_body = deepest_in_body.max(found.deepest);
                    let (press, tie) = term.press_and_tie(&group.x)?;
                    deepest_press_in_body = deepest_press_in_body.max(press);
                    widest_tie_displacement = widest_tie_displacement.max(tie);
                    others.push(BodyReaction {
                        other: *other,
                        force: found.force,
                        deepest: found.deepest,
                        touching: found.touching,
                    });
                }
                let ties = group
                    .ties
                    .iter()
                    .filter(|(from, _, _)| *from == body)
                    .map(|(_, into, tie)| {
                        let found = tie.load(&group.x);
                        TieReaction {
                            into: *into,
                            force: found.force,
                            largest_separation: found.largest_separation,
                        }
                    })
                    .collect();
                // Lane T, stage F0: a tendon that runs on as a line pulls
                // the links its path lies on.
                let mut tendons = Vec::new();
                for (line, term) in &terms.tendons {
                    if self.tendon_lines[*line].0.body != body {
                        continue;
                    }
                    let state = term.state(&group.x)?;
                    let forces = super::tendon_line::TendonTerm::link_forces(
                        &self.tendon_lines[*line].0,
                        &state,
                        kinematics,
                    )?;
                    for ((total, body_total), force) in
                        link_forces.iter_mut().zip(own.iter_mut()).zip(forces)
                    {
                        *total += force;
                        *body_total += force;
                    }
                    tendons.push(state);
                }
                bodies[body] = Some(BodyLoad {
                    attachments,
                    obstacles,
                    bodies: others,
                    ties,
                    tendons,
                    link_forces: own,
                    solve,
                    halvings,
                });
            }
        }
        Ok(TissueLoad {
            joint_forces: skeleton.generalized_force(q, &link_forces)?,
            contact_joint_forces: skeleton.generalized_force(q, &contact_forces)?,
            link_forces,
            bodies: bodies.into_iter().flatten().collect(),
            energy,
            deepest_in_obstacle,
            deepest_in_body,
            deepest_press_in_body,
            widest_tie_displacement,
        })
    }
}
