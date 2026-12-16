//! Permanent interfaces between two bodies that meet on one shared surface
//! (round P10; the design of round R13c, section 6,
//! `docs/plans/accurate-arm-baseline/reports/r13c-tissue-interfaces.md`).
//!
//! # Why
//!
//! [`super::mesh_contact`] keeps two closed surfaces apart: each point of
//! body A is either pressed into body B or free, so every balance is found
//! by updating which points press, and the pressures and planes between
//! balances. Almost no interface in the arm can open (R13c, section 1.2):
//! neighbouring muscles are joined by loose connective tissue and slide on
//! one another without parting. Here each interface is one surface, carried
//! by both bodies. Body A's points on it are held to B's side of it by a
//! law with no active set, so a balance is one minimisation of one energy.
//!
//! # The laws ([`InterfaceLaw`])
//!
//! For a point `x_a` of A, `p(x)` is the closest point of B's side of the
//! interface ([`InterfacePatch`]) in the present shape, and `g` its signed
//! distance, positive outside B (read from the winding number when B's side
//! is its whole closed surface, as [`super::mesh_contact`] reads it; from
//! the face normal on an open patch). The closest point is found either
//! inside every evaluation of the energy, or held through a search and
//! renewed between searches ([`SharedInterface::held`]; see *Two ways of
//! pairing* below).
//! `a(x)` is the material point of B that faced the point at rest (its
//! *anchor*: a triangle of B's side and a barycentric place on it, carried
//! by B's nodes), and `r = x_a − a(x) − r₀` the point's displacement from its
//! anchor, less the rest offset `r₀`. With `k` the interface's stiffness
//! and `A` the reference area the point stands for:
//!
//! - **Bonded:** `E = ½ k A |r|²`. This is the tie of [`super::tie`] with
//!   the anchor on B's surface: no slip, no separation.
//! - **Sliding, frictionless (tied normal):** `E = ½ k A (g − g₀)²`, `g₀` the
//!   rest gap. An equality, not an inequality: it pulls as well as pushes, so
//!   no point turns on or off. Where the closest point lies inside a
//!   triangle and `g₀ = 0`, `E = ½ k A |x_a − p|²`, a smooth function of the
//!   positions whose gradient `k A (x_a − p)` is continuous as the point
//!   crosses from one triangle to the next: the closest point re-pairs as
//!   the surfaces slide, and the energy stays one potential.
//! - **Sliding, saturating shear:** the tied normal plus
//!   `E_t = A φ(|r|)` with `φ(s) = (τ²/k_t) ln cosh(k_t s / τ)` (R13c,
//!   section 4.4): traction `τ tanh(k_t s / τ)` along `r`, stiff (`k_t`) for
//!   the first fraction of a millimetre and bounded by `τ` beyond. `φ` is
//!   even, convex and smooth, so its exact second derivative is positive
//!   semi-definite and the law needs no lagging.
//! - **Tethered** (soft-tissue round ST1): `E_t` alone, no normal term. The
//!   two bodies keep the contact that keeps them apart, and the tether adds
//!   the bounded shear of the loose tissue between them: the intermuscular
//!   filler where the surfaces are drawn apart or overlapping at rest, as
//!   the atlas's are (see *What it leaves*).
//!
//! **The slip `r` is a chord, not a convected surface coordinate.** R13c
//! measures slip on B's reference surface from the current projection's
//! reference coordinates. Here the anchor is a material point carried by
//! B's nodes, so `r` is linear in the nodes and the shear energy needs no
//! derivative of the projection. On a flat interface the two agree; on one
//! curved with radius `R` the chord's normal part is about `s²/2R`
//! (3 mm of 28 mm on a 130 mm radius), which the tied normal carries. The
//! shear traction is then along the chord, at most `τ` in size.
//!
//! # Derivatives
//!
//! The gradient of each term is exact: for the normal term the closest
//! point's slide along B does not change the distance to first order (the
//! envelope theorem), so `∂g/∂x_a = u`, the unit vector from `p` to `x_a`
//! with the sign of `g` (B's face normal where `x_a` is on the surface),
//! and `∂g/∂y_i = −w_i u` for B's corners `y_i` with barycentric weights
//! `w_i`. The stiffness given to the search is the Gauss–Newton part
//! `k A u uᵀ` for the normal term (exact on a flat face; the dropped part
//! is of the size of the interface pressure times the face's turning, as
//! in [`super::mesh_contact`]) and the exact second derivative of the bond
//! and the shear law. Every term is positive semi-definite. Action equals
//! reaction: the shares of each point's force sum to zero over the nodes of
//! A and B.
//!
//! # Two ways of pairing
//!
//! - **Inside the energy** ([`SharedInterface::held`] `None`): the energy is
//!   one function of the positions, a true potential. Its gradient turns
//!   where a point's closest feature changes, so it has creases, and its
//!   stiffness is the Gauss–Newton part. Measured (round P10): on the arm's
//!   first balance the search stalled at 0.075 N for 400 iterations; on the
//!   sliding blocks it stalls near 1e-8 N, and under the trapezoidal rule
//!   it gained energy.
//! - **Held** ([`SharedInterface::renew`]): each point is held against the
//!   plane through its closest point, as [`super::mesh_contact`] holds its
//!   planes, so the gap is linear in the nodes and the stiffness exact;
//!   the pairing is renewed at the start of each solve (and, if asked,
//!   again after it). Renewing changes the energy function, as renewing
//!   held planes does.
//!
//! # What it leaves
//!
//! - **Re-pairing.** As the surfaces slide, the closest point crosses B's
//!   triangles, so the stiffness's pattern still changes; it changes only
//!   as points cross triangles, not as they touch and part.
//!   [`SharedInterface::pairing`] gives each point's triangle, so a
//!   measurement can count the crossings.
//! - **The edge of the patch.** A point that slides past the edge of B's
//!   side is held to the edge's nearest point, as a point over the patch is
//!   held to its face. A shared surface built from a gap-free labelled
//!   volume has no free edge inside the limb (R13c, section 6.4); the
//!   existing atlas surfaces do.
//! - **The rest gap.** Between surfaces that were drawn apart or
//!   overlapping (the atlas's), `g₀` and `r₀` are the gap and offset at rest,
//!   so the rest shape stores no energy; the gap is then kept, not closed.
//!
//! # Tractions
//!
//! [`SharedInterface::tractions`] gives each point's traction, normal
//! pressure (positive in compression) and shear, as the law's own output
//! (R13c, section 6.2): equal and opposite on the two sides by
//! construction, with the slip and the gap beside them, for the stress
//! display of round P6.

