//! A [`System`]'s contact terms evaluated on the GPU (feature `cuda`, lane
//! GPU4; `biomech_cuda`'s `gpu/contact.rs` and `kernels/contact.cu`).
//!
//! Three kinds of term go to the device ([`EnergyTerm::device_contact`]):
//! the bones' contact ([`super::super::contact::Augmented`] over
//! [`super::super::contact::Smooth`] [`super::super::contact::ObstacleContact`]:
//! every surface point read through the smooth interpolant of the bone's
//! signed distance), the muscles kept apart against each other's held
//! planes ([`super::super::mesh_contact::MeshContact`] with
//! [`super::super::mesh_contact::MeshContact::frozen`]), and the tethers of
//! loose tissue between them ([`super::super::interface::SharedInterface`]
//! with [`super::super::interface::InterfaceLaw::Tethered`]). On the curl's
//! first 12 steps they were most of the host's terms' time
//! (`KENOMA_CUDA_TERM_PROFILE`): 51,600 points read against the bones'
//! grids and 9,300 planes an evaluation, of which about 63 points and 200
//! planes press, and every tethered point.
//!
//! The device finds every item's gap, pressure and energy; the host reads
//! back which press (a byte each) and makes the plan of the pressing items:
//! each one's nodes with their coefficients (a plane's slope, made by
//! [`super::super::mesh_contact::MeshContact::slopes`] itself, so it is the
//! term's to the bit; a point's corner weights; a tethered point's shares,
//! made by [`super::super::interface::SharedInterface::anchor_shares`]) in
//! the system's numbering and over the unknowns (each tied node spread over
//! its masters as [`super::super::extension::Extension::targets`] gives
//! them). The device then sums each node's force and each block over the
//! pressing items in their order. Within a term every sum is the term's
//! own, in its order, so with no tied nodes the two contacts' energy,
//! forces and blocks are the CPU's bit for bit, and the tethers' to the
//! last place of `tanh`, `exp` and `log1p` (`tests/tissue_cuda_contact.rs`);
//! over the unknowns a block is the sum of each item's spread block, where
//! the CPU spreads the summed block (rounding only).
//! `KENOMA_CUDA_CONTACT=off` keeps them on the host, as lane GPU3 did.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use nalgebra::Vector3;

use super::super::extension::Extension;
use super::super::interface::{InterfaceLaw, Tangential};
use biomech_cuda::AnchorLaw as Law;
use super::super::sparse::BlockMatrix;
use super::{DeviceContact, System};

/// `KENOMA_CUDA_CONTACT=off` keeps the contact terms on the host.
pub(super) const CONTACT_VARIABLE: &str = "KENOMA_CUDA_CONTACT";

/// Whether the contact terms go to the device.
pub(super) fn contact_wanted() -> bool {
    static WANTED: OnceLock<bool> = OnceLock::new();
    *WANTED.get_or_init(|| {
        !std::env::var(CONTACT_VARIABLE).is_ok_and(|value| value.trim().eq_ignore_ascii_case("off"))
    })
}

/// A plan with the places of its blocks outside the pattern, shared (lane
/// GPU5 knows a set of places again by that).
pub(super) type KeyedPlan = (biomech_cuda::ContactPlan, Arc<Vec<(usize, usize)>>);

/// `KENOMA_CUDA_SLIDES=off` keeps the bonded and held frictionless
/// interfaces (the deep fascia's slides) on the host, as before lane GPU6;
/// the tethers stay on the device with the other contact terms.
pub(super) const SLIDES_VARIABLE: &str = "KENOMA_CUDA_SLIDES";

/// Whether the bonded and held frictionless interfaces go to the device.
fn slides_wanted() -> bool {
    static WANTED: OnceLock<bool> = OnceLock::new();
    *WANTED.get_or_init(|| {
        !std::env::var(SLIDES_VARIABLE).is_ok_and(|value| value.trim().eq_ignore_ascii_case("off"))
    })
}

/// A node list with a coefficient (3 numbers) for each node.
type List = Vec<(usize, [f64; 3])>;

