//! Ligaments as deformable bodies bound to bone, as a force element.
//!
//! A [`super::ligament::LigamentBundle`] is a line between two bone points.
//! Here each ligament is a solid of bricks ([`crate::tissue::solid::Solid`])
//! with its own fibre directions and fibre law: some of its nodes are bound
//! to bones over its footprints and move with them, the rest take the shape
//! that balances the tissue's forces, as in [`crate::tissue::attached`]. Its
//! surface may be kept out of bones ([`crate::tissue::contact`]), and part
//! of one body may be tied to the material of another (a ligament that ends
//! in another ligament, as the radial collateral ligament ends in the
//! annular ligament).
//!
//! The tissue has no mass and no rate here: in every pose of the skeleton it
//! is in the shape of least stored energy, found by the tissue's own search
//! ([`crate::tissue::newton::minimise`]) from the shape found in the last
//! pose. Each bound node pulls on its bone with minus the force that holds
//! it, and each bone the tissue presses on is pushed back by minus the
//! contact force; those are the element's forces on the links. Because the
//! free nodes are balanced, the joint forces they give are minus the
//! derivative of the stored energy with respect to the joint coordinates
//! (virtual work), which this module's tests check against a difference of
//! energies.
//!
//! # Carrying the tissue to a new pose
//!
//! The search must start from a shape with no brick inside out. When the
//! skeleton has moved far since the last pose (a statics search that jumps
//! from one flexion angle to the next) the bound nodes are carried in steps
//! of at most [`SolidLigamentSettings::largest_move`], each step solved; if a
//! step fails the number of steps is doubled, up to
//! [`SolidLigamentSettings::max_halvings`] times. Between the poses a
//! statics search compares (a step of a micrometre) the start is the last
//! balance and one search does.
//!
//! # The differences a statics search takes
//!
//! A statics search of the skeleton estimates its stiffness by moving each
//! free coordinate a little either way and asking for the forces
//! ([`ForceElement::apply_linearised`]). With
//! [`SolidLigamentSettings::linearised_probes`] the element answers those
//! from its last balance without a new search: the bound nodes are put where
//! the moved bones carry them, and the free nodes take steps of the tissue's
//! stiffness at that balance, factorised once for all the differences
//! ([`crate::tissue::newton::LinearResponse`]), until they balance to the
//! tissue search's own tolerance (three to six steps for a tenth of a
//! micrometre; the first leaves about a fiftieth of the force, so the kept
//! stiffness is not quite the tangent). If they do not within
//! [`PROBE_STEPS`], the pose is balanced in full. The differences are
//! therefore those of balanced tissue, as before, and every pose the search
//! accepts is balanced in full.

use std::sync::Mutex;

use nalgebra::{DVector, Vector3, Vector6};

use super::{add_wrench, ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState};
use crate::multibody::{Kinematics, Multibody};
use crate::tissue::contact::{
    ContactSettings, ContactSurface, ObstacleContact, RigidObstacle, Smooth,
};
use crate::tissue::coupled::LinkObstacle;
use crate::tissue::layer_contact::{
    pair, pairing_change, LayerContact, LayerFace, LayerLoad, LayerPoint, Pairing,
    PAIRING_TOLERANCE,
};
use crate::tissue::newton::{minimise_reusing, Factorisation, LinearResponse};
use crate::tissue::solid::{Curvature, NewtonOptions, NewtonReport, Solid, SolidError};
use crate::tissue::sparse::{BlockMatrix, Held};
use crate::tissue::system::{EnergyTerm, System};

/// A node of a body bound to a link of the skeleton.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Binding {
    /// Node index in the body's solid.
    pub node: usize,
    /// Link the node moves with.
    pub link: usize,
    /// The node's position in the link's frame, in metres.
    pub location: Vector3<f64>,
}

/// Part of a body's surface kept out of one obstacle.
#[derive(Clone, Debug)]
pub struct ContactPatch {
    /// Index of the obstacle in [`SolidLigaments::new`]'s list.
    pub obstacle: usize,
    /// The points, with node indices in the body's own numbering.
    pub surface: ContactSurface,
    /// The obstacle's surface moved inwards by this much, in metres: a
    /// negative value keeps the points that far outside the bone (a layer
    /// of cartilage that is not modelled as a body).
    pub offset: f64,
}

/// One ligament.
pub struct LigamentBody {
    pub name: String,
    pub solid: Solid,
    pub bindings: Vec<Binding>,
    pub contacts: Vec<ContactPatch>,
}

/// A node of one body held to a material point of another: the point that
/// lay in the same place in the reference shape, as the trilinear weights of
/// eight nodes of the other body give it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmbeddedTie {
    pub body: usize,
    pub node: usize,
    pub into: usize,
    pub nodes: [usize; 8],
    pub weights: [f64; 8],
    /// Area of surface the node stands for, in square metres.
    pub area: f64,
}

/// One body's articular face pressed on another's: a layer of joint
/// cartilage on the layer of the opposite bone
/// ([`crate::tissue::layer_contact`]). Node indices are each body's own.
#[derive(Clone, Debug, PartialEq)]
pub struct LayerContactSpec {
    pub name: String,
    /// The body whose points press, and the points.
    pub slave: usize,
    pub points: Vec<LayerPoint>,
    /// The body whose face is pressed on, and the face.
    pub master: usize,
    pub face: LayerFace,
    /// Penalty, in pascals per metre of overlap.
    pub stiffness: f64,
    /// Points further than this from the face are not paired, in metres.
    pub reach: f64,
}