use nalgebra::{Matrix3, Vector3};

use super::contact::ContactPoint;
use super::mesh_contact::SamplePoint;
use super::solid::{Curvature, SolidError};
use super::sparse::BlockMatrix;
use super::system::EnergyTerm;
use crate::geometry::bvh::Bvh;
use crate::geometry::mesh::TriangleMesh;
use crate::geometry::winding::WindingTree;

/// Tangential stiffness of loose connective tissue between muscles, in
/// pascals per metre of slip: R14i's composite (section 5.1, derived; range
/// 5e5–1e7), the geometric mean of four estimates, `iatridis2003`'s rat
/// subcutis G/h (3e6), `osamura2007`'s human SSCT (5.6e6, an upper
/// analogue), `bernabei2016`'s rat pathway (1.6e6 at its low end) and an
/// MR-elastography slip bound (2e6), 2.7e6, lowered for the two upper
/// bounds (`tools/research/st1/st1_checks.py`). R13c's 1e6, the value until
/// soft-tissue round ST1, lies in the range; past 0.45 mm of slip the law is
/// its limit to 0.5 %, so arm results hardly depend on it.
pub const LOOSE_TISSUE_SHEAR_STIFFNESS: f64 = 2.0e6;

/// Largest shear traction of loose connective tissue between muscles, in
/// pascals: R13c's value, kept by R14i (section 5.1, derived; range
/// 30–1000) on three human or rat routes, the small force passed between
/// healthy muscles spread over an assumed area (`tian2012`, `diong2019`)
/// and rat passive transmission (`bernabei2016`); the geometric mean of
/// their central values is 329 Pa (`tools/research/st1/st1_checks.py`).
pub const LOOSE_TISSUE_SHEAR_LIMIT: f64 = 300.0;

/// A held point is stale when its gap against its new pairing differs from
/// its gap against the held one by more than this fraction of the reach
/// ([`SharedInterface::renew`]); a construction (2 µm for the arm's 2 mm).
pub const STALE_GAP_FRACTION: f64 = 1e-3;

/// A point closer than this to B's side, in metres, is read as on it: its
/// direction is B's face normal.
const ON_SURFACE: f64 = 1e-12;

/// The tangential law of a sliding interface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tangential {
    /// No shear: the surfaces slide freely.
    Free,
    /// The saturating elastic shear `τ tanh(k_t s / τ)` of R13c, section 4.4.
    Saturating {
        /// `k_t`, in pascals per metre of slip.
        stiffness: f64,
        /// `τ`, the largest shear traction, in pascals.
        limit: f64,
    },
}

impl Tangential {
    /// R13c's law for loose connective tissue between muscles.
    pub fn loose_tissue() -> Self {
        Self::Saturating {
            stiffness: LOOSE_TISSUE_SHEAR_STIFFNESS,
            limit: LOOSE_TISSUE_SHEAR_LIMIT,
        }
    }
}

/// How the two sides of an interface are held together; see the module
/// description.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum InterfaceLaw {
    /// Neither slip nor separation.
    Bonded,
    /// No separation; slip resisted by the tangential law.
    Sliding(Tangential),
    /// Tissue round 18: frictionless contact. The point is kept from going
    /// into B's side beyond its rest gap (`½ k A min(0, g − g₀)²`) and is
    /// free to slide and to lift off: a membrane laid on a body that can
    /// press on it but not pull it ([`super::membrane_body`]).
    Touching,
    /// Soft-tissue round ST1: a tether of loose tissue, the saturating
    /// shear `A φ(|r|)` of [`Tangential::Saturating`] alone, with no normal
    /// term. The normal is left to what else holds the pair (in the arm,
    /// the contact that keeps the two bodies apart), so surfaces drawn
    /// apart or overlapping at rest keep no gap of their own: round P10's
    /// tied normal failed on the atlas's surfaces by holding each point's
    /// rest gap after it had slid elsewhere.
    Tethered {
        /// `k_t`, in pascals per metre of slip.
        stiffness: f64,
        /// `τ`, the largest shear traction, in pascals.
        limit: f64,
    },
}

impl InterfaceLaw {
    /// R14i's loose tissue between muscles as a tether
    /// ([`Self::Tethered`]).
    pub fn loose_tether() -> Self {
        Self::Tethered {
            stiffness: LOOSE_TISSUE_SHEAR_STIFFNESS,
            limit: LOOSE_TISSUE_SHEAR_LIMIT,
        }
    }
}

/// An interface's law and its penalty.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InterfaceSettings {
    pub law: InterfaceLaw,
    /// Stiffness of the bond, or of the tied normal, in pascals per metre
    /// of separation: a penalty, so under a traction `t` the sides part by
    /// `t / k`.
    pub stiffness: f64,
    /// Points of A further than this from B's side at rest are not on the
    /// interface, and a point further than this in a later shape is read
    /// as unpaired (it stores nothing), in metres.
    pub reach: f64,
}

/// The choice of permanent interfaces between the bodies of a
/// [`super::coupled::CoupledTissue`] in place of contact between them
/// ([`super::coupled::TissuePath::interfaces`]), with the stiffness of the
/// contact it replaces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SharedInterfaces {
    pub law: InterfaceLaw,
    /// The reach of the pairing at rest ([`InterfaceSettings::reach`]), in
    /// metres.
    pub reach: f64,
    /// Hold each point's closest point through each search and pair again
    /// between searches ([`SharedInterface::held`]), instead of searching
    /// inside the energy.
    pub held: bool,
    /// Most times, within one solve, the held points are paired again and
    /// the balance sought again while any changes triangle; zero pairs them
    /// only at the start of each solve, so that a point slides over one
    /// solve along the plane it was held by.
    pub repairings: usize,
}

/// B's side of an interface: triangles of B's surface, each vertex carried
/// by B's lattice.
#[derive(Clone, Debug, PartialEq)]
pub struct InterfacePatch {
    /// Each vertex: the eight nodes that carry it and their weights (the
    /// area is not used). Vertices no triangle names are allowed.
    pub vertices: Vec<ContactPoint>,
    /// Triangles, outward from B by the right-hand rule.
    pub triangles: Vec<[u32; 3]>,
    /// Whether the triangles are B's whole closed surface. The side of a
    /// point is then read from the winding number, as
    /// [`super::mesh_contact`] reads it; on an open patch, from the normal
    /// of the triangle the closest point lies on, which is right inside a
    /// face and may be wrong by an edge or a corner where the gap is not
    /// zero.
    pub closed: bool,
}