/// One item the device evaluates: an obstacle term's surface point (its
/// corners and weights), or a mesh term's held plane (the term's index
/// among the system's terms, and the plane's index among its planes).
#[derive(Clone, Copy, Debug)]
enum Item {
    Point {
        nodes: [usize; 8],
        weights: [f64; 8],
    },
    Plane {
        term: usize,
        held: usize,
    },
    Tether {
        term: usize,
        point: usize,
        /// Whether the item acts through the point's held closest point
        /// (else through its anchor).
        held: bool,
    },
}

/// A system's contact terms as the device takes them, with what the host
/// needs to make each evaluation's plan.
pub(super) struct HostContacts {
    /// For each of the system's terms, its energy's place among the
    /// device's energies (obstacle terms first, then mesh terms), if it is
    /// evaluated there.
    pub(super) energy_slot: Vec<Option<usize>>,
    grids: Vec<biomech_cuda::GridShape>,
    grid_values: Vec<f64>,
    points: Vec<biomech_cuda::CarriedPoint>,
    obstacle_terms: Vec<biomech_cuda::ObstacleTerm>,
    obstacle_first: Vec<u32>,
    obstacle_points: Vec<u32>,
    obstacle_multipliers: Vec<f64>,
    sample_start: Vec<u32>,
    sample_nodes: Vec<u32>,
    sample_weights: Vec<f64>,
    vertices: Vec<biomech_cuda::CarriedPoint>,
    triangles: Vec<[u32; 3]>,
    mesh_terms: Vec<biomech_cuda::MeshTerm>,
    mesh_first: Vec<u32>,
    planes: Vec<biomech_cuda::Plane>,
    tether_terms: Vec<biomech_cuda::TetherTerm>,
    tether_first: Vec<u32>,
    tethers: Vec<biomech_cuda::Tether>,
    /// The obstacle items, then the tethered points, then the planes.
    items: Vec<Item>,
    /// Each item's node lists, made when it first presses: in the system's
    /// numbering, and over the unknowns.
    lists: Vec<Option<(List, List)>>,
    /// The last plan made, with the keys of its blocks outside the pattern.
    last: Option<KeyedPlan>,
}

fn to_u32(value: usize) -> Result<u32, String> {
    u32::try_from(value).map_err(|_| "a contact index does not fit 32 bits".to_owned())
}