/// How the bodies are solved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolidLigamentSettings {
    pub newton: NewtonOptions,
    /// Penalty between tissue and bone, in pascals per metre of penetration.
    pub contact_stiffness: f64,
    /// Stiffness of the ties between bodies, in pascals per metre of separation.
    pub tie_stiffness: f64,
    /// Longest a bound node is carried in one step to a new pose, in metres.
    pub largest_move: f64,
    pub max_halvings: usize,
    /// Whether the forces for a statics search's differences come from the
    /// last balance's stiffness (see the module description) instead of a
    /// search in every moved pose.
    pub linearised_probes: bool,
}

impl Default for SolidLigamentSettings {
    fn default() -> Self {
        Self {
            newton: NewtonOptions {
                // A micronewton: well below the out-of-balance force a
                // statics search of the skeleton accepts (10 µN for a slide
                // at its default tolerance), and above the floor that
                // rounding leaves on the elbow's seven bodies (the search
                // stalled at 0.25 µN with a tenth of a micronewton asked,
                // round 2).
                force_tolerance: 1e-6,
                // Enough for the slow end of a search, not a cap that ends
                // one still converging: with the thinner bodies of
                // modelling round M-B the search at the elbow's rest at 60°
                // was still converging after 200 iterations (3.3 µN left)
                // and reached its tolerance with more. A search that
                // converges stops at its tolerance, so the limit changes
                // no result that 200 iterations reached.
                max_iterations: 1000,
                linear_tolerance: 1e-10,
                max_linear_iterations: 20_000,
            },
            contact_stiffness: 1e11,
            tie_stiffness: 1e12,
            largest_move: 1e-3,
            max_halvings: 4,
            linearised_probes: true,
        }
    }
}

/// What the bodies were doing at the last pose solved.
#[derive(Clone, Debug)]
pub struct SolidLigamentState {
    pub q: DVector<f64>,
    /// Node positions of every body, in world coordinates.
    pub positions: Vec<Vec<Vector3<f64>>>,
    /// Force each body applies to each link through its bindings, in world
    /// coordinates, by link index (zero for links it is not bound to).
    pub binding_forces: Vec<Vec<Vector3<f64>>>,
    /// Force each body applies to each obstacle it touches, world coordinates.
    pub contact_forces: Vec<Vec<Vector3<f64>>>,
    /// Wrench each body applies to each link through its bindings and its
    /// contacts, by link index, in the form [`ForceElement::apply`] adds
    /// them (moment then force, in the link's frame): the body's own share
    /// of the element's joint forces, by
    /// [`Multibody::generalized_force`].
    pub wrenches: Vec<Vec<Vector6<f64>>>,
    /// What each contact between layers is doing
    /// ([`SolidLigaments::with_layer_contacts`]), by name.
    pub layer_loads: Vec<(String, LayerLoad)>,
    /// Stored energy of the tissue and its contacts and ties, in joules.
    pub energy: f64,
    pub solve: NewtonReport,
    /// Steps the last change of pose was carried in.
    pub steps: usize,
}

struct Cache {
    q: DVector<f64>,
    x: Vec<Vector3<f64>>,
    last: Option<SolidLigamentState>,
    /// The direct solver's analysis, kept from one balance to the next: the
    /// bodies' pattern does not change between poses.
    factorisation: Factorisation,
    /// The pairing of every contact between layers at `x`.
    pairings: Vec<Vec<Option<Pairing>>>,
    /// The tissue's stiffness at `x` in pose `q`, factorised for the
    /// differences of a statics search; dropped whenever `x` changes.
    response: Option<LinearResponse>,
}

/// Ligament bodies bound to a skeleton; see the module description.
pub struct SolidLigaments {
    name: String,
    bodies: Vec<LigamentBody>,
    obstacles: Vec<LinkObstacle>,
    ties: NodeTies,
    /// First node of each body in the numbering of all bodies together.
    offsets: Vec<usize>,
    /// Contact patches with node indices in that numbering.
    patches: Vec<(usize, ContactPatch)>,
    held: Vec<Held>,
    /// Contacts between layers, with node indices in the numbering of all
    /// bodies together.
    layers: Vec<LayerContactSpec>,
    pub settings: SolidLigamentSettings,
    cache: Mutex<Cache>,
}

/// Rounds of pairing again and balancing a contact between layers may take
/// in one pose (see [`crate::tissue::layer_contact`]).
const PAIRING_ROUNDS: usize = 12;

/// Steps of the last balance's stiffness a difference of a statics search
/// may take before it is balanced in full instead.
const PROBE_STEPS: usize = 12;

impl std::fmt::Debug for SolidLigaments {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SolidLigaments")
            .field("name", &self.name)
            .field(
                "bodies",
                &self
                    .bodies
                    .iter()
                    .map(|body| &body.name)
                    .collect::<Vec<_>>(),
            )
            .field("obstacles", &self.obstacles.len())
            .finish()
    }
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum SolidLigamentError {
    #[error("body `{body}`: node {node} is out of range ({count} nodes)")]
    UnknownNode {
        body: String,
        node: usize,
        count: usize,
    },
    #[error("body `{body}`: node {node} is bound twice")]
    BoundTwice { body: String, node: usize },
    #[error("body `{body}`: a contact names obstacle {obstacle}, but there are {count}")]
    UnknownObstacle {
        body: String,
        obstacle: usize,
        count: usize,
    },
    #[error("a tie names body {body}, but there are {count}")]
    UnknownBody { body: usize, count: usize },
    #[error("the starting pose has {found} coordinates; the skeleton has {expected}")]
    WrongPose { expected: usize, found: usize },
    #[error("contact `{name}`: {message}")]
    Layer { name: String, message: String },
}

