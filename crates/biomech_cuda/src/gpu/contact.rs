//! The tissue's contact terms on the GPU (lane GPU4, `kernels/contact.cu`):
//! a body's surface points against a rigid obstacle's signed distance (the
//! bones), a body's points held against the planes of another body's
//! triangles (the muscles kept apart), and the tethers between muscles (a
//! point pulled towards its anchor on the other body by the saturating
//! shear law).
//!
//! The host describes a system's contact terms once ([`ContactSet`],
//! [`super::Bricks::set_contacts`]); the tables that do not change from
//! one system to the next (the grids, the surfaces, the carried meshes)
//! are copied only when they change. Each evaluation then has three
//! stages, at the positions the bricks were last given
//! ([`super::Bricks::points`]):
//!
//! 1. [`super::Bricks::contact_activity`]: every point's and plane's gap
//!    and pressure, each term's energy, and which of them press (a byte
//!    each);
//! 2. [`super::Bricks::contact_forces`]: from the host's plan of the
//!    pressing items (their nodes, and the nodes each reaches;
//!    [`ContactPlan`]), the force on every node they reach;
//! 3. [`super::Bricks::contact_blocks`]: with the stiffness, their blocks
//!    over the unknowns, each block summed over the items in their order;
//!    those in the reduced matrix's pattern are kept on the device and
//!    added to it by the next assembly, those outside it are returned.
//!
//! What crosses: the plan (a few hundred items' node lists), the bytes of
//! activity, the forces on the nodes reached, the energies, and the blocks
//! outside the pattern.
//!
//! **Unsafe code.** The module's only unsafe operations are kernel
//! launches. Their invariants: every index a kernel reads is checked on the
//! host against what it indexes before the arrays are copied
//! ([`ContactState::set`] for the tables and items, [`ContactState::plan`]
//! for a plan, [`ContactState::set_pattern`] for the pattern), every device
//! array is at least as long as the kernels index it for the counts given
//! (allocated with those lengths here), and every copy and launch is on the
//! bricks' one stream, which each stage waits for before it returns.
#![allow(unsafe_code)]

use std::sync::Arc;

use cudarc::driver::{
    CudaSlice, CudaStream, DeviceRepr, LaunchConfig, PushKernelArg, ValidAsZeroBits,
};

use super::kernels::Kernels;
use crate::CudaError;

fn driver(error: cudarc::driver::DriverError) -> CudaError {
    CudaError::Driver(error.to_string())
}

fn to_u32(what: &'static str, value: usize) -> Result<u32, CudaError> {
    u32::try_from(value).map_err(|_| CudaError::TooLarge { what, value })
}

fn to_i32(what: &'static str, value: usize) -> Result<i32, CudaError> {
    i32::try_from(value).map_err(|_| CudaError::TooLarge { what, value })
}

fn invalid<T>(what: &str) -> Result<T, CudaError> {
    Err(CudaError::InvalidPattern(format!("contact: {what}")))
}

/// Threads per block.
const THREADS: u32 = 128;

fn spread(count: usize) -> Result<LaunchConfig, CudaError> {
    let count = to_u32("threads", count)?;
    Ok(LaunchConfig {
        grid_dim: (count.div_ceil(THREADS).max(1), 1, 1),
        block_dim: (THREADS, 1, 1),
        shared_mem_bytes: 0,
    })
}

/// A signed distance on a regular grid: its first node's place, its
/// spacing, its numbers of nodes along each axis, and where its values
/// begin in [`ContactSet::grid_values`] (`x` fastest, then `y`, then `z`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridShape {
    pub origin: [f64; 3],
    pub spacing: f64,
    pub dimensions: [u32; 3],
    pub first: u64,
}

/// A point carried by the eight corners of a cube: the corners' nodes,
/// their weights, and the area it stands for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarriedPoint {
    pub nodes: [u32; 8],
    pub weights: [f64; 8],
    pub area: f64,
}

/// One obstacle term: its grid, where the grid's frame is (`rotation`
/// column major, `translation`), its penalty and offset, and its points
/// (the items `first .. first + count` of the obstacle items).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObstacleTerm {
    pub grid: u32,
    pub rotation: [f64; 9],
    pub translation: [f64; 3],
    pub stiffness: f64,
    pub offset: f64,
}

/// One mesh term: its penalty, its offset, and the part of its energy its
/// pressures carry whatever presses (summed by the host as the term sums
/// it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshTerm {
    pub stiffness: f64,
    pub offset: f64,
    pub constant: f64,
}

/// One held plane: its term, its point (in the samples), its triangle (in
/// the triangles), the place on the triangle, the unit direction, the
/// point's area and the plane's pressure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plane {
    pub term: u32,
    pub point: u32,
    pub triangle: u32,
    pub weights: [f64; 3],
    pub normal: [f64; 3],
    pub area: f64,
    pub multiplier: f64,
}

/// What one item of a term of points held to places on another body's
/// triangles does (`SharedInterface`'s laws; lane GPU6 added every law but
/// GPU4's tether). "The anchor" is the item's `triangle` and `weights`;
/// "the held point" its `held_triangle` and `held_weights`, with `normal`
/// and `rest_gap`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnchorLaw {
    /// The saturating shear `A φ(|r|)` of the offset `r` from the anchor
    /// (`InterfaceLaw::Tethered`, or a sliding point left unpaired); it
    /// always pulls.
    #[default]
    Saturating,
    /// `½ k A |r|²` (`InterfaceLaw::Bonded`); it always pulls.
    Bonded,
    /// `½ k A min(0, g − g₀)²`, `g` the gap along the held normal from the
    /// held point (`InterfaceLaw::Touching` on held pairings); it presses
    /// only while `g < g₀`.
    Touching,
    /// The tied normal `½ k A (g − g₀)²` of a frictionless sliding point
    /// (`InterfaceLaw::Sliding(Tangential::Free)` on held pairings), with
    /// its energy; it always pulls.
    SlidingNormal,
    /// The tied normal's force and block alone of a sliding point with the
    /// saturating shear (its energy is the next item's).
    SlidingNormalPart,
    /// That point's shear through its anchor, with the point's whole
    /// energy, `½ k A (g − g₀)² + A φ(|r|)`, and the anchor's slope as the
    /// CPU forms it (the whole slope less the normal part).
    SlidingShear,
}

impl AnchorLaw {
    fn code(self) -> f64 {
        match self {
            Self::Saturating => 0.0,
            Self::Bonded => 1.0,
            Self::Touching => 2.0,
            Self::SlidingNormal => 3.0,
            Self::SlidingNormalPart => 4.0,
            Self::SlidingShear => 5.0,
        }
    }
}

/// One tether term: the saturating shear law's stiffness and limit, and
/// the penalty `k` of a bond, contact or tied normal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TetherTerm {
    pub stiffness: f64,
    pub limit: f64,
    pub penalty: f64,
}

/// One item of a tether term: its term, its point (in the samples), its
/// law, its anchor's triangle (in the triangles) and place on it, its
/// offset from the anchor at rest and its area; for the laws that read a
/// gap, its held closest point's triangle and place, the held normal and
/// the gap at rest (unused otherwise).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tether {
    pub term: u32,
    pub point: u32,
    pub law: AnchorLaw,
    pub triangle: u32,
    pub weights: [f64; 3],
    pub rest_offset: [f64; 3],
    pub area: f64,
    pub held_triangle: u32,
    pub held_weights: [f64; 3],
    pub normal: [f64; 3],
    pub rest_gap: f64,
}

/// A system's contact terms as the device evaluates them.
#[derive(Clone, Copy, Debug)]
pub struct ContactSet<'a> {
    pub grids: &'a [GridShape],
    pub grid_values: &'a [f64],
    /// The obstacles' surface points.
    pub points: &'a [CarriedPoint],
    pub obstacle_terms: &'a [ObstacleTerm],
    /// Each obstacle term's first item, and one past its last
    /// (`obstacle_terms.len() + 1` values from 0).
    pub obstacle_first: &'a [u32],
    /// Each obstacle item's point and pressure.
    pub obstacle_points: &'a [u32],
    pub obstacle_multipliers: &'a [f64],
    /// The mesh terms' sample points in compressed rows: their nodes and
    /// weights.
    pub sample_start: &'a [u32],
    pub sample_nodes: &'a [u32],
    pub sample_weights: &'a [f64],
    /// The carried meshes' vertices (their areas unused) and triangles.
    pub vertices: &'a [CarriedPoint],
    pub triangles: &'a [[u32; 3]],
    pub mesh_terms: &'a [MeshTerm],
    /// Each mesh term's first plane, and one past its last.
    pub mesh_first: &'a [u32],
    pub planes: &'a [Plane],
    pub tether_terms: &'a [TetherTerm],
    /// Each tether term's first point, and one past its last.
    pub tether_first: &'a [u32],
    pub tethers: &'a [Tether],
}

