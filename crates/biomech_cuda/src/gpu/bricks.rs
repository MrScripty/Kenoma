//! Eight-node brick elements evaluated on the GPU, their stiffness
//! assembled there into a block sparse matrix and reduced to the unknowns
//! of tied nodes (`kernels/bricks.cu`).
//!
//! A [`Bricks`] holds one mesh's reference data on the device (uploaded
//! once) and the plan of its matrix: which brick blocks make each block of
//! the matrix over every node, which pairs of an aggregate's vectors add
//! to it, and how that matrix reduces to the unknowns. An evaluation has
//! three stages, with the host between them:
//!
//! 1. [`Bricks::points`]: the volume ratio and isochoric fibre stretch at
//!    every Gauss point, for the host's fibre laws and volume laws (which
//!    stay in Rust: they are many and varied, and cheap);
//! 2. [`Bricks::respond`]: each brick's energy, forces and derivative of
//!    its mean volume ratio, and with the stiffness its 24 × 24 matrix,
//!    kept on the device;
//! 3. [`Bricks::assemble`]: the matrix over every node, formed block by
//!    block from its parts, plus blocks the host adds, then reduced to the
//!    unknowns and copied to the host.
//!
//! Every sum is formed in a fixed order, so an evaluation repeats bit for
//! bit.
//!
//! **Unsafe code.** The module's only unsafe operations are the kernel
//! launches, which the driver cannot check: a kernel reads and writes
//! whatever its pointer arguments and counts let it. Their invariants:
//!
//! - **Every buffer is as long as the kernels index it.** [`Bricks::new`]
//!   checks every list of the mesh and plan against the number of bricks,
//!   nodes and blocks, every index in them against what it indexes, and
//!   allocates each device buffer with the length the kernels use for those
//!   numbers; each stage checks its inputs' lengths before copying them.
//! - **One stream.** Every copy and launch of a [`Bricks`] is ordered on its
//!   own stream, and each stage waits for its copies back before it
//!   returns, so the host never reads a buffer the device is writing.
//! - **`&mut self` for every stage**, so one evaluation's buffers are never
//!   used by two threads at once.
#![allow(unsafe_code)]

use std::sync::Arc;
use std::time::Instant;

use cudarc::driver::{CudaSlice, CudaStream, LaunchConfig, PushKernelArg};

use super::kernels::{kernels, Kernels};
use super::resident::DeviceBlocks;
use super::Device;
use crate::CudaError;

fn driver(error: cudarc::driver::DriverError) -> CudaError {
    CudaError::Driver(error.to_string())
}

fn to_i32(what: &'static str, value: usize) -> Result<i32, CudaError> {
    i32::try_from(value).map_err(|_| CudaError::TooLarge { what, value })
}

fn to_u32(what: &'static str, value: usize) -> Result<u32, CudaError> {
    u32::try_from(value).map_err(|_| CudaError::TooLarge { what, value })
}

fn check(what: &'static str, expected: usize, found: usize) -> Result<(), CudaError> {
    if expected == found {
        Ok(())
    } else {
        Err(CudaError::WrongLength {
            what,
            expected,
            found,
        })
    }
}

/// Numbers each brick's fibre law takes on the device
/// ([`Bricks::set_fibre_laws`], `kernels/fibre.cu`).
pub const FIBRE_PARAMETERS: usize = 12;

/// Threads per block of the kernels that take one thread per value.
const THREADS: u32 = 256;

/// Which kernel forms the bricks' responses (lane GPU7).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BrickForm {
    /// `brick_response` (lane GPU2): one thread forms each Gauss point's
    /// response, and each of the 64 threads its own contraction.
    Reference,
    /// `brick_response_shared` (the default): the same values bit for bit,
    /// the points' responses made side by side and the contractions shared
    /// by the threads of a row.
    Shared,
    /// `brick_response_single`: as `Shared`, with the stiffness alone (its
    /// entries, contraction and sums over the points) in 32 bits; the
    /// energy, forces and volume derivative are `Shared`'s. A measured
    /// option, off by default.
    Single,
}

/// The variable that chooses the form: `reference`, `single`, or the
/// default (`shared`).
pub const BRICK_FORM_VARIABLE: &str = "KENOMA_CUDA_BRICKS";

thread_local! {
    /// A form set on this thread by [`set_brick_form`] (0: none, else the
    /// form's number + 1).
    static FORM_SET: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

/// The form [`Bricks`] use on this thread: one set by [`set_brick_form`],
/// else the one [`BRICK_FORM_VARIABLE`] names, else [`BrickForm::Shared`].
pub fn brick_form() -> BrickForm {
    match FORM_SET.with(std::cell::Cell::get) {
        1 => return BrickForm::Reference,
        2 => return BrickForm::Shared,
        3 => return BrickForm::Single,
        _ => {}
    }
    static NAMED: std::sync::OnceLock<BrickForm> = std::sync::OnceLock::new();
    *NAMED.get_or_init(
        || match std::env::var(BRICK_FORM_VARIABLE).as_deref().map(str::trim) {
            Ok("reference") => BrickForm::Reference,
            Ok("single") => BrickForm::Single,
            _ => BrickForm::Shared,
        },
    )
}

/// Sets the form for evaluations launched from this thread (`None`: back
/// to the variable's), for comparisons of the forms in one process.
pub fn set_brick_form(form: Option<BrickForm>) {
    let number = match form {
        None => 0,
        Some(BrickForm::Reference) => 1,
        Some(BrickForm::Shared) => 2,
        Some(BrickForm::Single) => 3,
    };
    FORM_SET.with(|set| set.set(number));
}

fn spread(count: usize) -> Result<LaunchConfig, CudaError> {
    let count = to_u32("threads", count)?;
    Ok(LaunchConfig {
        grid_dim: (count.div_ceil(THREADS).max(1), 1, 1),
        block_dim: (THREADS, 1, 1),
        shared_mem_bytes: 0,
    })
}

/// Where [`Bricks::assemble_to`] puts the reduced matrix: copied to the
/// host, or kept on the device with the host's parts added.
enum Target<'a> {
    Host(&'a mut [f64]),
    Device {
        touched: &'a [u32],
        finish: &'a mut dyn FnMut(&mut [f64]),
    },
}

/// A mesh of bricks as the host describes it. `b` is a brick, `g` a Gauss
/// point (numbered as the corner it lies nearest), `a` a corner, `j` an
/// axis.
#[derive(Clone, Copy, Debug)]
pub struct BrickMesh<'a> {
    /// Number of nodes the positions given to [`Bricks::points`] have.
    pub node_count: usize,
    /// The node of each corner of each brick.
    pub nodes: &'a [[u32; 8]],
    /// Shape-function gradients, `gradients[192 b + 24 g + 3 a + j]`.
    pub gradients: &'a [f64],
    /// Reference volume of each Gauss point times its share, `[8 b + g]`.
    pub weights: &'a [f64],
    /// Each brick's volume: its weights summed in order.
    pub volumes: &'a [f64],
    /// Shear modulus of each brick's ground substance, in pascals.
    pub shear: &'a [f64],
    /// Each brick's unit fibre direction, and whether it has fibres.
    pub fibres: &'a [[f64; 3]],
    pub fibred: &'a [bool],
    /// The factor each brick's stiffness is multiplied by in the matrix.
    pub fill: &'a [f64],
}

/// How the matrix is formed from the bricks' blocks and how it reduces.
/// Every list is in compressed rows: the parts of block `s` are
/// `start[s] .. start[s + 1]`.
#[derive(Clone, Copy, Debug)]
pub struct BlockPlan<'a> {
    /// The parts of each block of the matrix over every node: brick blocks
    /// `64 b + 8 a + c` (corner `a`'s row, corner `c`'s column).
    pub full_start: &'a [u32],
    pub full_parts: &'a [u32],
    /// Pairs added to each block of that matrix: `curvature[group] ·
    /// v[left] v[right]ᵀ`, with vectors given at [`Bricks::assemble`].
    pub pair_start: &'a [u32],
    pub pair_left: &'a [u32],
    pub pair_right: &'a [u32],
    pub pair_group: &'a [u32],
    /// The reduction: block `s` of the reduced matrix is `Σ weight · full
    /// block source` over its parts.
    pub reduce_start: &'a [u32],
    pub reduce_sources: &'a [u32],
    pub reduce_weights: &'a [f64],
}

/// What [`Bricks::points`] found.
#[derive(Debug)]
pub struct Points<'a> {
    /// Volume ratio `J` at each Gauss point, `[8 b + g]` (lane GPU9: empty
    /// when only the bricks' volume ratios were asked for and no point is
    /// inverted).
    pub jacobian: &'a [f64],
    /// Lane GPU9: each brick's volume ratio `θ = Σ_g w_g J_g / V`, when
    /// asked for ([`Bricks::points_with`]); else empty.
    pub theta: &'a [f64],
    /// Isochoric fibre stretch at each Gauss point (1 without fibres).
    pub stretch: &'a [f64],
    /// The first brick with a point that is inverted (`J` not positive or
    /// not a number), if any.
    pub first_inverted: Option<usize>,
}

/// What [`Bricks::respond`] found, each before the brick's fill weight.
#[derive(Debug)]
pub struct Responses<'a> {
    /// Energy of shape change and fibres, in joules.
    pub energy: &'a [f64],
    /// Its derivative, `[24 b + 3 a + i]`, in newtons.
    pub gradient: &'a [f64],
    /// Derivative of each brick's mean volume ratio, `[24 b + 3 a + i]`.
    pub dilatation: &'a [f64],
}

/// The GPU's time in each stage, in nanoseconds, over the process.
static TIMES: [std::sync::atomic::AtomicU64; 6] =
    [const { std::sync::atomic::AtomicU64::new(0) }; 6];

/// Counts and seconds of the three stages so far in this process:
/// `(points, respond, assemble)` as `(count, seconds)`.
pub fn brick_timings() -> [(u64, f64); 3] {
    use std::sync::atomic::Ordering;
    let read = |index: usize| {
        TIMES
            .get(index)
            .map_or(0, |time| time.load(Ordering::Relaxed))
    };
    [
        (read(0), read(1) as f64 * 1e-9),
        (read(2), read(3) as f64 * 1e-9),
        (read(4), read(5) as f64 * 1e-9),
    ]
}

fn record(stage: usize, started: Instant) {
    use std::sync::atomic::Ordering;
    if let (Some(count), Some(time)) = (TIMES.get(2 * stage), TIMES.get(2 * stage + 1)) {
        count.fetch_add(1, Ordering::Relaxed);
        time.fetch_add(started.elapsed().as_nanos() as u64, Ordering::Relaxed);
    }
}