/// Zero-length springs between a node and a material point of another body.
struct NodeTies {
    /// In the numbering of all bodies: the node, the eight nodes and weights
    /// of the point, and `k A`.
    ties: Vec<(usize, [usize; 8], [f64; 8], f64)>,
}

impl NodeTies {
    fn separation(
        &self,
        tie: &(usize, [usize; 8], [f64; 8], f64),
        x: &[Vector3<f64>],
    ) -> Vector3<f64> {
        let (node, nodes, weights, _) = tie;
        let mut point = Vector3::zeros();
        for (other, weight) in nodes.iter().zip(weights) {
            point += x[*other] * *weight;
        }
        x[*node] - point
    }
}

impl EnergyTerm for NodeTies {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let mut energy = 0.0;
        for tie in &self.ties {
            let (node, nodes, weights, k) = *tie;
            let gap = self.separation(tie, x);
            energy += 0.5 * k * gap.norm_squared();
            gradient[node] += gap * k;
            for (other, weight) in nodes.iter().zip(&weights) {
                gradient[*other] -= gap * (k * weight);
            }
            if let Some(matrix) = stiffness.as_deref_mut() {
                // The tie is linear in the nodes: its second derivative is
                // k cᵢ cⱼ I with c = 1 for the node and −w for the others.
                let mut members = vec![(node, 1.0)];
                members.extend(nodes.iter().zip(&weights).map(|(n, w)| (*n, -*w)));
                for &(row, a) in &members {
                    for &(column, b) in &members {
                        matrix.add(row, column, &(nalgebra::Matrix3::identity() * (k * a * b)));
                    }
                }
            }
        }
        Ok(energy)
    }
}

impl SolidLigaments {
    /// Binds `bodies` to a skeleton carrying `obstacles`, with `ties`
    /// between them. `start` is the skeleton pose in which every body has
    /// its reference shape (the pose its mesh was drawn in).
    pub fn new(
        name: impl Into<String>,
        bodies: Vec<LigamentBody>,
        obstacles: Vec<LinkObstacle>,
        ties: &[EmbeddedTie],
        start: DVector<f64>,
        settings: SolidLigamentSettings,
    ) -> Result<Self, SolidLigamentError> {
        let mut offsets = Vec::with_capacity(bodies.len());
        let mut x = Vec::new();
        let mut held = Vec::new();
        let mut patches = Vec::new();
        for (index, body) in bodies.iter().enumerate() {
            let offset = x.len();
            offsets.push(offset);
            let count = body.solid.node_count();
            x.extend_from_slice(body.solid.reference());
            let mut flags = vec![[false; 3]; count];
            for binding in &body.bindings {
                let flag =
                    flags
                        .get_mut(binding.node)
                        .ok_or_else(|| SolidLigamentError::UnknownNode {
                            body: body.name.clone(),
                            node: binding.node,
                            count,
                        })?;
                if flag[0] {
                    return Err(SolidLigamentError::BoundTwice {
                        body: body.name.clone(),
                        node: binding.node,
                    });
                }
                *flag = [true; 3];
            }
            held.extend(flags);
            for patch in &body.contacts {
                if patch.obstacle >= obstacles.len() {
                    return Err(SolidLigamentError::UnknownObstacle {
                        body: body.name.clone(),
                        obstacle: patch.obstacle,
                        count: obstacles.len(),
                    });
                }
                let mut shifted = patch.clone();
                for point in &mut shifted.surface.points {
                    for node in &mut point.nodes {
                        if *node >= count {
                            return Err(SolidLigamentError::UnknownNode {
                                body: body.name.clone(),
                                node: *node,
                                count,
                            });
                        }
                        *node += offset;
                    }
                }
                patches.push((index, shifted));
            }
        }
        let mut list = Vec::with_capacity(ties.len());
        for tie in ties {
            for body in [tie.body, tie.into] {
                if body >= bodies.len() {
                    return Err(SolidLigamentError::UnknownBody {
                        body,
                        count: bodies.len(),
                    });
                }
            }
            let (from, into) = (offsets[tie.body], offsets[tie.into]);
            list.push((
                from + tie.node,
                tie.nodes.map(|node| into + node),
                tie.weights,
                settings.tie_stiffness * tie.area,
            ));
        }
        Ok(Self {
            name: name.into(),
            bodies,
            obstacles,
            ties: NodeTies { ties: list },
            offsets,
            patches,
            held,
            layers: Vec::new(),
            settings,
            cache: Mutex::new(Cache {
                q: start,
                x,
                last: None,
                factorisation: Factorisation::default(),
                pairings: Vec::new(),
                response: None,
            }),
        })
    }