impl HostContacts {
    /// The system's contact terms the device can evaluate; `None` when it
    /// has none.
    pub(super) fn new(system: &System<'_>) -> Result<Option<Self>, String> {
        if !contact_wanted() {
            return Ok(None);
        }
        let mut found = Self {
            energy_slot: vec![None; system.terms.len()],
            grids: Vec::new(),
            grid_values: Vec::new(),
            points: Vec::new(),
            obstacle_terms: Vec::new(),
            obstacle_first: vec![0],
            obstacle_points: Vec::new(),
            obstacle_multipliers: Vec::new(),
            sample_start: vec![0],
            sample_nodes: Vec::new(),
            sample_weights: Vec::new(),
            vertices: Vec::new(),
            triangles: Vec::new(),
            mesh_terms: Vec::new(),
            mesh_first: vec![0],
            tether_terms: Vec::new(),
            tether_first: vec![0],
            tethers: Vec::new(),
            planes: Vec::new(),
            items: Vec::new(),
            lists: Vec::new(),
            last: None,
        };
        // Grids, surfaces and carried meshes shared by several terms are
        // given once (by address: they are the tissue's own, alive while
        // the system is).
        let mut grids: Vec<(usize, u32)> = Vec::new();
        let mut surfaces: Vec<(usize, u32)> = Vec::new();
        let mut samples: Vec<(usize, u32)> = Vec::new();
        let mut meshes: Vec<(usize, u32)> = Vec::new();
        let node_count = system.node_count;
        let carried = |nodes: &[usize; 8], weights: &[f64; 8], area: f64| {
            if nodes.iter().any(|&node| node >= node_count) {
                return None;
            }
            Some(biomech_cuda::CarriedPoint {
                nodes: nodes.map(|node| node as u32),
                weights: *weights,
                area,
            })
        };
        // Obstacle terms first, then mesh terms (the device's order).
        let mut mesh_list = Vec::new();
        let mut tether_list = Vec::new();
        for (index, term) in system.terms.iter().enumerate() {
            match term.device_contact() {
                Some(DeviceContact::Obstacle {
                    contact,
                    multipliers,
                }) => {
                    let grid = contact.obstacle.distance;
                    let address = std::ptr::from_ref(grid) as usize;
                    let grid_index = match grids.iter().find(|(known, _)| *known == address) {
                        Some(&(_, place)) => place,
                        None => {
                            let place = to_u32(found.grids.len())?;
                            let origin = grid.origin();
                            let dimensions = grid.dimensions();
                            found.grids.push(biomech_cuda::GridShape {
                                origin: [origin.x, origin.y, origin.z],
                                spacing: grid.spacing(),
                                dimensions: [
                                    to_u32(dimensions[0])?,
                                    to_u32(dimensions[1])?,
                                    to_u32(dimensions[2])?,
                                ],
                                first: found.grid_values.len() as u64,
                            });
                            found.grid_values.extend_from_slice(grid.values());
                            grids.push((address, place));
                            place
                        }
                    };
                    let surface = contact.surface;
                    let address = std::ptr::from_ref(surface) as usize;
                    let first = match surfaces.iter().find(|(known, _)| *known == address) {
                        Some(&(_, first)) => first,
                        None => {
                            let first = to_u32(found.points.len())?;
                            for point in &surface.points {
                                let Some(point) = carried(&point.nodes, &point.weights, point.area)
                                else {
                                    return Ok(None);
                                };
                                found.points.push(point);
                            }
                            surfaces.push((address, first));
                            first
                        }
                    };
                    found.energy_slot[index] = Some(found.obstacle_terms.len());
                    found.obstacle_terms.push(biomech_cuda::ObstacleTerm {
                        grid: grid_index,
                        rotation: contact
                            .obstacle
                            .rotation
                            .as_slice()
                            .try_into()
                            .map_err(|_| "a rotation is not 3 × 3")?,
                        translation: [
                            contact.obstacle.translation.x,
                            contact.obstacle.translation.y,
                            contact.obstacle.translation.z,
                        ],
                        stiffness: contact.settings.stiffness,
                        offset: contact.settings.offset,
                    });
                    for (point_index, point) in surface.points.iter().enumerate() {
                        found.obstacle_points.push(first + to_u32(point_index)?);
                        found
                            .obstacle_multipliers
                            .push(multipliers.get(point_index).copied().unwrap_or(0.0));
                        found.items.push(Item::Point {
                            nodes: point.nodes,
                            weights: point.weights,
                        });
                    }
                    found
                        .obstacle_first
                        .push(to_u32(found.obstacle_points.len())?);
                }
                Some(DeviceContact::Mesh { .. }) => mesh_list.push(index),
                Some(DeviceContact::Tether { interface, .. }) => {
                    if slides_wanted()
                        || matches!(interface.settings.law, InterfaceLaw::Tethered { .. })
                    {
                        tether_list.push(index);
                    }
                }
                None => {}
            }
        }
        let obstacle_terms = found.obstacle_terms.len();
        let obstacle_items = std::mem::take(&mut found.items);
        for index in mesh_list {
            let Some(DeviceContact::Mesh { contact, planes }) =
                system.terms[index].device_contact()
            else {
                continue;
            };
            let surface = contact.surface;
            let address = std::ptr::from_ref(surface) as usize;
            let sample_base = match samples.iter().find(|(known, _)| *known == address) {
                Some(&(_, first)) => first,
                None => {
                    let first = to_u32(found.sample_start.len() - 1)?;
                    for point in &surface.points {
                        for &(node, weight) in &point.nodes {
                            if node >= node_count {
                                return Ok(None);
                            }
                            found.sample_nodes.push(to_u32(node)?);
                            found.sample_weights.push(weight);
                        }
                        found.sample_start.push(to_u32(found.sample_nodes.len())?);
                    }
                    samples.push((address, first));
                    first
                }
            };
            let other = contact.other;
            let address = std::ptr::from_ref(other) as usize;
            let triangle_base = match meshes.iter().find(|(known, _)| *known == address) {
                Some(&(_, triangles)) => triangles,
                None => {
                    let vertices = to_u32(found.vertices.len())?;
                    let triangles = to_u32(found.triangles.len())?;
                    for vertex in &other.vertices {
                        let Some(vertex) = carried(&vertex.nodes, &vertex.weights, 0.0) else {
                            return Ok(None);
                        };
                        found.vertices.push(vertex);
                    }
                    for triangle in &other.triangles {
                        if triangle
                            .iter()
                            .any(|&corner| corner as usize >= other.vertices.len())
                        {
                            return Ok(None);
                        }
                        found
                            .triangles
                            .push(triangle.map(|corner| corner + vertices));
                    }
                    meshes.push((address, triangles));
                    triangles
                }
            };
            let k = contact.settings.stiffness;
            // The pressures' part of the energy, as `accumulate` sums it.
            let area_of = |index: usize| {
                planes
                    .get(index)
                    .map(|held| held.point)
                    .and_then(|point| surface.points.get(point))
                    .map_or(0.0, |point| point.area)
            };
            let constant: f64 = contact
                .multipliers
                .iter()
                .enumerate()
                .map(|(index, multiplier)| -0.5 * area_of(index) * multiplier * multiplier / k)
                .sum();
            let term = to_u32(found.mesh_terms.len())?;
            found.energy_slot[index] = Some(obstacle_terms + found.mesh_terms.len());
            found.mesh_terms.push(biomech_cuda::MeshTerm {
                stiffness: k,
                offset: contact.settings.offset,
                constant,
            });
            for (held_index, held) in planes.iter().enumerate() {
                // A plane whose point or triangle is missing is read as
                // nothing, as `readings` reads it.
                let (Some(point), true) = (
                    surface.points.get(held.point),
                    held.plane.triangle < other.triangles.len(),
                ) else {
                    continue;
                };
                let normal = held.plane.normal;
                found.planes.push(biomech_cuda::Plane {
                    term,
                    point: sample_base + to_u32(held.point)?,
                    triangle: triangle_base + to_u32(held.plane.triangle)?,
                    weights: held.plane.weights,
                    normal: [normal.x, normal.y, normal.z],
                    area: point.area,
                    multiplier: contact.multipliers.get(held_index).copied().unwrap_or(0.0),
                });
                found.items.push(Item::Plane {
                    term: index,
                    held: held_index,
                });
            }
            found.mesh_first.push(to_u32(found.planes.len())?);
        }
        let plane_items = std::mem::take(&mut found.items);
        // The tethers: each point pulled towards its anchor on the other
        // body's side; every point presses.
        let mut patches: Vec<(usize, u32)> = Vec::new();
        for index in tether_list {
            let Some(DeviceContact::Tether {
                interface,
                stiffness,
                limit,
            }) = system.terms[index].device_contact()
            else {
                continue;
            };
            let patch = &interface.patch;
            let address = std::ptr::from_ref(patch) as usize;
            let triangle_base = match patches.iter().find(|(known, _)| *known == address) {
                Some(&(_, triangles)) => triangles,
                None => {
                    let vertices = to_u32(found.vertices.len())?;
                    let triangles = to_u32(found.triangles.len())?;
                    for vertex in &patch.vertices {
                        let Some(vertex) = carried(&vertex.nodes, &vertex.weights, 0.0) else {
                            return Ok(None);
                        };
                        found.vertices.push(vertex);
                    }
                    for triangle in &patch.triangles {
                        if triangle
                            .iter()
                            .any(|&corner| corner as usize >= patch.vertices.len())
                        {
                            return Ok(None);
                        }
                        found
                            .triangles
                            .push(triangle.map(|corner| corner + vertices));
                    }
                    patches.push((address, triangles));
                    triangles
                }
            };
            let term = to_u32(found.tether_terms.len())?;
            found.tether_terms.push(biomech_cuda::TetherTerm {
                stiffness,
                limit,
                penalty: interface.settings.stiffness,
            });
            for (point_index, point) in interface.points.iter().enumerate() {
                if point.anchor.0 >= patch.triangles.len()
                    || point.nodes.iter().any(|&(node, _)| node >= node_count)
                {
                    return Ok(None);
                }
                let pairing = interface
                    .held
                    .as_ref()
                    .and_then(|held| held.get(point_index).copied().flatten());
                if pairing.is_some_and(|pairing| pairing.triangle >= patch.triangles.len()) {
                    return Ok(None);
                }
                // The point's items, each with whether it acts through the
                // held point (else through the anchor).
                let laws: &[(Law, bool)] = match (interface.settings.law, pairing.is_some()) {
                    (InterfaceLaw::Tethered { .. }, _) => &[(Law::Saturating, false)],
                    (InterfaceLaw::Bonded, _) => &[(Law::Bonded, false)],
                    (InterfaceLaw::Touching, true) => &[(Law::Touching, true)],
                    (InterfaceLaw::Sliding(Tangential::Free), true) => {
                        &[(Law::SlidingNormal, true)]
                    }
                    (InterfaceLaw::Sliding(Tangential::Saturating { .. }), true) => {
                        &[(Law::SlidingNormalPart, true), (Law::SlidingShear, false)]
                    }
                    // Unpaired: the shear alone, or nothing.
                    (InterfaceLaw::Sliding(Tangential::Saturating { .. }), false) => {
                        &[(Law::Saturating, false)]
                    }
                    (InterfaceLaw::Touching | InterfaceLaw::Sliding(Tangential::Free), false) => {
                        &[]
                    }
                };
                if laws.is_empty() {
                    continue;
                }
                let sample = to_u32(found.sample_start.len() - 1)?;
                for &(node, weight) in &point.nodes {
                    found.sample_nodes.push(to_u32(node)?);
                    found.sample_weights.push(weight);
                }
                found.sample_start.push(to_u32(found.sample_nodes.len())?);
                let (held_triangle, held_weights, normal) = match pairing {
                    Some(pairing) => (
                        pairing.triangle,
                        pairing.weights,
                        [pairing.normal.x, pairing.normal.y, pairing.normal.z],
                    ),
                    None => (point.anchor.0, point.anchor.1, [0.0; 3]),
                };
                for &(law, through_held) in laws {
                    found.tethers.push(biomech_cuda::Tether {
                        term,
                        point: sample,
                        law,
                        triangle: triangle_base + to_u32(point.anchor.0)?,
                        weights: point.anchor.1,
                        rest_offset: [
                            point.rest_offset.x,
                            point.rest_offset.y,
                            point.rest_offset.z,
                        ],
                        area: point.area,
                        held_triangle: triangle_base + to_u32(held_triangle)?,
                        held_weights,
                        normal,
                        rest_gap: point.rest_gap,
                    });
                    found.items.push(Item::Tether {
                        term: index,
                        point: point_index,
                        held: through_held,
                    });
                }
            }
            found.tether_first.push(to_u32(found.tethers.len())?);
            found.energy_slot[index] =
                Some(obstacle_terms + found.mesh_terms.len() + found.tether_terms.len() - 1);
        }
        let tether_items = std::mem::take(&mut found.items);
        found.items = obstacle_items;
        found.items.extend(tether_items);
        found.items.extend(plane_items);
        if found.obstacle_terms.is_empty()
            && found.mesh_terms.is_empty()
            && found.tether_terms.is_empty()
        {
            return Ok(None);
        }
        found.lists = vec![None; found.items.len()];
        Ok(Some(found))
    }