/// A mesh of bricks and its matrix's plan on the GPU.
pub struct Bricks {
    kernels: &'static Kernels,
    stream: Arc<CudaStream>,
    bricks: usize,
    node_count: usize,
    full_slots: usize,
    reduced_slots: usize,
    nodes: CudaSlice<u32>,
    gradients: CudaSlice<f64>,
    weights: CudaSlice<f64>,
    volumes: CudaSlice<f64>,
    shear: CudaSlice<f64>,
    fibres: CudaSlice<f64>,
    fibred: CudaSlice<i32>,
    fill: CudaSlice<f64>,
    full_start: CudaSlice<u32>,
    full_parts: CudaSlice<u32>,
    pair_start: CudaSlice<u32>,
    pair_left: CudaSlice<u32>,
    pair_right: CudaSlice<u32>,
    pair_group: CudaSlice<u32>,
    pairs: bool,
    reduce_start: CudaSlice<u32>,
    reduce_sources: CudaSlice<u32>,
    reduce_weights: CudaSlice<f64>,
    // Each evaluation's values.
    x: CudaSlice<f64>,
    jacobian: CudaSlice<f64>,
    /// Each brick's volume ratio (lane GPU9, [`Self::points_with`]).
    theta: CudaSlice<f64>,
    host_theta: Vec<f64>,
    stretch: CudaSlice<f64>,
    inverted: CudaSlice<i32>,
    fibre_law: CudaSlice<f64>,
    coefficients: CudaSlice<f64>,
    energy: CudaSlice<f64>,
    gradient: CudaSlice<f64>,
    dilatation: CudaSlice<f64>,
    blocks: CudaSlice<f64>,
    curvature: CudaSlice<f64>,
    vectors: CudaSlice<f64>,
    extra: CudaSlice<f64>,
    extra_slots: CudaSlice<u32>,
    /// Each brick's Prony stiffness apart, for its positive part.
    scratch: CudaSlice<f64>,
    /// How many vectors and groups the aggregates' pairs name.
    pair_vectors: usize,
    pair_groups: usize,
    // The Prony laws' bricks (`Self::set_prony`).
    prony: bool,
    prony_flags: CudaSlice<i32>,
    prony_values: CudaSlice<f64>,
    unit_fibres: CudaSlice<f64>,
    point_volumes: CudaSlice<f64>,
    history: CudaSlice<f64>,
    prony_fibre: CudaSlice<f64>,
    prony_energy: CudaSlice<f64>,
    prony_gradient: CudaSlice<f64>,
    host_prony_energy: Vec<f64>,
    host_prony_gradient: Vec<f64>,
    full: CudaSlice<f64>,
    reduced: CudaSlice<f64>,
    /// Each brick's fibre law for the device (`set_fibre_laws`), the
    /// inputs of an evaluation of them, and whether the fibre laws' values
    /// on the device are the last positions' (`fibre_laws`).
    fibre_kinds: CudaSlice<i32>,
    fibre_parameters: CudaSlice<f64>,
    law_activation: CudaSlice<f64>,
    law_step: CudaSlice<f64>,
    law_previous: CudaSlice<f64>,
    /// The fibre laws' inputs last copied up (lane GPU9): copied again
    /// only when they differ to the bit.
    sent_activation: Vec<f64>,
    sent_step: Vec<f64>,
    sent_previous: Vec<f64>,
    laws_set: bool,
    laws_on_device: bool,
    /// Each node's corners, `8 b + a` in the order of the bricks and their
    /// corners, in compressed rows by node, and the nodes' summed forces
    /// ([`Self::respond_summed`]).
    node_start: CudaSlice<u32>,
    incidence: CudaSlice<u32>,
    node_forces: CudaSlice<f64>,
    host_node_forces: Vec<f64>,
    /// When the responses [`Self::fetch_respond_summed`] waits for were
    /// launched (lane GPU6).
    response_started: Option<Instant>,
    /// When the Prony laws [`Self::fetch_prony`] waits for were launched
    /// (lane GPU7).
    prony_started: Option<Instant>,
    /// Buffers of resident reduced matrices ([`Self::assemble_resident`]):
    /// one is reused when no [`DeviceBlocks`] holds it any longer.
    pool: Vec<Arc<super::resident::BlockBuffer>>,
    // Their copies on the host.
    host_jacobian: Vec<f64>,
    host_stretch: Vec<f64>,
    host_inverted: Vec<i32>,
    host_energy: Vec<f64>,
    host_gradient: Vec<f64>,
    host_dilatation: Vec<f64>,
    /// The system's contact terms on the device (lane GPU4).
    contact: super::contact::ContactState,
    /// The viscosity of a step on the bricks (lane GPU7).
    voigt: VoigtState,
    /// Lane GPU9: the work kept on the device so that its results need not
    /// cross ([`Bricks::set_term_sums`], [`Bricks::set_vector_sums`],
    /// [`Bricks::set_prony_branches`]).
    kept: KeptSums,
}

/// Lane GPU9: what the device sums in the host's order, and the Prony
/// term's fibre branches it scales.
struct KeptSums {
    /// Each summed term's corners `8 b + a` by node, in the order the host
    /// adds them (starts, corners).
    viscosity: Option<(CudaSlice<u32>, CudaSlice<u32>)>,
    prony: Option<(CudaSlice<u32>, CudaSlice<u32>)>,
    /// The host's running sum copied up, and the sums.
    running: CudaSlice<f64>,
    summed: CudaSlice<f64>,
    host_summed: Vec<f64>,
    /// The aggregates' vectors: how many, each one's parts (starts,
    /// corners, factors), and whether `vectors` holds those of the last
    /// responses with the stiffness.
    vectors: usize,
    vector_start: CudaSlice<u32>,
    vector_incidence: CudaSlice<u32>,
    vector_factors: CudaSlice<f64>,
    vector_plan: bool,
    vectors_ready: bool,
    /// The Prony term's fibre branches: per brick whether it has them and
    /// the step's scale, per point the linear term.
    branched: CudaSlice<i32>,
    branch_scale: CudaSlice<f64>,
    branch_linear: CudaSlice<f64>,
    branches: bool,
}

/// A term whose forces the device adds to the host's running sum in the
/// host's order ([`Bricks::term_node_sums`], lane GPU9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SummedTerm {
    /// The Kelvin–Voigt viscosity ([`Bricks::launch_voigt`]).
    Viscosity,
    /// The Prony laws ([`Bricks::launch_prony`]).
    Prony,
}

/// Lane GPU9: copies `values` to `device` unless they are, to the bit, the
/// values copied last (`host`, then made `values`); whether they were
/// copied.
#[track_caller]
fn copy_changed(
    stream: &Arc<CudaStream>,
    host: &mut Vec<f64>,
    values: &[f64],
    device: &mut CudaSlice<f64>,
) -> Result<bool, CudaError> {
    if host.len() == values.len()
        && host
            .iter()
            .zip(values)
            .all(|(old, new)| old.to_bits() == new.to_bits())
    {
        return Ok(false);
    }
    stream.memcpy_htod(values, device).map_err(driver)?;
    super::sent::<f64>(values.len());
    host.clear();
    host.extend_from_slice(values);
    Ok(true)
}

/// The Kelvin–Voigt viscosity of one step on the device ([`Bricks::set_voigt`]).
struct VoigtState {
    set: bool,
    geometric: bool,
    viscosity: CudaSlice<f64>,
    volume: CudaSlice<f64>,
    rate: CudaSlice<f64>,
    shift: CudaSlice<f64>,
    start: CudaSlice<f64>,
    energy: CudaSlice<f64>,
    gradient: CudaSlice<f64>,
    bad: CudaSlice<f64>,
    host_energy: Vec<f64>,
    host_gradient: Vec<f64>,
    host_bad: Vec<f64>,
    started: Option<Instant>,
}

/// What [`Bricks::fetch_voigt`] found: each brick's viscous energy and its
/// forces (`24` per brick), and the first brick with an inverted start
/// shape at a point, if any (the CPU's term reports it).
#[derive(Debug)]
pub struct Viscous<'a> {
    pub energy: &'a [f64],
    pub gradient: &'a [f64],
    pub first_inverted: Option<usize>,
}

impl std::fmt::Debug for Bricks {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Bricks")
            .field("bricks", &self.bricks)
            .field("full_slots", &self.full_slots)
            .field("reduced_slots", &self.reduced_slots)
            .finish()
    }
}

/// Checks a list in compressed rows of `rows` rows whose parts index
/// below `limit`, and returns its number of parts.
fn check_rows(
    what: &'static str,
    start: &[u32],
    parts: &[u32],
    rows: usize,
    limit: usize,
) -> Result<(), CudaError> {
    check(what, rows + 1, start.len())?;
    let invalid = |reason: &str| Err(CudaError::InvalidPattern(format!("{what}: {reason}")));
    if start.first() != Some(&0) || start.last().map(|&end| end as usize) != Some(parts.len()) {
        return invalid("does not run from 0 to its parts");
    }
    if start
        .windows(2)
        .any(|pair| matches!(pair, &[a, b] if b < a))
    {
        return invalid("its starts decrease");
    }
    if parts.iter().any(|&part| part as usize >= limit) {
        return invalid("a part is out of range");
    }
    Ok(())
}

impl Bricks {
    /// Uploads `mesh` (checked first). The matrix's plan is given later
    /// ([`Self::set_plan`]), when the stiffness is first wanted: the
    /// forces alone do not need it.
    pub fn new(device: &'static Device, mesh: &BrickMesh<'_>) -> Result<Self, CudaError> {
        let kernels = kernels(device)?;
        let bricks = mesh.nodes.len();
        check("gradients", 192 * bricks, mesh.gradients.len())?;
        check("weights", 8 * bricks, mesh.weights.len())?;
        check("volumes", bricks, mesh.volumes.len())?;
        check("shear moduli", bricks, mesh.shear.len())?;
        check("fibres", bricks, mesh.fibres.len())?;
        check("fibre flags", bricks, mesh.fibred.len())?;
        check("fill weights", bricks, mesh.fill.len())?;
        to_i32("bricks", 64 * bricks)?;
        if mesh
            .nodes
            .iter()
            .flatten()
            .any(|&node| node as usize >= mesh.node_count)
        {
            return Err(CudaError::InvalidPattern("a corner is not a node".into()));
        }
        let context = device.context();
        context.bind_to_thread().map_err(driver)?;
        let stream = context.new_stream().map_err(driver)?;
        let up_u32 = |values: &[u32]| -> Result<CudaSlice<u32>, CudaError> {
            if values.is_empty() {
                stream.alloc_zeros::<u32>(1).map_err(driver)
            } else {
                stream.clone_htod(values).map_err(driver)
            }
        };
        let up_f64 = |values: &[f64]| -> Result<CudaSlice<f64>, CudaError> {
            if values.is_empty() {
                stream.alloc_zeros::<f64>(1).map_err(driver)
            } else {
                stream.clone_htod(values).map_err(driver)
            }
        };
        let zeros = |count: usize| stream.alloc_zeros::<f64>(count.max(1)).map_err(driver);
        let nodes: Vec<u32> = mesh.nodes.iter().flatten().copied().collect();
        let fibres: Vec<f64> = mesh.fibres.iter().flatten().copied().collect();
        let fibred: Vec<i32> = mesh.fibred.iter().map(|&flag| i32::from(flag)).collect();
        let points = 8 * bricks;
        // Each node's corners in the order of the bricks and their corners.
        let corners = nodes
            .iter()
            .enumerate()
            .map(|(corner, &node)| Ok((node as usize, to_u32("corners", corner)?)))
            .collect::<Result<Vec<_>, CudaError>>()?;
        let (node_start, incidence) = super::compressed_rows(mesh.node_count, &corners)
            .ok_or_else(|| CudaError::InvalidPattern("a corner is not a node".into()))?;
        Ok(Self {
            kernels,
            bricks,
            node_count: mesh.node_count,
            full_slots: 0,
            reduced_slots: 0,
            nodes: up_u32(&nodes)?,
            gradients: up_f64(mesh.gradients)?,
            weights: up_f64(mesh.weights)?,
            volumes: up_f64(mesh.volumes)?,
            shear: up_f64(mesh.shear)?,
            fibres: up_f64(&fibres)?,
            fibred: if fibred.is_empty() {
                stream.alloc_zeros::<i32>(1).map_err(driver)?
            } else {
                stream.clone_htod(&fibred).map_err(driver)?
            },
            fill: up_f64(mesh.fill)?,
            full_start: up_u32(&[0])?,
            full_parts: up_u32(&[])?,
            pair_start: up_u32(&[])?,
            pair_left: up_u32(&[])?,
            pair_right: up_u32(&[])?,
            pair_group: up_u32(&[])?,
            pairs: false,
            reduce_start: up_u32(&[0])?,
            reduce_sources: up_u32(&[])?,
            reduce_weights: up_f64(&[])?,
            x: zeros(3 * mesh.node_count)?,
            jacobian: zeros(points)?,
            theta: zeros(bricks)?,
            host_theta: vec![0.0; bricks],
            stretch: zeros(points)?,
            inverted: stream.alloc_zeros::<i32>(bricks.max(1)).map_err(driver)?,
            fibre_law: zeros(3 * points)?,
            coefficients: zeros(2 * bricks)?,
            energy: zeros(bricks)?,
            gradient: zeros(24 * bricks)?,
            dilatation: zeros(24 * bricks)?,
            blocks: zeros(576 * bricks)?,
            curvature: zeros(1)?,
            vectors: zeros(1)?,
            extra: zeros(1)?,
            extra_slots: stream.alloc_zeros::<u32>(1).map_err(driver)?,
            scratch: zeros(1)?,
            pair_vectors: 0,
            pair_groups: 0,
            prony: false,
            prony_flags: stream.alloc_zeros::<i32>(1).map_err(driver)?,
            prony_values: zeros(1)?,
            unit_fibres: zeros(1)?,
            point_volumes: zeros(1)?,
            history: zeros(1)?,
            prony_fibre: zeros(1)?,
            prony_energy: zeros(bricks)?,
            prony_gradient: zeros(24 * bricks)?,
            host_prony_energy: vec![0.0; bricks],
            host_prony_gradient: vec![0.0; 24 * bricks],
            full: zeros(1)?,
            reduced: zeros(1)?,
            fibre_kinds: stream.alloc_zeros::<i32>(1).map_err(driver)?,
            fibre_parameters: zeros(1)?,
            law_activation: zeros(1)?,
            law_step: zeros(1)?,
            law_previous: zeros(1)?,
            sent_activation: Vec::new(),
            sent_step: Vec::new(),
            sent_previous: Vec::new(),
            laws_set: false,
            laws_on_device: false,
            node_start: up_u32(&node_start)?,
            incidence: up_u32(&incidence)?,
            node_forces: zeros(3 * mesh.node_count)?,
            host_node_forces: vec![0.0; 3 * mesh.node_count],
            response_started: None,
            prony_started: None,
            pool: Vec::new(),
            host_jacobian: vec![0.0; points],
            host_stretch: vec![0.0; points],
            host_inverted: vec![0; bricks],
            host_energy: vec![0.0; bricks],
            host_gradient: vec![0.0; 24 * bricks],
            host_dilatation: vec![0.0; 24 * bricks],
            contact: super::contact::ContactState::new(&stream)?,
            voigt: VoigtState {
                set: false,
                geometric: false,
                viscosity: zeros(1)?,
                volume: zeros(1)?,
                rate: zeros(1)?,
                shift: zeros(1)?,
                start: zeros(1)?,
                energy: zeros(bricks)?,
                gradient: zeros(24 * bricks)?,
                bad: zeros(bricks)?,
                host_energy: vec![0.0; bricks],
                host_gradient: vec![0.0; 24 * bricks],
                host_bad: vec![0.0; bricks],
                started: None,
            },
            kept: KeptSums {
                viscosity: None,
                prony: None,
                running: zeros(3 * mesh.node_count)?,
                summed: zeros(3 * mesh.node_count)?,
                host_summed: vec![0.0; 3 * mesh.node_count],
                vectors: 0,
                vector_start: up_u32(&[0])?,
                vector_incidence: up_u32(&[])?,
                vector_factors: up_f64(&[])?,
                vector_plan: false,
                vectors_ready: false,
                branched: stream.alloc_zeros::<i32>(bricks.max(1)).map_err(driver)?,
                branch_scale: zeros(bricks)?,
                branch_linear: zeros(points)?,
                branches: false,
            },
            stream,
        })
    }