/// B's side in one shape.
struct Placed {
    normals: Vec<Vector3<f64>>,
    tree: Tree,
}

/// The closest-point search over B's side, with the winding number of a
/// closed side.
enum Tree {
    Open(Bvh),
    Closed(WindingTree),
}

impl Tree {
    fn bvh(&self) -> &Bvh {
        match self {
            Self::Open(tree) => tree,
            Self::Closed(tree) => tree.bvh(),
        }
    }
}

impl InterfacePatch {
    fn place(&self, x: &[Vector3<f64>]) -> Option<Placed> {
        let positions: Vec<Vector3<f64>> = self
            .vertices
            .iter()
            .map(|vertex| vertex.position(x))
            .collect();
        let normals = self
            .triangles
            .iter()
            .map(|triangle| {
                let [a, b, c] = triangle.map(|v| positions[v as usize]);
                (b - a)
                    .cross(&(c - a))
                    .try_normalize(0.0)
                    .unwrap_or_else(Vector3::zeros)
            })
            .collect();
        let mesh = TriangleMesh::new(positions, self.triangles.clone()).ok()?;
        let tree = if self.closed {
            Tree::Closed(WindingTree::new(&mesh).ok()?)
        } else {
            Tree::Open(Bvh::build(&mesh).ok()?)
        };
        Some(Placed { normals, tree })
    }

    /// The node shares of the place `weights` on triangle `triangle`,
    /// scaled by `scale`, added to `shares`.
    fn add_shares(
        &self,
        triangle: usize,
        weights: [f64; 3],
        scale: f64,
        shares: &mut Vec<(usize, f64)>,
    ) {
        for (corner, share) in self.triangles[triangle].iter().zip(weights) {
            let carried = &self.vertices[*corner as usize];
            for (node, weight) in carried.nodes.iter().zip(&carried.weights) {
                shares.push((*node, scale * share * weight));
            }
        }
    }

    /// Where the place `weights` on triangle `triangle` is with the
    /// system's nodes at `x`.
    fn position(&self, x: &[Vector3<f64>], triangle: usize, weights: [f64; 3]) -> Vector3<f64> {
        self.triangles[triangle]
            .iter()
            .zip(weights)
            .map(|(corner, share)| self.vertices[*corner as usize].position(x) * share)
            .sum()
    }
}

/// One point of A on the interface.
#[derive(Clone, Debug, PartialEq)]
pub struct InterfacePoint {
    /// The nodes that carry the point, with their weights.
    pub nodes: Vec<(usize, f64)>,
    /// Reference area of interface the point stands for, in square metres.
    pub area: f64,
    /// The triangle of B's side, and the barycentric place on it, that
    /// faced the point at rest: the point's anchor.
    pub anchor: (usize, [f64; 3]),
    /// Signed gap to B's side at rest, in metres (`g₀`).
    pub rest_gap: f64,
    /// The point's offset from its anchor at rest, in metres (`r₀`).
    pub rest_offset: Vector3<f64>,
}

impl InterfacePoint {
    fn position(&self, x: &[Vector3<f64>]) -> Vector3<f64> {
        self.nodes
            .iter()
            .map(|(node, weight)| x[*node] * *weight)
            .sum()
    }
}

/// One point's reading against B's side in one shape.
#[derive(Clone, Copy, Debug)]
struct Reading {
    /// Signed gap, positive outside B.
    gap: f64,
    /// Derivative of the gap with respect to the point (unit).
    direction: Vector3<f64>,
    /// Outward face normal of the triangle the closest point lies on.
    normal: Vector3<f64>,
    triangle: usize,
    weights: [f64; 3],
    closest: Vector3<f64>,
}

/// What one point does in one shape: its energy, and the force-like
/// derivative with respect to the point and the node shares it acts
/// through.
struct Response {
    energy: f64,
    /// Derivative of the point's energy with respect to the point's
    /// position, in newtons: minus the force B's side applies to A there.
    slope: Vector3<f64>,
    reading: Option<Reading>,
    /// The point's displacement from its anchor, less the rest offset.
    offset: Vector3<f64>,
}

/// The traction across the interface at one point of A, as the law gives
/// it; see the module description.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InterfaceTraction {
    /// The point of A, in the world, in metres.
    pub on_a: Vector3<f64>,
    /// The closest point of B's side, in the world; the point itself where
    /// the point is unpaired.
    pub on_b: Vector3<f64>,
    /// B's outward face normal there (unit); zero where unpaired.
    pub normal: Vector3<f64>,
    /// The triangle of B's side the point is paired with now.
    pub triangle: Option<usize>,
    /// Reference area the point stands for, in square metres.
    pub area: f64,
    /// Traction B applies to A, force per unit reference area, in pascals;
    /// A applies minus this to B.
    pub traction: Vector3<f64>,
    /// Normal pressure, `traction · normal`, in pascals, positive in
    /// compression; the same on both sides.
    pub pressure: f64,
    /// The traction's part along the interface, on A, in pascals; B
    /// receives minus this.
    pub shear: Vector3<f64>,
    /// The point's displacement from its anchor less the rest offset, along
    /// the interface, in metres: its slip.
    pub slip: Vector3<f64>,
    /// Signed gap beyond the rest gap, `g − g₀`, in metres; zero for a
    /// bonded interface, which reads no gap.
    pub gap: f64,
}

/// What A's points do to B in one shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InterfaceLoad {
    /// Total force A applies to B through the interface, in newtons.
    pub force: Vector3<f64>,
    /// Largest `|g − g₀|`, in metres (for a bonded interface, the largest
    /// `|r|`).
    pub largest_gap: f64,
    /// Tissue round T30: `largest_gap` split by sign. The largest press
    /// beyond the rest gap, `g₀ − g` (sliding and touching interfaces), in
    /// metres; zero for a bonded or tethered one.
    pub largest_press: f64,
    /// The largest opening beyond the rest gap, `g − g₀`, of a sliding
    /// interface, whose law allows none (a touching one may open freely),
    /// in metres; zero otherwise.
    pub largest_opening: f64,
    /// Largest slip, in metres.
    pub largest_slip: f64,
    /// Points with no closest point within the reach.
    pub unpaired: usize,
}