    /// The bodies with contacts between their faces (layers of cartilage),
    /// paired in the bodies' reference shapes.
    pub fn with_layer_contacts(
        mut self,
        contacts: Vec<LayerContactSpec>,
    ) -> Result<Self, SolidLigamentError> {
        let mut shifted = Vec::with_capacity(contacts.len());
        for mut contact in contacts {
            let failed = |message: &str| SolidLigamentError::Layer {
                name: contact.name.clone(),
                message: message.into(),
            };
            let (Some(&slave), Some(&master)) = (
                self.offsets.get(contact.slave),
                self.offsets.get(contact.master),
            ) else {
                return Err(failed("names a body the element does not have"));
            };
            let count = |body: usize| self.bodies[body].solid.node_count();
            if contact.face.nodes.len() != contact.face.rows * contact.face.columns {
                return Err(failed("the face's grid does not match its nodes"));
            }
            if contact
                .points
                .iter()
                .any(|p| p.node >= count(contact.slave))
                || contact
                    .face
                    .nodes
                    .iter()
                    .any(|&n| n >= count(contact.master))
            {
                return Err(failed("a node is out of range"));
            }
            for point in &mut contact.points {
                point.node += slave;
            }
            for node in &mut contact.face.nodes {
                *node += master;
            }
            shifted.push(contact);
        }
        let name = self.name.clone();
        let cache = self
            .cache
            .get_mut()
            .map_err(|_| SolidLigamentError::Layer {
                name,
                message: "the cache is unusable".into(),
            })?;
        cache.pairings = shifted
            .iter()
            .map(|contact| {
                pair(
                    &contact.face,
                    &contact.points,
                    &cache.x,
                    None,
                    contact.reach,
                )
            })
            .collect();
        self.layers = shifted;
        Ok(self)
    }

    pub fn bodies(&self) -> &[LigamentBody] {
        &self.bodies
    }

    /// Index of the body called `name`.
    pub fn body(&self, name: &str) -> Option<usize> {
        self.bodies.iter().position(|body| body.name == name)
    }

    /// What the bodies were doing in the last pose solved.
    pub fn last_state(&self) -> Option<SolidLigamentState> {
        self.cache.lock().ok().and_then(|cache| cache.last.clone())
    }