/// The pressing items of an evaluation and where they reach, made by the
/// host from [`ContactActivity`]. Item `j` is `items[j]`: an obstacle item
/// below the number of obstacle items, then a tethered point (all of them
/// press), then a plane.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContactPlan {
    pub items: Vec<u32>,
    /// Each item's nodes in the system's numbering, increasing, with their
    /// coefficients (3 each: a plane's slope; an obstacle point's weight
    /// first, then two zeros): `forces_start[j] .. forces_start[j + 1]`.
    pub forces_start: Vec<u32>,
    pub forces_nodes: Vec<u32>,
    pub forces_coef: Vec<f64>,
    /// The same over the unknowns (each tied node spread over its
    /// masters).
    pub blocks_start: Vec<u32>,
    pub blocks_nodes: Vec<u32>,
    pub blocks_coef: Vec<f64>,
    /// The nodes reached, increasing, each with its items in their order:
    /// `(item j, slot in j's node list)`.
    pub force_rows: Vec<u32>,
    pub force_row_start: Vec<u32>,
    pub force_items: Vec<u32>,
    pub force_slots: Vec<u32>,
    pub block_rows: Vec<u32>,
    pub block_row_start: Vec<u32>,
    pub block_items: Vec<u32>,
    pub block_slots: Vec<u32>,
    /// Each block row's columns, increasing (every column its items reach;
    /// `block_column_start` has one start per block row and one past the
    /// last), each with its slot in the reduced matrix's pattern, or
    /// `u32::MAX` outside it; and the places in `block_columns` of the
    /// blocks outside the pattern, in order. Empty when no stiffness is
    /// wanted.
    pub block_column_start: Vec<u32>,
    pub block_columns: Vec<u32>,
    pub block_column_slots: Vec<u32>,
    pub outside: Vec<u32>,
}

/// What [`super::Bricks::contact_activity`] finds: each obstacle term's
/// energy, then each mesh term's, then each tether term's; which obstacle
/// items press, and which planes (1 each when it does). Every tethered
/// point presses.
#[derive(Debug)]
pub struct ContactActivity<'a> {
    pub energies: &'a [f64],
    pub obstacle_active: &'a [u8],
    pub plane_active: &'a [u8],
    /// Which tethered points pull (1 each when one does): all of a
    /// saturating or bonded term's, a held contact's while pressed (lane
    /// GPU6).
    pub tether_active: &'a [u8],
}

/// The blocks [`super::Bricks::contact_blocks`] returns: those outside the
/// pattern, in the order of the plan's [`ContactPlan::outside`], 9 values
/// each (column major).
#[derive(Debug)]
pub struct OutsideBlocks<'a> {
    pub values: &'a [f64],
}

/// Which obstacle items and planes would press were their gaps a margin
/// smaller ([`super::Bricks::contact_near`], lane GPU5): 1 each that would.
#[derive(Debug)]
pub struct ContactNear<'a> {
    pub obstacle: &'a [u8],
    pub plane: &'a [u8],
}

/// How [`super::Bricks::contact_blocks_kept`] merges the host's blocks
/// outside the pattern with the contact's (lane GPU5): block `k` of the
/// result is the host's block `from_host[k]` (9 values each in `host`, the
/// host's sums) with the contact's block `from_device[k]` (in the order of
/// [`ContactPlan::outside`]) added to it; a negative index names no part.
#[derive(Clone, Copy, Debug)]
pub struct OutsideMerge<'a> {
    pub from_host: &'a [i32],
    pub from_device: &'a [i32],
    pub host: &'a [f64],
}

/// Seconds (as nanoseconds) and counts of the blocks stage's two halves:
/// the blocks' kernel, and the gather and copy of those outside the
/// pattern (lane GPU4's measurements).
static TIMES: [std::sync::atomic::AtomicU64; 4] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 4];

fn record(stage: usize, started: std::time::Instant) {
    use std::sync::atomic::Ordering;
    if let (Some(count), Some(time)) = (TIMES.get(2 * stage), TIMES.get(2 * stage + 1)) {
        count.fetch_add(1, Ordering::Relaxed);
        time.fetch_add(started.elapsed().as_nanos() as u64, Ordering::Relaxed);
    }
}

/// The contact blocks' kernel and their copy back so far: (count,
/// seconds) each.
pub fn contact_timings() -> [(u64, f64); 2] {
    use std::sync::atomic::Ordering;
    let read = |index: usize| {
        TIMES
            .get(index)
            .map_or(0, |value| value.load(Ordering::Relaxed))
    };
    [
        (read(0), read(1) as f64 * 1e-9),
        (read(2), read(3) as f64 * 1e-9),
    ]
}

/// A table copied to the device, with the host's copy it was made from.
pub(crate) struct Mirror<T: DeviceRepr> {
    host: Vec<T>,
    pub(crate) device: CudaSlice<T>,
}

/// Equal to the last bit (lane GPU8): what a [`Mirror`] need not copy
/// again.
pub(crate) trait Bits: Copy {
    fn same(self, other: Self) -> bool;
}

impl Bits for f64 {
    fn same(self, other: Self) -> bool {
        self.to_bits() == other.to_bits()
    }
}

impl Bits for u32 {
    fn same(self, other: Self) -> bool {
        self == other
    }
}

impl Bits for u64 {
    fn same(self, other: Self) -> bool {
        self == other
    }
}

impl Bits for i32 {
    fn same(self, other: Self) -> bool {
        self == other
    }
}

impl<T: DeviceRepr + ValidAsZeroBits + Clone + PartialEq + Bits> Mirror<T> {
    fn new(stream: &Arc<CudaStream>) -> Result<Self, CudaError> {
        Ok(Self {
            host: Vec::new(),
            device: stream.alloc_zeros::<T>(1).map_err(driver)?,
        })
    }

    /// Copies `values` when they differ from the last; whether they did.
    /// Since lane GPU8 only the span between the first and the last value
    /// that differ from the last (to the bit) is copied, the buffer being
    /// long enough: the device then holds `values` exactly, as when the
    /// whole list was copied (a contact plan merged from the last changes
    /// a few of its rows, and its longest lists were most of the copies up).
    #[track_caller]
    fn set(&mut self, stream: &Arc<CudaStream>, values: &[T]) -> Result<bool, CudaError> {
        if self.host.as_slice() == values {
            return Ok(false);
        }
        let (first, end) = if self.device.len() < values.len() {
            self.device = stream.alloc_zeros::<T>(values.len()).map_err(driver)?;
            (0, values.len())
        } else {
            let first = self
                .host
                .iter()
                .zip(values)
                .position(|(&old, &new)| !old.same(new))
                .unwrap_or_else(|| self.host.len().min(values.len()));
            let end = if self.host.len() == values.len() {
                let after = self
                    .host
                    .iter()
                    .rev()
                    .zip(values.iter().rev())
                    .take(values.len() - first)
                    .position(|(&old, &new)| !old.same(new))
                    .unwrap_or(values.len() - first);
                values.len() - after
            } else {
                values.len()
            };
            (first, end)
        };
        if first < end {
            let span = values
                .get(first..end)
                .ok_or_else(|| CudaError::WrongLength {
                    what: "a mirror's span",
                    expected: values.len(),
                    found: end,
                })?;
            stream
                .memcpy_htod(span, &mut self.device.slice_mut(first..end))
                .map_err(driver)?;
            super::sent::<T>(end - first);
        }
        if self.host.len() == values.len() {
            if let (Some(host), Some(span)) =
                (self.host.get_mut(first..end), values.get(first..end))
            {
                host.copy_from_slice(span);
            }
        } else {
            self.host.clear();
            self.host.extend_from_slice(values);
        }
        Ok(true)
    }
}

/// A device buffer at least as long as asked for.
fn room<T: DeviceRepr + ValidAsZeroBits>(
    stream: &Arc<CudaStream>,
    buffer: &mut CudaSlice<T>,
    length: usize,
) -> Result<(), CudaError> {
    if buffer.len() < length.max(1) {
        *buffer = stream.alloc_zeros::<T>(length.max(1)).map_err(driver)?;
    }
    Ok(())
}