    /// The terms as [`biomech_cuda::Bricks::set_contacts`] takes them.
    pub(super) fn set(&self) -> biomech_cuda::ContactSet<'_> {
        biomech_cuda::ContactSet {
            grids: &self.grids,
            grid_values: &self.grid_values,
            points: &self.points,
            obstacle_terms: &self.obstacle_terms,
            obstacle_first: &self.obstacle_first,
            obstacle_points: &self.obstacle_points,
            obstacle_multipliers: &self.obstacle_multipliers,
            sample_start: &self.sample_start,
            sample_nodes: &self.sample_nodes,
            sample_weights: &self.sample_weights,
            vertices: &self.vertices,
            triangles: &self.triangles,
            mesh_terms: &self.mesh_terms,
            mesh_first: &self.mesh_first,
            planes: &self.planes,
            tether_terms: &self.tether_terms,
            tether_first: &self.tether_first,
            tethers: &self.tethers,
        }
    }

    /// Item `item`'s node lists: in the system's numbering, and over the
    /// unknowns.
    fn lists(&mut self, system: &System<'_>, item: usize) -> Result<&(List, List), String> {
        if self.lists.get(item).is_some_and(Option::is_none) {
            let made = match self.items.get(item) {
                Some(Item::Point { nodes, weights }) => {
                    let full: List = nodes
                        .iter()
                        .zip(weights)
                        .map(|(&node, &weight)| (node, [weight, 0.0, 0.0]))
                        .collect();
                    let reduced = spread_list(&system.extension, &full, false);
                    (full, reduced)
                }
                Some(&Item::Plane { term, held }) => {
                    let Some(DeviceContact::Mesh { contact, planes }) = system
                        .terms
                        .get(term)
                        .and_then(|term| term.device_contact())
                    else {
                        return Err("a mesh term went missing".into());
                    };
                    let Some(held) = planes.get(held) else {
                        return Err("a held plane went missing".into());
                    };
                    let full: List = contact
                        .slopes(
                            held.point,
                            held.plane.normal,
                            held.plane.triangle,
                            held.plane.weights,
                        )
                        .into_iter()
                        .map(|(node, slope)| (node, [slope.x, slope.y, slope.z]))
                        .collect();
                    let reduced = spread_list(&system.extension, &full, true);
                    (full, reduced)
                }
                Some(&Item::Tether { term, point, held }) => {
                    let Some(DeviceContact::Tether { interface, .. }) = system
                        .terms
                        .get(term)
                        .and_then(|term| term.device_contact())
                    else {
                        return Err("a tether went missing".into());
                    };
                    let shares = if held {
                        interface.held_shares(point)
                    } else {
                        interface
                            .points
                            .get(point)
                            .map(|point| interface.anchor_shares(point))
                    };
                    let Some(shares) = shares else {
                        return Err("a tethered point went missing".into());
                    };
                    let full: List = shares
                        .into_iter()
                        .map(|(node, share)| (node, [share, 0.0, 0.0]))
                        .collect();
                    let reduced = spread_list(&system.extension, &full, false);
                    (full, reduced)
                }
                None => return Err("a contact item is out of range".into()),
            };
            if let Some(place) = self.lists.get_mut(item) {
                *place = Some(made);
            }
        }
        self.lists
            .get(item)
            .and_then(Option::as_ref)
            .ok_or_else(|| "a contact item is out of range".to_owned())
    }

    /// The plan of the items `activity` finds pressing.
    ///
    /// With `pattern` (the reduced matrix the blocks go to), also each
    /// block row's columns, their slots in the pattern, and the keys of
    /// the blocks outside it (returned, in the order of the plan's
    /// [`biomech_cuda::ContactPlan::outside`]). A plan of the same pressing
    /// items as the last is the last one again (with the same keys, shared:
    /// lane GPU5 knows them again by that).
    pub(super) fn plan(
        &mut self,
        system: &System<'_>,
        obstacle_active: &[u8],
        tether_active: &[u8],
        plane_active: &[u8],
        pattern: Option<&BlockMatrix>,
    ) -> Result<KeyedPlan, String> {
        if tether_active.len() != self.tethers.len() {
            return Err("the tethers' flags have another length".into());
        }
        let items: Vec<u32> = obstacle_active
            .iter()
            .chain(tether_active)
            .chain(plane_active)
            .enumerate()
            .filter(|(_, &flag)| flag != 0)
            .map(|(item, _)| to_u32(item))
            .collect::<Result<_, _>>()?;
        if let Some((plan, keys)) = &self.last {
            if plan.items == items && (pattern.is_none() || !plan.block_column_start.is_empty()) {
                return Ok((plan.clone(), Arc::clone(keys)));
            }
        }
        let (mut plan, keys) = self.plan_of(system, &items)?;
        if let Some(pattern) = pattern {
            let keys = Arc::new(columns_of(&mut plan, pattern)?);
            self.last = Some((plan.clone(), Arc::clone(&keys)));
            return Ok((plan, keys));
        }
        let keys = Arc::new(keys);
        self.last = Some((plan.clone(), Arc::clone(&keys)));
        Ok((plan, keys))
    }

    /// The places of the blocks outside `pattern` (in increasing order)
    /// that the obstacle items `obstacle_near` and planes `plane_near`
    /// flag, with every tethered point (a held contact's too, pressing or
    /// not: lane GPU6), would make were they all to press
    /// (lane GPU5): the candidates of a covering pattern
    /// ([`biomech_cuda::Bricks::contact_near`]).
    pub(super) fn candidate_keys(
        &mut self,
        system: &System<'_>,
        obstacle_near: &[u8],
        plane_near: &[u8],
        pattern: &BlockMatrix,
    ) -> Result<Vec<(usize, usize)>, String> {
        let tethers = vec![1_u8; self.tethers.len()];
        let items: Vec<u32> = obstacle_near
            .iter()
            .chain(&tethers)
            .chain(plane_near)
            .enumerate()
            .filter(|(_, &flag)| flag != 0)
            .map(|(item, _)| to_u32(item))
            .collect::<Result<_, _>>()?;
        let (mut plan, _) = self.plan_of(system, &items)?;
        columns_of(&mut plan, pattern)
    }

    /// The plan of the pressing items `items` (without the columns).
    fn plan_of(
        &mut self,
        system: &System<'_>,
        items: &[u32],
    ) -> Result<(biomech_cuda::ContactPlan, Vec<(usize, usize)>), String> {
        let mut plan = biomech_cuda::ContactPlan {
            forces_start: vec![0],
            blocks_start: vec![0],
            ..Default::default()
        };
        let mut force_entries: Vec<(u32, u32, u32)> = Vec::new();
        let mut block_entries: Vec<(u32, u32, u32)> = Vec::new();
        for &item in items {
            let item = item as usize;
            let j = to_u32(plan.items.len())?;
            plan.items.push(to_u32(item)?);
            let (full, reduced) = self.lists(system, item)?;
            for (slot, (node, coef)) in full.iter().enumerate() {
                force_entries.push((to_u32(*node)?, j, to_u32(slot)?));
                plan.forces_nodes.push(to_u32(*node)?);
                plan.forces_coef.extend_from_slice(coef);
            }
            plan.forces_start.push(to_u32(plan.forces_nodes.len())?);
            for (slot, (node, coef)) in reduced.iter().enumerate() {
                block_entries.push((to_u32(*node)?, j, to_u32(slot)?));
                plan.blocks_nodes.push(to_u32(*node)?);
                plan.blocks_coef.extend_from_slice(coef);
            }
            plan.blocks_start.push(to_u32(plan.blocks_nodes.len())?);
        }
        // Rows in increasing order, each row's items in their order: the
        // entries were made in the order of the items and of each item's
        // slots, and a counting sort by row keeps that order (lane GPU6; a
        // stable sort did the same in O(n log n)).
        let rows = |entries: &mut Vec<(u32, u32, u32)>,
                    nodes: &mut Vec<u32>,
                    start: &mut Vec<u32>,
                    items: &mut Vec<u32>,
                    slots: &mut Vec<u32>|
         -> Result<(), String> {
            let count = entries
                .iter()
                .map(|&(row, _, _)| row as usize + 1)
                .max()
                .unwrap_or(0);
            let mut first = vec![0_usize; count + 1];
            for &(row, _, _) in entries.iter() {
                first[row as usize + 1] += 1;
            }
            for row in 0..count {
                first[row + 1] += first[row];
            }
            items.resize(entries.len(), 0);
            slots.resize(entries.len(), 0);
            let mut next = first.clone();
            for &(row, item, slot) in entries.iter() {
                let place = next[row as usize];
                items[place] = item;
                slots[place] = slot;
                next[row as usize] += 1;
            }
            start.push(0);
            for row in 0..count {
                if first[row + 1] > first[row] {
                    nodes.push(to_u32(row)?);
                    start.push(to_u32(first[row + 1])?);
                }
            }
            Ok(())
        };
        rows(
            &mut force_entries,
            &mut plan.force_rows,
            &mut plan.force_row_start,
            &mut plan.force_items,
            &mut plan.force_slots,
        )?;
        rows(
            &mut block_entries,
            &mut plan.block_rows,
            &mut plan.block_row_start,
            &mut plan.block_items,
            &mut plan.block_slots,
        )?;
        Ok((plan, Vec::new()))
    }
}