    /// Uploads the plan of the matrix [`Self::assemble`] forms (checked
    /// first), in place of any given before.
    pub fn set_plan(&mut self, plan: &BlockPlan<'_>) -> Result<(), CudaError> {
        let bricks = self.bricks;
        let full_slots = plan.full_start.len().saturating_sub(1);
        to_i32("blocks", 9 * full_slots)?;
        check_rows(
            "the matrix's parts",
            plan.full_start,
            plan.full_parts,
            full_slots,
            64 * bricks,
        )?;
        let pairs = !plan.pair_left.is_empty();
        if pairs {
            check_rows(
                "the aggregates' pairs",
                plan.pair_start,
                plan.pair_left,
                full_slots,
                usize::MAX,
            )?;
            check("pair columns", plan.pair_left.len(), plan.pair_right.len())?;
            check("pair groups", plan.pair_left.len(), plan.pair_group.len())?;
        }
        let reduced_slots = plan.reduce_start.len().saturating_sub(1);
        to_i32("reduced blocks", 9 * reduced_slots)?;
        check_rows(
            "the reduction",
            plan.reduce_start,
            plan.reduce_sources,
            reduced_slots,
            full_slots,
        )?;
        check(
            "reduction weights",
            plan.reduce_sources.len(),
            plan.reduce_weights.len(),
        )?;
        let stream = &self.stream;
        let up_u32 = |values: &[u32]| -> Result<CudaSlice<u32>, CudaError> {
            if values.is_empty() {
                stream.alloc_zeros::<u32>(1).map_err(driver)
            } else {
                stream.clone_htod(values).map_err(driver)
            }
        };
        let up_f64 = |values: &[f64]| -> Result<CudaSlice<f64>, CudaError> {
            if values.is_empty() {
                stream.alloc_zeros::<f64>(1).map_err(driver)
            } else {
                stream.clone_htod(values).map_err(driver)
            }
        };
        self.full_start = up_u32(plan.full_start)?;
        self.full_parts = up_u32(plan.full_parts)?;
        self.pair_start = up_u32(if pairs { plan.pair_start } else { &[] })?;
        self.pair_left = up_u32(plan.pair_left)?;
        self.pair_right = up_u32(plan.pair_right)?;
        self.pair_group = up_u32(plan.pair_group)?;
        self.pairs = pairs;
        self.reduce_start = up_u32(plan.reduce_start)?;
        self.reduce_sources = up_u32(plan.reduce_sources)?;
        self.reduce_weights = up_f64(plan.reduce_weights)?;
        self.pair_vectors = if pairs {
            plan.pair_left
                .iter()
                .chain(plan.pair_right)
                .map(|&index| index as usize + 1)
                .max()
                .unwrap_or(0)
        } else {
            0
        };
        self.pair_groups = if pairs {
            plan.pair_group
                .iter()
                .map(|&index| index as usize + 1)
                .max()
                .unwrap_or(0)
        } else {
            0
        };
        if self.full.len() < 9 * full_slots {
            self.full = stream.alloc_zeros::<f64>(9 * full_slots).map_err(driver)?;
        }
        if self.reduced.len() < 9 * reduced_slots {
            self.reduced = stream
                .alloc_zeros::<f64>(9 * reduced_slots)
                .map_err(driver)?;
        }
        self.full_slots = full_slots;
        self.reduced_slots = reduced_slots;
        Ok(())
    }

    /// Number of bricks.
    pub fn brick_count(&self) -> usize {
        self.bricks
    }

    /// Number of blocks of the reduced matrix [`Self::assemble`] writes.
    pub fn reduced_blocks(&self) -> usize {
        self.reduced_slots
    }

    /// Number of blocks of the matrix over every node.
    pub fn full_blocks(&self) -> usize {
        self.full_slots
    }