/// The contact terms of the system last given, on the device.
pub(crate) struct ContactState {
    // Tables.
    grid_real: Mirror<f64>,
    grid_dims: Mirror<u32>,
    grid_first: Mirror<u64>,
    grid_values: Mirror<f64>,
    point_nodes: Mirror<u32>,
    point_weights: Mirror<f64>,
    point_areas: Mirror<f64>,
    sample_start: Mirror<u32>,
    sample_nodes: Mirror<u32>,
    sample_weights: Mirror<f64>,
    vertex_nodes: Mirror<u32>,
    vertex_weights: Mirror<f64>,
    triangles: Mirror<u32>,
    // The system's terms and items.
    obstacle_term_real: Mirror<f64>,
    obstacle_term_grid: Mirror<u32>,
    obstacle_first: Mirror<u32>,
    obstacle_item_term: Mirror<u32>,
    obstacle_item_point: Mirror<u32>,
    obstacle_multipliers: Mirror<f64>,
    mesh_term_real: Mirror<f64>,
    mesh_first: Mirror<u32>,
    plane_term: Mirror<u32>,
    plane_point: Mirror<u32>,
    plane_triangle: Mirror<u32>,
    plane_real: Mirror<f64>,
    plane_multipliers: Mirror<f64>,
    tether_term_real: Mirror<f64>,
    tether_first: Mirror<u32>,
    tether_term: Mirror<u32>,
    tether_point: Mirror<u32>,
    tether_triangle: Mirror<u32>,
    tether_real: Mirror<f64>,
    obstacle_count: usize,
    tether_count: usize,
    tether_terms: usize,
    /// Whether any tether term is a held contact ([`AnchorLaw::Touching`]),
    /// whose points' flags come back.
    tether_touching: bool,
    plane_count: usize,
    obstacle_terms: usize,
    mesh_terms: usize,
    /// The node count the plan is checked against.
    node_count: usize,
    // Each evaluation's values.
    kind: CudaSlice<i32>,
    obstacle_active: CudaSlice<u8>,
    obstacle_energy: CudaSlice<f64>,
    pull: CudaSlice<f64>,
    core: CudaSlice<f64>,
    plane_active: CudaSlice<u8>,
    plane_energy: CudaSlice<f64>,
    pressure: CudaSlice<f64>,
    tether_energy: CudaSlice<f64>,
    tether_active: CudaSlice<u8>,
    energies: CudaSlice<f64>,
    host_energies: Vec<f64>,
    host_obstacle_active: Vec<u8>,
    host_plane_active: Vec<u8>,
    host_tether_active: Vec<u8>,
    /// Whether each obstacle item and plane would press were its gap
    /// `margin` smaller (lane GPU5), on the device and as last read.
    margin: f64,
    obstacle_near: CudaSlice<u8>,
    plane_near: CudaSlice<u8>,
    host_obstacle_near: Vec<u8>,
    host_plane_near: Vec<u8>,
    /// Whether the last activity's positions and curvature are still the
    /// bricks' (cleared by every [`super::Bricks::points`]).
    pub(crate) fresh: bool,
    // The plan.
    plan: Option<ContactPlan>,
    plan_items: Mirror<u32>,
    forces_start: Mirror<u32>,
    forces_coef: Mirror<f64>,
    blocks_start: Mirror<u32>,
    blocks_nodes: Mirror<u32>,
    blocks_coef: Mirror<f64>,
    force_row_start: Mirror<u32>,
    force_items: Mirror<u32>,
    force_slots: Mirror<u32>,
    block_rows: Mirror<u32>,
    block_row_start: Mirror<u32>,
    block_items: Mirror<u32>,
    block_slots: Mirror<u32>,
    forces: CudaSlice<f64>,
    host_forces: Vec<f64>,
    // The reduced matrix's pattern's size, and the blocks.
    pattern_rows: usize,
    pattern_blocks: usize,
    column_start: Mirror<u32>,
    columns: Mirror<u32>,
    /// Each column's slot in the pattern (all ones outside it), and the
    /// blocks, as the next assembly adds them.
    pub(crate) inside_slots: Mirror<u32>,
    pub(crate) inside_values: CudaSlice<f64>,
    outside_index: Mirror<u32>,
    /// The last merge of the host's blocks outside the pattern with the
    /// contact's (lane GPU5, [`Self::blocks_kept`]).
    merge_from_host: Mirror<i32>,
    merge_from_device: Mirror<i32>,
    outside_values: CudaSlice<f64>,
    host_outside_values: Vec<f64>,
    /// Blocks in the pattern waiting for the next assembly (0 when none).
    pub(crate) pending: usize,
}

impl ContactState {
    pub(crate) fn new(stream: &Arc<CudaStream>) -> Result<Self, CudaError> {
        let f64s = || stream.alloc_zeros::<f64>(1).map_err(driver);
        let bytes = || stream.alloc_zeros::<u8>(1).map_err(driver);
        Ok(Self {
            grid_real: Mirror::new(stream)?,
            grid_dims: Mirror::new(stream)?,
            grid_first: Mirror::new(stream)?,
            grid_values: Mirror::new(stream)?,
            point_nodes: Mirror::new(stream)?,
            point_weights: Mirror::new(stream)?,
            point_areas: Mirror::new(stream)?,
            sample_start: Mirror::new(stream)?,
            sample_nodes: Mirror::new(stream)?,
            sample_weights: Mirror::new(stream)?,
            vertex_nodes: Mirror::new(stream)?,
            vertex_weights: Mirror::new(stream)?,
            triangles: Mirror::new(stream)?,
            obstacle_term_real: Mirror::new(stream)?,
            obstacle_term_grid: Mirror::new(stream)?,
            obstacle_first: Mirror::new(stream)?,
            obstacle_item_term: Mirror::new(stream)?,
            obstacle_item_point: Mirror::new(stream)?,
            obstacle_multipliers: Mirror::new(stream)?,
            mesh_term_real: Mirror::new(stream)?,
            mesh_first: Mirror::new(stream)?,
            plane_term: Mirror::new(stream)?,
            plane_point: Mirror::new(stream)?,
            plane_triangle: Mirror::new(stream)?,
            plane_real: Mirror::new(stream)?,
            plane_multipliers: Mirror::new(stream)?,
            tether_term_real: Mirror::new(stream)?,
            tether_first: Mirror::new(stream)?,
            tether_term: Mirror::new(stream)?,
            tether_point: Mirror::new(stream)?,
            tether_triangle: Mirror::new(stream)?,
            tether_real: Mirror::new(stream)?,
            obstacle_count: 0,
            tether_count: 0,
            tether_terms: 0,
            tether_touching: false,
            plane_count: 0,
            obstacle_terms: 0,
            mesh_terms: 0,
            node_count: 0,
            kind: stream.alloc_zeros::<i32>(1).map_err(driver)?,
            obstacle_active: bytes()?,
            obstacle_energy: f64s()?,
            pull: f64s()?,
            core: f64s()?,
            plane_active: bytes()?,
            plane_energy: f64s()?,
            pressure: f64s()?,
            tether_energy: f64s()?,
            tether_active: bytes()?,
            energies: f64s()?,
            host_energies: Vec::new(),
            host_obstacle_active: Vec::new(),
            host_plane_active: Vec::new(),
            host_tether_active: Vec::new(),
            margin: 0.0,
            obstacle_near: bytes()?,
            plane_near: bytes()?,
            host_obstacle_near: Vec::new(),
            host_plane_near: Vec::new(),
            fresh: false,
            plan: None,
            plan_items: Mirror::new(stream)?,
            forces_start: Mirror::new(stream)?,
            forces_coef: Mirror::new(stream)?,
            blocks_start: Mirror::new(stream)?,
            blocks_nodes: Mirror::new(stream)?,
            blocks_coef: Mirror::new(stream)?,
            force_row_start: Mirror::new(stream)?,
            force_items: Mirror::new(stream)?,
            force_slots: Mirror::new(stream)?,
            block_rows: Mirror::new(stream)?,
            block_row_start: Mirror::new(stream)?,
            block_items: Mirror::new(stream)?,
            block_slots: Mirror::new(stream)?,
            forces: f64s()?,
            host_forces: Vec::new(),
            pattern_rows: 0,
            pattern_blocks: 0,
            column_start: Mirror::new(stream)?,
            columns: Mirror::new(stream)?,
            inside_slots: Mirror::new(stream)?,
            inside_values: f64s()?,
            outside_index: Mirror::new(stream)?,
            merge_from_host: Mirror::new(stream)?,
            merge_from_device: Mirror::new(stream)?,
            outside_values: f64s()?,
            host_outside_values: Vec::new(),
            pending: 0,
        })
    }