impl InterfaceLoad {
    /// Tissue round T30: how far the interface's tie has moved from its
    /// rest, both ways, in metres: `largest_gap` for a law that ties the
    /// two sides (bonded, sliding), zero for one that does not (touching,
    /// tethered), whose pressing in is a penetration.
    pub fn tie_displacement(&self, law: InterfaceLaw) -> f64 {
        match law {
            InterfaceLaw::Bonded | InterfaceLaw::Sliding(_) => self.largest_gap,
            InterfaceLaw::Touching | InterfaceLaw::Tethered { .. } => 0.0,
        }
    }
}

/// A permanent interface between body A (its points) and body B (its side
/// of the shared surface): an [`EnergyTerm`]. See the module description.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedInterface {
    pub points: Vec<InterfacePoint>,
    pub patch: InterfacePatch,
    pub settings: InterfaceSettings,
    /// When set, each point's closest point is not searched for in the
    /// energy but held where [`Self::pairings`] found it (one entry per
    /// point; `None` leaves the point unpaired): the plane through it,
    /// with the triangle, the barycentric place and the normal fixed, as
    /// [`super::mesh_contact::MeshContact::frozen`] holds a plane. The gap
    /// is then linear in the nodes, the normal term has no crease and its
    /// stiffness is exact; the pairing is renewed between searches by
    /// whoever drives them. `None` searches inside the energy.
    pub held: Option<Vec<Option<HeldPairing>>>,
    /// Soft-tissue round ST7: with the closest point searched inside the
    /// energy, give a sliding law's tied normal the stiffness of the fold or
    /// corner its closest point lies on (`feature_block`), not only the
    /// Gauss–Newton part. Off by default (every existing interface as
    /// before); the probe block sets it, whose layers slide millimetres over
    /// curved, faceted surfaces.
    pub folds: bool,
}

/// Where one point of A is held against B's side
/// ([`SharedInterface::held`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeldPairing {
    pub triangle: usize,
    pub weights: [f64; 3],
    /// The unit direction of the gap there, outward from B.
    pub normal: Vector3<f64>,
}

impl SharedInterface {
    /// The interface between A's points `samples` and B's side `patch`,
    /// paired at rest with the system's nodes at `rest`: each sample within
    /// the reach of the patch becomes a point anchored at its closest point,
    /// with the gap and offset it has there as its rest gap and offset.
    /// Samples beyond the reach are left out.
    pub fn pair(
        samples: &[SamplePoint],
        patch: InterfacePatch,
        rest: &[Vector3<f64>],
        settings: InterfaceSettings,
    ) -> Result<Self, SolidError> {
        let mut interface = Self {
            points: Vec::new(),
            patch,
            settings,
            held: None,
            folds: false,
        };
        interface.check_length(rest, samples)?;
        let Some(placed) = interface.patch.place(rest) else {
            return Ok(interface);
        };
        for sample in samples {
            let at = sample.position(rest);
            let Some(reading) = interface.read(&placed, &at) else {
                continue;
            };
            interface.points.push(InterfacePoint {
                nodes: sample.nodes.clone(),
                area: sample.area,
                anchor: (reading.triangle, reading.weights),
                rest_gap: reading.gap,
                rest_offset: at - reading.closest,
            });
        }
        Ok(interface)
    }

    fn check_length(&self, x: &[Vector3<f64>], samples: &[SamplePoint]) -> Result<(), SolidError> {
        let largest = samples
            .iter()
            .flat_map(|sample| sample.nodes.iter().map(|(node, _)| *node))
            .chain(
                self.points
                    .iter()
                    .flat_map(|p| p.nodes.iter().map(|(n, _)| *n)),
            )
            .chain(self.patch.vertices.iter().flat_map(|vertex| vertex.nodes))
            .max()
            .map_or(0, |node| node + 1);
        if x.len() < largest {
            return Err(SolidError::WrongLength {
                expected: largest,
                found: x.len(),
            });
        }
        Ok(())
    }

    /// The point `at` against B's side; `None` beyond the reach.
    fn read(&self, placed: &Placed, at: &Vector3<f64>) -> Option<Reading> {
        let found = placed
            .tree
            .bvh()
            .closest_point_within(at, self.settings.reach)?;
        let normal = placed.normals[found.triangle];
        let offset = at - found.point;
        let (gap, direction) = if found.distance > ON_SURFACE {
            let outside = match &placed.tree {
                Tree::Closed(tree) => !tree.inside(at),
                Tree::Open(_) => offset.dot(&normal) >= 0.0,
            };
            let sign = if outside { 1.0 } else { -1.0 };
            (sign * found.distance, offset * (sign / found.distance))
        } else {
            (0.0, normal)
        };
        Some(Reading {
            gap,
            direction,
            normal,
            triangle: found.triangle,
            weights: found.barycentric,
            closest: found.point,
        })
    }

    /// One point's response in shape `x`; its node shares, when wanted,
    /// are left in `normal_shares` (the point and its closest point) and
    /// `anchor_shares` (the point and its anchor).
    fn respond(
        &self,
        placed: Option<&Placed>,
        x: &[Vector3<f64>],
        index: usize,
        point: &InterfacePoint,
    ) -> Response {
        let k = self.settings.stiffness;
        let at = point.position(x);
        let (triangle, weights) = point.anchor;
        let offset = at - self.patch.position(x, triangle, weights) - point.rest_offset;
        let reading = match &self.held {
            Some(held) => held.get(index).copied().flatten().map(|pairing| {
                let closest = self.patch.position(x, pairing.triangle, pairing.weights);
                Reading {
                    gap: pairing.normal.dot(&(at - closest)),
                    direction: pairing.normal,
                    normal: pairing.normal,
                    triangle: pairing.triangle,
                    weights: pairing.weights,
                    closest,
                }
            }),
            None => placed.and_then(|placed| self.read(placed, &at)),
        };
        let mut response = Response {
            energy: 0.0,
            slope: Vector3::zeros(),
            reading,
            offset,
        };
        match self.settings.law {
            InterfaceLaw::Bonded => {
                response.energy = 0.5 * k * point.area * offset.norm_squared();
                response.slope = offset * (k * point.area);
            }
            InterfaceLaw::Sliding(tangential) => {
                if let Some(reading) = reading {
                    let stretch = reading.gap - point.rest_gap;
                    response.energy = 0.5 * k * point.area * stretch * stretch;
                    response.slope = reading.direction * (k * point.area * stretch);
                }
                if let Tangential::Saturating { stiffness, limit } = tangential {
                    let law = SaturatingShear::at(offset.norm(), stiffness, limit);
                    response.energy += point.area * law.energy;
                    response.slope += offset * (point.area * law.slope_over_slip);
                }
            }
            InterfaceLaw::Touching => {
                if let Some(reading) = reading {
                    let stretch = (reading.gap - point.rest_gap).min(0.0);
                    response.energy = 0.5 * k * point.area * stretch * stretch;
                    response.slope = reading.direction * (k * point.area * stretch);
                }
            }
            InterfaceLaw::Tethered { stiffness, limit } => {
                let law = SaturatingShear::at(offset.norm(), stiffness, limit);
                response.energy = point.area * law.energy;
                response.slope = offset * (point.area * law.slope_over_slip);
            }
        }
        response
    }