/// Each of `plan`'s block rows' columns (every column its items reach,
/// increasing) and their slots in `pattern`; the keys of those outside it.
fn columns_of(
    plan: &mut biomech_cuda::ContactPlan,
    pattern: &BlockMatrix,
) -> Result<Vec<(usize, usize)>, String> {
    let row_columns = |row: usize| -> Vec<u32> {
        let (Some(&first), Some(&last)) = (
            plan.block_row_start.get(row),
            plan.block_row_start.get(row + 1),
        ) else {
            return Vec::new();
        };
        let mut columns: Vec<u32> = Vec::new();
        for &item in &plan.block_items[first as usize..last as usize] {
            let (Some(&from), Some(&to)) = (
                plan.blocks_start.get(item as usize),
                plan.blocks_start.get(item as usize + 1),
            ) else {
                continue;
            };
            columns.extend_from_slice(&plan.blocks_nodes[from as usize..to as usize]);
        }
        columns.sort_unstable();
        columns.dedup();
        columns
    };
    let rows = plan.block_rows.len();
    #[cfg(feature = "parallel")]
    let per_row: Vec<Vec<u32>> = {
        use rayon::prelude::*;
        (0..rows).into_par_iter().map(row_columns).collect()
    };
    #[cfg(not(feature = "parallel"))]
    let per_row: Vec<Vec<u32>> = (0..rows).map(row_columns).collect();
    let mut keys = Vec::new();
    plan.block_column_start = vec![0];
    plan.block_columns.clear();
    plan.block_column_slots.clear();
    plan.outside.clear();
    for (row, columns) in plan.block_rows.iter().zip(per_row) {
        for column in columns {
            let slot = match pattern.slot(*row as usize, column as usize) {
                Some(slot) => to_u32(slot)?,
                None => {
                    plan.outside.push(to_u32(plan.block_columns.len())?);
                    keys.push((*row as usize, column as usize));
                    u32::MAX
                }
            };
            plan.block_columns.push(column);
            plan.block_column_slots.push(slot);
        }
        plan.block_column_start
            .push(to_u32(plan.block_columns.len())?);
    }
    Ok(keys)
}

/// `list` (nodes in the system's numbering) spread over the unknowns: each
/// tied node's coefficient shared among its masters by their weights, each
/// unknown's sum begun from zero in the order of the list; increasing by
/// node. `vector`: all three numbers are spread (a slope), else the first
/// alone (a weight).
fn spread_list(extension: &Extension, list: &List, vector: bool) -> List {
    let mut sums: BTreeMap<usize, [f64; 3]> = BTreeMap::new();
    for &(node, coef) in list {
        let (targets, weights, count) = extension.targets(node);
        for (&target, &weight) in targets.iter().zip(&weights).take(count) {
            let sum = sums.entry(target).or_insert([0.0; 3]);
            if vector {
                let part = Vector3::from(coef) * weight;
                for axis in 0..3 {
                    sum[axis] += part[axis];
                }
            } else {
                sum[0] += coef[0] * weight;
            }
        }
    }
    sums.into_iter().collect()
}