    /// Checks `set` against the system's `node_count` nodes and copies
    /// what changed.
    pub(crate) fn set(
        &mut self,
        stream: &Arc<CudaStream>,
        node_count: usize,
        set: &ContactSet<'_>,
    ) -> Result<(), CudaError> {
        check_set(node_count, set)?;
        let grid_real: Vec<f64> = set
            .grids
            .iter()
            .flat_map(|grid| [grid.origin[0], grid.origin[1], grid.origin[2], grid.spacing])
            .collect();
        let grid_dims: Vec<u32> = set.grids.iter().flat_map(|grid| grid.dimensions).collect();
        let grid_first: Vec<u64> = set.grids.iter().map(|grid| grid.first).collect();
        self.grid_real.set(stream, &grid_real)?;
        self.grid_dims.set(stream, &grid_dims)?;
        self.grid_first.set(stream, &grid_first)?;
        self.grid_values.set(stream, set.grid_values)?;
        let nodes: Vec<u32> = set.points.iter().flat_map(|point| point.nodes).collect();
        let weights: Vec<f64> = set.points.iter().flat_map(|point| point.weights).collect();
        let areas: Vec<f64> = set.points.iter().map(|point| point.area).collect();
        self.point_nodes.set(stream, &nodes)?;
        self.point_weights.set(stream, &weights)?;
        self.point_areas.set(stream, &areas)?;
        self.sample_start.set(stream, set.sample_start)?;
        self.sample_nodes.set(stream, set.sample_nodes)?;
        self.sample_weights.set(stream, set.sample_weights)?;
        let nodes: Vec<u32> = set
            .vertices
            .iter()
            .flat_map(|vertex| vertex.nodes)
            .collect();
        let weights: Vec<f64> = set
            .vertices
            .iter()
            .flat_map(|vertex| vertex.weights)
            .collect();
        self.vertex_nodes.set(stream, &nodes)?;
        self.vertex_weights.set(stream, &weights)?;
        let triangles: Vec<u32> = set.triangles.iter().flatten().copied().collect();
        self.triangles.set(stream, &triangles)?;
        let real: Vec<f64> = set
            .obstacle_terms
            .iter()
            .flat_map(|term| {
                let mut values = [0.0; 14];
                values[..9].copy_from_slice(&term.rotation);
                values[9..12].copy_from_slice(&term.translation);
                values[12] = term.stiffness;
                values[13] = term.offset;
                values
            })
            .collect();
        let grids: Vec<u32> = set.obstacle_terms.iter().map(|term| term.grid).collect();
        self.obstacle_term_real.set(stream, &real)?;
        self.obstacle_term_grid.set(stream, &grids)?;
        self.obstacle_first.set(stream, set.obstacle_first)?;
        let mut item_term = Vec::with_capacity(set.obstacle_points.len());
        for (term, bounds) in set.obstacle_first.windows(2).enumerate() {
            let count = match bounds {
                &[first, last] => last.saturating_sub(first) as usize,
                _ => 0,
            };
            item_term.extend(std::iter::repeat_n(to_u32("obstacle terms", term)?, count));
        }
        self.obstacle_item_term.set(stream, &item_term)?;
        self.obstacle_item_point.set(stream, set.obstacle_points)?;
        self.obstacle_multipliers
            .set(stream, set.obstacle_multipliers)?;
        let real: Vec<f64> = set
            .mesh_terms
            .iter()
            .flat_map(|term| [term.stiffness, term.offset, term.constant])
            .collect();
        self.mesh_term_real.set(stream, &real)?;
        self.mesh_first.set(stream, set.mesh_first)?;
        let terms: Vec<u32> = set.planes.iter().map(|plane| plane.term).collect();
        let points: Vec<u32> = set.planes.iter().map(|plane| plane.point).collect();
        let triangles: Vec<u32> = set.planes.iter().map(|plane| plane.triangle).collect();
        let real: Vec<f64> = set
            .planes
            .iter()
            .flat_map(|plane| {
                [
                    plane.weights[0],
                    plane.weights[1],
                    plane.weights[2],
                    plane.normal[0],
                    plane.normal[1],
                    plane.normal[2],
                    plane.area,
                ]
            })
            .collect();
        let multipliers: Vec<f64> = set.planes.iter().map(|plane| plane.multiplier).collect();
        self.plane_term.set(stream, &terms)?;
        self.plane_point.set(stream, &points)?;
        self.plane_triangle.set(stream, &triangles)?;
        self.plane_real.set(stream, &real)?;
        self.plane_multipliers.set(stream, &multipliers)?;
        let real: Vec<f64> = set
            .tether_terms
            .iter()
            .flat_map(|term| [term.stiffness, term.limit, term.penalty])
            .collect();
        self.tether_term_real.set(stream, &real)?;
        self.tether_first.set(stream, set.tether_first)?;
        let terms: Vec<u32> = set.tethers.iter().map(|tether| tether.term).collect();
        let points: Vec<u32> = set.tethers.iter().map(|tether| tether.point).collect();
        let triangles: Vec<u32> = set
            .tethers
            .iter()
            .flat_map(|tether| [tether.triangle, tether.held_triangle])
            .collect();
        let real: Vec<f64> = set
            .tethers
            .iter()
            .flat_map(|tether| {
                [
                    tether.weights[0],
                    tether.weights[1],
                    tether.weights[2],
                    tether.rest_offset[0],
                    tether.rest_offset[1],
                    tether.rest_offset[2],
                    tether.area,
                    tether.normal[0],
                    tether.normal[1],
                    tether.normal[2],
                    tether.rest_gap,
                    tether.held_weights[0],
                    tether.held_weights[1],
                    tether.held_weights[2],
                    tether.law.code(),
                ]
            })
            .collect();
        self.tether_term.set(stream, &terms)?;
        self.tether_point.set(stream, &points)?;
        self.tether_triangle.set(stream, &triangles)?;
        self.tether_real.set(stream, &real)?;
        self.tether_count = set.tethers.len();
        self.tether_terms = set.tether_terms.len();
        self.tether_touching = set
            .tethers
            .iter()
            .any(|tether| tether.law == AnchorLaw::Touching);
        self.obstacle_count = set.obstacle_points.len();
        self.plane_count = set.planes.len();
        self.obstacle_terms = set.obstacle_terms.len();
        self.mesh_terms = set.mesh_terms.len();
        self.node_count = node_count;
        let obstacles = self.obstacle_count;
        let planes = self.plane_count;
        let pointlike = obstacles + self.tether_count;
        room(stream, &mut self.kind, obstacles)?;
        room(stream, &mut self.obstacle_active, obstacles)?;
        room(stream, &mut self.obstacle_near, obstacles)?;
        room(stream, &mut self.plane_near, planes)?;
        room(stream, &mut self.obstacle_energy, obstacles)?;
        room(stream, &mut self.pull, 3 * pointlike)?;
        room(stream, &mut self.core, 9 * pointlike)?;
        room(stream, &mut self.tether_energy, self.tether_count)?;
        room(stream, &mut self.tether_active, self.tether_count)?;
        self.host_tether_active = vec![1; self.tether_count];
        room(stream, &mut self.plane_active, planes)?;
        room(stream, &mut self.plane_energy, planes)?;
        room(stream, &mut self.pressure, planes)?;
        let terms = self.obstacle_terms + self.mesh_terms + self.tether_terms;
        room(stream, &mut self.energies, terms)?;
        self.host_energies = vec![0.0; terms];
        self.host_obstacle_active = vec![0; obstacles];
        self.host_plane_active = vec![0; planes];
        self.host_obstacle_near = vec![0; obstacles];
        self.host_plane_near = vec![0; planes];
        self.plan = None;
        self.fresh = false;
        self.pending = 0;
        Ok(())
    }

    /// Whether any contact term was given.
    pub(crate) fn is_empty(&self) -> bool {
        self.obstacle_terms + self.mesh_terms + self.tether_terms == 0
    }

    /// The reduced matrix's pattern (`rows + 1` row starts, columns
    /// increasing within each row, each below `rows`), for the blocks.
    pub(crate) fn set_pattern(
        &mut self,
        stream: &Arc<CudaStream>,
        start: &[u32],
        columns: &[u32],
    ) -> Result<(), CudaError> {
        let rows = start.len().saturating_sub(1);
        if start.first() != Some(&0) || start.last().map(|&end| end as usize) != Some(columns.len())
        {
            return invalid("the pattern's rows do not run from 0 to its columns");
        }
        for bounds in start.windows(2) {
            let (Some(&first), Some(&last)) = (bounds.first(), bounds.get(1)) else {
                return invalid("the pattern's rows");
            };
            if last < first {
                return invalid("the pattern's rows decrease");
            }
            let Some(row) = columns.get(first as usize..last as usize) else {
                return invalid("a row runs past the columns");
            };
            if row.iter().any(|&column| column as usize >= rows) || !increasing(row) {
                return invalid("a row's columns do not increase within the pattern");
            }
        }
        let _ = stream;
        self.pattern_rows = rows;
        self.pattern_blocks = columns.len();
        Ok(())
    }