    /// Each point's node shares: in the gap (the point, less its closest
    /// point) and in the offset from the anchor (the point, less its
    /// anchor).
    fn shares(&self, point: &InterfacePoint, reading: Option<&Reading>) -> [Vec<(usize, f64)>; 2] {
        let mut normal = point.nodes.clone();
        if let Some(reading) = reading {
            self.patch
                .add_shares(reading.triangle, reading.weights, -1.0, &mut normal);
        }
        [merge(normal), self.anchor_shares(point)]
    }

    /// A point's node shares in its offset from its anchor (the point, less
    /// its anchor), merged by node in increasing order. They do not depend
    /// on the shape, so the CUDA back end makes them once per system for a
    /// tether's points (lane GPU4).
    pub(super) fn anchor_shares(&self, point: &InterfacePoint) -> Vec<(usize, f64)> {
        let mut anchor = point.nodes.clone();
        self.patch
            .add_shares(point.anchor.0, point.anchor.1, -1.0, &mut anchor);
        merge(anchor)
    }

    /// A held point's node shares in its gap against its held
    /// pairing (the point, less its held closest point), merged by node in
    /// increasing order, as [`EnergyTerm::accumulate`] makes them; `None`
    /// where the point is unpaired. For the CUDA back end (lane GPU6).
    #[cfg(all(feature = "cuda", not(target_arch = "wasm32")))]
    pub(super) fn held_shares(&self, index: usize) -> Option<Vec<(usize, f64)>> {
        let point = self.points.get(index)?;
        let pairing = self.held.as_ref()?.get(index).copied().flatten()?;
        let mut normal = point.nodes.clone();
        self.patch
            .add_shares(pairing.triangle, pairing.weights, -1.0, &mut normal);
        Some(merge(normal))
    }

    /// The triangle of B's side each point is paired with in shape `x`
    /// (`None` where unpaired): a measurement counts the re-pairings as the
    /// changes of this list.
    pub fn pairing(&self, x: &[Vector3<f64>]) -> Result<Vec<Option<usize>>, SolidError> {
        self.check_length(x, &[])?;
        let placed = self.patch.place(x);
        Ok(self
            .points
            .iter()
            .map(|point| {
                placed
                    .as_ref()
                    .and_then(|placed| self.read(placed, &point.position(x)))
                    .map(|reading| reading.triangle)
            })
            .collect())
    }

    /// Holds each point where the closest-point search pairs it in shape
    /// `x` ([`Self::held`]). Returns how many points changed triangle, and
    /// how many read a gap against the new pairing that differs from the
    /// gap against the old one by more than [`STALE_GAP_FRACTION`] of the
    /// reach (or were paired and are no longer, or the reverse): only those
    /// change the balance. On a shared surface many points lie on an edge
    /// or a corner of B's side, and change triangle with every search
    /// without any change of gap.
    pub fn renew(&mut self, x: &[Vector3<f64>]) -> Result<(usize, usize), SolidError> {
        let new = self.pairings(x)?;
        let tolerance = STALE_GAP_FRACTION * self.settings.reach;
        let (mut moved, mut stale) = (0, 0);
        match &self.held {
            Some(old) => {
                for ((point, old), new) in self.points.iter().zip(old).zip(&new) {
                    let gap = |pairing: &HeldPairing| {
                        pairing.normal.dot(
                            &(point.position(x)
                                - self.patch.position(x, pairing.triangle, pairing.weights)),
                        )
                    };
                    match (old, new) {
                        (Some(old), Some(new)) => {
                            moved += usize::from(old.triangle != new.triangle);
                            stale += usize::from((gap(old) - gap(new)).abs() > tolerance);
                        }
                        (None, None) => {}
                        _ => {
                            moved += 1;
                            stale += 1;
                        }
                    }
                }
            }
            None => (moved, stale) = (new.len(), new.len()),
        }
        self.held = Some(new);
        Ok((moved, stale))
    }

    /// Where each point is paired in shape `x` by the closest-point search,
    /// to hold ([`Self::held`]); `None` where a point is beyond the reach.
    pub fn pairings(&self, x: &[Vector3<f64>]) -> Result<Vec<Option<HeldPairing>>, SolidError> {
        self.check_length(x, &[])?;
        let placed = self.patch.place(x);
        Ok(self
            .points
            .iter()
            .map(|point| {
                placed
                    .as_ref()
                    .and_then(|placed| self.read(placed, &point.position(x)))
                    .map(|reading| HeldPairing {
                        triangle: reading.triangle,
                        weights: reading.weights,
                        normal: reading.direction,
                    })
            })
            .collect())
    }

    /// The traction at every point in shape `x`; see the module
    /// description.
    pub fn tractions(&self, x: &[Vector3<f64>]) -> Result<Vec<InterfaceTraction>, SolidError> {
        self.check_length(x, &[])?;
        let placed = self.held.is_none().then(|| self.patch.place(x)).flatten();
        Ok(self
            .points
            .iter()
            .enumerate()
            .map(|(index, point)| {
                let response = self.respond(placed.as_ref(), x, index, point);
                let at = point.position(x);
                let traction = -response.slope / point.area;
                let (normal, on_b, triangle, gap) = match response.reading {
                    Some(reading) => (
                        reading.normal,
                        reading.closest,
                        Some(reading.triangle),
                        match self.settings.law {
                            InterfaceLaw::Bonded => 0.0,
                            InterfaceLaw::Sliding(_)
                            | InterfaceLaw::Touching
                            | InterfaceLaw::Tethered { .. } => reading.gap - point.rest_gap,
                        },
                    ),
                    None => (Vector3::zeros(), at, None, 0.0),
                };
                let pressure = traction.dot(&normal);
                InterfaceTraction {
                    on_a: at,
                    on_b,
                    normal,
                    triangle,
                    area: point.area,
                    traction,
                    pressure,
                    shear: traction - normal * pressure,
                    slip: response.offset - normal * response.offset.dot(&normal),
                    gap,
                }
            })
            .collect())
    }