    /// The contact terms with the skeleton in pose `kinematics`.
    fn contact_terms<'a>(
        &'a self,
        kinematics: &Kinematics,
    ) -> Result<Vec<(usize, usize, Smooth<ObstacleContact<'a>>)>, ElementError> {
        let mut terms = Vec::with_capacity(self.patches.len());
        for (body, patch) in &self.patches {
            let carried = &self.obstacles[patch.obstacle];
            terms.push((
                *body,
                patch.obstacle,
                Smooth(ObstacleContact {
                    surface: &patch.surface,
                    obstacle: RigidObstacle {
                        distance: &carried.distance,
                        rotation: *kinematics.rotation(carried.link)?,
                        translation: *kinematics.origin(carried.link)?,
                    },
                    settings: ContactSettings {
                        stiffness: self.settings.contact_stiffness,
                        offset: patch.offset,
                    },
                }),
            ));
        }
        Ok(terms)
    }

    /// Where every bound node is in pose `kinematics`, in the numbering of
    /// all bodies.
    fn targets(&self, kinematics: &Kinematics) -> Result<Vec<(usize, Vector3<f64>)>, ElementError> {
        let mut targets = Vec::new();
        for (body, offset) in self.bodies.iter().zip(&self.offsets) {
            for binding in &body.bindings {
                targets.push((
                    offset + binding.node,
                    kinematics.point(binding.link, &binding.location)?,
                ));
            }
        }
        Ok(targets)
    }

    /// One balance of the tissue with the skeleton in pose `kinematics`,
    /// starting from `x`.
    fn balance(
        &self,
        kinematics: &Kinematics,
        x: &mut [Vector3<f64>],
        factorisation: &mut Factorisation,
        pairings: &mut Vec<Vec<Option<Pairing>>>,
    ) -> Result<NewtonReport, String> {
        for (node, target) in self.targets(kinematics).map_err(|e| e.to_string())? {
            x[node] = target;
        }
        let terms = self.contact_terms(kinematics).map_err(|e| e.to_string())?;
        let loads = vec![Vector3::zeros(); x.len()];
        // With contacts between layers: paired again and balanced again
        // until a balance starts in balance with its pairing.
        let rounds = if self.layers.is_empty() {
            1
        } else {
            PAIRING_ROUNDS
        };
        let mut last = None;
        if !self.layers.is_empty() {
            *pairings = self
                .layers
                .iter()
                .zip(pairings.iter())
                .map(|(contact, previous)| {
                    pair(
                        &contact.face,
                        &contact.points,
                        x,
                        Some(previous),
                        contact.reach,
                    )
                })
                .collect();
        }
        for _ in 0..rounds {
            let layer_terms: Vec<LayerContact<'_>> = self
                .layers
                .iter()
                .zip(pairings.iter())
                .map(|(contact, pairing)| LayerContact {
                    points: &contact.points,
                    face: &contact.face,
                    pairing,
                    stiffness: contact.stiffness,
                    offset: 0.0,
                })
                .collect();
            let mut system = System::new();
            let activations = [0.0];
            for body in &self.bodies {
                system.add_body(&body.solid, &activations, None);
            }
            for (_, _, term) in &terms {
                system.add_term(term);
            }
            if !self.ties.ties.is_empty() {
                system.add_term(&self.ties);
            }
            for term in &layer_terms {
                system.add_term(term);
            }
            let report = minimise_reusing(
                &system,
                x,
                &self.held,
                &loads,
                &self.settings.newton,
                factorisation,
            )
            .map_err(|e| e.to_string())?;
            if !report.converged {
                return Err(format!(
                    "the tissue did not balance: {} iterations left {:.3e} N",
                    report.iterations, report.residual
                ));
            }
            last = Some(report);
            if self.layers.is_empty() {
                break;
            }
            // Paired again in the shape found; balanced again unless the
            // new pairing moves no overlap by more than the tolerance.
            let fresh: Vec<Vec<Option<Pairing>>> = self
                .layers
                .iter()
                .zip(pairings.iter())
                .map(|(contact, previous)| {
                    pair(
                        &contact.face,
                        &contact.points,
                        x,
                        Some(previous),
                        contact.reach,
                    )
                })
                .collect();
            let change = layer_terms
                .iter()
                .zip(&fresh)
                .map(|(term, new)| pairing_change(term, new, x))
                .fold(0.0, f64::max);
            drop(layer_terms);
            if change < PAIRING_TOLERANCE {
                break;
            }
            *pairings = fresh;
        }
        last.ok_or_else(|| "no balance was tried".into())
    }

    /// The system of every body with the terms given: contacts with bone,
    /// the ties, and the contacts between layers.
    fn system<'s>(
        &'s self,
        terms: &'s [(usize, usize, Smooth<ObstacleContact<'s>>)],
        layer_terms: &'s [LayerContact<'s>],
    ) -> System<'s> {
        /// The bodies are passive.
        const ACTIVATIONS: [f64; 1] = [0.0];
        let mut system = System::new();
        for body in &self.bodies {
            system.add_body(&body.solid, &ACTIVATIONS, None);
        }
        for (_, _, term) in terms {
            system.add_term(term);
        }
        if !self.ties.ties.is_empty() {
            system.add_term(&self.ties);
        }
        for term in layer_terms {
            system.add_term(term);
        }
        system
    }

    /// The contacts between layers with the given pairing.
    fn layer_terms<'s>(&'s self, pairings: &'s [Vec<Option<Pairing>>]) -> Vec<LayerContact<'s>> {
        self.layers
            .iter()
            .zip(pairings)
            .map(|(contact, pairing)| LayerContact {
                points: &contact.points,
                face: &contact.face,
                pairing,
                stiffness: contact.stiffness,
                offset: 0.0,
            })
            .collect()
    }

    /// The forces in pose `state`, balanced from the last balance with its
    /// kept stiffness (see the module description); `None` when there is no
    /// balance to answer from, its stiffness cannot be factorised, or the
    /// steps do not balance the tissue.
    fn linearised(
        &self,
        state: &SkeletonState<'_>,
        forces: &mut [Vector6<f64>],
    ) -> Result<Option<ElementLoad>, ElementError> {
        let failed = |message: String| ElementError::Tissue {
            element: self.name.clone(),
            message,
        };
        let mut guard = self
            .cache
            .lock()
            .map_err(|_| failed("the tissue's state was left unusable by a failed solve".into()))?;
        let cache = &mut *guard;
        let Some(last) = &cache.last else {
            return Ok(None);
        };
        if cache.q.len() != state.q.len() {
            return Ok(None);
        }
        let report = (last.solve, last.steps);
        let loads = vec![Vector3::zeros(); cache.x.len()];
        if cache.response.is_none() {
            let kinematics = state.skeleton.kinematics(&cache.q)?;
            let terms = self.contact_terms(&kinematics)?;
            let layer_terms = self.layer_terms(&cache.pairings);
            let system = self.system(&terms, &layer_terms);
            // A stiffness that cannot be formed leaves the full balance.
            cache.response =
                LinearResponse::at(&system, &cache.x, &self.held, &mut cache.factorisation)
                    .ok()
                    .flatten();
        }
        let Some(response) = &cache.response else {
            return Ok(None);
        };
        let mut x = cache.x.clone();
        for (node, target) in self.targets(state.kinematics)? {
            x[node] = target;
        }
        let terms = self.contact_terms(state.kinematics)?;
        let layer_terms = self.layer_terms(&cache.pairings);
        let system = self.system(&terms, &layer_terms);
        // Steps of the kept stiffness until the tissue is in balance to the
        // search's own tolerance: the kept stiffness is not quite the
        // tangent (a step leaves a fiftieth or so of the force), so one step
        // is not enough for the differences of a statics search.
        let mut balanced = false;
        for _ in 0..PROBE_STEPS {
            // A step that fails (a brick turned inside out) leaves the full
            // balance too.
            let Ok(left) = response.respond(&system, &mut x, &self.held, &loads) else {
                break;
            };
            if left <= self.settings.newton.force_tolerance {
                balanced = true;
                break;
            }
        }
        if !balanced {
            return Ok(None);
        }
        drop(system);
        drop(layer_terms);
        let found = self.loads(
            state.skeleton,
            state.q,
            state.kinematics,
            (&x, &cache.pairings),
            forces,
            report,
        )?;
        Ok(Some(ElementLoad {
            energy: found.energy,
            dissipation: 0.0,
        }))
    }

    /// Carries the tissue from the cached pose to `q` and balances it there.
    fn solve_at(
        &self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        cache: &mut Cache,
    ) -> Result<(NewtonReport, usize), ElementError> {
        let failed = |message: String| ElementError::Tissue {
            element: self.name.clone(),
            message,
        };
        if cache.q.len() != q.len() {
            return Err(failed(format!(
                "the pose has {} coordinates; the tissue was started with {}",
                q.len(),
                cache.q.len()
            )));
        }
        let kinematics = skeleton.kinematics(q)?;
        let farthest = self
            .targets(&kinematics)?
            .iter()
            .map(|(node, target)| (target - cache.x[*node]).norm())
            .fold(0.0, f64::max);
        let mut steps = ((farthest / self.settings.largest_move).ceil() as usize).max(1);
        let mut last_error = String::new();
        for _ in 0..=self.settings.max_halvings {
            let mut x = cache.x.clone();
            let mut pairings = cache.pairings.clone();
            let mut outcome = Ok(None);
            for step in 1..=steps {
                let fraction = step as f64 / steps as f64;
                let between = &cache.q + (q - &cache.q) * fraction;
                let kinematics = skeleton.kinematics(&between)?;
                match self.balance(&kinematics, &mut x, &mut cache.factorisation, &mut pairings) {
                    Ok(report) => outcome = Ok(Some(report)),
                    Err(error) => {
                        outcome = Err(error);
                        break;
                    }
                }
            }
            match outcome {
                Ok(Some(report)) => {
                    cache.x = x;
                    cache.pairings = pairings;
                    cache.q = q.clone();
                    cache.response = None;
                    return Ok((report, steps));
                }
                Ok(None) => last_error = "no step was taken".into(),
                Err(error) => last_error = error,
            }
            steps *= 2;
        }
        Err(failed(last_error))
    }

    /// The forces of the tissue on the links in pose `q` with the tissue in
    /// shape `x`, and the record of that state.
    fn loads(
        &self,
        skeleton: &Multibody,
        q: &DVector<f64>,
        kinematics: &Kinematics,
        (x, pairings): (&[Vector3<f64>], &[Vec<Option<Pairing>>]),
        forces: &mut [Vector6<f64>],
        (solve, steps): (NewtonReport, usize),
    ) -> Result<SolidLigamentState, ElementError> {
        let failed = |message: String| ElementError::Tissue {
            element: self.name.clone(),
            message,
        };
        let terms = self.contact_terms(kinematics)?;
        let mut system = System::new();
        let activations = [0.0];
        for body in &self.bodies {
            system.add_body(&body.solid, &activations, None);
        }
        for (_, _, term) in &terms {
            system.add_term(term);
        }
        if !self.ties.ties.is_empty() {
            system.add_term(&self.ties);
        }
        let layer_terms: Vec<LayerContact<'_>> = self
            .layers
            .iter()
            .zip(pairings)
            .map(|(contact, pairing)| LayerContact {
                points: &contact.points,
                face: &contact.face,
                pairing,
                stiffness: contact.stiffness,
                offset: 0.0,
            })
            .collect();
        for term in &layer_terms {
            system.add_term(term);
        }
        let evaluation = system
            .evaluate(x, None, Curvature::Exact)
            .map_err(|e| failed(e.to_string()))?;
        let links = skeleton.link_count();
        let mut binding_forces = vec![vec![Vector3::zeros(); links]; self.bodies.len()];
        let mut wrenches = vec![vec![Vector6::zeros(); links]; self.bodies.len()];
        for (((body, offset), record), wrench) in self
            .bodies
            .iter()
            .zip(&self.offsets)
            .zip(binding_forces.iter_mut())
            .zip(wrenches.iter_mut())
        {
            for binding in &body.bindings {
                let node = offset + binding.node;
                // The energy's derivative at a held node is the force that
                // holds it; the tissue pulls on the bone with the opposite.
                let force = -evaluation.gradient[node];
                let moment = x[node].cross(&force);
                add_wrench(kinematics, binding.link, &force, &moment, forces)?;
                add_wrench(kinematics, binding.link, &force, &moment, wrench)?;
                if let Some(entry) = record.get_mut(binding.link) {
                    *entry += force;
                }
            }
        }
        let mut contact_forces =
            vec![vec![Vector3::zeros(); self.obstacles.len()]; self.bodies.len()];
        for (body, obstacle, term) in &terms {
            let load = term.load(x);
            let link = self.obstacles[*obstacle].link;
            let moment = load.moment + load.about.cross(&load.force);
            add_wrench(kinematics, link, &load.force, &moment, forces)?;
            if let Some(wrench) = wrenches.get_mut(*body) {
                add_wrench(kinematics, link, &load.force, &moment, wrench)?;
            }
            if let Some(entry) = contact_forces
                .get_mut(*body)
                .and_then(|row| row.get_mut(*obstacle))
            {
                *entry += load.force;
            }
        }
        Ok(SolidLigamentState {
            q: q.clone(),
            positions: self
                .bodies
                .iter()
                .zip(&self.offsets)
                .map(|(body, offset)| x[*offset..offset + body.solid.node_count()].to_vec())
                .collect(),
            binding_forces,
            contact_forces,
            wrenches,
            layer_loads: self
                .layers
                .iter()
                .zip(&layer_terms)
                .map(|(contact, term)| (contact.name.clone(), term.load(x)))
                .collect(),
            energy: evaluation.energy,
            solve,
            steps,
        })
    }
}