    /// The volume ratio and isochoric fibre stretch at every Gauss point
    /// with the nodes at `x` (`3 × node_count` coordinates).
    pub fn points(&mut self, x: &[f64]) -> Result<Points<'_>, CudaError> {
        self.points_with(x, true, false)
    }

    /// [`Self::points`] (lane GPU9), the fibre stretches copied back only
    /// with `stretch` (none is needed on the host when the fibre laws and
    /// the Prony term's scaled laws are evaluated on the device; `stretch`
    /// is then empty), and with `theta` each brick's volume ratio formed on
    /// the device (the Gauss points' `w_g J_g` summed in order from zero,
    /// over the brick's volume, as the host forms it) and copied back in
    /// place of the points' `J` (which are copied only when a point is
    /// inverted).
    pub fn points_with(
        &mut self,
        x: &[f64],
        stretch: bool,
        theta: bool,
    ) -> Result<Points<'_>, CudaError> {
        let started = Instant::now();
        check("positions", 3 * self.node_count, x.len())?;
        let count = 8 * self.bricks;
        if count == 0 {
            return Ok(Points {
                jacobian: &[],
                theta: &[],
                stretch: &[],
                first_inverted: None,
            });
        }
        self.laws_on_device = false;
        self.kept.vectors_ready = false;
        // The contact terms' last activity and blocks were of other
        // positions.
        self.contact.fresh = false;
        self.contact.pending = 0;
        let stream = &self.stream;
        stream.memcpy_htod(x, &mut self.x).map_err(driver)?;
        super::sent::<f64>(x.len());
        stream.memset_zeros(&mut self.inverted).map_err(driver)?;
        let count_i32 = to_i32("points", count)?;
        let mark = super::clock::start(stream);
        let mut launch = stream.launch_builder(&self.kernels.brick_points);
        launch
            .arg(&count_i32)
            .arg(&self.nodes)
            .arg(&self.gradients)
            .arg(&self.fibres)
            .arg(&self.fibred)
            .arg(&self.x)
            .arg(&mut self.jacobian)
            .arg(&mut self.stretch)
            .arg(&mut self.inverted);
        // SAFETY: `brick_points` reads `nodes` (8 per brick), `gradients`
        // (24 per point), `fibres` (3 per brick), `fibred` (1 per brick)
        // and `x` (3 per node, every corner a node, checked in `new`), and
        // writes `jacobian` and `stretch` (1 per point) and `inverted` (1
        // per brick), for points below `count` = 8 × bricks only; every
        // buffer was allocated with at least those lengths in `new`.
        unsafe { launch.launch(spread(count)?) }.map_err(driver)?;
        super::clock::stop(stream, "brick_points", mark);
        if theta {
            let bricks = to_i32("bricks", self.bricks)?;
            let mark = super::clock::start(stream);
            let mut launch = stream.launch_builder(&self.kernels.brick_theta);
            launch
                .arg(&bricks)
                .arg(&self.weights)
                .arg(&self.volumes)
                .arg(&self.jacobian)
                .arg(&mut self.theta);
            // SAFETY: one thread per brick below `bricks`; brick b reads
            // entries 8b..8b+8 of `weights` and `jacobian` (8 per brick) and
            // entry b of `volumes` (allocated so in `new`), and writes entry
            // b of `theta` (`bricks` long, `new`).
            unsafe { launch.launch(spread(self.bricks)?) }.map_err(driver)?;
            super::clock::stop(stream, "brick_theta", mark);
            stream
                .memcpy_dtoh(&self.theta, &mut self.host_theta)
                .map_err(driver)?;
            super::fetched::<f64>(self.bricks);
        } else {
            stream
                .memcpy_dtoh(&self.jacobian, &mut self.host_jacobian)
                .map_err(driver)?;
            super::fetched::<f64>(count);
        }
        if stretch {
            stream
                .memcpy_dtoh(&self.stretch, &mut self.host_stretch)
                .map_err(driver)?;
            super::fetched::<f64>(count);
        }
        stream
            .memcpy_dtoh(&self.inverted, &mut self.host_inverted)
            .map_err(driver)?;
        super::fetched::<i32>(self.bricks);
        stream.synchronize().map_err(driver)?;
        let first_inverted = self.host_inverted.iter().position(|&flag| flag != 0);
        // The points' `J` for the report of an inverted brick.
        let jacobian = !theta || first_inverted.is_some();
        if theta && jacobian {
            stream
                .memcpy_dtoh(&self.jacobian, &mut self.host_jacobian)
                .map_err(driver)?;
            super::fetched::<f64>(count);
            stream.synchronize().map_err(driver)?;
        }
        record(0, started);
        Ok(Points {
            jacobian: if jacobian { &self.host_jacobian } else { &[] },
            theta: if theta { &self.host_theta } else { &[] },
            stretch: if stretch { &self.host_stretch } else { &[] },
            first_inverted,
        })
    }

    /// Each brick's response at the positions last given to
    /// [`Self::points`], with `fibre_law` the fibre law's energy, stress
    /// and stiffness at each point (`3 × 8 × bricks`) and `coefficients`
    /// each brick's volume law as `(alpha, beta)` (`2 × bricks`): its
    /// stiffness has the part `alpha dθ dθᵀ + beta ∇²θ`. With
    /// `with_stiffness` each brick's stiffness is formed and kept for
    /// [`Self::assemble`].
    pub fn respond(
        &mut self,
        fibre_law: &[f64],
        coefficients: &[f64],
        with_stiffness: bool,
    ) -> Result<Responses<'_>, CudaError> {
        let started = Instant::now();
        if self.bricks == 0 {
            check("fibre law values", 0, fibre_law.len())?;
            check("volume law coefficients", 0, coefficients.len())?;
            return Ok(Responses {
                energy: &[],
                gradient: &[],
                dilatation: &[],
            });
        }
        self.launch_response(Some(fibre_law), coefficients, with_stiffness)?;
        let stream = &self.stream;
        stream
            .memcpy_dtoh(&self.energy, &mut self.host_energy)
            .map_err(driver)?;
        stream
            .memcpy_dtoh(&self.gradient, &mut self.host_gradient)
            .map_err(driver)?;
        stream
            .memcpy_dtoh(&self.dilatation, &mut self.host_dilatation)
            .map_err(driver)?;
        super::fetched::<f64>(49 * self.bricks);
        stream.synchronize().map_err(driver)?;
        record(1, started);
        Ok(Responses {
            energy: &self.host_energy,
            gradient: &self.host_gradient,
            dilatation: &self.host_dilatation,
        })
    }

    /// [`Self::respond`] with the bricks' forces summed on the device into
    /// each node's (lane GPU3): `gradient` of the result is `3 ×
    /// node_count`, each node's `Σ (force + dilatation · beta) · fill` over
    /// its corners in the order of the bricks and their corners, from zero
    /// (the sum the host forms corner by corner, bit for bit), instead of
    /// each brick's 24 forces. `dilatation` is copied back only when
    /// `dilatation` is asked for (the aggregates' volume vectors need it),
    /// else it is empty.
    ///
    /// `fibre_law` `None` takes the values [`Self::fibre_laws`] left on the
    /// device.
    pub fn respond_summed(
        &mut self,
        fibre_law: Option<&[f64]>,
        coefficients: &[f64],
        with_stiffness: bool,
        dilatation: bool,
    ) -> Result<Responses<'_>, CudaError> {
        self.launch_respond_summed(fibre_law, coefficients, with_stiffness)?;
        self.fetch_respond_summed(dilatation)
    }

    /// The first half of [`Self::respond_summed`] (lane GPU6): the values
    /// copied up and every brick's response and the nodes' sums launched,
    /// not waited for, so that the host can work beside them. Its results
    /// are [`Self::fetch_respond_summed`]'s.
    pub fn launch_respond_summed(
        &mut self,
        fibre_law: Option<&[f64]>,
        coefficients: &[f64],
        with_stiffness: bool,
    ) -> Result<(), CudaError> {
        self.response_started = Some(Instant::now());
        if self.bricks == 0 {
            check("fibre law values", 0, fibre_law.map_or(0, <[f64]>::len))?;
            check("volume law coefficients", 0, coefficients.len())?;
            return Ok(());
        }
        self.launch_response(fibre_law, coefficients, with_stiffness)?;
        let stream = &self.stream;
        let nodes = to_i32("nodes", self.node_count)?;
        let mark = super::clock::start(stream);
        let mut launch = stream.launch_builder(&self.kernels.node_forces);
        launch
            .arg(&nodes)
            .arg(&self.node_start)
            .arg(&self.incidence)
            .arg(&self.gradient)
            .arg(&self.dilatation)
            .arg(&self.coefficients)
            .arg(&self.fill)
            .arg(&mut self.node_forces);
        // SAFETY: one thread per node and axis below `3 × node_count`; node
        // n reads its starts (`node_count + 1` of them, from 0 to the
        // incidences, not decreasing: made so in `new`) and its incidences
        // `8 b + a` (each brick b below `bricks`, corner a below 8: made in
        // `new` from the mesh), and so entries `24 b + 3 a + i` of
        // `gradient` and `dilatation` (24 per brick), `2 b + 1` of
        // `coefficients` (2 per brick) and `b` of `fill`, and writes its own
        // entry of `node_forces` (`3 × node_count` long).
        unsafe { launch.launch(spread(3 * self.node_count)?) }.map_err(driver)?;
        super::clock::stop(stream, "node_forces", mark);
        Ok(())
    }

    /// The second half of [`Self::respond_summed`]: the responses launched
    /// by [`Self::launch_respond_summed`] copied back (each brick's volume
    /// derivative only with `dilatation`).
    pub fn fetch_respond_summed(&mut self, dilatation: bool) -> Result<Responses<'_>, CudaError> {
        let started = self.response_started.take().unwrap_or_else(Instant::now);
        if self.bricks == 0 {
            self.host_node_forces.fill(0.0);
            return Ok(Responses {
                energy: &[],
                gradient: &self.host_node_forces,
                dilatation: &[],
            });
        }
        let stream = &self.stream;
        stream
            .memcpy_dtoh(&self.energy, &mut self.host_energy)
            .map_err(driver)?;
        stream
            .memcpy_dtoh(&self.node_forces, &mut self.host_node_forces)
            .map_err(driver)?;
        super::fetched::<f64>(self.bricks + 3 * self.node_count);
        if dilatation {
            stream
                .memcpy_dtoh(&self.dilatation, &mut self.host_dilatation)
                .map_err(driver)?;
            super::fetched::<f64>(24 * self.bricks);
        }
        stream.synchronize().map_err(driver)?;
        record(1, started);
        Ok(Responses {
            energy: &self.host_energy,
            gradient: &self.host_node_forces,
            dilatation: if dilatation {
                &self.host_dilatation
            } else {
                &[]
            },
        })
    }

    /// Copies the fibre laws' values (unless they are on the device
    /// already, `None`) and the volume laws' coefficients up (their lengths
    /// checked) and launches each brick's response.
    fn launch_response(
        &mut self,
        fibre_law: Option<&[f64]>,
        coefficients: &[f64],
        with_stiffness: bool,
    ) -> Result<(), CudaError> {
        check(
            "volume law coefficients",
            2 * self.bricks,
            coefficients.len(),
        )?;
        self.kept.vectors_ready = false;
        let stream = &self.stream;
        if let Some(fibre_law) = fibre_law {
            check("fibre law values", 24 * self.bricks, fibre_law.len())?;
            stream
                .memcpy_htod(fibre_law, &mut self.fibre_law)
                .map_err(driver)?;
            super::sent::<f64>(fibre_law.len());
        } else if !self.laws_on_device {
            return Err(CudaError::InvalidPattern(
                "the fibre laws were not evaluated on the device".into(),
            ));
        }
        stream
            .memcpy_htod(coefficients, &mut self.coefficients)
            .map_err(driver)?;
        super::sent::<f64>(coefficients.len());
        let bricks = to_i32("bricks", self.bricks)?;
        let with = i32::from(with_stiffness);
        let (kernel, name) = match brick_form() {
            BrickForm::Reference => (&self.kernels.brick_response, "brick_response"),
            BrickForm::Shared => (&self.kernels.brick_response_shared, "brick_response_shared"),
            BrickForm::Single => (&self.kernels.brick_response_single, "brick_response_single"),
        };
        let mark = super::clock::start(stream);
        let mut launch = stream.launch_builder(kernel);
        launch
            .arg(&bricks)
            .arg(&with)
            .arg(&self.nodes)
            .arg(&self.gradients)
            .arg(&self.weights)
            .arg(&self.volumes)
            .arg(&self.shear)
            .arg(&self.fibres)
            .arg(&self.fibred)
            .arg(&self.fill)
            .arg(&self.x)
            .arg(&self.fibre_law)
            .arg(&self.coefficients)
            .arg(&mut self.energy)
            .arg(&mut self.gradient)
            .arg(&mut self.dilatation)
            .arg(&mut self.blocks);
        let config = LaunchConfig {
            grid_dim: (to_u32("bricks", self.bricks)?, 1, 1),
            block_dim: (64, 1, 1),
            shared_mem_bytes: 0,
        };
        // SAFETY: each form of `brick_response` (`bricks.cu`: the
        // reference, shared and single forms take the same arguments and
        // index them alike) runs one block of 64 threads per brick
        // below `bricks`; for brick b it reads entries 8b.., 192b.., 3b..,
        // b, 24b.. and 2b.. of the mesh's buffers and the inputs (allocated
        // per brick in `new`, the inputs' lengths checked above) and `x` at
        // the brick's corners (nodes checked in `new`), and writes entry b
        // of `energy`, 24b.. of `gradient` and `dilatation` and, with the
        // stiffness, 576b.. of `blocks`: all within their allocations.
        unsafe { launch.launch(config) }.map_err(driver)?;
        super::clock::stop(stream, name, mark);
        Ok(())
    }

    /// Gives each brick's fibre law as the device evaluates it (lane GPU3):
    /// `kinds[b]` 0 (no fibres), 1 (a belly's fibres), 2 (tendon by its
    /// muscle's force) or 3 (tendon tissue's own toe–linear law, tissue
    /// round T27), and
    /// [`FIBRE_PARAMETERS`] numbers each in `parameters` (the layout
    /// `kernels/fibre.cu` reads). Kept until set again.
    pub fn set_fibre_laws(&mut self, kinds: &[i32], parameters: &[f64]) -> Result<(), CudaError> {
        check("fibre law kinds", self.bricks, kinds.len())?;
        check(
            "fibre law parameters",
            FIBRE_PARAMETERS * self.bricks,
            parameters.len(),
        )?;
        if kinds.iter().any(|&kind| !(0..=3).contains(&kind)) {
            return Err(CudaError::InvalidPattern("an unknown fibre law".into()));
        }
        if self.bricks == 0 {
            return Ok(());
        }
        let stream = &self.stream;
        self.fibre_kinds = stream.clone_htod(kinds).map_err(driver)?;
        self.fibre_parameters = stream.clone_htod(parameters).map_err(driver)?;
        self.law_activation = stream.alloc_zeros::<f64>(self.bricks).map_err(driver)?;
        self.law_step = stream.alloc_zeros::<f64>(self.bricks).map_err(driver)?;
        self.law_previous = stream.alloc_zeros::<f64>(8 * self.bricks).map_err(driver)?;
        self.sent_activation.clear();
        self.sent_step.clear();
        self.sent_previous.clear();
        super::sent::<i32>(kinds.len());
        super::sent::<f64>(parameters.len());
        self.laws_set = true;
        Ok(())
    }

    /// Evaluates every Gauss point's fibre law on the device at the fibre
    /// stretches of the last [`Self::points`] (lane GPU3), for
    /// [`Self::respond_summed`] with `fibre_law` `None`: `activation` each
    /// brick's, `time_step` each brick's step (0 for fibres held still) and
    /// `previous` each point's stretch at the step's start (read only where
    /// the step is not 0; empty when no brick has a step).
    pub fn fibre_laws(
        &mut self,
        activation: &[f64],
        time_step: &[f64],
        previous: &[f64],
    ) -> Result<(), CudaError> {
        if !self.laws_set {
            return Err(CudaError::InvalidPattern("no fibre laws were given".into()));
        }
        check("activations", self.bricks, activation.len())?;
        check("time steps", self.bricks, time_step.len())?;
        if !previous.is_empty() {
            check("previous stretches", 8 * self.bricks, previous.len())?;
        }
        self.laws_on_device = false;
        if self.bricks == 0 {
            return Ok(());
        }
        let stream = &self.stream;
        // Lane GPU9: the activations, steps and stretches at the step's
        // start change between steps, not between the evaluations of one
        // step: copied only when they differ.
        copy_changed(
            stream,
            &mut self.sent_activation,
            activation,
            &mut self.law_activation,
        )?;
        copy_changed(stream, &mut self.sent_step, time_step, &mut self.law_step)?;
        if !previous.is_empty() {
            copy_changed(
                stream,
                &mut self.sent_previous,
                previous,
                &mut self.law_previous,
            )?;
        } else if time_step.iter().any(|&step| step != 0.0) {
            return Err(CudaError::InvalidPattern(
                "a step without the stretches it began with".into(),
            ));
        }
        let points = to_i32("points", 8 * self.bricks)?;
        let mark = super::clock::start(stream);
        let mut launch = stream.launch_builder(&self.kernels.fibre_laws);
        launch
            .arg(&points)
            .arg(&self.fibre_kinds)
            .arg(&self.fibre_parameters)
            .arg(&self.law_activation)
            .arg(&self.law_step)
            .arg(&self.law_previous)
            .arg(&self.stretch)
            .arg(&mut self.fibre_law);
        // SAFETY: one thread per Gauss point below `8 × bricks`; point p of
        // brick b = p / 8 reads `kinds[b]`, `activation[b]`, `time_step[b]`
        // (`bricks` long), `parameters[12 b ..]` (`12 × bricks`, checked
        // in `set_fibre_laws`), `previous[p]` and `stretch[p]` (`8 ×
        // bricks`, allocated so) and writes `fibre_law[3 p ..]` (`24 ×
        // bricks`).
        unsafe { launch.launch(spread(8 * self.bricks)?) }.map_err(driver)?;
        super::clock::stop(stream, "fibre_laws", mark);
        self.laws_on_device = true;
        Ok(())
    }

    /// Forms the matrix over every node from the bricks' stiffnesses of the
    /// last [`Self::respond`] (and [`Self::prony`]) with the stiffness, the
    /// aggregates' pairs (`curvature` per group, `vectors` 3 per vector the
    /// plan's pairs name) and the blocks `values` (9 per block, column
    /// major) added to the blocks `slots` (each named once), reduces it,
    /// and writes the reduced matrix's blocks to `out` (9 per block, each
    /// column major).
    pub fn assemble(
        &mut self,
        curvature: &[f64],
        vectors: &[f64],
        slots: &[u32],
        values: &[f64],
        out: &mut [f64],
    ) -> Result<(), CudaError> {
        check("reduced blocks", 9 * self.reduced_slots, out.len())?;
        self.assemble_to(curvature, vectors, slots, values, Target::Host(out))
            .map(|_| ())
    }

    /// [`Self::assemble`] with the reduced matrix kept on the device (lane
    /// GPU3): only the reduced blocks `touched` (each named once) are
    /// copied to the host, changed there by `finish` (9 values a block,
    /// column major, in the order of `touched`: the host adds its terms'
    /// blocks spread inside the pattern, one after another, as it would to
    /// its own copy of the matrix) and copied back.
    pub fn assemble_resident(
        &mut self,
        curvature: &[f64],
        vectors: &[f64],
        slots: &[u32],
        values: &[f64],
        touched: &[u32],
        finish: &mut dyn FnMut(&mut [f64]),
    ) -> Result<DeviceBlocks, CudaError> {
        if touched
            .iter()
            .any(|&slot| slot as usize >= self.reduced_slots)
        {
            return Err(CudaError::InvalidPattern(
                "a touched block is not in the reduced pattern".into(),
            ));
        }
        let target = Target::Device { touched, finish };
        match self.assemble_to(curvature, vectors, slots, values, target)? {
            Some(blocks) => Ok(blocks),
            None => Err(CudaError::Driver("the resident matrix was not made".into())),
        }
    }

    fn assemble_to(
        &mut self,
        curvature: &[f64],
        vectors: &[f64],
        slots: &[u32],
        values: &[f64],
        target: Target<'_>,
    ) -> Result<Option<DeviceBlocks>, CudaError> {
        let started = Instant::now();
        check("added blocks", 9 * slots.len(), values.len())?;
        if slots.iter().any(|&slot| slot as usize >= self.full_slots) {
            return Err(CudaError::InvalidPattern(
                "an added block is not in the pattern".into(),
            ));
        }
        {
            let mut seen = vec![false; self.full_slots];
            for &slot in slots {
                match seen.get_mut(slot as usize) {
                    Some(flag) if !*flag => *flag = true,
                    _ => return Err(CudaError::InvalidPattern("a block is added twice".into())),
                }
            }
        }
        let pairs = self.pairs && !curvature.is_empty();
        if pairs {
            check("aggregate curvatures", self.pair_groups, curvature.len())?;
            // Lane GPU9: no vectors given, those made on the device
            // ([`Self::launch_vectors`]) for these responses.
            if vectors.is_empty() {
                if !self.kept.vectors_ready || self.kept.vectors != self.pair_vectors {
                    return Err(CudaError::InvalidPattern(
                        "no aggregate vectors on the device for these responses".into(),
                    ));
                }
            } else {
                check("aggregate vectors", 3 * self.pair_vectors, vectors.len())?;
            }
        }
        // The reduced matrix's buffer: the host's copy is made from
        // `self.reduced`; a resident matrix gets a buffer of the pool that
        // no [`DeviceBlocks`] holds, or a new one.
        let mut resident = match &target {
            Target::Host(_) => None,
            Target::Device { .. } => Some(self.free_buffer()?),
        };
        if self.full_slots == 0 || self.reduced_slots == 0 {
            return match target {
                Target::Host(out) => {
                    out.fill(0.0);
                    Ok(None)
                }
                Target::Device { .. } => Ok(resident.map(|buffer| self.keep(buffer))),
            };
        }
        let stream = Arc::clone(&self.stream);
        let upload = |values: &[f64], buffer: &mut CudaSlice<f64>| -> Result<(), CudaError> {
            if values.is_empty() {
                return Ok(());
            }
            if buffer.len() < values.len() {
                *buffer = stream.alloc_zeros::<f64>(values.len()).map_err(driver)?;
            }
            stream.memcpy_htod(values, buffer).map_err(driver)
        };
        super::sent::<f64>(curvature.len() + vectors.len() + values.len());
        super::sent::<u32>(slots.len());
        if pairs {
            upload(curvature, &mut self.curvature)?;
            upload(vectors, &mut self.vectors)?;
        }
        upload(values, &mut self.extra)?;
        if !slots.is_empty() {
            if self.extra_slots.len() < slots.len() {
                self.extra_slots = stream.alloc_zeros::<u32>(slots.len()).map_err(driver)?;
            }
            stream
                .memcpy_htod(slots, &mut self.extra_slots)
                .map_err(driver)?;
        }
        let with_pairs = i32::from(pairs);
        let no_extra = 0_i32;
        let count = to_i32("blocks", self.full_slots)?;
        let mark = super::clock::start(&stream);
        let mut launch = stream.launch_builder(&self.kernels.assemble_blocks);
        launch
            .arg(&count)
            .arg(&self.full_start)
            .arg(&self.full_parts)
            .arg(&self.blocks)
            .arg(&with_pairs)
            .arg(&self.pair_start)
            .arg(&self.pair_left)
            .arg(&self.pair_right)
            .arg(&self.pair_group)
            .arg(&self.curvature)
            .arg(&self.vectors)
            .arg(&no_extra)
            .arg(&self.extra)
            .arg(&mut self.full);
        // SAFETY: one thread per entry of the `full_slots` blocks; block s
        // reads its parts `full_start[s]..full_start[s + 1]` of `full_parts`
        // (each below 64 × bricks, checked in `new`) in `blocks` (576 per
        // brick); with pairs, its pairs in `pair_*` (checked in `new`) and
        // the vectors and curvatures they name (every vector index below
        // `pair_vectors` and group below `pair_groups`, found in `new`; the
        // lengths given checked above); and writes its 9 entries of `full`
        // (9 per block). `extra` is not read (its flag is 0).
        unsafe { launch.launch(spread(9 * self.full_slots)?) }.map_err(driver)?;
        super::clock::stop(&stream, "assemble_blocks", mark);
        if !slots.is_empty() {
            let count = to_i32("added blocks", slots.len())?;
            let mark = super::clock::start(&stream);
            let mut launch = stream.launch_builder(&self.kernels.add_blocks);
            launch
                .arg(&count)
                .arg(&self.extra_slots)
                .arg(&self.extra)
                .arg(&mut self.full);
            // SAFETY: one thread per entry of the `slots.len()` added
            // blocks: it reads its slot (below `full_slots`, checked above)
            // and its value (9 per block, length checked above), and adds
            // to that block of `full` (9 per slot); each slot is named once
            // (checked above), so no two threads write one entry.
            unsafe { launch.launch(spread(9 * slots.len())?) }.map_err(driver)?;
            super::clock::stop(&stream, "add_blocks", mark);
        }
        let slots = to_i32("reduced blocks", self.reduced_slots)?;
        let reduced = match resident.as_mut() {
            Some(buffer) => &mut buffer.values,
            None => &mut self.reduced,
        };
        let mark = super::clock::start(&stream);
        let mut launch = stream.launch_builder(&self.kernels.reduce_blocks);
        launch
            .arg(&slots)
            .arg(&self.reduce_start)
            .arg(&self.reduce_sources)
            .arg(&self.reduce_weights)
            .arg(&self.full)
            .arg(reduced);
        // SAFETY: one thread per entry of the reduced blocks; block s reads
        // its parts of `reduce_sources` and `reduce_weights` (each source
        // below `full_slots`, checked in `new`) and their entries of `full`,
        // and writes its 9 entries of `reduced` (`self.reduced`, or a
        // pool buffer, each at least `9 × reduced_slots` long: `set_plan`
        // and `free_buffer`).
        unsafe { launch.launch(spread(9 * self.reduced_slots)?) }.map_err(driver)?;
        super::clock::stop(&stream, "reduce_blocks", mark);
        let made = match (target, resident) {
            (Target::Host(out), _) => {
                self.add_contact_blocks(None)?;
                stream
                    .memcpy_dtoh(&self.reduced.slice(0..9 * self.reduced_slots), out)
                    .map_err(driver)?;
                super::fetched::<f64>(9 * self.reduced_slots);
                None
            }
            (
                Target::Device {
                    touched, finish, ..
                },
                Some(mut buffer),
            ) => {
                super::resident::touch_up(
                    self.kernels,
                    &stream,
                    touched,
                    finish,
                    &mut buffer.values,
                )?;
                self.add_contact_blocks(Some(&mut buffer.values))?;
                Some(self.keep(buffer))
            }
            (Target::Device { .. }, None) => None,
        };
        // Every write to the reduced blocks is finished when this returns:
        // a resident matrix is then read on other streams (the
        // factorisation's), and the host reads its copy.
        stream.synchronize().map_err(driver)?;
        record(2, started);
        Ok(made)
    }

    /// Adds the contact terms' blocks in the pattern that
    /// [`Self::contact_blocks`] left for this assembly to the reduced
    /// matrix (`reduced`, or this one's own), after the host's parts.
    fn add_contact_blocks(
        &mut self,
        reduced: Option<&mut CudaSlice<f64>>,
    ) -> Result<(), CudaError> {
        let count = self.contact.pending;
        self.contact.pending = 0;
        if count == 0 {
            return Ok(());
        }
        if self.contact.pattern_blocks() != self.reduced_slots {
            return Err(CudaError::InvalidPattern(
                "the contact terms' blocks are of another pattern".into(),
            ));
        }
        let reduced = match reduced {
            Some(values) => values,
            None => &mut self.reduced,
        };
        let count_i32 = to_i32("contact blocks", count)?;
        let mark = super::clock::start(&self.stream);
        let mut launch = self.stream.launch_builder(&self.kernels.add_slotted_blocks);
        launch
            .arg(&count_i32)
            .arg(&self.contact.inside_slots.device)
            .arg(&self.contact.inside_values)
            .arg(reduced);
        // SAFETY: one thread per entry of the `count` blocks the contact
        // terms left: each reads its slot (all ones, skipped, or below the
        // pattern's blocks, which are `reduced_slots`: both checked in
        // `contact_blocks` and above) and its 9 values (`inside_slots` and
        // `inside_values` hold at least `count` and `9 × count`), and adds
        // to that block of `reduced` (`9 × reduced_slots` long). Each slot
        // is named once: the host lists each row's columns once, and the
        // rows are distinct nodes.
        unsafe { launch.launch(spread(9 * count)?) }.map_err(driver)?;
        super::clock::stop(&self.stream, "add_slotted_blocks", mark);
        Ok(())
    }

    /// Gives the system's contact terms (lane GPU4; checked first). The
    /// tables that did not change since the last are not copied.
    pub fn set_contacts(&mut self, set: &super::ContactSet<'_>) -> Result<(), CudaError> {
        self.contact.set(&self.stream, self.node_count, set)
    }

    /// Whether the last [`Self::set_contacts`] gave any term.
    pub fn has_contacts(&self) -> bool {
        !self.contact.is_empty()
    }

    /// Gives the reduced matrix's pattern the contact terms' blocks are
    /// placed in: `rows + 1` row starts, each row's columns increasing.
    pub fn set_contact_pattern(&mut self, start: &[u32], columns: &[u32]) -> Result<(), CudaError> {
        self.contact.set_pattern(&self.stream, start, columns)
    }

    /// The contact terms' energies and which items press, at the positions
    /// last given to [`Self::points`]; `exact` keeps the obstacles'
    /// curvature in their blocks (the positive stiffness leaves it out).
    pub fn contact_activity(
        &mut self,
        exact: bool,
    ) -> Result<super::ContactActivity<'_>, CudaError> {
        self.contact
            .activity(self.kernels, &self.stream, &self.x, exact)
    }

    /// The contact terms' force on each of `plan`'s force rows (3 each),
    /// after [`Self::contact_activity`] at the same positions.
    pub fn contact_forces(&mut self, plan: &super::ContactPlan) -> Result<&[f64], CudaError> {
        self.contact.forces(self.kernels, &self.stream, plan)
    }

    /// The contact terms' blocks over the unknowns for the plan last given
    /// to [`Self::contact_forces`]: those in the pattern of
    /// [`Self::set_contact_pattern`] are added by the next assembly, after
    /// the host's parts; those outside it are returned.
    pub fn contact_blocks(&mut self) -> Result<super::OutsideBlocks<'_>, CudaError> {
        self.contact.blocks(self.kernels, &self.stream)
    }

    /// Sets how much nearer than pressing an obstacle point or a plane may
    /// be to count as a candidate ([`Self::contact_near`], lane GPU5;
    /// metres, zero until set).
    pub fn set_contact_margin(&mut self, margin: f64) -> Result<(), CudaError> {
        self.contact.set_margin(margin)
    }

    /// Which obstacle items and planes the last
    /// [`Self::contact_activity`] found would press were their gaps the
    /// margin smaller (lane GPU5): the candidates a covering pattern is
    /// made for.
    pub fn contact_near(&mut self) -> Result<super::ContactNear<'_>, CudaError> {
        self.contact.near(&self.stream)
    }

    /// [`Self::contact_blocks`] with the blocks outside the pattern kept on
    /// the device (lane GPU5), merged with the host's as `merge` says
    /// ([`super::OutsideMerge`]).
    pub fn contact_blocks_kept(
        &mut self,
        merge: super::OutsideMerge<'_>,
    ) -> Result<super::DeviceOutside, CudaError> {
        self.contact.blocks_kept(self.kernels, &self.stream, merge)
    }

    /// The contact terms' blocks in the pattern that wait for the next
    /// assembly ([`Self::contact_blocks`]): their slots in the pattern and
    /// their values (9 each, column major), copied back for checks against
    /// the CPU.
    pub fn contact_pending_blocks(&self) -> Result<(Vec<u32>, Vec<f64>), CudaError> {
        self.contact.pending_blocks(&self.stream)
    }

    /// A buffer for a resident reduced matrix: one of the pool's that no
    /// [`DeviceBlocks`] holds, else a new one; at least `9 ×
    /// reduced_slots` long.
    fn free_buffer(&mut self) -> Result<super::resident::BlockBuffer, CudaError> {
        let length = (9 * self.reduced_slots).max(1);
        if let Some(place) = self
            .pool
            .iter()
            .position(|kept| Arc::strong_count(kept) == 1 && kept.values.len() >= length)
        {
            let kept = self.pool.swap_remove(place);
            if let Ok(buffer) = Arc::try_unwrap(kept) {
                return Ok(buffer);
            }
        }
        // Forget buffers no matrix holds any longer before making another.
        self.pool.retain(|kept| Arc::strong_count(kept) > 1);
        Ok(super::resident::BlockBuffer {
            values: self.stream.alloc_zeros::<f64>(length).map_err(driver)?,
            blocks: 0,
            stream: Arc::clone(&self.stream),
        })
    }

    /// `buffer`, now holding the reduced matrix, kept in the pool and
    /// handed out as a [`DeviceBlocks`].
    fn keep(&mut self, mut buffer: super::resident::BlockBuffer) -> DeviceBlocks {
        buffer.blocks = self.reduced_slots;
        let shared = Arc::new(buffer);
        self.pool.push(Arc::clone(&shared));
        DeviceBlocks::new(shared)
    }

    /// Makes each brick's stiffness of the last [`Self::respond`] with the
    /// stiffness positive in place: left as it is when it is positive
    /// definite but for rounding (a ten-billionth of its mean diagonal
    /// added), else its negative eigenvalues set to zero
    /// (`biomech::tissue::solid::positive_part`).
    pub fn positive(&mut self) -> Result<(), CudaError> {
        if self.bricks == 0 {
            return Ok(());
        }
        launch_positive(
            self.kernels,
            &self.stream,
            self.bricks,
            false,
            &mut self.blocks,
        )
    }

    /// Gives the bricks the Prony series laws of one step: per brick its
    /// flags and four values (`kernels/prony.cu`), its unit fibre
    /// direction (3), its Gauss points' volumes with its fill weight (8)
    /// and their history `H` (9 per point, row major). Every brick's flags
    /// zero: no laws (the default).
    pub fn set_prony(
        &mut self,
        flags: &[i32],
        values: &[f64],
        unit_fibres: &[f64],
        point_volumes: &[f64],
        history: &[f64],
    ) -> Result<(), CudaError> {
        let bricks = self.bricks;
        check("Prony flags", bricks, flags.len())?;
        check("Prony values", 4 * bricks, values.len())?;
        check("unit fibres", 3 * bricks, unit_fibres.len())?;
        check("point volumes", 8 * bricks, point_volumes.len())?;
        check("histories", 72 * bricks, history.len())?;
        self.prony = flags.iter().any(|&flag| flag != 0);
        if !self.prony || bricks == 0 {
            return Ok(());
        }
        let stream = &self.stream;
        self.prony_flags = stream.clone_htod(flags).map_err(driver)?;
        self.prony_values = stream.clone_htod(values).map_err(driver)?;
        self.unit_fibres = stream.clone_htod(unit_fibres).map_err(driver)?;
        self.point_volumes = stream.clone_htod(point_volumes).map_err(driver)?;
        self.history = stream.clone_htod(history).map_err(driver)?;
        self.prony_fibre = stream.alloc_zeros::<f64>(24 * bricks).map_err(driver)?;
        Ok(())
    }

    /// Gives the bricks the Kelvin–Voigt viscosity of one step (lane
    /// GPU7): per brick its viscosity η in Pa·s (0: not damped), per Gauss
    /// point its reference volume, the rate rule's `k` and `b / k` (9 each,
    /// row-major), the step's start positions (3 per node), and whether the
    /// exact stiffness has the geometric part. All zero viscosities clear
    /// it. Kept until set again.
    pub fn set_voigt(
        &mut self,
        viscosity: &[f64],
        volumes: &[f64],
        rates: &[f64],
        shifts: &[f64],
        start: &[f64],
        geometric: bool,
    ) -> Result<(), CudaError> {
        let bricks = self.bricks;
        check("viscosities", bricks, viscosity.len())?;
        check("viscous point volumes", 8 * bricks, volumes.len())?;
        check("viscous rates", 8 * bricks, rates.len())?;
        check("viscous shifts", 72 * bricks, shifts.len())?;
        check("start positions", 3 * self.node_count, start.len())?;
        self.voigt.set = viscosity.iter().any(|&eta| eta != 0.0);
        self.voigt.geometric = geometric;
        if !self.voigt.set || bricks == 0 {
            return Ok(());
        }
        let stream = &self.stream;
        self.voigt.viscosity = stream.clone_htod(viscosity).map_err(driver)?;
        self.voigt.volume = stream.clone_htod(volumes).map_err(driver)?;
        self.voigt.rate = stream.clone_htod(rates).map_err(driver)?;
        self.voigt.shift = stream.clone_htod(shifts).map_err(driver)?;
        self.voigt.start = stream.clone_htod(start).map_err(driver)?;
        super::sent::<f64>(bricks * 89 + start.len());
        Ok(())
    }

    /// Whether a viscosity was given ([`Self::set_voigt`]).
    pub fn has_voigt(&self) -> bool {
        self.voigt.set
    }

    /// Launches the viscosity's response at the positions of the last
    /// [`Self::respond`] (lane GPU7), after whatever the stream holds: each
    /// brick's viscous energy and forces and, with `with_stiffness`, its
    /// stiffness added to the brick's blocks (with the geometric part when
    /// `exact` and the viscosity asked for it). Its results are
    /// [`Self::fetch_voigt`]'s.
    pub fn launch_voigt(&mut self, with_stiffness: bool, exact: bool) -> Result<(), CudaError> {
        self.voigt.started = Some(Instant::now());
        if !self.voigt.set || self.bricks == 0 {
            return Ok(());
        }
        let stream = &self.stream;
        stream.memset_zeros(&mut self.voigt.bad).map_err(driver)?;
        let bricks = to_i32("bricks", self.bricks)?;
        let with = i32::from(with_stiffness);
        let geometric = i32::from(exact && self.voigt.geometric);
        let mark = super::clock::start(stream);
        let mut launch = stream.launch_builder(&self.kernels.voigt_response);
        launch
            .arg(&bricks)
            .arg(&with)
            .arg(&geometric)
            .arg(&self.nodes)
            .arg(&self.gradients)
            .arg(&self.x)
            .arg(&self.voigt.start)
            .arg(&self.voigt.viscosity)
            .arg(&self.voigt.volume)
            .arg(&self.voigt.rate)
            .arg(&self.voigt.shift)
            .arg(&mut self.voigt.energy)
            .arg(&mut self.voigt.gradient)
            .arg(&mut self.blocks)
            .arg(&mut self.voigt.bad);
        let config = LaunchConfig {
            grid_dim: (to_u32("bricks", self.bricks)?, 1, 1),
            block_dim: (64, 1, 1),
            shared_mem_bytes: 0,
        };
        // SAFETY: one block of 64 threads per brick below `bricks`; brick b
        // reads entries b, 8b.., 72b.. and 192b.. of buffers allocated per
        // brick with those strides (`new`, and `set_voigt`, which checked
        // their lengths), `x` and `start` at its corners' nodes (nodes
        // checked below `node_count` in `new`; both 3 per node), and writes
        // entry b of `energy` and `bad`, 24b.. of `gradient` and adds to
        // 576b.. of `blocks` (all allocated per brick in `new`), each entry
        // by one thread (`bad` by any of the brick's threads, the same
        // value).
        unsafe { launch.launch(config) }.map_err(driver)?;
        super::clock::stop(stream, "voigt_response", mark);
        Ok(())
    }

    /// The viscosity's response launched by [`Self::launch_voigt`], copied
    /// back (zero when no viscosity was given).
    pub fn fetch_voigt(&mut self) -> Result<Viscous<'_>, CudaError> {
        let started = self.voigt.started.take().unwrap_or_else(Instant::now);
        if !self.voigt.set || self.bricks == 0 {
            self.voigt.host_energy.fill(0.0);
            self.voigt.host_gradient.fill(0.0);
            return Ok(Viscous {
                energy: &self.voigt.host_energy,
                gradient: &self.voigt.host_gradient,
                first_inverted: None,
            });
        }
        let stream = &self.stream;
        stream
            .memcpy_dtoh(&self.voigt.energy, &mut self.voigt.host_energy)
            .map_err(driver)?;
        stream
            .memcpy_dtoh(&self.voigt.gradient, &mut self.voigt.host_gradient)
            .map_err(driver)?;
        stream
            .memcpy_dtoh(&self.voigt.bad, &mut self.voigt.host_bad)
            .map_err(driver)?;
        super::fetched::<f64>(26 * self.bricks);
        stream.synchronize().map_err(driver)?;
        record(1, started);
        Ok(Viscous {
            energy: &self.voigt.host_energy,
            gradient: &self.voigt.host_gradient,
            first_inverted: self.voigt.host_bad.iter().position(|&bad| bad != 0.0),
        })
    }

    /// Whether Prony laws were given ([`Self::set_prony`]).
    pub fn has_prony(&self) -> bool {
        self.prony
    }

    /// The Prony laws' response at the positions of the last
    /// [`Self::respond`] (which must come first), with `fibre_law` the
    /// scaled fibre law's energy, stress and stiffness at each point
    /// (`3 × 8 × bricks`): each brick's energy and forces (`24` per brick),
    /// its stiffness added to the brick's blocks when `with_stiffness`
    /// (which must be as in the [`Self::respond`] before it).
    pub fn prony(
        &mut self,
        fibre_law: &[f64],
        with_stiffness: bool,
    ) -> Result<Responses<'_>, CudaError> {
        self.prony_as(fibre_law, with_stiffness, false)
    }

    /// [`Self::prony`] with each brick's Prony stiffness made positive
    /// (its negative eigenvalues set to zero, as
    /// [`Self::positive`] with `symmetrise`) before it is added to the
    /// brick's blocks: the Prony term's own positive stiffness.
    pub fn prony_positive(&mut self, fibre_law: &[f64]) -> Result<Responses<'_>, CudaError> {
        self.prony_as(fibre_law, true, true)
    }

    fn prony_as(
        &mut self,
        fibre_law: &[f64],
        with_stiffness: bool,
        positive: bool,
    ) -> Result<Responses<'_>, CudaError> {
        self.launch_prony(fibre_law, with_stiffness, positive)?;
        self.fetch_prony()
    }

    /// The first half of [`Self::prony`] (with `positive`, of
    /// [`Self::prony_positive`]), lane GPU7: the fibre values copied up and
    /// the Prony laws' kernels launched after whatever the stream holds
    /// (the bricks' responses, and their positive part), not waited for,
    /// so that the host can work beside them. Its results are
    /// [`Self::fetch_prony`]'s.
    pub fn launch_prony(
        &mut self,
        fibre_law: &[f64],
        with_stiffness: bool,
        positive: bool,
    ) -> Result<(), CudaError> {
        self.prony_started = Some(Instant::now());
        check("Prony fibre values", 24 * self.bricks, fibre_law.len())?;
        if !self.prony || self.bricks == 0 {
            return Ok(());
        }
        let stream = &self.stream;
        stream
            .memcpy_htod(fibre_law, &mut self.prony_fibre)
            .map_err(driver)?;
        super::sent::<f64>(fibre_law.len());
        self.launch_prony_kernels(with_stiffness, positive)
    }

    /// The Prony laws' kernels of [`Self::launch_prony`], on the scaled
    /// fibre laws `prony_fibre` holds.
    fn launch_prony_kernels(
        &mut self,
        with_stiffness: bool,
        positive: bool,
    ) -> Result<(), CudaError> {
        let stream = &self.stream;
        let bricks = to_i32("bricks", self.bricks)?;
        let with = i32::from(with_stiffness);
        if positive {
            if self.scratch.len() < 576 * self.bricks {
                self.scratch = stream
                    .alloc_zeros::<f64>(576 * self.bricks)
                    .map_err(driver)?;
            } else {
                stream.memset_zeros(&mut self.scratch).map_err(driver)?;
            }
        }
        let target = if positive {
            &mut self.scratch
        } else {
            &mut self.blocks
        };
        let (kernel, name) = match brick_form() {
            BrickForm::Reference => (&self.kernels.prony_response, "prony_response"),
            BrickForm::Shared => (&self.kernels.prony_response_shared, "prony_response_shared"),
            BrickForm::Single => (&self.kernels.prony_response_single, "prony_response_single"),
        };
        let mark = super::clock::start(stream);
        let mut launch = stream.launch_builder(kernel);
        launch
            .arg(&bricks)
            .arg(&with)
            .arg(&self.nodes)
            .arg(&self.gradients)
            .arg(&self.fibres)
            .arg(&self.x)
            .arg(&self.prony_flags)
            .arg(&self.prony_values)
            .arg(&self.unit_fibres)
            .arg(&self.point_volumes)
            .arg(&self.history)
            .arg(&self.prony_fibre)
            .arg(&mut self.prony_energy)
            .arg(&mut self.prony_gradient)
            .arg(target);
        let config = LaunchConfig {
            grid_dim: (to_u32("bricks", self.bricks)?, 1, 1),
            block_dim: (64, 1, 1),
            shared_mem_bytes: 0,
        };
        // SAFETY: each form of `prony_response` (`prony.cu`: the
        // reference, shared and single forms take the same arguments and
        // index them alike) runs one block of 64 threads per brick below
        // `bricks`; brick b reads entries b, 3b.., 4b.., 8b.., 24b.., 72b.. and 192b.. of
        // buffers allocated per brick with those strides (`new` and
        // `set_prony`, lengths checked there; `prony_fibre` checked above),
        // `x` at its corners (checked in `new`), and writes entry b of
        // `prony_energy`, 24b.. of `prony_gradient` and adds to 576b.. of
        // `blocks` (or of `scratch`, at least 576 per brick, allocated
        // above), each entry by one thread.
        unsafe { launch.launch(config) }.map_err(driver)?;
        super::clock::stop(stream, name, mark);
        if positive {
            launch_positive(self.kernels, stream, self.bricks, true, &mut self.scratch)?;
            let count = 576 * self.bricks;
            let count_i32 = to_i32("block entries", count)?;
            let mark = super::clock::start(stream);
            let mut launch = stream.launch_builder(&self.kernels.add_values);
            launch
                .arg(&count_i32)
                .arg(&self.scratch)
                .arg(&mut self.blocks);
            // SAFETY: one thread per entry below 576 × bricks, the length of
            // `blocks` (allocated in `new`) and at most that of `scratch`
            // (checked above); each entry read from `scratch` and added to
            // `blocks` by one thread.
            unsafe { launch.launch(spread(count)?) }.map_err(driver)?;
            super::clock::stop(stream, "add_values", mark);
        }
        Ok(())
    }

    /// The second half of [`Self::prony`]: the Prony laws' energies and
    /// forces launched by [`Self::launch_prony`] copied back (zero when the
    /// bricks have no Prony laws).
    pub fn fetch_prony(&mut self) -> Result<Responses<'_>, CudaError> {
        let started = self.prony_started.take().unwrap_or_else(Instant::now);
        if !self.prony || self.bricks == 0 {
            self.host_prony_energy.fill(0.0);
            self.host_prony_gradient.fill(0.0);
            return Ok(Responses {
                energy: &self.host_prony_energy,
                gradient: &self.host_prony_gradient,
                dilatation: &[],
            });
        }
        let stream = &self.stream;
        stream
            .memcpy_dtoh(&self.prony_energy, &mut self.host_prony_energy)
            .map_err(driver)?;
        stream
            .memcpy_dtoh(&self.prony_gradient, &mut self.host_prony_gradient)
            .map_err(driver)?;
        super::fetched::<f64>(25 * self.bricks);
        stream.synchronize().map_err(driver)?;
        record(1, started);
        Ok(Responses {
            energy: &self.host_prony_energy,
            gradient: &self.host_prony_gradient,
            dilatation: &[],
        })
    }

    /// Lane GPU9: the energies alone of the Prony laws launched by
    /// [`Self::launch_prony`] (zero when the bricks have none); their
    /// forces stay on the device for [`Self::term_node_sums`].
    pub fn fetch_prony_energy(&mut self) -> Result<&[f64], CudaError> {
        let started = self.prony_started.take().unwrap_or_else(Instant::now);
        if !self.prony || self.bricks == 0 {
            self.host_prony_energy.fill(0.0);
            return Ok(&self.host_prony_energy);
        }
        let stream = &self.stream;
        stream
            .memcpy_dtoh(&self.prony_energy, &mut self.host_prony_energy)
            .map_err(driver)?;
        super::fetched::<f64>(self.bricks);
        stream.synchronize().map_err(driver)?;
        record(1, started);
        Ok(&self.host_prony_energy)
    }

    /// Lane GPU9: [`Self::fetch_voigt`] without the forces, which stay on
    /// the device for [`Self::term_node_sums`] (`gradient` is empty).
    pub fn fetch_voigt_energy(&mut self) -> Result<Viscous<'_>, CudaError> {
        let started = self.voigt.started.take().unwrap_or_else(Instant::now);
        if !self.voigt.set || self.bricks == 0 {
            self.voigt.host_energy.fill(0.0);
            return Ok(Viscous {
                energy: &self.voigt.host_energy,
                gradient: &[],
                first_inverted: None,
            });
        }
        let stream = &self.stream;
        stream
            .memcpy_dtoh(&self.voigt.energy, &mut self.voigt.host_energy)
            .map_err(driver)?;
        stream
            .memcpy_dtoh(&self.voigt.bad, &mut self.voigt.host_bad)
            .map_err(driver)?;
        super::fetched::<f64>(2 * self.bricks);
        stream.synchronize().map_err(driver)?;
        record(1, started);
        Ok(Viscous {
            energy: &self.voigt.host_energy,
            gradient: &[],
            first_inverted: self.voigt.host_bad.iter().position(|&bad| bad != 0.0),
        })
    }

    /// Lane GPU9: which corners of `term`'s bricks add to each node, in the
    /// order the host adds them: `items` are `(node, 8 b + a)`, in that
    /// order. Kept until set again; an empty list clears it.
    pub fn set_term_sums(
        &mut self,
        term: SummedTerm,
        items: &[(usize, u32)],
    ) -> Result<(), CudaError> {
        if items
            .iter()
            .any(|&(_, corner)| corner as usize >= 8 * self.bricks)
        {
            return Err(CudaError::InvalidPattern(
                "a summed corner is not a brick's".into(),
            ));
        }
        let (start, corners) = super::compressed_rows(self.node_count, items).ok_or_else(|| {
            CudaError::InvalidPattern("a summed corner's node is out of range".into())
        })?;
        let kept = if items.is_empty() {
            None
        } else {
            let stream = &self.stream;
            let start = stream.clone_htod(&start).map_err(driver)?;
            let corners = stream.clone_htod(&corners).map_err(driver)?;
            super::sent::<u32>(self.node_count + 1 + items.len());
            Some((start, corners))
        };
        match term {
            SummedTerm::Viscosity => self.kept.viscosity = kept,
            SummedTerm::Prony => self.kept.prony = kept,
        }
        Ok(())
    }

    /// Lane GPU9: `running` (3 per node, the host's forces so far) with the
    /// forces of `terms` (one or two, in the order given; each launched
    /// since the last positions and given its corners by
    /// [`Self::set_term_sums`]) added node by node in the host's order, as
    /// the host would add them: its sums bit for bit. Only the nodes' sums
    /// cross, not each brick's 24 forces.
    pub fn term_node_sums(
        &mut self,
        running: &[f64],
        terms: &[SummedTerm],
    ) -> Result<&[f64], CudaError> {
        check("running forces", 3 * self.node_count, running.len())?;
        if terms.is_empty() || terms.len() > 2 {
            return Err(CudaError::InvalidPattern("one or two summed terms".into()));
        }
        for &term in terms {
            let ready = match term {
                SummedTerm::Viscosity => self.voigt.set && self.kept.viscosity.is_some(),
                SummedTerm::Prony => self.prony && self.kept.prony.is_some(),
            };
            if !ready {
                return Err(CudaError::InvalidPattern(format!(
                    "{term:?} has no forces or corners on the device"
                )));
            }
        }
        if self.node_count == 0 {
            return Ok(&self.kept.host_summed);
        }
        let stream = &self.stream;
        stream
            .memcpy_htod(running, &mut self.kept.running)
            .map_err(driver)?;
        super::sent::<f64>(running.len());
        let parts =
            |term: SummedTerm| -> Option<(&CudaSlice<u32>, &CudaSlice<u32>, &CudaSlice<f64>)> {
                match term {
                    SummedTerm::Viscosity => self
                        .kept
                        .viscosity
                        .as_ref()
                        .map(|(start, corners)| (start, corners, &self.voigt.gradient)),
                    SummedTerm::Prony => self
                        .kept
                        .prony
                        .as_ref()
                        .map(|(start, corners)| (start, corners, &self.prony_gradient)),
                }
            };
        let first = terms
            .first()
            .and_then(|&term| parts(term))
            .ok_or_else(|| CudaError::InvalidPattern("no first summed term".into()))?;
        let second = match terms.get(1) {
            Some(&term) => Some(
                parts(term)
                    .ok_or_else(|| CudaError::InvalidPattern("no second summed term".into()))?,
            ),
            None => None,
        };
        let two = i32::from(second.is_some());
        let second = second.unwrap_or(first);
        let nodes = to_i32("nodes", self.node_count)?;
        let mark = super::clock::start(stream);
        let mut launch = stream.launch_builder(&self.kernels.term_node_sums);
        launch
            .arg(&nodes)
            .arg(&self.kept.running)
            .arg(first.0)
            .arg(first.1)
            .arg(first.2)
            .arg(&two)
            .arg(second.0)
            .arg(second.1)
            .arg(second.2)
            .arg(&mut self.kept.summed);
        // SAFETY: one thread per node and axis below `3 × node_count`; node
        // n reads `running` (copied above, its length checked) and its
        // starts `n` and `n + 1` of each term's (`node_count + 1` of them,
        // not decreasing, the last the corners' count: `compressed_rows` in
        // `set_term_sums`), the corners between them (each below `8 ×
        // bricks`, checked there) and so entries `24 b + 3 a + i` of the
        // term's forces (24 per brick, allocated in `new`), and writes its
        // own entry of `summed` (`3 × node_count`).
        unsafe { launch.launch(spread(3 * self.node_count)?) }.map_err(driver)?;
        super::clock::stop(stream, "term_node_sums", mark);
        stream
            .memcpy_dtoh(&self.kept.summed, &mut self.kept.host_summed)
            .map_err(driver)?;
        super::fetched::<f64>(3 * self.node_count);
        stream.synchronize().map_err(driver)?;
        Ok(&self.kept.host_summed)
    }

    /// Lane GPU9: the aggregates' node vectors made on the device from each
    /// brick's volume derivative: vector `v` (3 numbers) is the sum, from
    /// zero and in the order given, of its parts' `dilatation[8 b + a] ·
    /// factor`; `items` are `(v, (8 b + a, factor))` in the host's order,
    /// for `vectors` vectors. An assembly given no vectors then uses
    /// these. Kept until set again.
    pub fn set_vector_sums(
        &mut self,
        vectors: usize,
        items: &[(usize, (u32, f64))],
    ) -> Result<(), CudaError> {
        if items
            .iter()
            .any(|&(_, (corner, _))| corner as usize >= 8 * self.bricks)
        {
            return Err(CudaError::InvalidPattern(
                "a vector's corner is not a brick's".into(),
            ));
        }
        let (start, parts) = super::compressed_rows(vectors, items)
            .ok_or_else(|| CudaError::InvalidPattern("a part's vector is out of range".into()))?;
        let corners: Vec<u32> = parts.iter().map(|&(corner, _)| corner).collect();
        let factors: Vec<f64> = parts.iter().map(|&(_, factor)| factor).collect();
        let stream = &self.stream;
        self.kept.vector_start = stream.clone_htod(&start).map_err(driver)?;
        self.kept.vector_incidence = if corners.is_empty() {
            stream.alloc_zeros::<u32>(1).map_err(driver)?
        } else {
            stream.clone_htod(&corners).map_err(driver)?
        };
        self.kept.vector_factors = if factors.is_empty() {
            stream.alloc_zeros::<f64>(1).map_err(driver)?
        } else {
            stream.clone_htod(&factors).map_err(driver)?
        };
        super::sent::<u32>(start.len() + corners.len());
        super::sent::<f64>(factors.len());
        self.kept.vectors = vectors;
        self.kept.vector_plan = true;
        self.kept.vectors_ready = false;
        Ok(())
    }

    /// Lane GPU9: forms the aggregates' vectors ([`Self::set_vector_sums`])
    /// from the volume derivatives of the responses last launched with the
    /// stiffness, for the next assembly given no vectors.
    pub fn launch_vectors(&mut self) -> Result<(), CudaError> {
        if !self.kept.vector_plan {
            return Err(CudaError::InvalidPattern("no plan of the vectors".into()));
        }
        self.kept.vectors_ready = false;
        let count = 3 * self.kept.vectors;
        if count == 0 {
            self.kept.vectors_ready = true;
            return Ok(());
        }
        let stream = &self.stream;
        if self.vectors.len() < count {
            self.vectors = stream.alloc_zeros::<f64>(count).map_err(driver)?;
        }
        let vectors = to_i32("vectors", self.kept.vectors)?;
        let mark = super::clock::start(stream);
        let mut launch = stream.launch_builder(&self.kernels.aggregate_vectors);
        launch
            .arg(&vectors)
            .arg(&self.kept.vector_start)
            .arg(&self.kept.vector_incidence)
            .arg(&self.kept.vector_factors)
            .arg(&self.dilatation)
            .arg(&mut self.vectors);
        // SAFETY: one thread per vector and axis below `3 × vectors`;
        // vector v reads its starts `v`, `v + 1` (`vectors + 1` of them, not
        // decreasing, the last the parts' count: `compressed_rows` in
        // `set_vector_sums`), its parts' corners (each below `8 × bricks`,
        // checked there) and factors, and so entries `24 b + 3 a + i` of
        // `dilatation` (24 per brick), and writes its own entry of
        // `vectors` (at least `3 × vectors` long, made so above).
        unsafe { launch.launch(spread(count)?) }.map_err(driver)?;
        super::clock::stop(stream, "aggregate_vectors", mark);
        self.kept.vectors_ready = true;
        Ok(())
    }

    /// Lane GPU9: the Prony term's fibre branches for
    /// [`Self::launch_prony_device_fibres`]: per brick whether it has them
    /// and the step's scale, per Gauss point the linear term (`8 ×
    /// bricks`). Needs the fibre laws ([`Self::set_fibre_laws`]). Kept
    /// until set again.
    pub fn set_prony_branches(
        &mut self,
        branched: &[i32],
        scale: &[f64],
        linear: &[f64],
    ) -> Result<(), CudaError> {
        check("branched bricks", self.bricks, branched.len())?;
        check("branch scales", self.bricks, scale.len())?;
        check("branch linear terms", 8 * self.bricks, linear.len())?;
        self.kept.branches = false;
        if self.bricks == 0 {
            return Ok(());
        }
        let stream = &self.stream;
        stream
            .memcpy_htod(branched, &mut self.kept.branched)
            .map_err(driver)?;
        stream
            .memcpy_htod(scale, &mut self.kept.branch_scale)
            .map_err(driver)?;
        stream
            .memcpy_htod(linear, &mut self.kept.branch_linear)
            .map_err(driver)?;
        super::sent::<i32>(branched.len());
        super::sent::<f64>(scale.len() + linear.len());
        self.kept.branches = true;
        Ok(())
    }

    /// Lane GPU9: [`Self::launch_prony`] with the Prony term's scaled fibre
    /// laws evaluated on the device at the last [`Self::points`]' stretches
    /// ([`Self::set_prony_branches`]) instead of copied up. The device's
    /// transcendental functions may differ from the host's by an ulp.
    pub fn launch_prony_device_fibres(
        &mut self,
        with_stiffness: bool,
        positive: bool,
    ) -> Result<(), CudaError> {
        self.prony_started = Some(Instant::now());
        if !self.laws_set || !self.kept.branches {
            return Err(CudaError::InvalidPattern(
                "no fibre laws or branches on the device".into(),
            ));
        }
        if !self.prony || self.bricks == 0 {
            return Ok(());
        }
        let stream = &self.stream;
        if self.prony_fibre.len() < 24 * self.bricks {
            self.prony_fibre = stream
                .alloc_zeros::<f64>(24 * self.bricks)
                .map_err(driver)?;
        }
        let points = to_i32("points", 8 * self.bricks)?;
        let mark = super::clock::start(stream);
        let mut launch = stream.launch_builder(&self.kernels.prony_fibre_laws);
        launch
            .arg(&points)
            .arg(&self.fibre_kinds)
            .arg(&self.fibre_parameters)
            .arg(&self.kept.branched)
            .arg(&self.kept.branch_scale)
            .arg(&self.kept.branch_linear)
            .arg(&self.stretch)
            .arg(&mut self.prony_fibre);
        // SAFETY: one thread per Gauss point below `8 × bricks`; point p of
        // brick b = p / 8 reads `kinds[b]`, `branched[b]`, `scale[b]`
        // (`bricks` long), `parameters[12 b ..]` (`12 × bricks`, checked
        // in `set_fibre_laws`), `linear[p]` and `stretch[p]` (`8 × bricks`)
        // and writes `prony_fibre[3 p ..]` (at least `24 × bricks`, made so
        // above).
        unsafe { launch.launch(spread(8 * self.bricks)?) }.map_err(driver)?;
        super::clock::stop(stream, "prony_fibre_laws", mark);
        self.launch_prony_kernels(with_stiffness, positive)
    }
}