    /// The interface against the surface it lies on in shape `x`, read by
    /// a closest-point search with no reach (soft-tissue rounds ST7, ST8): a
    /// monitor, never part of the energy. With held pairings it reports
    /// how far each point's held plane has drifted from the surface's true
    /// closest point and the points left unpaired; either way, the deepest
    /// point below the surface (A passed through B) and the farthest above
    /// it, beyond each point's rest gap.
    pub fn health(&self, x: &[Vector3<f64>]) -> Result<InterfaceHealth, SolidError> {
        let mut wide = self.clone();
        wide.settings.reach = f64::INFINITY;
        let truth = wide.pairings(x)?;
        let mut health = InterfaceHealth {
            points: self.points.len(),
            ..InterfaceHealth::default()
        };
        for (index, point) in self.points.iter().enumerate() {
            let at = point.position(x);
            let gap = |pairing: &HeldPairing| {
                pairing
                    .normal
                    .dot(&(at - self.patch.position(x, pairing.triangle, pairing.weights)))
            };
            let true_gap = truth.get(index).copied().flatten().map(|p| gap(&p));
            let held = self
                .held
                .as_ref()
                .map(|held| held.get(index).copied().flatten());
            if let Some(g) = true_gap {
                let g = g - point.rest_gap;
                health.deepest = health.deepest.min(g);
                health.widest = health.widest.max(g);
            }
            match (held, true_gap) {
                // Searched in the energy: the true closest point itself.
                (None, _) => {}
                (Some(None), _) => {
                    health.unpaired += 1;
                    health.drift = f64::INFINITY;
                }
                (Some(Some(pairing)), Some(truth)) => {
                    health.drift = health.drift.max((gap(&pairing) - truth).abs());
                }
                (Some(Some(_)), None) => {}
            }
        }
        Ok(health)
    }

    /// What A's points do to B in shape `x`.
    pub fn load(&self, x: &[Vector3<f64>]) -> Result<InterfaceLoad, SolidError> {
        let mut load = InterfaceLoad {
            force: Vector3::zeros(),
            largest_gap: 0.0,
            largest_press: 0.0,
            largest_opening: 0.0,
            largest_slip: 0.0,
            unpaired: 0,
        };
        // A tether has no normal of its own (the pair's contact reports how
        // deep the bodies go), and no closest point to find: its force is
        // its shear's, its slip the whole offset from its anchor.
        if matches!(self.settings.law, InterfaceLaw::Tethered { .. }) {
            self.check_length(x, &[])?;
            for (index, point) in self.points.iter().enumerate() {
                let response = self.respond(None, x, index, point);
                load.force += response.slope;
                load.largest_slip = load.largest_slip.max(response.offset.norm());
            }
            return Ok(load);
        }
        for (traction, point) in self.tractions(x)?.iter().zip(&self.points) {
            load.force -= traction.traction * point.area;
            load.largest_slip = load.largest_slip.max(traction.slip.norm());
            if traction.triangle.is_none() {
                load.unpaired += 1;
            }
            let gap = match self.settings.law {
                InterfaceLaw::Bonded => {
                    let (triangle, weights) = point.anchor;
                    (traction.on_a - self.patch.position(x, triangle, weights) - point.rest_offset)
                        .norm()
                }
                InterfaceLaw::Sliding(_) => traction.gap.abs(),
                // An open gap is allowed; only a point pressed in counts.
                InterfaceLaw::Touching => (-traction.gap).max(0.0),
                // Answered above.
                InterfaceLaw::Tethered { .. } => 0.0,
            };
            load.largest_gap = load.largest_gap.max(gap);
            match self.settings.law {
                InterfaceLaw::Sliding(_) => {
                    load.largest_press = load.largest_press.max(-traction.gap);
                    load.largest_opening = load.largest_opening.max(traction.gap);
                }
                InterfaceLaw::Touching => {
                    load.largest_press = load.largest_press.max(-traction.gap);
                }
                InterfaceLaw::Bonded | InterfaceLaw::Tethered { .. } => {}
            }
        }
        Ok(load)
    }
}

/// A shared interface against the surface it lies on
/// ([`SharedInterface::health`]), metres.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InterfaceHealth {
    pub points: usize,
    /// Points with no held pairing (beyond the reach at the last renewal):
    /// they store nothing and are free to pass through.
    pub unpaired: usize,
    /// The deepest point below the surface (negative: A has passed through
    /// B) and the farthest above it, beyond each point's rest gap, by the
    /// true closest point.
    pub deepest: f64,
    pub widest: f64,
    /// The largest difference between a point's gap against its held plane
    /// and against the true closest point (0 when searched in the energy;
    /// infinite where a point is unpaired).
    pub drift: f64,
}

/// Node shares with each node once, in increasing order of node.
fn merge(mut shares: Vec<(usize, f64)>) -> Vec<(usize, f64)> {
    shares.sort_unstable_by_key(|(node, _)| *node);
    let mut merged: Vec<(usize, f64)> = Vec::with_capacity(shares.len());
    for (node, share) in shares {
        match merged.last_mut() {
            Some((last, total)) if *last == node => *total += share,
            _ => merged.push((node, share)),
        }
    }
    merged
}

/// The saturating shear law at slip `s`: `φ(s) = (τ²/k) ln cosh(k s / τ)`,
/// its slope `φ′ = τ tanh(k s / τ)`, its curvature `φ″`, and `φ′/s`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SaturatingShear {
    /// Energy per unit reference area, in joules per square metre.
    pub energy: f64,
    /// Traction, in pascals.
    pub traction: f64,
    /// `dφ′/ds`, in pascals per metre.
    pub curvature: f64,
    /// `φ′/s`, in pascals per metre (`k` at `s = 0`).
    pub slope_over_slip: f64,
}

impl SaturatingShear {
    /// The law with stiffness `stiffness` (`k`) and limit `limit` (`τ`) at
    /// slip `slip` (`s ≥ 0`).
    pub fn at(slip: f64, stiffness: f64, limit: f64) -> Self {
        let z = stiffness * slip / limit;
        let tanh = z.tanh();
        // ln cosh z without overflow, and without cancellation near zero.
        let log_cosh = if z.abs() < 1e-3 {
            let square = z * z;
            square * (0.5 - square / 12.0)
        } else {
            z.abs() + (-2.0 * z.abs()).exp().ln_1p() - std::f64::consts::LN_2
        };
        let slope_over_slip = if z.abs() < 1e-4 {
            stiffness * (1.0 - z * z / 3.0)
        } else {
            limit * tanh / slip
        };
        Self {
            energy: limit * limit / stiffness * log_cosh,
            traction: limit * tanh,
            curvature: stiffness * (1.0 - tanh * tanh),
            slope_over_slip,
        }
    }
}