impl ForceElement for SolidLigaments {
    fn name(&self) -> &str {
        &self.name
    }

    fn kind(&self) -> ElementKind {
        ElementKind::Ligament
    }

    fn apply(
        &self,
        state: &SkeletonState<'_>,
        forces: &mut [Vector6<f64>],
    ) -> Result<ElementLoad, ElementError> {
        let mut cache = self.cache.lock().map_err(|_| ElementError::Tissue {
            element: self.name.clone(),
            message: "the tissue's state was left unusable by a failed solve".into(),
        })?;
        let solved = self.solve_at(state.skeleton, state.q, &mut cache)?;
        let x = cache.x.clone();
        let pairings = cache.pairings.clone();
        let found = self.loads(
            state.skeleton,
            state.q,
            state.kinematics,
            (&x, &pairings),
            forces,
            solved,
        )?;
        let energy = found.energy;
        cache.last = Some(found);
        Ok(ElementLoad {
            energy,
            dissipation: 0.0,
        })
    }

    fn apply_linearised(
        &self,
        state: &SkeletonState<'_>,
        forces: &mut [Vector6<f64>],
    ) -> Result<ElementLoad, ElementError> {
        if self.settings.linearised_probes {
            // Forces are added only once an answer is certain.
            let mut found = vec![Vector6::zeros(); forces.len()];
            if let Some(load) = self.linearised(state, &mut found)? {
                for (total, force) in forces.iter_mut().zip(&found) {
                    *total += force;
                }
                return Ok(load);
            }
        }
        self.apply(state, forces)
    }
}