    /// Stage 1 at the positions in `x`.
    pub(crate) fn activity(
        &mut self,
        kernels: &Kernels,
        stream: &Arc<CudaStream>,
        x: &CudaSlice<f64>,
        exact: bool,
    ) -> Result<ContactActivity<'_>, CudaError> {
        self.pending = 0;
        if self.obstacle_count > 0 {
            let count = to_i32("obstacle items", self.obstacle_count)?;
            let exact = i32::from(exact);
            let mark = super::clock::start(stream);
            let mut launch = stream.launch_builder(&kernels.obstacle_items);
            launch
                .arg(&count)
                .arg(&exact)
                .arg(&self.margin)
                .arg(&self.obstacle_item_term.device)
                .arg(&self.obstacle_item_point.device)
                .arg(&self.obstacle_multipliers.device)
                .arg(&self.point_nodes.device)
                .arg(&self.point_weights.device)
                .arg(&self.point_areas.device)
                .arg(&self.obstacle_term_real.device)
                .arg(&self.obstacle_term_grid.device)
                .arg(&self.grid_real.device)
                .arg(&self.grid_dims.device)
                .arg(&self.grid_first.device)
                .arg(&self.grid_values.device)
                .arg(x)
                .arg(&mut self.kind)
                .arg(&mut self.obstacle_active)
                .arg(&mut self.obstacle_energy)
                .arg(&mut self.pull)
                .arg(&mut self.core)
                .arg(&mut self.obstacle_near);
            // SAFETY: one thread per obstacle item below `count`; it reads
            // its term and point (checked below the terms and points in
            // `set`), its multiplier (one per item), its point's 8 nodes,
            // weights and area, its term's 14 numbers and grid (checked
            // below the grids), the grid's 4 numbers, 3 dimensions, first
            // value, and the 27 values the interpolant reads (only where
            // the point lies half a cell inside the grid, so every index is
            // below its dimension; each grid's values checked to lie in
            // `grid_values` in `set`), and the positions of its nodes
            // (each below the node count, checked in `set`; `x` holds 3 per
            // node); it writes its own entry of each output, allocated with
            // 1, 1, 1, 3, 9 and 1 per item in `set`.
            unsafe { launch.launch(spread(self.obstacle_count)?) }.map_err(driver)?;
            super::clock::stop(stream, "obstacle_items", mark);
            let terms = to_i32("obstacle terms", self.obstacle_terms)?;
            let mark = super::clock::start(stream);
            let mut launch = stream.launch_builder(&kernels.obstacle_energies);
            launch
                .arg(&terms)
                .arg(&self.obstacle_first.device)
                .arg(&self.kind)
                .arg(&self.obstacle_energy)
                .arg(&mut self.energies);
            // SAFETY: one thread per obstacle term; it reads its items'
            // range (`terms + 1` starts, the last the item count, checked in
            // `set`) and their kinds and energies (one per item), and writes
            // its own energy (`energies` holds one per term).
            unsafe { launch.launch(spread(self.obstacle_terms)?) }.map_err(driver)?;
            super::clock::stop(stream, "obstacle_energies", mark);
        }
        if self.plane_count > 0 {
            let count = to_i32("planes", self.plane_count)?;
            let mark = super::clock::start(stream);
            let mut launch = stream.launch_builder(&kernels.plane_items);
            launch
                .arg(&count)
                .arg(&self.margin)
                .arg(&self.plane_term.device)
                .arg(&self.plane_point.device)
                .arg(&self.plane_triangle.device)
                .arg(&self.plane_real.device)
                .arg(&self.plane_multipliers.device)
                .arg(&self.mesh_term_real.device)
                .arg(&self.sample_start.device)
                .arg(&self.sample_nodes.device)
                .arg(&self.sample_weights.device)
                .arg(&self.vertex_nodes.device)
                .arg(&self.vertex_weights.device)
                .arg(&self.triangles.device)
                .arg(x)
                .arg(&mut self.plane_active)
                .arg(&mut self.plane_energy)
                .arg(&mut self.pressure)
                .arg(&mut self.plane_near);
            // SAFETY: one thread per plane below `count`; it reads its term,
            // point and triangle (each checked below the mesh terms, sample
            // points and triangles in `set`), its 7 numbers and multiplier,
            // its term's 3 numbers, its point's nodes and weights (the
            // compressed rows checked in `set`), its triangle's 3 vertices
            // (checked below the vertices) and their 8 nodes and weights,
            // and the positions of every node named (each checked below the
            // node count); it writes its own entry of each output (one per
            // plane, allocated in `set`).
            unsafe { launch.launch(spread(self.plane_count)?) }.map_err(driver)?;
            super::clock::stop(stream, "plane_items", mark);
            let terms = to_i32("mesh terms", self.mesh_terms)?;
            let mut energies = self.energies.slice_mut(self.obstacle_terms..);
            let mark = super::clock::start(stream);
            let mut launch = stream.launch_builder(&kernels.plane_energies);
            launch
                .arg(&terms)
                .arg(&self.mesh_first.device)
                .arg(&self.mesh_term_real.device)
                .arg(&self.plane_active)
                .arg(&self.plane_energy)
                .arg(&mut energies);
            // SAFETY: one thread per mesh term; it reads its planes' range
            // (`terms + 1` starts, the last the plane count, checked in
            // `set`), its constant, and its planes' flags and energies, and
            // writes its own energy in the part of `energies` after the
            // obstacle terms' (one per mesh term).
            unsafe { launch.launch(spread(self.mesh_terms)?) }.map_err(driver)?;
            super::clock::stop(stream, "plane_energies", mark);
        } else if self.mesh_terms > 0 {
            // Mesh terms without planes: their constants alone.
            let constants: Vec<f64> = self
                .mesh_term_real
                .host
                .chunks_exact(3)
                .filter_map(|term| term.get(2).copied())
                .collect();
            let mut energies = self.energies.slice_mut(self.obstacle_terms..);
            stream
                .memcpy_htod(&constants, &mut energies)
                .map_err(driver)?;
        }
        if self.tether_count > 0 {
            let count = to_i32("tethered points", self.tether_count)?;
            let first = to_u32("obstacle items", self.obstacle_count)?;
            let exact_flag = i32::from(exact);
            let mark = super::clock::start(stream);
            let mut launch = stream.launch_builder(&kernels.tether_items);
            launch
                .arg(&count)
                .arg(&first)
                .arg(&exact_flag)
                .arg(&self.tether_term.device)
                .arg(&self.tether_point.device)
                .arg(&self.tether_triangle.device)
                .arg(&self.tether_real.device)
                .arg(&self.tether_term_real.device)
                .arg(&self.sample_start.device)
                .arg(&self.sample_nodes.device)
                .arg(&self.sample_weights.device)
                .arg(&self.vertex_nodes.device)
                .arg(&self.vertex_weights.device)
                .arg(&self.triangles.device)
                .arg(x)
                .arg(&mut self.tether_energy)
                .arg(&mut self.tether_active)
                .arg(&mut self.pull)
                .arg(&mut self.core);
            // SAFETY: one thread per tethered point below `count`; it reads
            // its term, point and triangle (each checked below the tether
            // terms, sample points and triangles in `set`), its 15 numbers,
            // its 2 triangles, its term's 3, its point's nodes and weights
            // (the compressed
            // rows checked in `set`), its triangles' 3 vertices each
            // (checked below the vertices) and their 8 nodes and weights, and
            // the positions of every node named (each checked below the node
            // count); it writes its own energy and flag (one each per point,
            // allocated in `set`) and its own pull and core at
            // `first + point` (`pull` and `core` hold 3
            // and 9 per obstacle item and tethered point, allocated in
            // `set`).
            unsafe { launch.launch(spread(self.tether_count)?) }.map_err(driver)?;
            super::clock::stop(stream, "tether_items", mark);
            let terms = to_i32("tether terms", self.tether_terms)?;
            let mut energies = self
                .energies
                .slice_mut(self.obstacle_terms + self.mesh_terms..);
            let mark = super::clock::start(stream);
            let mut launch = stream.launch_builder(&kernels.tether_energies);
            launch
                .arg(&terms)
                .arg(&self.tether_first.device)
                .arg(&self.tether_energy)
                .arg(&mut energies);
            // SAFETY: one thread per tether term; it reads its points' range
            // (`terms + 1` starts, the last the point count, checked in
            // `set`) and their energies (one per point), and writes its own
            // energy in the part of `energies` after the obstacle and mesh
            // terms' (one per tether term).
            unsafe { launch.launch(spread(self.tether_terms)?) }.map_err(driver)?;
            super::clock::stop(stream, "tether_energies", mark);
        } else if self.tether_terms > 0 {
            let zeros = vec![0.0; self.tether_terms];
            let mut energies = self
                .energies
                .slice_mut(self.obstacle_terms + self.mesh_terms..);
            stream.memcpy_htod(&zeros, &mut energies).map_err(driver)?;
        }
        let terms = self.obstacle_terms + self.mesh_terms + self.tether_terms;
        if terms > 0 {
            stream
                .memcpy_dtoh(&self.energies.slice(0..terms), &mut self.host_energies)
                .map_err(driver)?;
            super::fetched::<f64>(terms);
        }
        if self.obstacle_count > 0 {
            stream
                .memcpy_dtoh(
                    &self.obstacle_active.slice(0..self.obstacle_count),
                    &mut self.host_obstacle_active,
                )
                .map_err(driver)?;
            super::fetched::<u8>(self.obstacle_count);
        }
        // Only a held contact's points can be idle; the others' flags stay
        // the ones `set` wrote.
        if self.tether_touching {
            stream
                .memcpy_dtoh(
                    &self.tether_active.slice(0..self.tether_count),
                    &mut self.host_tether_active,
                )
                .map_err(driver)?;
            super::fetched::<u8>(self.tether_count);
        }
        if self.plane_count > 0 {
            stream
                .memcpy_dtoh(
                    &self.plane_active.slice(0..self.plane_count),
                    &mut self.host_plane_active,
                )
                .map_err(driver)?;
            super::fetched::<u8>(self.plane_count);
        }
        stream.synchronize().map_err(driver)?;
        self.fresh = true;
        Ok(ContactActivity {
            energies: &self.host_energies,
            obstacle_active: &self.host_obstacle_active,
            plane_active: &self.host_plane_active,
            tether_active: &self.host_tether_active,
        })
    }

    /// Sets the margin of [`Self::near`] for the activities that follow
    /// (lane GPU5; zero until set).
    pub(crate) fn set_margin(&mut self, margin: f64) -> Result<(), CudaError> {
        if !(margin.is_finite() && margin >= 0.0) {
            return invalid("the candidates' margin is not a length");
        }
        self.margin = margin;
        Ok(())
    }

    /// Which obstacle items and planes the last [`Self::activity`] found
    /// would press were their gaps the margin smaller (lane GPU5), copied
    /// back.
    pub(crate) fn near(&mut self, stream: &Arc<CudaStream>) -> Result<ContactNear<'_>, CudaError> {
        if !self.fresh {
            return invalid("candidates asked for without the activity at these positions");
        }
        if self.obstacle_count > 0 {
            stream
                .memcpy_dtoh(
                    &self.obstacle_near.slice(0..self.obstacle_count),
                    &mut self.host_obstacle_near,
                )
                .map_err(driver)?;
            super::fetched::<u8>(self.obstacle_count);
        }
        if self.plane_count > 0 {
            stream
                .memcpy_dtoh(
                    &self.plane_near.slice(0..self.plane_count),
                    &mut self.host_plane_near,
                )
                .map_err(driver)?;
            super::fetched::<u8>(self.plane_count);
        }
        stream.synchronize().map_err(driver)?;
        Ok(ContactNear {
            obstacle: &self.host_obstacle_near,
            plane: &self.host_plane_near,
        })
    }

    /// Checks `plan` and copies what changed from the last.
    fn plan(&mut self, stream: &Arc<CudaStream>, plan: &ContactPlan) -> Result<(), CudaError> {
        if self.plan.as_ref() == Some(plan) {
            return Ok(());
        }
        let items = plan.items.len();
        let limit = self.obstacle_count + self.tether_count + self.plane_count;
        if plan.items.iter().any(|&item| item as usize >= limit) {
            return invalid("a plan's item is not an item");
        }
        let lists = |start: &[u32], nodes: &[u32], coef: &[f64], what: &str| {
            if start.len() != items + 1
                || start.first() != Some(&0)
                || start.last().map(|&end| end as usize) != Some(nodes.len())
                || decreasing(start)
                || coef.len() != 3 * nodes.len()
                || nodes.iter().any(|&node| node as usize >= self.node_count)
            {
                return invalid(what);
            }
            Ok(())
        };
        lists(
            &plan.forces_start,
            &plan.forces_nodes,
            &plan.forces_coef,
            "the plan's node lists",
        )?;
        lists(
            &plan.blocks_start,
            &plan.blocks_nodes,
            &plan.blocks_coef,
            "the plan's lists over the unknowns",
        )?;
        let rows = |nodes: &[u32],
                    start: &[u32],
                    entries: &[u32],
                    slots: &[u32],
                    lists: &[u32],
                    limit: usize,
                    what: &str| {
            if start.len() != nodes.len() + 1
                || start.first() != Some(&0)
                || start.last().map(|&end| end as usize) != Some(entries.len())
                || decreasing(start)
                || slots.len() != entries.len()
                || nodes.iter().any(|&node| node as usize >= limit)
            {
                return invalid(what);
            }
            for (&item, &slot) in entries.iter().zip(slots) {
                let (Some(&first), Some(&last)) =
                    (lists.get(item as usize), lists.get(item as usize + 1))
                else {
                    return invalid(what);
                };
                if slot >= last.saturating_sub(first) {
                    return invalid(what);
                }
            }
            Ok(())
        };
        rows(
            &plan.force_rows,
            &plan.force_row_start,
            &plan.force_items,
            &plan.force_slots,
            &plan.forces_start,
            self.node_count,
            "the plan's force rows",
        )?;
        rows(
            &plan.block_rows,
            &plan.block_row_start,
            &plan.block_items,
            &plan.block_slots,
            &plan.blocks_start,
            self.node_count,
            "the plan's block rows",
        )?;
        self.plan_items.set(stream, &plan.items)?;
        self.forces_start.set(stream, &plan.forces_start)?;
        self.forces_coef.set(stream, &plan.forces_coef)?;
        self.blocks_start.set(stream, &plan.blocks_start)?;
        self.blocks_nodes.set(stream, &plan.blocks_nodes)?;
        self.blocks_coef.set(stream, &plan.blocks_coef)?;
        self.force_row_start.set(stream, &plan.force_row_start)?;
        self.force_items.set(stream, &plan.force_items)?;
        self.force_slots.set(stream, &plan.force_slots)?;
        self.block_rows.set(stream, &plan.block_rows)?;
        self.block_row_start.set(stream, &plan.block_row_start)?;
        self.block_items.set(stream, &plan.block_items)?;
        self.block_slots.set(stream, &plan.block_slots)?;
        let rows_count = plan.block_rows.len();
        if !plan.block_column_start.is_empty() {
            let start = &plan.block_column_start;
            if start.len() != rows_count + 1
                || start.first() != Some(&0)
                || start.last().map(|&end| end as usize) != Some(plan.block_columns.len())
                || decreasing(start)
                || plan.block_column_slots.len() != plan.block_columns.len()
                || plan
                    .block_columns
                    .iter()
                    .any(|&column| column as usize >= self.node_count)
                || start.windows(2).any(|pair| match pair {
                    &[first, last] => plan
                        .block_columns
                        .get(first as usize..last as usize)
                        .is_none_or(|row| !increasing(row)),
                    _ => true,
                })
                || plan
                    .outside
                    .iter()
                    .any(|&place| plan.block_column_slots.get(place as usize) != Some(&u32::MAX))
            {
                return invalid("the plan's columns");
            }
        }
        self.column_start.set(stream, &plan.block_column_start)?;
        self.columns.set(stream, &plan.block_columns)?;
        self.inside_slots.set(stream, &plan.block_column_slots)?;
        self.outside_index.set(stream, &plan.outside)?;
        self.plan = Some(plan.clone());
        Ok(())
    }

    /// Stage 2: the force on each of the plan's force rows (3 each).
    pub(crate) fn forces(
        &mut self,
        kernels: &Kernels,
        stream: &Arc<CudaStream>,
        plan: &ContactPlan,
    ) -> Result<&[f64], CudaError> {
        if !self.fresh {
            return invalid("forces asked for without the activity at these positions");
        }
        self.plan(stream, plan)?;
        let rows = plan.force_rows.len();
        self.host_forces.resize(3 * rows, 0.0);
        if rows == 0 {
            return Ok(&self.host_forces);
        }
        room(stream, &mut self.forces, 3 * rows)?;
        let count = to_i32("force rows", rows)?;
        let obstacle_count = to_u32("point-like items", self.obstacle_count + self.tether_count)?;
        let mark = super::clock::start(stream);
        let mut launch = stream.launch_builder(&kernels.contact_forces);
        launch
            .arg(&count)
            .arg(&self.force_row_start.device)
            .arg(&self.force_items.device)
            .arg(&self.force_slots.device)
            .arg(&self.plan_items.device)
            .arg(&obstacle_count)
            .arg(&self.forces_start.device)
            .arg(&self.forces_coef.device)
            .arg(&self.pull)
            .arg(&self.pressure)
            .arg(&self.plane_real.device)
            .arg(&mut self.forces);
        // SAFETY: one thread per force row below `count`; it reads its
        // entries (row starts checked to run from 0 to the entries, each
        // entry's item below the plan's items and slot below that item's
        // list in `plan`), the item (checked below the obstacle items and
        // planes), its coefficients (3 per listed node), and the item's
        // pull (3 per obstacle item) or pressure and area (per plane), and
        // writes its own 3 values of `forces` (3 per row, allocated above).
        unsafe { launch.launch(spread(rows)?) }.map_err(driver)?;
        super::clock::stop(stream, "contact_forces", mark);
        stream
            .memcpy_dtoh(&self.forces.slice(0..3 * rows), &mut self.host_forces)
            .map_err(driver)?;
        super::fetched::<f64>(3 * rows);
        stream.synchronize().map_err(driver)?;
        Ok(&self.host_forces)
    }

    /// Stage 3 for the plan last given to [`Self::forces`]: the blocks in
    /// the pattern kept for the next assembly ([`Self::pending`]), those
    /// outside it returned.
    pub(crate) fn blocks(
        &mut self,
        kernels: &Kernels,
        stream: &Arc<CudaStream>,
    ) -> Result<OutsideBlocks<'_>, CudaError> {
        self.host_outside_values.clear();
        let outside = self.block_values(kernels, stream)?;
        let started = std::time::Instant::now();
        if outside > 0 {
            room(stream, &mut self.outside_values, 9 * outside)?;
            let count = to_i32("contact blocks outside the pattern", outside)?;
            let mark = super::clock::start(stream);
            let mut launch = stream.launch_builder(&kernels.gather_blocks);
            launch
                .arg(&count)
                .arg(&self.outside_index.device)
                .arg(&self.inside_values)
                .arg(&mut self.outside_values);
            // SAFETY: one thread per entry of the `outside` blocks: each
            // reads its place (below the columns, checked in `plan`) and
            // that block of `inside_values` (9 per column), and writes its
            // own 9 entries of `outside_values` (allocated above).
            unsafe { launch.launch(spread(9 * outside)?) }.map_err(driver)?;
            super::clock::stop(stream, "gather_blocks", mark);
            self.host_outside_values.resize(9 * outside, 0.0);
            stream
                .memcpy_dtoh(
                    &self.outside_values.slice(0..9 * outside),
                    &mut self.host_outside_values,
                )
                .map_err(driver)?;
            super::fetched::<f64>(9 * outside);
        }
        stream.synchronize().map_err(driver)?;
        record(1, started);
        Ok(OutsideBlocks {
            values: &self.host_outside_values,
        })
    }

    /// [`Self::blocks`] with the blocks outside the pattern left on the
    /// device (lane GPU5), merged with the host's: block `k` of the result
    /// is the host's block `merge.from_host[k]` (its `9` values in
    /// `merge.host`), then the contact's block `merge.from_device[k]` (in
    /// the order of the plan's [`ContactPlan::outside`]) added to it, as
    /// the host's map of extra blocks would sum them (a negative index: no
    /// part). In a buffer of their own, finished before this returns and
    /// never written again.
    pub(crate) fn blocks_kept(
        &mut self,
        kernels: &Kernels,
        stream: &Arc<CudaStream>,
        merge: OutsideMerge<'_>,
    ) -> Result<super::outside::DeviceOutside, CudaError> {
        let outside = self.block_values(kernels, stream)?;
        let started = std::time::Instant::now();
        let count = merge.from_host.len();
        let hosts = merge.host.len() / 9;
        if merge.from_device.len() != count || merge.host.len() != 9 * hosts {
            return invalid("the merge's lists have other lengths");
        }
        if merge
            .from_host
            .iter()
            .any(|&h| usize::try_from(h).is_ok_and(|h| h >= hosts))
            || merge
                .from_device
                .iter()
                .any(|&d| usize::try_from(d).is_ok_and(|d| d >= outside))
        {
            return invalid("the merge names a block beyond its lists");
        }
        let mut values = stream
            .alloc_zeros::<f64>((9 * count).max(1))
            .map_err(driver)?;
        if count > 0 {
            self.merge_from_host.set(stream, merge.from_host)?;
            self.merge_from_device.set(stream, merge.from_device)?;
            let host = if merge.host.is_empty() {
                stream.alloc_zeros::<f64>(1).map_err(driver)?
            } else {
                let host = stream.clone_htod(merge.host).map_err(driver)?;
                super::sent::<f64>(merge.host.len());
                host
            };
            let count_i32 = to_i32("blocks outside the pattern", count)?;
            let mark = super::clock::start(stream);
            let mut launch = stream.launch_builder(&kernels.merge_outside);
            launch
                .arg(&count_i32)
                .arg(&self.merge_from_host.device)
                .arg(&self.merge_from_device.device)
                .arg(&host)
                .arg(&self.outside_index.device)
                .arg(&self.inside_values)
                .arg(&mut values);
            // SAFETY: one thread per entry of the `count` blocks: block k
            // reads its two indices (both lists `count` long, copied above),
            // the host's block `from_host[k]` when not negative (below the
            // host's blocks, 9 values each: checked above), and the contact's
            // block `from_device[k]` when not negative (below the plan's
            // blocks outside the pattern, checked above), whose place in
            // `outside_index` is below the columns (checked in `plan`) and
            // whose 9 values lie in `inside_values` (9 per column); it writes
            // its own 9 entries of `values` (`9 × count`, allocated above).
            unsafe { launch.launch(spread(9 * count)?) }.map_err(driver)?;
            super::clock::stop(stream, "merge_outside", mark);
        }
        // The buffer is written only here (`outside`'s module invariants).
        stream.synchronize().map_err(driver)?;
        record(1, started);
        super::outside::DeviceOutside::new(values, count, Arc::clone(stream))
    }

    /// The contact blocks' kernel for the plan last given to
    /// [`Self::forces`]: every block into `inside_values`, those in the
    /// pattern left for the next assembly ([`Self::pending`]); the number
    /// of blocks outside the pattern.
    fn block_values(
        &mut self,
        kernels: &Kernels,
        stream: &Arc<CudaStream>,
    ) -> Result<usize, CudaError> {
        self.pending = 0;
        let Some((rows, total, outside)) = self.plan.as_ref().map(|plan| {
            (
                plan.block_rows.len(),
                plan.block_columns.len(),
                plan.outside.len(),
            )
        }) else {
            return invalid("blocks asked for without a plan");
        };
        if !self.fresh {
            return invalid("blocks asked for without the activity at these positions");
        }
        let (pattern_rows, pattern_blocks) = (self.pattern_rows, self.pattern_blocks);
        if self.plan.as_ref().is_some_and(|plan| {
            plan.block_column_start.len() != rows + 1
                || plan
                    .block_rows
                    .iter()
                    .any(|&row| row as usize >= pattern_rows)
                || plan
                    .block_column_slots
                    .iter()
                    .any(|&slot| slot != u32::MAX && slot as usize >= pattern_blocks)
        }) {
            return invalid("the plan's blocks do not fit the pattern");
        }
        if rows == 0 || total == 0 {
            return Ok(0);
        }
        let started = std::time::Instant::now();
        room(stream, &mut self.inside_values, 9 * total)?;
        let count = to_i32("contact blocks", total)?;
        let rows_i32 = to_i32("block rows", rows)?;
        let obstacle_count = to_u32("point-like items", self.obstacle_count + self.tether_count)?;
        let mark = super::clock::start(stream);
        let mut launch = stream.launch_builder(&kernels.contact_blocks);
        launch
            .arg(&count)
            .arg(&rows_i32)
            .arg(&self.block_row_start.device)
            .arg(&self.block_items.device)
            .arg(&self.block_slots.device)
            .arg(&self.plan_items.device)
            .arg(&obstacle_count)
            .arg(&self.blocks_start.device)
            .arg(&self.blocks_nodes.device)
            .arg(&self.blocks_coef.device)
            .arg(&self.core)
            .arg(&self.plane_term.device)
            .arg(&self.mesh_term_real.device)
            .arg(&self.plane_real.device)
            .arg(&self.column_start.device)
            .arg(&self.columns.device)
            .arg(&mut self.inside_values);
        // SAFETY: one thread per block below `count` (the columns' total);
        // it finds its row by bisection in the `rows + 1` column starts
        // (from 0 to the columns, increasing: checked in `plan` and above,
        // so the row is below `rows`), and reads its column, the row's
        // entries (row starts from 0 to the entries, each item below the
        // plan's items, each slot below its list: `plan`), the entries'
        // node lists (starts from 0 to the nodes, increasing) and
        // coefficients (3 per node), the items' cores (9 per point-like
        // item) or their planes' term, area and penalty; it writes only its
        // own block of `inside_values` (9 per column, allocated above).
        unsafe { launch.launch(spread(total)?) }.map_err(driver)?;
        super::clock::stop(stream, "contact_blocks", mark);
        stream.synchronize().map_err(driver)?;
        record(0, started);
        self.pending = total;
        Ok(outside)
    }

    /// The blocks in the pattern waiting for the next assembly: their
    /// slots and values (9 each, column major), copied back for checks.
    pub(crate) fn pending_blocks(
        &self,
        stream: &Arc<CudaStream>,
    ) -> Result<(Vec<u32>, Vec<f64>), CudaError> {
        let count = self.pending;
        let mut values = vec![0.0; 9 * count];
        if count > 0 {
            stream
                .memcpy_dtoh(&self.inside_values.slice(0..9 * count), &mut values)
                .map_err(driver)?;
            super::fetched::<f64>(9 * count);
            stream.synchronize().map_err(driver)?;
        }
        let slots: Vec<u32> = self.inside_slots.host.iter().take(count).copied().collect();
        // Only the blocks in the pattern.
        let (mut kept_slots, mut kept_values) = (Vec::new(), Vec::new());
        for (slot, block) in slots.iter().zip(values.chunks_exact(9)) {
            if *slot != u32::MAX {
                kept_slots.push(*slot);
                kept_values.extend_from_slice(block);
            }
        }
        Ok((kept_slots, kept_values))
    }

    /// The pattern's number of blocks the pending blocks' slots index.
    pub(crate) fn pattern_blocks(&self) -> usize {
        self.pattern_blocks
    }
}