impl EnergyTerm for SharedInterface {
    fn device_contact(&self) -> Option<super::system::DeviceContact<'_>> {
        match self.settings.law {
            InterfaceLaw::Tethered { stiffness, limit } => {
                Some(super::system::DeviceContact::Tether {
                    interface: self,
                    stiffness,
                    limit,
                })
            }
            // Lane GPU6: the bond acts through the anchor alone, and the
            // frictionless contact on held pairings through a fixed plane;
            // neither needs a closest point found on the device. (A bond
            // with no held pairings reads closest points on the host only
            // to add zero forces through them.) The laws searched inside the
            // energy stay on the host.
            InterfaceLaw::Bonded => Some(super::system::DeviceContact::Tether {
                interface: self,
                stiffness: self.settings.stiffness,
                limit: 0.0,
            }),
            InterfaceLaw::Touching if self.held.is_some() => {
                Some(super::system::DeviceContact::Tether {
                    interface: self,
                    stiffness: self.settings.stiffness,
                    limit: 0.0,
                })
            }
            // The sliding laws on held pairings: the tied normal against
            // the held plane, the shear (`stiffness`, `limit`) through the
            // anchor.
            InterfaceLaw::Sliding(tangential) if self.held.is_some() => {
                let (stiffness, limit) = match tangential {
                    Tangential::Free => (0.0, 0.0),
                    Tangential::Saturating { stiffness, limit } => (stiffness, limit),
                };
                Some(super::system::DeviceContact::Tether {
                    interface: self,
                    stiffness,
                    limit,
                })
            }
            _ => None,
        }
    }

    /// By law and pairing, for the CUDA back end's profile of the host's
    /// terms (lane GPU6).
    fn kind(&self) -> &'static str {
        match (self.settings.law, self.held.is_some()) {
            (InterfaceLaw::Bonded, _) => "SharedInterface (bonded)",
            (InterfaceLaw::Tethered { .. }, _) => "SharedInterface (tethered)",
            (InterfaceLaw::Touching, true) => "SharedInterface (touching, held)",
            (InterfaceLaw::Touching, false) => "SharedInterface (touching, searched)",
            (InterfaceLaw::Sliding(_), true) => "SharedInterface (sliding, held)",
            (InterfaceLaw::Sliding(_), false) => "SharedInterface (sliding, searched)",
        }
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        let mut groups = Vec::new();
        for nodes in self.coupled_nodes() {
            pair_groups(&nodes, &mut groups);
        }
        groups
    }

    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        mut stiffness: Option<&mut BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, SolidError> {
        self.check_length(x, &[])?;
        // A tether reads no closest point: its shear acts through the anchor.
        let tethered = matches!(self.settings.law, InterfaceLaw::Tethered { .. });
        let placed = (self.held.is_none() && !tethered)
            .then(|| self.patch.place(x))
            .flatten();
        let k = self.settings.stiffness;
        let mut energy = 0.0;
        for (index, point) in self.points.iter().enumerate() {
            let response = self.respond(placed.as_ref(), x, index, point);
            energy += response.energy;
            let [normal_shares, anchor_shares] = self.shares(point, response.reading.as_ref());
            // The normal term acts through the closest point, the bond and
            // the shear through the anchor.
            let (normal_slope, anchor_slope) = match self.settings.law {
                InterfaceLaw::Bonded | InterfaceLaw::Tethered { .. } => {
                    (Vector3::zeros(), response.slope)
                }
                InterfaceLaw::Sliding(_) => {
                    let normal = response.reading.map_or_else(Vector3::zeros, |reading| {
                        reading.direction * (k * point.area * (reading.gap - point.rest_gap))
                    });
                    (normal, response.slope - normal)
                }
                InterfaceLaw::Touching => (response.slope, Vector3::zeros()),
            };
            for (node, share) in &normal_shares {
                gradient[*node] += normal_slope * *share;
            }
            for (node, share) in &anchor_shares {
                gradient[*node] += anchor_slope * *share;
            }
            let Some(matrix) = stiffness.as_deref_mut() else {
                continue;
            };
            let anchor_block = match self.settings.law {
                InterfaceLaw::Bonded => Some(Matrix3::identity() * (k * point.area)),
                InterfaceLaw::Sliding(Tangential::Free) | InterfaceLaw::Touching => None,
                InterfaceLaw::Sliding(Tangential::Saturating { stiffness, limit })
                | InterfaceLaw::Tethered { stiffness, limit } => {
                    let slip = response.offset.norm();
                    let law = SaturatingShear::at(slip, stiffness, limit);
                    let mut block = Matrix3::identity() * law.slope_over_slip;
                    if slip > 0.0 {
                        let unit = response.offset / slip;
                        block += unit * unit.transpose() * (law.curvature - law.slope_over_slip);
                    }
                    Some(block * point.area)
                }
            };
            if let Some(block) = anchor_block {
                add_outer(matrix, &anchor_shares, &block);
            }
            let pressed = |reading: &Reading| match self.settings.law {
                InterfaceLaw::Touching => reading.gap - point.rest_gap < 0.0,
                _ => true,
            };
            if let (InterfaceLaw::Sliding(_) | InterfaceLaw::Touching, Some(reading)) =
                (self.settings.law, response.reading.as_ref())
            {
                if pressed(reading) {
                    let mut block = reading.direction * reading.direction.transpose();
                    if self.folds
                        && self.held.is_none()
                        && matches!(self.settings.law, InterfaceLaw::Sliding(_))
                    {
                        block = self.feature_block(x, reading, point.rest_gap, block);
                    }
                    add_outer(matrix, &normal_shares, &(block * (k * point.area)));
                }
            }
        }
        Ok(energy)
    }
}