#[cfg(test)]
mod tests {
    use nalgebra::Matrix3;

    use super::*;
    use crate::multibody::{Joint, LinkSpec};
    use crate::tissue::solid::Material;
    use crate::tissue::weiss_maker::WeissMaker;

    /// Two links: a fixed base and an arm turning about z through the
    /// origin, then sliding along x; a block of ligament tissue spans the gap
    /// between a footprint on the base and one on the arm.
    fn scene() -> (Multibody, SolidLigaments) {
        let base = LinkSpec {
            name: "base".into(),
            parent: None,
            joint: Joint::Prismatic { axis: Vector3::y() },
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: Vector3::zeros(),
            mass: 1.0,
            com: Vector3::zeros(),
            inertia_about_com: Matrix3::identity() * 1e-3,
        };
        let turn = LinkSpec {
            name: "turn".into(),
            parent: Some(0),
            joint: Joint::Revolute { axis: Vector3::z() },
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: Vector3::zeros(),
            mass: 0.0,
            com: Vector3::zeros(),
            inertia_about_com: Matrix3::zeros(),
        };
        let arm = LinkSpec {
            name: "arm".into(),
            parent: Some(1),
            joint: Joint::Prismatic { axis: Vector3::x() },
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: Vector3::zeros(),
            mass: 1.0,
            com: Vector3::new(0.02, 0.0, 0.0),
            inertia_about_com: Matrix3::identity() * 1e-3,
        };
        let skeleton = match Multibody::new(&[base, turn, arm], Vector3::zeros()) {
            Ok(skeleton) => skeleton,
            Err(error) => panic!("{error}"),
        };
        let law = WeissMaker::knee_mcl().with_fibre_scale(0.2);
        let material: Material = match law.material(1.02) {
            Ok(material) => material,
            Err(error) => panic!("{error}"),
        };
        let size = Vector3::new(10e-3, 3e-3, 1.5e-3);
        let origin = Vector3::new(-2e-3, 5e-3, 0.0);
        let solid = match Solid::block(origin, size, [5, 2, 2], material, Vector3::x()) {
            Ok(solid) => solid,
            Err(error) => panic!("{error}"),
        };
        let mut bindings = Vec::new();
        for (node, at) in solid.reference().iter().enumerate() {
            let local = at.x - origin.x;
            if local < 2.5e-3 {
                bindings.push(Binding {
                    node,
                    link: 0,
                    location: *at,
                });
            } else if local > size.x - 2.5e-3 {
                bindings.push(Binding {
                    node,
                    link: 2,
                    location: *at,
                });
            }
        }
        let body = LigamentBody {
            name: "block".into(),
            solid,
            bindings,
            contacts: Vec::new(),
        };
        let ligaments = match SolidLigaments::new(
            "test",
            vec![body],
            Vec::new(),
            &[],
            DVector::zeros(3),
            SolidLigamentSettings::default(),
        ) {
            Ok(ligaments) => ligaments,
            Err(error) => panic!("{error}"),
        };
        (skeleton, ligaments)
    }

    fn joint_forces_and_energy(
        skeleton: &Multibody,
        ligaments: &SolidLigaments,
        q: &DVector<f64>,
    ) -> (DVector<f64>, f64) {
        let kinematics = match skeleton.kinematics(q) {
            Ok(kinematics) => kinematics,
            Err(error) => panic!("{error}"),
        };
        let state = SkeletonState {
            skeleton,
            q,
            kinematics: &kinematics,
            motion: None,
        };
        let mut forces = vec![Vector6::zeros(); skeleton.link_count()];
        let load = match ligaments.apply(&state, &mut forces) {
            Ok(load) => load,
            Err(error) => panic!("{error}"),
        };
        match skeleton.generalized_force(q, &forces) {
            Ok(joint) => (joint, load.energy),
            Err(error) => panic!("{error}"),
        }
    }