/// Whether `list` ever decreases.
fn decreasing(list: &[u32]) -> bool {
    list.windows(2)
        .any(|pair| matches!(pair, &[first, second] if second < first))
}

/// Whether `list` strictly increases.
fn increasing(list: &[u32]) -> bool {
    list.windows(2)
        .all(|pair| matches!(pair, &[first, second] if first < second))
}

/// Whether `index` lies in the range `bounds` (a start and an end).
fn within(bounds: &[u32], index: usize) -> bool {
    matches!(bounds, &[first, last] if (first as usize..last as usize).contains(&index))
}

/// Checks every index of `set`.
fn check_set(node_count: usize, set: &ContactSet<'_>) -> Result<(), CudaError> {
    for grid in set.grids {
        let [nx, ny, nz] = grid.dimensions.map(|count| count as u64);
        let end = nx
            .checked_mul(ny)
            .and_then(|count| count.checked_mul(nz))
            .and_then(|count| count.checked_add(grid.first));
        if end.is_none_or(|end| end > set.grid_values.len() as u64)
            || grid.dimensions.iter().any(|&count| count < 3)
            || !(grid.spacing.is_finite() && grid.spacing > 0.0)
        {
            return invalid("a grid does not fit its values");
        }
    }
    let nodes_ok = |nodes: &[u32]| nodes.iter().all(|&node| (node as usize) < node_count);
    if set.points.iter().any(|point| !nodes_ok(&point.nodes))
        || set.vertices.iter().any(|vertex| !nodes_ok(&vertex.nodes))
        || !nodes_ok(set.sample_nodes)
    {
        return invalid("a node is not a node of the system");
    }
    if set
        .obstacle_terms
        .iter()
        .any(|term| term.grid as usize >= set.grids.len())
    {
        return invalid("an obstacle term's grid is missing");
    }
    let ranges = |first: &[u32], terms: usize, items: usize, what: &str| {
        if first.len() != terms + 1
            || first.first() != Some(&0)
            || first.last().map(|&end| end as usize) != Some(items)
            || decreasing(first)
        {
            return invalid(what);
        }
        Ok(())
    };
    ranges(
        set.obstacle_first,
        set.obstacle_terms.len(),
        set.obstacle_points.len(),
        "the obstacle terms' items",
    )?;
    ranges(
        set.mesh_first,
        set.mesh_terms.len(),
        set.planes.len(),
        "the mesh terms' planes",
    )?;
    if set.obstacle_multipliers.len() != set.obstacle_points.len()
        || set
            .obstacle_points
            .iter()
            .any(|&point| point as usize >= set.points.len())
    {
        return invalid("an obstacle item's point or pressure is missing");
    }
    let samples = set.sample_start.len().saturating_sub(1);
    if set.sample_start.first().is_some_and(|&first| first != 0)
        || set.sample_start.last().map_or(0, |&end| end as usize) != set.sample_nodes.len()
        || decreasing(set.sample_start)
        || set.sample_weights.len() != set.sample_nodes.len()
    {
        return invalid("the sample points' rows");
    }
    if set
        .triangles
        .iter()
        .flatten()
        .any(|&vertex| vertex as usize >= set.vertices.len())
    {
        return invalid("a triangle's vertex is missing");
    }
    ranges(
        set.tether_first,
        set.tether_terms.len(),
        set.tethers.len(),
        "the tether terms' points",
    )?;
    for (index, tether) in set.tethers.iter().enumerate() {
        let term_ok = set
            .tether_first
            .get(tether.term as usize..tether.term as usize + 2)
            .is_some_and(|bounds| within(bounds, index));
        if !term_ok
            || tether.point as usize >= samples
            || tether.triangle as usize >= set.triangles.len()
            || tether.held_triangle as usize >= set.triangles.len()
        {
            return invalid("a tethered point's term, point or triangle is missing");
        }
    }
    for (index, plane) in set.planes.iter().enumerate() {
        let term_ok = set
            .mesh_first
            .get(plane.term as usize..plane.term as usize + 2)
            .is_some_and(|bounds| within(bounds, index));
        if !term_ok
            || plane.point as usize >= samples
            || plane.triangle as usize >= set.triangles.len()
        {
            return invalid("a plane's term, point or triangle is missing");
        }
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::indexing_slicing)] // a test's own lists, of known lengths
mod tests {
    use super::Mirror;
    use crate::CudaError;