impl SharedInterface {
    /// The tied normal's stiffness (per unit `k A`) when the closest point
    /// is searched inside the energy (soft-tissue round ST7). The
    /// Gauss–Newton part `u uᵀ` (`gauss_newton`) is the exact second
    /// derivative of `½ (g − g₀)²` where the closest point lies inside a
    /// triangle. Where it lies on an edge or a corner of B's faceted side,
    /// the closest point stays on that feature as the point moves, and the
    /// exact derivative with respect to the point is `u uᵀ + c (Q − u uᵀ)`,
    /// with `Q = I − t tᵀ` on an edge along `t` and `Q = I` at a corner, and
    /// `c = (g − g₀)/g`: with no rest gap (`c = 1`) the projector `Q`, the
    /// fold's own stiffness, which the Gauss–Newton part leaves out and
    /// without which Newton's method crawls as points slide over the folds
    /// of a curved surface (measured: 300 iterations at 2–4e-6 N on the
    /// anterior forearm's section; ST7 section 2). `c` is kept in [0, 1] so
    /// that the block stays positive semi-definite where a rest gap is held.
    /// It is applied to the point's and the feature's corners' shares alike
    /// (the dropped part, from the feature's own turning, is of the size of
    /// the gap).
    ///
    /// The projector holds only inside the fold's own region, as wide as the
    /// gap times the fold's angle: on a flat or nearly flat patch a Newton
    /// step leaves it at once, and the projector then holds the free slide by
    /// the full penalty (measured: P10's two blocks on a flat face stopped at
    /// 2.5e-9 N against 1e-10 with it at every edge). Taking it only past a
    /// fold angle (one degree tried) brought the crawl back on the probe
    /// block. So it is the interface's choice ([`Self::folds`]), off unless
    /// set.
    fn feature_block(
        &self,
        x: &[Vector3<f64>],
        reading: &Reading,
        rest_gap: f64,
        gauss_newton: Matrix3<f64>,
    ) -> Matrix3<f64> {
        const ZERO: f64 = 1e-9;
        let corners = self.patch.triangles[reading.triangle];
        let live: Vec<usize> = (0..3).filter(|&i| reading.weights[i] > ZERO).collect();
        let projector = match live.as_slice() {
            [i, j] => {
                let a = self.patch.vertices[corners[*i] as usize].position(x);
                let b = self.patch.vertices[corners[*j] as usize].position(x);
                match (b - a).try_normalize(1e-15) {
                    Some(t) => Matrix3::identity() - t * t.transpose(),
                    None => return gauss_newton,
                }
            }
            [_] => Matrix3::identity(),
            _ => return gauss_newton,
        };
        let c = if reading.gap.abs() > ON_SURFACE {
            ((reading.gap - rest_gap) / reading.gap).clamp(0.0, 1.0)
        } else {
            1.0
        };
        gauss_newton + (projector - gauss_newton) * c
    }

    /// The nodes each point's terms couple, as far as they are known
    /// without a shape: the point and its anchor (for the bond and the
    /// shear law), and the point and its held closest point (for the tied
    /// normal, when held).
    fn coupled_nodes(&self) -> Vec<Vec<usize>> {
        let mut lists = Vec::new();
        for (index, point) in self.points.iter().enumerate() {
            let mut add = |triangle: usize, weights: [f64; 3]| {
                let mut shares = point.nodes.clone();
                self.patch.add_shares(triangle, weights, -1.0, &mut shares);
                lists.push(merge(shares).into_iter().map(|(node, _)| node).collect());
            };
            if !matches!(
                self.settings.law,
                InterfaceLaw::Sliding(Tangential::Free) | InterfaceLaw::Touching
            ) {
                add(point.anchor.0, point.anchor.1);
            }
            let held = self
                .held
                .as_ref()
                .and_then(|held| held.get(index).copied().flatten());
            if let (InterfaceLaw::Sliding(_) | InterfaceLaw::Touching, Some(pairing)) =
                (self.settings.law, held)
            {
                add(pairing.triangle, pairing.weights);
            }
        }
        lists
    }
}

/// Groups of eight nodes that hold every pair of `nodes`: the nodes in
/// fours, each four with each other four (and with itself).
fn pair_groups(nodes: &[usize], groups: &mut Vec<[usize; 8]>) {
    let fours: Vec<[usize; 4]> = nodes
        .chunks(4)
        .map(|chunk| std::array::from_fn(|k| chunk[k.min(chunk.len() - 1)]))
        .collect();
    for (first, a) in fours.iter().enumerate() {
        for b in &fours[first..] {
            groups.push([a[0], a[1], a[2], a[3], b[0], b[1], b[2], b[3]]);
        }
    }
}

/// Adds `block · s_i s_j` to the matrix for every pair of shares.
fn add_outer(matrix: &mut BlockMatrix, shares: &[(usize, f64)], block: &Matrix3<f64>) {
    for (row, row_share) in shares {
        for (column, column_share) in shares {
            matrix.add(*row, *column, &(block * (row_share * column_share)));
        }
    }
}

/// The points of a body's surface on an interface: each vertex of
/// `triangles` (vertices carried as `vertices` gives them, at `reference`
/// in the reference shape) with a third of the area of the listed
/// triangles round it, and the chord centre of each triangle (the mean of
/// its three vertices, as [`SampleSurface::with_chord_centres`] samples
/// it) with the other half, so that the vertices take half of each
/// triangle and the centres half.
///
/// [`SampleSurface::with_chord_centres`]: super::mesh_contact::SampleSurface::with_chord_centres
pub fn interface_samples(
    vertices: &[ContactPoint],
    reference: &[Vector3<f64>],
    triangles: &[[u32; 3]],
) -> Vec<SamplePoint> {
    let mut vertex_area = vec![0.0; vertices.len()];
    let mut centres = Vec::new();
    for corners in triangles {
        let [a, b, c] = corners.map(|corner| corner as usize);
        let (Some(pa), Some(pb), Some(pc)) = (reference.get(a), reference.get(b), reference.get(c))
        else {
            continue;
        };
        if [a, b, c].iter().any(|&corner| corner >= vertices.len()) {
            continue;
        }
        let area = 0.5 * (pb - pa).cross(&(pc - pa)).norm();
        let mut nodes = Vec::with_capacity(24);
        for corner in [a, b, c] {
            vertex_area[corner] += area / 6.0;
            let carried = &vertices[corner];
            nodes.extend(
                carried
                    .nodes
                    .iter()
                    .zip(&carried.weights)
                    .map(|(node, weight)| (*node, weight / 3.0)),
            );
        }
        centres.push(SamplePoint {
            nodes: merge(nodes),
            area: 0.5 * area,
        });
    }
    let mut samples: Vec<SamplePoint> = vertices
        .iter()
        .zip(&vertex_area)
        .filter(|(_, area)| **area > 0.0)
        .map(|(vertex, area)| SamplePoint {
            nodes: vertex.nodes.iter().copied().zip(vertex.weights).collect(),
            area: *area,
        })
        .collect();
    samples.extend(centres);
    samples
}