    #[test]
    fn the_joint_forces_are_minus_the_derivative_of_the_stored_energy() {
        let (skeleton, ligaments) = scene();
        let q = DVector::from_vec(vec![0.0, 0.08, 0.4e-3]);
        let (joint, _) = joint_forces_and_energy(&skeleton, &ligaments, &q);
        // The bodies' own wrenches add up to the element's.
        let Some(state) = ligaments.last_state() else {
            panic!("no state was kept");
        };
        let mut summed = DVector::zeros(3);
        for wrench in &state.wrenches {
            match skeleton.generalized_force(&q, wrench) {
                Ok(share) => summed += share,
                Err(error) => panic!("{error}"),
            }
        }
        assert!((summed - &joint).amax() < 1e-9 * joint.amax().max(1e-3));
        for coordinate in 0..3 {
            let step = if coordinate == 1 { 1e-5 } else { 1e-6 };
            let (mut plus, mut minus) = (q.clone(), q.clone());
            plus[coordinate] += step;
            minus[coordinate] -= step;
            let (_, above) = joint_forces_and_energy(&skeleton, &ligaments, &plus);
            let (_, below) = joint_forces_and_energy(&skeleton, &ligaments, &minus);
            let numeric = -(above - below) / (2.0 * step);
            assert!(
                (numeric - joint[coordinate]).abs() < 1e-4 * joint.amax().max(1e-3),
                "coordinate {coordinate}: −dE/dq {numeric} against {}",
                joint[coordinate]
            );
        }
        // Pulled straight out, the tissue pulls the arm back along x.
        let straight = DVector::from_vec(vec![0.0, 0.0, 0.4e-3]);
        let (pulled, _) = joint_forces_and_energy(&skeleton, &ligaments, &straight);
        assert!(pulled[2] < 0.0, "{pulled}");
        // Action equals reaction: moving the whole skeleton (the base's
        // slide) costs nothing.
        assert!(joint[0].abs() < 1e-6 * joint.amax());
    }

    /// The element's joint forces in pose `q`, by `apply` or by
    /// `apply_linearised`.
    fn joint_forces(
        skeleton: &Multibody,
        ligaments: &SolidLigaments,
        q: &DVector<f64>,
        linearised: bool,
    ) -> DVector<f64> {
        let kinematics = match skeleton.kinematics(q) {
            Ok(kinematics) => kinematics,
            Err(error) => panic!("{error}"),
        };
        let state = SkeletonState {
            skeleton,
            q,
            kinematics: &kinematics,
            motion: None,
        };
        let mut forces = vec![Vector6::zeros(); skeleton.link_count()];
        let applied = if linearised {
            ligaments.apply_linearised(&state, &mut forces)
        } else {
            ligaments.apply(&state, &mut forces)
        };
        if let Err(error) = applied {
            panic!("{error}");
        }
        match skeleton.generalized_force(q, &forces) {
            Ok(joint) => joint,
            Err(error) => panic!("{error}"),
        }
    }

    #[test]
    fn the_linearised_forces_give_the_stiffness_of_full_balances() {
        // The stiffness a statics search estimates by central differences
        // (steps of a tenth of a micrometre and five microradians, as the
        // elbow's search takes), from the linearised forces about one
        // balance and from a full balance in every moved pose.
        let (skeleton, ligaments) = scene();
        let (_, full) = scene();
        let q = DVector::from_vec(vec![0.0, 0.08, 0.4e-3]);
        let at = joint_forces(&skeleton, &ligaments, &q, false);
        let _ = joint_forces(&skeleton, &full, &q, false);
        let before = ligaments.last_state().map(|state| state.positions);
        let mut largest: f64 = 0.0;
        let mut worst: f64 = 0.0;
        for coordinate in 1..3 {
            let step = if coordinate == 1 { 5e-6 } else { 1e-7 };
            let mut column = [DVector::zeros(3), DVector::zeros(3)];
            for (index, linearised) in [true, false].into_iter().enumerate() {
                let model = if linearised { &ligaments } else { &full };
                let (mut plus, mut minus) = (q.clone(), q.clone());
                plus[coordinate] += step;
                minus[coordinate] -= step;
                let above = joint_forces(&skeleton, model, &plus, linearised);
                let below = joint_forces(&skeleton, model, &minus, linearised);
                column[index] = -(above - below) / (2.0 * step);
            }
            largest = largest.max(column[1].amax());
            worst = worst.max((&column[0] - &column[1]).amax());
        }
        assert!(largest > 0.0);
        assert!(
            worst < 1e-3 * largest,
            "linearised and full differences differ by {worst:e} (largest {largest:e})"
        );
        // The linearised answers leave the element as it was: the same
        // balance and the same forces at `q`.
        assert_eq!(before, ligaments.last_state().map(|state| state.positions));
        let again = joint_forces(&skeleton, &ligaments, &q, false);
        assert!((again - &at).amax() <= 1e-9 * at.amax());
    }

    #[test]
    fn a_large_change_of_pose_is_carried_in_steps() {
        let (skeleton, ligaments) = scene();
        let q = DVector::from_vec(vec![0.0, 0.5, 2e-3]);
        let _ = joint_forces_and_energy(&skeleton, &ligaments, &q);
        let Some(state) = ligaments.last_state() else {
            panic!("no state was kept");
        };
        assert!(state.steps >= 2, "{} steps", state.steps);
        assert!(state.solve.converged);
    }
}