/// Launches `positive_part` on the first `bricks` bricks' blocks of `blocks`
/// (576 entries each), on `stream`.
fn launch_positive(
    kernels: &Kernels,
    stream: &Arc<CudaStream>,
    bricks: usize,
    symmetrise: bool,
    blocks: &mut CudaSlice<f64>,
) -> Result<(), CudaError> {
    if blocks.len() < 576 * bricks {
        return Err(CudaError::WrongLength {
            what: "brick blocks",
            expected: 576 * bricks,
            found: blocks.len(),
        });
    }
    let count = to_i32("bricks", bricks)?;
    let flag = i32::from(symmetrise);
    // Lane GPU7: the shared form (one block of 32 threads per brick) but
    // with the reference form of the bricks' kernels.
    let reference = brick_form() == BrickForm::Reference;
    let (kernel, name, config) = if reference {
        let threads = 64_u32;
        let config = LaunchConfig {
            grid_dim: (to_u32("bricks", bricks)?.div_ceil(threads).max(1), 1, 1),
            block_dim: (threads, 1, 1),
            shared_mem_bytes: 0,
        };
        (&kernels.positive_part, "positive_part", config)
    } else {
        let config = LaunchConfig {
            grid_dim: (to_u32("bricks", bricks)?, 1, 1),
            block_dim: (32, 1, 1),
            shared_mem_bytes: 0,
        };
        (
            &kernels.positive_part_shared,
            "positive_part_shared",
            config,
        )
    };
    let mark = super::clock::start(stream);
    let mut launch = stream.launch_builder(kernel);
    launch.arg(&count).arg(&flag).arg(blocks);
    // SAFETY: `positive_part` runs one thread per brick below `bricks`,
    // `positive_part_shared` one block of 32 threads per brick below
    // `bricks`; either reads and writes only the 576 entries of the brick's
    // own blocks, `576 b ..576 (b + 1)`, within `blocks` (at least 576 ×
    // bricks long, checked above): no entry is shared between bricks, and
    // within a block each entry is written by one thread between barriers.
    unsafe { launch.launch(config) }.map_err(driver)?;
    super::clock::stop(stream, name, mark);
    Ok(())
}