    /// Lane GPU8: a mirror given a list that differs from its last copies
    /// only the span that differs, and the device then holds the new list
    /// exactly, to the bit (a zero's sign too), as a whole copy would leave
    /// it; shorter and longer lists, and a list grown past the buffer, too.
    #[test]
    fn a_mirror_copies_only_what_changed_and_holds_the_list() -> Result<(), CudaError> {
        let device = match crate::device() {
            Ok(device) => device,
            Err(error) => {
                eprintln!("skipped: {error}");
                return Ok(());
            }
        };
        let stream = device.context().default_stream();
        let mut mirror = Mirror::<f64>::new(&stream)?;
        let held = |mirror: &Mirror<f64>, length: usize| -> Result<Vec<f64>, CudaError> {
            let all = stream
                .clone_dtoh(&mirror.device)
                .map_err(|error| CudaError::Driver(error.to_string()))?;
            Ok(all.get(..length).map(<[f64]>::to_vec).unwrap_or_default())
        };
        let bits = |a: &[f64], b: &[f64]| {
            a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
        };
        let first: Vec<f64> = (0..1000).map(|i| f64::from(i) * 0.5).collect();
        assert!(mirror.set(&stream, &first)?);
        assert!(bits(&held(&mirror, 1000)?, &first));
        assert!(
            !mirror.set(&stream, &first)?,
            "an unchanged list was copied"
        );
        // A change in the middle, and a zero turned negative near the end.
        let mut second = first.clone();
        second[400] = -1.0;
        second[401] = 7.0;
        second[0] = -0.0;
        let before = crate::transfer_bytes().0;
        assert!(mirror.set(&stream, &second)?);
        let sent = crate::transfer_bytes().0 - before;
        assert!(bits(&held(&mirror, 1000)?, &second));
        assert_eq!(sent, 8 * 402, "copied {sent} bytes");
        let mut third = second.clone();
        third[500] = 3.0;
        third[700] = 4.0;
        let before = crate::transfer_bytes().0;
        assert!(mirror.set(&stream, &third)?);
        assert_eq!(crate::transfer_bytes().0 - before, 8 * 201);
        assert!(bits(&held(&mirror, 1000)?, &third));
        // Shorter, then longer than the buffer.
        let fourth: Vec<f64> = third.iter().take(600).map(|x| x + 1.0).collect();
        assert!(mirror.set(&stream, &fourth)?);
        assert!(bits(&held(&mirror, 600)?, &fourth));
        let fifth: Vec<f64> = (0..1500).map(|i| f64::from(i) * 0.25).collect();
        assert!(mirror.set(&stream, &fifth)?);
        assert!(bits(&held(&mirror, 1500)?, &fifth));
        Ok(())
    }
}
