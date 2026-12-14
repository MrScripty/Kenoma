//! A [`System`]'s bricks evaluated and its stiffness assembled on the GPU
//! (feature `cuda`, [`super::super::backend::SolverBackend::Cuda`]; lane GPU2).
//!
//! The bricks are most of a tissue system's evaluation: the eight-node
//! element with its ground substance, fibres and volume law, and the
//! reduction of the assembled matrix to the unknowns of the tied nodes
//! (`Eᵀ K E`). Here both run on the GPU (`biomech_cuda::Bricks`), in double
//! precision as on the CPU, and the host keeps what is small or varied:
//!
//! - **the fibre laws.** Each Gauss point's fibre law is a function of its
//!   isochoric fibre stretch (and, over a time step, of the stretch the step
//!   began with); the device finds the stretches, the host evaluates the
//!   laws (the same Rust code the CPU path calls, on the same stretch to the
//!   last digit or two) and the device uses their energy, stress and
//!   stiffness. Since lane GPU3 the laws the device knows (the arm's
//!   belly and tendon fibres, [`super::super::material::FibreLaw::device_law`])
//!   are evaluated there, from the same arithmetic in the same order
//!   (`kernels/fibre.cu`; the device's `exp`, `sinh` and `log1p` may
//!   differ from the host's by an ulp), when every brick's law has a device
//!   form; `KENOMA_CUDA_FIBRES=off` keeps them on the host;
//! - **the volume laws.** Each brick's mean volume ratio comes from the
//!   device's volume ratios at its Gauss points; the host forms each
//!   brick's or aggregate's pressure and curvature exactly as
//!   [`super::super::solid::Solid::add_responses`] does and gives the device each brick's two
//!   coefficients;
//! - **the energies' sum** over the bricks, in the CPU's order, from each
//!   brick's energy the device returns (the forces are summed into each
//!   node's on the device, in the CPU's order, since lane GPU3);
//! - **the Prony laws' term** ([`Viscoelastic`]): its bricks are evaluated
//!   on the device beside the bodies' own (`kernels/prony.cu`), their
//!   stiffness added to the same blocks; the host gives it the scaled fibre
//!   law at each point and adds its forces in the term's place among the
//!   terms;
//! - **every other energy term** ([`EnergyTerm`]), evaluated as on the CPU,
//!   in groups of consecutive terms side by side (each group into forces
//!   and blocks of its own, summed in the order of the groups); the blocks
//!   inside the pattern are added on the device before the reduction, the
//!   others (contact between bodies) spread on the host as
//!   [`super::super::extension::Reduction::reduce`] spreads them.
//!
//! The device's copy of the bricks is made once for a set of unchanged
//! bodies ([`super::super::solid::Solid::identity`]) and shared by every
//! system of those bodies (a step's searches build a new system each); the
//! matrix's plan (which brick blocks make each block, and the reduction)
//! is made per system, when its stiffness is first wanted, on several
//! threads and with the CPU's reduction's parts in its order.
//!
//! The reduced matrix stays on the GPU (lane GPU3): the [`BlockMatrix`] the
//! search holds keeps the device's blocks and copies them back only when
//! the host reads them, and the factorisation gathers them on the device;
//! the search, the factorisation and every diagnostic see the same matrix
//! as before (`KENOMA_CUDA_RESIDENT=off` copies it back after each
//! assembly, as lane GPU2 did). What differs from the CPU is the order of a few
//! sums (each brick's own sums are formed in the CPU's order; the bricks'
//! blocks are summed before the aggregates' and the terms' blocks rather
//! than body by body; the terms' sums are grouped) and the last digits of
//! `pow`, `sqrt` and division on the device: rounding only, measured at a
//! few parts in 10¹⁶ of the largest entry (`tests/tissue_cuda_bricks.rs`).
//!
//! Both stiffnesses the search asks for are assembled here: the exact one,
//! and the positive one ([`super::super::solid::Curvature::Positive`]),
//! each brick's negative curvature removed on the device (`positive_part`:
//! left as it is when positive definite but for rounding, else its
//! eigenvalues clamped at zero by Jacobi rotations; the Prony term's own
//! apart, as the CPU's term does) and the terms' positive parts on the host.
//! The bricks' own stiffnesses are not kept on the host
//! ([`super::KeptStiffness`]): [`System::positive_stiffness`] finds them
//! missing and evaluates the system again, here, with the positive
//! curvature; an evaluation that only keeps them (for the other filters of
//! [`super::EigenFilter`]) is made on the CPU.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use nalgebra::Vector3;

use super::super::material::{FibreLaw, FibreResponse, MaterialError};
use super::super::prony::{BranchStrain, Scaled, Viscoelastic};
use super::super::solid::{KeptBricks, SolidError};
use super::super::sparse::{BlockMatrix, Pattern};
use super::{EnergyTerm, Evaluation, System};

/// Warnings printed before they are only counted.
const WARNINGS: u64 = 5;

/// Whether the bricks are evaluated on the GPU when the CUDA back end is
/// selected: `KENOMA_CUDA_ASSEMBLY=off` keeps them on the CPU (for
/// measurements of the factorisation alone).
pub(super) const ASSEMBLY_VARIABLE: &str = "KENOMA_CUDA_ASSEMBLY";

fn assembly_wanted() -> bool {
    static WANTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WANTED.get_or_init(|| {
        std::env::var(ASSEMBLY_VARIABLE).map_or(true, |value| {
            !matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "off" | "0" | "no"
            )
        })
    })
}

/// The fewest free coordinates a system has for its bricks to be evaluated
/// on the GPU (`KENOMA_CUDA_ASSEMBLY_MIN_UNKNOWNS`; never fewer than the
/// factorisation's own threshold).
pub(super) const ASSEMBLY_MIN_VARIABLE: &str = "KENOMA_CUDA_ASSEMBLY_MIN_UNKNOWNS";

/// Default of [`ASSEMBLY_MIN_VARIABLE`] (judgement). Below it a system's
/// assembly takes a few milliseconds on the CPU, about what the GPU's
/// stages cost in copies and waits alone; the arm's tissue has about
/// 14,500. It also keeps small, very stiff test systems, whose searches
/// must reach forces near the rounding of their own (`tissue_interface`'s
/// saturating interface: 10⁻¹⁰ N with a penalty of 10⁹ Pa/m), on the
/// matrices the CPU assembles; on the GPU's, equal to a few parts in 10¹⁶,
/// that search stalls at 6 × 10⁻⁹ N (lane GPU2's report, section 4).
pub(super) const DEFAULT_ASSEMBLY_MIN_UNKNOWNS: usize = 8_000;

/// Whether the reduced matrix is kept on the GPU between its assembly and
/// its factorisations (lane GPU3): `KENOMA_CUDA_RESIDENT=off` copies it
/// back to the host after each assembly, as lane GPU2 did (for
/// comparisons; the same matrix bit for bit).
pub(super) const RESIDENT_VARIABLE: &str = "KENOMA_CUDA_RESIDENT";

fn resident_wanted() -> bool {
    static WANTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WANTED.get_or_init(|| {
        std::env::var(RESIDENT_VARIABLE).map_or(true, |value| {
            !matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "off" | "0" | "no"
            )
        })
    })
}

/// Whether the contact terms' blocks outside the reduced pattern (the
/// contact between bodies) stay on the GPU where they are formed, for the
/// factorisations and products there (lane GPU5): `KENOMA_CUDA_OUTSIDE=host`
/// copies them back to the host's extra blocks, as lane GPU4 did (for
/// comparisons; the same matrix bit for bit).
pub(super) const OUTSIDE_VARIABLE: &str = "KENOMA_CUDA_OUTSIDE";

fn outside_kept_wanted() -> bool {
    static WANTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WANTED.get_or_init(|| {
        std::env::var(OUTSIDE_VARIABLE).map_or(true, |value| {
            !matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "host" | "off" | "0" | "no"
            )
        })
    })
}

/// How much nearer than pressing a contact item may be to count among a
/// system's candidates, whose blocks the covering patterns of its matrices
/// lay out before they are filled (lane GPU5): `KENOMA_CUDA_COVER` in
/// metres (`on` for [`DEFAULT_COVER_MARGIN`]). Off unless set: the covering
/// patterns of GPU1–GPU4, made from the blocks a matrix has. With it the
/// run takes another path to the same balances (the factor rounds
/// differently); measured on the curl's setup and 12 steps only (lane
/// GPU5's report), a whole curl against the CPU's spread is still to be
/// run. `None` when off.
pub(super) const COVER_VARIABLE: &str = "KENOMA_CUDA_COVER";

/// The margin `KENOMA_CUDA_COVER=on` takes, metres (lane GPU5's
/// measurement: half the analyses for 6 % more factor entries).
pub(super) const DEFAULT_COVER_MARGIN: f64 = 1.0e-3;

fn cover_margin() -> Option<f64> {
    static MARGIN: std::sync::OnceLock<Option<f64>> = std::sync::OnceLock::new();
    *MARGIN.get_or_init(|| match std::env::var(COVER_VARIABLE) {
        Err(_) => None,
        Ok(value) => {
            let value = value.trim().to_ascii_lowercase();
            if matches!(value.as_str(), "off" | "no" | "0") {
                None
            } else if matches!(value.as_str(), "on" | "yes") {
                Some(DEFAULT_COVER_MARGIN)
            } else {
                match value.parse::<f64>() {
                    Ok(margin) if margin.is_finite() && margin >= 0.0 => Some(margin),
                    _ => {
                        eprintln!(
                            "{COVER_VARIABLE}={value} is not a margin in metres or `off`; \
                             the default {DEFAULT_COVER_MARGIN} m is used"
                        );
                        Some(DEFAULT_COVER_MARGIN)
                    }
                }
            }
        }
    })
}

/// Systems whose covering places were made, and their candidates' blocks
/// (lane GPU5).
static COVER_MADE: AtomicU64 = AtomicU64::new(0);
static COVER_CANDIDATES: AtomicU64 = AtomicU64::new(0);

/// Assemblies whose contact blocks outside the pattern stayed on the GPU,
/// and the host's terms' blocks left outside the reduced pattern after
/// their spreading (lane GPU5).
static OUTSIDE_ON_DEVICE: AtomicU64 = AtomicU64::new(0);
static SPREAD_EXTRA: AtomicU64 = AtomicU64::new(0);

fn assembly_min_unknowns() -> usize {
    static MINIMUM: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let own = *MINIMUM.get_or_init(|| {
        std::env::var(ASSEMBLY_MIN_VARIABLE)
            .ok()
            .and_then(|text| text.trim().parse().ok())
            .unwrap_or(DEFAULT_ASSEMBLY_MIN_UNKNOWNS)
    });
    own.max(super::super::backend::cuda_min_unknowns())
}

static HOST_NANOS: AtomicU64 = AtomicU64::new(0);
/// Evaluations whose viscosity was evaluated on the device (lane GPU7).
static VOIGT_EVALUATIONS: AtomicU64 = AtomicU64::new(0);
/// Lane GPU9: node sums made on the device (round trips, terms summed),
/// aggregate vectors made there, Prony scaled laws evaluated there.
static NODE_SUMS: AtomicU64 = AtomicU64::new(0);
static NODE_SUM_TERMS: AtomicU64 = AtomicU64::new(0);
static DEVICE_VECTORS: AtomicU64 = AtomicU64::new(0);
static DEVICE_PRONY_FIBRES: AtomicU64 = AtomicU64::new(0);
/// Parts of an evaluation's host time (lane GPU4): the contact terms'
/// first stages (the device's work and waits included), the host's terms,
/// sorting their blocks, spreading those outside the pattern, the contact
/// terms' blocks, and the candidates of covering patterns (lane GPU5);
/// lane GPU8: the evaluation's start to the points' stretches back on the
/// host (positions sent, the plans' set-ups, the points' kernel and copy),
/// the fibre laws' inputs and launch, the volume laws on the host, the
/// Prony term's scaled fibre laws on the host, the wait for the
/// responses after the contact stage, and inside the first part the
/// points' kernel with its copies; and in a system's plan of its matrix,
/// the full pattern, the reduction's parts, and the device's plan sent.
static PART_NANOS: [AtomicU64; 15] = [const { AtomicU64::new(0) }; 15];

fn add_part(part: usize, started: Instant) {
    if let Some(counter) = PART_NANOS.get(part) {
        counter.fetch_add(started.elapsed().as_nanos() as u64, Ordering::Relaxed);
    }
}
static EVALUATIONS: AtomicU64 = AtomicU64::new(0);
static ASSEMBLIES: AtomicU64 = AtomicU64::new(0);
static BUILDS: AtomicU64 = AtomicU64::new(0);
static BUILD_NANOS: AtomicU64 = AtomicU64::new(0);

/// Evaluations made on the GPU so far in this process.
pub(in super::super) fn evaluations() -> u64 {
    EVALUATIONS.load(Ordering::Relaxed)
}

/// The device evaluation's work so far in this process.
pub(in super::super) fn work() -> String {
    let read = |counter: &AtomicU64| counter.load(Ordering::Relaxed);
    let [points, respond, assemble] = biomech_cuda::brick_timings();
    let terms = term_work();
    let line = format!(
        "device bricks: evaluations {} ({} with the stiffness, {} with the fibre laws there), \
         set-ups {} in {:.2} s; \
         points {} in {:.2} s, responses {} in {:.2} s, assemblies {} in {:.2} s; \
         host's share (laws, sums, terms) {:.2} s; copied to the device {:.1} MB, back {:.1} MB; \
         matrices kept on the device read back {}, products there {}; terms' blocks outside \
         the pattern {}, reduced blocks they touched {}, terms' blocks inside it {}; contact on \
         the device: evaluations {}, items pressing {}, blocks outside the pattern {}; host parts: \
         contact {:.2} s, terms {:.2} s, sorting {:.2} s, spreading {:.2} s, contact blocks {:.2} s",
        read(&EVALUATIONS),
        read(&ASSEMBLIES),
        read(&DEVICE_LAWS),
        read(&BUILDS),
        read(&BUILD_NANOS) as f64 * 1e-9,
        points.0,
        points.1,
        respond.0,
        respond.1,
        assemble.0,
        assemble.1,
        read(&HOST_NANOS) as f64 * 1e-9,
        biomech_cuda::transfer_bytes().0 as f64 * 1e-6,
        biomech_cuda::transfer_bytes().1 as f64 * 1e-6,
        super::super::sparse::resident_downloads().0,
        super::super::sparse::resident_downloads().1,
        read(&SPREAD_BLOCKS),
        read(&SPREAD_TOUCHED),
        read(&TERM_BLOCKS_INSIDE),
        read(&CONTACT_EVALUATIONS),
        read(&CONTACT_PRESSING),
        read(&CONTACT_OUTSIDE),
        read(&PART_NANOS[0]) as f64 * 1e-9,
        read(&PART_NANOS[1]) as f64 * 1e-9,
        read(&PART_NANOS[2]) as f64 * 1e-9,
        read(&PART_NANOS[3]) as f64 * 1e-9,
        read(&PART_NANOS[4]) as f64 * 1e-9,
    );
    let [kernel, copy] = biomech_cuda::contact_timings();
    let (kept, read_back) = super::super::sparse::outside_counts();
    let line = format!(
        "{line}; contact blocks' kernel {} in {:.2} s, copies {} in {:.2} s; host terms' blocks \
         outside the reduced pattern {}; assemblies with the blocks outside the pattern kept on \
         the device {} (matrices keeping them {}, read back {}); covering places made {} ({} \
         candidate blocks, margin {:?} m) in {:.2} s",
        kernel.0,
        kernel.1,
        copy.0,
        copy.1,
        read(&SPREAD_EXTRA),
        read(&OUTSIDE_ON_DEVICE),
        kept,
        read_back,
        read(&COVER_MADE),
        read(&COVER_CANDIDATES),
        cover_margin(),
        read(&PART_NANOS[5]) as f64 * 1e-9,
    );
    let line = format!(
        "{line}; evaluation parts (lane GPU8): to the points' stretches {:.2} s (the points' \
         kernel and copies {:.2} s), fibre laws {:.2} s, volume laws {:.2} s, the Prony term's scaled laws {:.2} s, waiting for the \
         responses {:.2} s",
        read(&PART_NANOS[6]) as f64 * 1e-9,
        read(&PART_NANOS[11]) as f64 * 1e-9,
        read(&PART_NANOS[7]) as f64 * 1e-9,
        read(&PART_NANOS[8]) as f64 * 1e-9,
        read(&PART_NANOS[9]) as f64 * 1e-9,
        read(&PART_NANOS[10]) as f64 * 1e-9,
    );
    let line = format!(
        "{line}; systems' matrix plans (lane GPU8): full patterns {:.2} s, reductions {:.2} s, \
         the device's plan {:.2} s",
        read(&PART_NANOS[12]) as f64 * 1e-9,
        read(&PART_NANOS[13]) as f64 * 1e-9,
        read(&PART_NANOS[14]) as f64 * 1e-9,
    );
    let (made, merged, checked, [again, merging, afresh]) = super::device_contact::plan_counts();
    let line = format!(
        "{line}; contact plans made afresh {made} in {afresh:.2} s, merged from the last {merged} \
         in {merging:.2} s (checked {checked}), used again in {again:.2} s; viscosity on the \
         device: evaluations {}; kept on the device (lane GPU9): node sums {} ({} terms), \
         aggregate vectors {}, Prony scaled laws {}; bodies' patterns made {}, used again {} \
         (terms' couplings listed in {:.2} s, {} added and {} a body's brick again, merged in \
         {:.2} s)",
        read(&VOIGT_EVALUATIONS),
        read(&NODE_SUMS),
        read(&NODE_SUM_TERMS),
        read(&DEVICE_VECTORS),
        read(&DEVICE_PRONY_FIBRES),
        read(&KEPT_PATTERNS_MADE),
        read(&KEPT_PATTERNS_USED),
        read(&COUPLINGS_LISTED) as f64 * 1e-9,
        read(&COUPLINGS_ADDED),
        read(&COUPLINGS_SKIPPED),
        read(&COUPLINGS_MERGED) as f64 * 1e-9,
    );
    // Lane GPU7: each kernel's own time on the device, when
    // `KENOMA_CUDA_KERNEL_PROFILE=1`.
    let kernels = biomech_cuda::kernel_timings();
    let line = if kernels.is_empty() {
        line
    } else {
        let list: Vec<String> = kernels
            .iter()
            .map(|(name, count, seconds)| format!("{name} {count} in {seconds:.2} s"))
            .collect();
        format!("{line}\ndevice kernels (own time): {}", list.join(", "))
    };
    // Lane GPU8: the counted copies by their place in the source, when
    // `KENOMA_CUDA_COPY_PROFILE=1`.
    let sites = biomech_cuda::copy_sites();
    let line = if sites.is_empty() {
        line
    } else {
        let list: Vec<String> = sites
            .iter()
            .map(|(place, up, copies, bytes)| {
                let way = if *up { "up" } else { "back" };
                format!(
                    "{place} {way} {copies} copies {:.1} MB",
                    *bytes as f64 * 1e-6
                )
            })
            .collect();
        format!("{line}\ncopies by place: {}", list.join(", "))
    };
    if terms.is_empty() {
        line
    } else {
        format!("{line}\n{terms}")
    }
}

fn warn(message: &str) {
    static PRINTED: AtomicU64 = AtomicU64::new(0);
    if PRINTED.fetch_add(1, Ordering::Relaxed) < WARNINGS {
        eprintln!("CUDA back end: {message}; the bricks are evaluated on the CPU");
    }
}

/// One brick of the system, as the host needs it between the device's
/// stages.
#[derive(Clone, Copy, Debug)]
struct BrickRef {
    body: usize,
    element: usize,
    /// The brick's volume law: its own bulk modulus, or the index of its
    /// aggregate.
    volume: VolumeLaw,
}

#[derive(Clone, Copy, Debug)]
enum VolumeLaw {
    Own(f64),
    Shared,
}

/// An aggregate of bricks sharing one volume law ([`super::super::solid::Solid::with_aggregates`]).
#[derive(Clone, Debug)]
struct Aggregate {
    body: usize,
    /// System indices of its bricks, the root first.
    members: Vec<usize>,
    /// Its nodes, in the body's numbering, sorted.
    nodes: Vec<usize>,
    bulk_modulus: f64,
    /// Index of its first node's vector among every aggregate's.
    first_vector: usize,
}

/// A system's bodies on the GPU, with what the host keeps of them: made
/// once for a set of unchanged bodies ([`super::super::solid::Solid::identity`])
/// and shared by every system of those bodies ([`meshes`]); the matrix's
/// plan and the Prony laws on the device are those of the last system that
/// used it (`plan_owner`, `prony_owner`).
struct Mesh {
    bricks: biomech_cuda::Bricks,
    refs: Vec<BrickRef>,
    /// Each brick's corners, in the system's numbering.
    corner_nodes: Vec<[u32; 8]>,
    /// Each brick's volume (its Gauss points' volumes times their shares,
    /// summed in order) and its Gauss points' volumes.
    volumes: Vec<f64>,
    weights: Vec<[f64; 8]>,
    aggregates: Vec<Aggregate>,
    vector_count: usize,
    /// Whether the fibre laws are evaluated on the device (every brick's
    /// law has a device form; lane GPU3).
    laws_on_device: bool,
    plan_owner: u64,
    prony_owner: u64,
    /// The system whose viscosity the device holds (lane GPU7).
    voigt_owner: u64,
    /// The systems whose contact terms and reduced pattern the device's
    /// contact state holds (lane GPU4).
    contact_owner: u64,
    contact_pattern_owner: u64,
}

/// What names a [`Mesh`]: the number of nodes, and each body's identity and
/// first node.
type MeshKey = (usize, Vec<(u64, usize)>);

/// The meshes kept, each with its key.
type KeptMeshes = Mutex<Vec<(MeshKey, Arc<Mutex<Mesh>>)>>;

/// A reduction's parts in compressed rows: starts, sources, weights.
type Parts = (Vec<u32>, Vec<u32>, Vec<f64>);

/// One band's parts: reduced block, source, weight.
type Band = Vec<(u32, u32, f64)>;

/// Meshes kept for later systems, the last used last.
const KEPT_MESHES: usize = 4;

/// The meshes kept, by their keys.
fn meshes() -> &'static KeptMeshes {
    static MESHES: std::sync::OnceLock<KeptMeshes> = std::sync::OnceLock::new();
    MESHES.get_or_init(|| Mutex::new(Vec::new()))
}

/// Lane GPU9: the patterns of a set of bodies alone (their bricks' and
/// aggregates' groups), over every node and, made when first asked for,
/// over the unknowns; each system of those bodies adds its terms'
/// couplings to them ([`BlockMatrix::with_groups`]) instead of making its
/// patterns from every group.
struct BodyPatterns {
    full: BlockMatrix,
    reduced: std::sync::OnceLock<BlockMatrix>,
    /// The bodies' bricks' node lists (with the bodies' offsets): a term's
    /// coupling equal to one (the Prony and viscosity terms declare every
    /// brick again) adds nothing to the kept patterns and is skipped.
    bricks: std::collections::HashSet<[usize; 8]>,
}

/// The bodies' patterns kept, each with its key (a [`MeshKey`]).
type KeptPatterns = Mutex<Vec<(MeshKey, Arc<BodyPatterns>)>>;

/// `KENOMA_CUDA_KEPT_PATTERN=off` makes every system's patterns from all
/// its groups, as before lane GPU9.
pub(super) const KEPT_PATTERN_VARIABLE: &str = "KENOMA_CUDA_KEPT_PATTERN";

fn kept_pattern_wanted() -> bool {
    static WANTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WANTED.get_or_init(|| {
        !std::env::var(KEPT_PATTERN_VARIABLE).is_ok_and(|value| {
            matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "off" | "0" | "no"
            )
        })
    })
}

static KEPT_PATTERNS_MADE: AtomicU64 = AtomicU64::new(0);
static KEPT_PATTERNS_USED: AtomicU64 = AtomicU64::new(0);
/// Nanoseconds listing the terms' couplings, and merging them into the
/// kept patterns; couplings kept and skipped (a body's brick again).
static COUPLINGS_LISTED: AtomicU64 = AtomicU64::new(0);
static COUPLINGS_MERGED: AtomicU64 = AtomicU64::new(0);
static COUPLINGS_ADDED: AtomicU64 = AtomicU64::new(0);
static COUPLINGS_SKIPPED: AtomicU64 = AtomicU64::new(0);

fn nanos_since(started: Instant) -> u64 {
    u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX)
}

/// `system`'s terms' couplings that are not one of its bodies' bricks.
fn new_couplings(system: &System<'_>, patterns: &BodyPatterns) -> Vec<[usize; 8]> {
    let started = Instant::now();
    let mut kept = Vec::new();
    let mut skipped = 0_u64;
    for term in &system.terms {
        for group in term.couplings() {
            if patterns.bricks.contains(&group) {
                skipped += 1;
            } else {
                kept.push(group);
            }
        }
    }
    COUPLINGS_ADDED.fetch_add(kept.len() as u64, Ordering::Relaxed);
    COUPLINGS_SKIPPED.fetch_add(skipped, Ordering::Relaxed);
    COUPLINGS_LISTED.fetch_add(nanos_since(started), Ordering::Relaxed);
    kept
}

/// The kept patterns of `system`'s bodies, made when not kept; `None` when
/// the CUDA back end is not selected or the kept patterns are not wanted.
fn body_patterns(system: &System<'_>) -> Option<Arc<BodyPatterns>> {
    if super::super::backend::selected() != super::super::backend::SolverBackend::Cuda
        || !kept_pattern_wanted()
    {
        return None;
    }
    static KEPT: std::sync::OnceLock<KeptPatterns> = std::sync::OnceLock::new();
    let key: MeshKey = (
        system.node_count,
        system
            .bodies
            .iter()
            .map(|body| (body.solid.identity(), body.offset))
            .collect(),
    );
    let mut kept = KEPT
        .get_or_init(|| Mutex::new(Vec::new()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(place) = kept.iter().position(|(other, _)| *other == key) {
        let entry = kept.remove(place);
        let patterns = Arc::clone(&entry.1);
        kept.push(entry);
        KEPT_PATTERNS_USED.fetch_add(1, Ordering::Relaxed);
        return Some(patterns);
    }
    let bricks = system
        .bodies
        .iter()
        .flat_map(|body| {
            body.solid
                .elements()
                .iter()
                .map(move |element| element.nodes.map(|node| node + body.offset))
        })
        .collect();
    let patterns = Arc::new(BodyPatterns {
        full: BlockMatrix::for_elements(system.node_count, &system.body_groups()),
        reduced: std::sync::OnceLock::new(),
        bricks,
    });
    kept.push((key, Arc::clone(&patterns)));
    if kept.len() > KEPT_MESHES {
        kept.remove(0);
    }
    KEPT_PATTERNS_MADE.fetch_add(1, Ordering::Relaxed);
    Some(patterns)
}

/// Lane GPU9: `system`'s pattern over every node from its bodies' kept
/// one with its terms' couplings added: [`System::full_pattern_ref`]'s
/// pattern, slot for slot.
pub(super) fn kept_full_pattern(system: &System<'_>) -> Option<BlockMatrix> {
    let patterns = body_patterns(system)?;
    let couplings = new_couplings(system, &patterns);
    let started = Instant::now();
    let pattern = patterns.full.with_groups(&couplings);
    COUPLINGS_MERGED.fetch_add(nanos_since(started), Ordering::Relaxed);
    Some(pattern)
}

/// Lane GPU9: `system`'s pattern over the unknowns from its bodies' kept
/// one with its terms' couplings, mapped to the unknowns, added.
pub(super) fn kept_reduced_pattern(system: &System<'_>) -> Option<BlockMatrix> {
    let patterns = body_patterns(system)?;
    let extension = &system.extension;
    let bodies = patterns.reduced.get_or_init(|| {
        let groups = system.body_groups();
        let mapped: Vec<Vec<usize>> = extension
            .map_groups(groups.iter().map(|group| &group[..]))
            .collect();
        BlockMatrix::for_elements(system.node_count, &mapped)
    });
    let couplings = new_couplings(system, &patterns);
    let started = Instant::now();
    let mapped: Vec<Vec<usize>> = extension
        .map_groups(couplings.iter().map(|group| &group[..]))
        .collect();
    let pattern = bodies.with_groups(&mapped);
    COUPLINGS_MERGED.fetch_add(nanos_since(started), Ordering::Relaxed);
    Some(pattern)
}

/// A number for each [`DeviceSystem`], naming the owner of a mesh's plan.
fn next_owner() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// One system on the GPU: its bodies' shared [`Mesh`], and its own plan of
/// the matrix and Prony laws, and working memory.
pub(super) struct DeviceSystem {
    owner: u64,
    mesh: Arc<Mutex<Mesh>>,
    /// The pattern of the matrix the search holds (the reduced one), once
    /// the plan is made.
    pattern: Option<Pattern>,
    /// The Prony laws' term evaluated on the GPU, if the system has one.
    prony: Option<PronyPlan>,
    /// The Kelvin–Voigt viscosity's term evaluated on the GPU, if the
    /// system has one (lane GPU7).
    voigt: Option<VoigtPlan>,
    /// Working memory.
    fibre_law: Vec<f64>,
    prony_fibre: Vec<f64>,
    /// A matrix of the reduced pattern for the spread blocks of a matrix
    /// kept on the GPU (lane GPU3).
    scratch: Option<BlockMatrix>,
    coefficients: Vec<f64>,
    reduced: Vec<f64>,
    /// The contact terms evaluated on the device (lane GPU4), and the
    /// reduced pattern their blocks are placed in (row starts, columns).
    contacts: Option<super::device_contact::HostContacts>,
    contact_pattern: Option<(Vec<u32>, Vec<u32>)>,
    /// The last merge of the host's blocks outside the reduced pattern
    /// with the contact's (lane GPU5): made again only when either set of
    /// places changes.
    merge: Option<OutsideMerged>,
    /// The places outside the reduced pattern this system's matrices may
    /// come to fill (lane GPU5): its first stiffness's contact candidates
    /// ([`cover_margin`]) and the places that stiffness filled.
    cover: Option<Arc<Vec<(usize, usize)>>>,
}

/// The places of the host's blocks outside the reduced pattern and of the
/// contact's, and their merge ([`merge_outside`]).
struct OutsideMerged {
    host: Vec<(usize, usize)>,
    contact: Arc<Vec<(usize, usize)>>,
    union: Arc<Vec<(usize, usize)>>,
    from_host: Vec<i32>,
    from_device: Vec<i32>,
}

/// The union of `host` and `contact` (each in increasing order, each place
/// once), and for each place its index in each list (−1 where absent).
fn merge_outside(
    host: Vec<(usize, usize)>,
    contact: &Arc<Vec<(usize, usize)>>,
) -> Result<OutsideMerged, String> {
    let index = |k: usize| i32::try_from(k).map_err(|_| "too many blocks outside the pattern");
    let mut union = Vec::with_capacity(host.len() + contact.len());
    let (mut from_host, mut from_device) = (Vec::new(), Vec::new());
    let (mut h, mut d) = (0, 0);
    loop {
        let next = match (host.get(h), contact.get(d)) {
            (None, None) => break,
            (Some(&a), None) => (a, Some(h), None),
            (None, Some(&b)) => (b, None, Some(d)),
            (Some(&a), Some(&b)) if a < b => (a, Some(h), None),
            (Some(&a), Some(&b)) if b < a => (b, None, Some(d)),
            (Some(&a), Some(_)) => (a, Some(h), Some(d)),
        };
        union.push(next.0);
        from_host.push(match next.1 {
            Some(k) => {
                h += 1;
                index(k)?
            }
            None => -1,
        });
        from_device.push(match next.2 {
            Some(k) => {
                d += 1;
                index(k)?
            }
            None => -1,
        });
    }
    Ok(OutsideMerged {
        host,
        contact: Arc::clone(contact),
        union: Arc::new(union),
        from_host,
        from_device,
    })
}

/// The system's Prony laws' term ([`Viscoelastic`]) on the GPU: its index
/// among the terms, and for each of its bodies (in its order) the system's
/// body and the system's index of that body's first brick.
#[derive(Clone, Debug)]
struct PronyPlan {
    term: usize,
    bodies: Vec<(usize, usize)>,
}

/// Groups the host's terms are evaluated in, side by side, per thread.
const TERM_GROUPS_PER_THREAD: usize = 2;

impl System<'_> {
    /// Whether an evaluation with these arguments is made on the GPU.
    pub(super) fn device_wanted(&self, stiffness: bool, keep: bool) -> bool {
        if super::super::backend::selected() != super::super::backend::SolverBackend::Cuda
            || !assembly_wanted()
        {
            return false;
        }
        // The bricks' own stiffnesses are not kept on the host: an
        // evaluation that only keeps them (for a filter other than the
        // clamp) is made on the CPU.
        if keep && !stiffness {
            return false;
        }
        let free = 3 * (self.node_count - self.extension.tied().len());
        free >= assembly_min_unknowns() && !self.bodies.is_empty()
    }

    /// The device's copy of the system, made on first use; `None` (and the
    /// CPU used) when it cannot be made.
    fn device(&self) -> Option<&Mutex<DeviceSystem>> {
        self.device
            .get_or_init(|| {
                let started = Instant::now();
                let made = DeviceSystem::new(self);
                BUILDS.fetch_add(1, Ordering::Relaxed);
                BUILD_NANOS.fetch_add(started.elapsed().as_nanos() as u64, Ordering::Relaxed);
                match made {
                    Ok(device) => Some(Mutex::new(device)),
                    Err(reason) => {
                        warn(&reason);
                        None
                    }
                }
            })
            .as_ref()
    }

    /// [`System::evaluate_with`] on the GPU: `None` when the GPU cannot do
    /// it (the CPU then does), else the evaluation. `stiffness`, when
    /// given, is overwritten with the reduced exact stiffness; `keep`, when
    /// given, is left empty.
    pub(super) fn evaluate_on_device(
        &self,
        x: &[Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: super::Curvature,
        keep: Option<&mut [KeptBricks]>,
    ) -> Option<Result<Evaluation, SolidError>> {
        // With `keep` the stiffness is the exact one, as on the CPU.
        let curvature = if keep.is_some() {
            super::Curvature::Exact
        } else {
            curvature
        };
        let device = self.device()?;
        let mut device = device
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let evaluated = super::super::host_phases::timed(
            super::super::host_phases::Phase::DeviceEvaluation,
            || device.evaluate(self, x, stiffness, curvature),
        );
        match evaluated {
            Ok(result) => {
                EVALUATIONS.fetch_add(1, Ordering::Relaxed);
                if let Some(kept) = keep {
                    for bricks in kept {
                        bricks.bricks.clear();
                        bricks.aggregates.clear();
                    }
                }
                Some(result)
            }
            Err(reason) => {
                warn(&reason);
                None
            }
        }
    }
}

impl DeviceSystem {
    fn new(system: &System<'_>) -> Result<Self, String> {
        let key: MeshKey = (
            system.node_count,
            system
                .bodies
                .iter()
                .map(|body| (body.solid.identity(), body.offset))
                .collect(),
        );
        let mesh = {
            let mut kept = meshes()
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            match kept.iter().position(|(other, _)| *other == key) {
                Some(place) => {
                    let entry = kept.remove(place);
                    let mesh = Arc::clone(&entry.1);
                    kept.push(entry);
                    mesh
                }
                None => {
                    let mesh = Arc::new(Mutex::new(Mesh::new(system)?));
                    kept.push((key, Arc::clone(&mesh)));
                    if kept.len() > KEPT_MESHES {
                        kept.remove(0);
                    }
                    mesh
                }
            }
        };
        let count = mesh
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .refs
            .len();
        let prony = prony_plan(system)?.map(|(plan, _)| plan);
        let voigt = voigt_plan(system)?.map(|(plan, _)| plan);
        Ok(Self {
            owner: next_owner(),
            mesh,
            pattern: None,
            prony,
            voigt,
            reduced: Vec::new(),
            scratch: None,
            fibre_law: vec![0.0; 24 * count],
            prony_fibre: vec![0.0; 24 * count],
            coefficients: vec![0.0; 2 * count],
            contacts: super::device_contact::HostContacts::new(system)?,
            contact_pattern: None,
            merge: None,
            cover: None,
        })
    }
}

impl Mesh {
    fn new(system: &System<'_>) -> Result<Self, String> {
        let device = biomech_cuda::device().map_err(|error| error.to_string())?;
        let mut refs = Vec::new();
        let mut nodes = Vec::new();
        let mut gradients = Vec::new();
        let mut weights = Vec::new();
        let mut point_weights = Vec::new();
        let mut volumes = Vec::new();
        let mut shear = Vec::new();
        let mut fibres = Vec::new();
        let mut fibred = Vec::new();
        let mut fill = Vec::new();
        let mut aggregates = Vec::new();
        let mut vector_count = 0;
        for (body_index, body) in system.bodies.iter().enumerate() {
            let solid = body.solid;
            let first = refs.len();
            // Each brick's aggregate, if it shares one.
            let mut shared = vec![usize::MAX; solid.elements().len()];
            for (members, group_nodes) in solid
                .volume_groups()
                .into_iter()
                .zip(solid.volume_group_nodes())
            {
                let root = *members.first().ok_or("an empty aggregate")?;
                let bulk_modulus = solid
                    .material_of(root)
                    .ok_or("an aggregate's root has no material")?
                    .bulk_modulus;
                for &member in members {
                    *shared
                        .get_mut(member)
                        .ok_or("an aggregate's brick is missing")? = aggregates.len();
                }
                aggregates.push(Aggregate {
                    body: body_index,
                    members: members.iter().map(|&member| first + member).collect(),
                    nodes: group_nodes.to_vec(),
                    bulk_modulus,
                    first_vector: vector_count,
                });
                vector_count += group_nodes.len();
            }
            for (index, element) in solid.elements().iter().enumerate() {
                let (brick, material) = solid.brick_and_material(index);
                let (grads, volumes_at) = brick.gauss_points();
                let shares = solid.point_shares(index);
                let point: [f64; 8] = std::array::from_fn(|g| volumes_at[g] * shares[g]);
                let volume: f64 = point.iter().sum();
                for node in element.nodes {
                    nodes.push(u32::try_from(node + body.offset).map_err(|_| "too many nodes")?);
                }
                for corners in grads {
                    for gradient in corners {
                        gradients.extend_from_slice(gradient.as_slice());
                    }
                }
                weights.extend_from_slice(&point);
                point_weights.push(point);
                volumes.push(volume);
                shear.push(material.shear_modulus);
                fibres.push([element.fibre.x, element.fibre.y, element.fibre.z]);
                fibred.push(material.fibre_law.is_some());
                fill.push(solid.weight(index));
                let volume_law = match shared.get(index) {
                    Some(&group) if group != usize::MAX => VolumeLaw::Shared,
                    _ => VolumeLaw::Own(material.bulk_modulus),
                };
                refs.push(BrickRef {
                    body: body_index,
                    element: index,
                    volume: volume_law,
                });
            }
        }
        let corner_nodes: Vec<[u32; 8]> = nodes
            .chunks_exact(8)
            .map(|chunk| std::array::from_fn(|a| chunk.get(a).copied().unwrap_or(0)))
            .collect();
        let mesh = biomech_cuda::BrickMesh {
            node_count: system.node_count,
            nodes: &corner_nodes,
            gradients: &gradients,
            weights: &weights,
            volumes: &volumes,
            shear: &shear,
            fibres: &fibres,
            fibred: &fibred,
            fill: &fill,
        };
        let mut bricks =
            biomech_cuda::Bricks::new(device, &mesh).map_err(|error| error.to_string())?;
        // Lane GPU9: each aggregate vector's parts in the order the host
        // adds them (`DeviceSystem::evaluate`): aggregate by aggregate,
        // member by member, corner by corner, each with its factor.
        let mut parts = Vec::new();
        for aggregate in &aggregates {
            let body = &system.bodies[aggregate.body];
            for &member in &aggregate.members {
                let element = refs[member].element;
                let factor = body.solid.weight(element) * volumes[member];
                let nodes = &body.solid.elements()[element].nodes;
                for (a, node) in nodes.iter().enumerate() {
                    if let Ok(slot) = aggregate.nodes.binary_search(node) {
                        let corner =
                            u32::try_from(8 * member + a).map_err(|_| "too many corners")?;
                        parts.push((aggregate.first_vector + slot, (corner, factor)));
                    }
                }
            }
        }
        bricks
            .set_vector_sums(vector_count, &parts)
            .map_err(|error| error.to_string())?;
        // Lane GPU3: the fibre laws on the device when it knows every one.
        let laws_on_device = match device_laws(system, &refs) {
            Some((kinds, parameters)) => {
                bricks
                    .set_fibre_laws(&kinds, &parameters)
                    .map_err(|error| error.to_string())?;
                laws_wanted()
            }
            None => false,
        };
        Ok(Self {
            bricks,
            refs,
            corner_nodes,
            volumes,
            weights: point_weights,
            aggregates,
            vector_count,
            plan_owner: 0,
            prony_owner: 0,
            voigt_owner: 0,
            contact_owner: 0,
            contact_pattern_owner: 0,
            laws_on_device,
        })
    }
}

impl DeviceSystem {
    /// Works out and uploads the plan of the system's matrix (which block
    /// is made of which parts, and its reduction), once, when the stiffness
    /// is first wanted.
    fn ensure_plan(&mut self, system: &System<'_>, mesh: &mut Mesh) -> Result<(), String> {
        if mesh.plan_owner == self.owner {
            return Ok(());
        }
        let pattern_started = Instant::now();
        let full = system.full_pattern_ref();
        add_part(12, pattern_started);
        let reduction_started = Instant::now();
        let (reduce_start, reduce_sources, reduce_weights) = if system.extension.is_empty() {
            // No tied nodes: the reduced matrix is the full one, each block
            // its own single part.
            let count = full.pattern_block_count();
            let identity: Vec<u32> = (0..count)
                .map(|slot| u32::try_from(slot).map_err(|_| "too many blocks"))
                .collect::<Result<_, _>>()?;
            let mut start = identity.clone();
            start.push(u32::try_from(count).map_err(|_| "too many blocks")?);
            (start, identity, vec![1.0; count])
        } else {
            reduction_parts(full, system.reduced_pattern(), &system.extension)?
        };
        add_part(13, reduction_started);
        let rest_started = Instant::now();
        // Which brick blocks make each block of the full matrix, in the
        // order of the bodies and their bricks.
        let slots = full.pattern_block_count();
        let mut counts = vec![0_u32; slots + 1];
        let mut targets = Vec::with_capacity(64 * mesh.refs.len());
        for corners in &mesh.corner_nodes {
            for &row in corners {
                for &column in corners {
                    let slot = full
                        .slot(row as usize, column as usize)
                        .ok_or("a brick's block is outside the pattern")?;
                    targets.push(slot);
                    counts[slot + 1] += 1;
                }
            }
        }
        for slot in 0..slots {
            counts[slot + 1] += counts[slot];
        }
        let full_start = counts.clone();
        let mut next = counts;
        let mut full_parts = vec![0_u32; targets.len()];
        for (part, &slot) in targets.iter().enumerate() {
            full_parts[next[slot] as usize] = u32::try_from(part).map_err(|_| "too many parts")?;
            next[slot] += 1;
        }

        // The aggregates' pairs of node vectors, block by block.
        let mut pair_counts = vec![0_u32; slots + 1];
        let mut pairs = Vec::new();
        for (group, aggregate) in mesh.aggregates.iter().enumerate() {
            let offset = system.bodies[aggregate.body].offset;
            for (a, &row) in aggregate.nodes.iter().enumerate() {
                for (b, &column) in aggregate.nodes.iter().enumerate() {
                    let slot = full
                        .slot(row + offset, column + offset)
                        .ok_or("an aggregate's block is outside the pattern")?;
                    pairs.push((
                        slot,
                        aggregate.first_vector + a,
                        aggregate.first_vector + b,
                        group,
                    ));
                    pair_counts[slot + 1] += 1;
                }
            }
        }
        for slot in 0..slots {
            pair_counts[slot + 1] += pair_counts[slot];
        }
        let pair_start = pair_counts.clone();
        let mut next = pair_counts;
        let mut pair_left = vec![0_u32; pairs.len()];
        let mut pair_right = vec![0_u32; pairs.len()];
        let mut pair_group = vec![0_u32; pairs.len()];
        let to_u32 = |value: usize| u32::try_from(value).map_err(|_| "too many pairs");
        for &(slot, left, right, group) in &pairs {
            let place = next[slot] as usize;
            pair_left[place] = to_u32(left)?;
            pair_right[place] = to_u32(right)?;
            pair_group[place] = to_u32(group)?;
            next[slot] += 1;
        }

        let plan = biomech_cuda::BlockPlan {
            full_start: &full_start,
            full_parts: &full_parts,
            pair_start: &pair_start,
            pair_left: &pair_left,
            pair_right: &pair_right,
            pair_group: &pair_group,
            reduce_start: &reduce_start,
            reduce_sources: &reduce_sources,
            reduce_weights: &reduce_weights,
        };
        mesh.bricks
            .set_plan(&plan)
            .map_err(|error| error.to_string())?;
        self.reduced = vec![0.0; 9 * mesh.bricks.reduced_blocks()];
        self.pattern = Some(if system.extension.is_empty() {
            full.pattern()
        } else {
            system.reduced_pattern().pattern()
        });
        mesh.plan_owner = self.owner;
        add_part(14, rest_started);
        // The CPU's reduction is the same: give it to the system, so that a
        // positive stiffness formed on the CPU (the search's fallback) need
        // not work it out again (a quarter of a second on the curl).
        if !system.extension.is_empty() && system.reduction.get().is_none() {
            if let Some(reduction) = super::super::extension::Reduction::from_parts(
                full,
                system.reduced_pattern(),
                &reduce_start,
                reduce_sources,
                reduce_weights,
            ) {
                let _ = system.reduction.set(reduction);
            }
        }
        Ok(())
    }

    /// The system's energy and gradient at `x` and, when asked, its reduced
    /// exact stiffness; `Err` with a reason when the GPU failed.
    fn evaluate(
        &mut self,
        system: &System<'_>,
        x: &[Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        curvature: super::Curvature,
    ) -> Result<Result<Evaluation, SolidError>, String> {
        let prepare_started = Instant::now();
        let positive = stiffness.is_some() && curvature == super::Curvature::Positive;
        let with_stiffness = stiffness.is_some();
        let shared = Arc::clone(&self.mesh);
        let mut guard = shared
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mesh: &mut Mesh = &mut guard;
        if mesh.prony_owner != self.owner {
            match prony_plan(system)? {
                Some((_, laws)) => {
                    mesh.bricks
                        .set_prony(
                            &laws.flags,
                            &laws.values,
                            &laws.units,
                            &laws.volumes,
                            &laws.history,
                        )
                        .map_err(|error| error.to_string())?;
                    // Lane GPU9: its forces' order at each node, and its
                    // fibre branches for the scaled laws on the device.
                    mesh.bricks
                        .set_term_sums(biomech_cuda::SummedTerm::Prony, &laws.sums)
                        .map_err(|error| error.to_string())?;
                    mesh.bricks
                        .set_prony_branches(&laws.branched, &laws.scale, &laws.linear)
                        .map_err(|error| error.to_string())?;
                }
                None => {
                    clear_prony(&mut mesh.bricks).map_err(|error| error.to_string())?;
                    mesh.bricks
                        .set_term_sums(biomech_cuda::SummedTerm::Prony, &[])
                        .map_err(|error| error.to_string())?;
                }
            }
            mesh.prony_owner = self.owner;
        }
        if mesh.voigt_owner != self.owner {
            let count = mesh.bricks.brick_count();
            let nodes = 3 * x.len();
            let plan = voigt_plan(system)?;
            // Lane GPU9: the viscosity's forces' order at each node.
            let sums = plan.as_ref().map_or(&[][..], |(_, laws)| &laws.sums[..]);
            mesh.bricks
                .set_term_sums(biomech_cuda::SummedTerm::Viscosity, sums)
                .map_err(|error| error.to_string())?;
            match plan {
                Some((_, laws)) => mesh.bricks.set_voigt(
                    &laws.viscosity,
                    &laws.volumes,
                    &laws.rates,
                    &laws.shifts,
                    &laws.start,
                    laws.geometric,
                ),
                None => mesh.bricks.set_voigt(
                    &vec![0.0; count],
                    &vec![0.0; 8 * count],
                    &vec![0.0; 8 * count],
                    &vec![0.0; 72 * count],
                    &vec![0.0; nodes],
                    false,
                ),
            }
            .map_err(|error| error.to_string())?;
            mesh.voigt_owner = self.owner;
        }
        if with_stiffness {
            let started = Instant::now();
            self.ensure_plan(system, mesh)?;
            BUILD_NANOS.fetch_add(started.elapsed().as_nanos() as u64, Ordering::Relaxed);
        }
        let positions: Vec<f64> = x.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
        // The checks of `Solid::accumulate`, body by body.
        for body in &system.bodies {
            let part = &x[body.offset..body.offset + body.solid.node_count()];
            if let Err(error) = body.solid.check(part, part.len(), body.history) {
                return Ok(Err(error));
            }
            for (index, element) in body.solid.elements().iter().enumerate() {
                let (_, material) = body.solid.brick_and_material(index);
                if material.fibre_law.is_some()
                    && body.activations.get(element.activation_group).is_none()
                {
                    return Ok(Err(SolidError::UnknownActivation {
                        element: index,
                        group: element.activation_group,
                        count: body.activations.len(),
                    }));
                }
            }
        }
        // Lane GPU9: the round's paths; the Prony term's scaled fibre laws
        // on the device need the fibre laws there.
        let paths = super::super::backend::device_paths();
        let prony_fibres_on_device =
            self.prony.is_some() && paths.prony_fibres && mesh.laws_on_device;
        let stretch_wanted =
            !mesh.laws_on_device || (self.prony.is_some() && !prony_fibres_on_device);
        let vectors_on_device = paths.vectors && with_stiffness && !mesh.aggregates.is_empty();
        let points_started = Instant::now();
        let points = mesh
            .bricks
            .points_with(&positions, stretch_wanted, paths.volume_ratios)
            .map_err(|error| error.to_string())?;
        add_part(11, points_started);
        add_part(6, prepare_started);
        let host = Instant::now();
        if let Some(first) = points.first_inverted {
            let brick = mesh
                .refs
                .get(first)
                .ok_or("an inverted brick out of range")?;
            let j = points
                .jacobian
                .get(8 * first..8 * first + 8)
                .and_then(|list| list.iter().copied().find(|&j| j.is_nan() || j <= 0.0))
                .unwrap_or(f64::NAN);
            return Ok(Err(SolidError::Deformation {
                element: brick.element,
                source: MaterialError::Inverted(j),
            }));
        }
        // The fibre laws at every Gauss point, and each brick's mean volume
        // ratio.
        let jacobian = points.jacobian.to_vec();
        let device_theta = points.theta.to_vec();
        let stretch = points.stretch.to_vec();
        // Lane GPU4: the contact terms on the device. Their energies, the
        // plan of the items that press, and the forces those give.
        let contact_started = Instant::now();
        // Lane GPU5: the contact candidates of the system's first stiffness,
        // for the covering patterns of its matrices.
        let mut candidates: Option<Vec<(usize, usize)>> = None;
        // Lane GPU6: which items press, read before the bricks' responses
        // are launched; the plan is made while the device works on them.
        let activity = match self.contacts.as_mut() {
            Some(contacts) => {
                if mesh.contact_owner != self.owner {
                    mesh.bricks
                        .set_contacts(&contacts.set())
                        .map_err(|error| error.to_string())?;
                    mesh.bricks
                        .set_contact_margin(cover_margin().unwrap_or(0.0))
                        .map_err(|error| error.to_string())?;
                    mesh.contact_owner = self.owner;
                }
                let activity = mesh
                    .bricks
                    .contact_activity(!positive)
                    .map_err(|error| error.to_string())?;
                Some((
                    activity.energies.to_vec(),
                    activity.obstacle_active.to_vec(),
                    activity.tether_active.to_vec(),
                    activity.plane_active.to_vec(),
                ))
            }
            None => None,
        };
        add_part(0, contact_started);
        let laws_started = Instant::now();
        let fibre_law = if mesh.laws_on_device {
            let (activation, steps, previous) = law_inputs(system, &mesh.refs);
            mesh.bricks
                .fibre_laws(&activation, &steps, &previous)
                .map_err(|error| error.to_string())?;
            DEVICE_LAWS.fetch_add(1, Ordering::Relaxed);
            None
        } else {
            fibre_responses(system, &mesh.refs, &stretch, &mut self.fibre_law);
            Some(&self.fibre_law[..])
        };
        add_part(7, laws_started);
        let volumes_started = Instant::now();
        // Lane GPU9: formed on the device in the same order when asked for.
        let theta: Vec<f64> = if paths.volume_ratios {
            if device_theta.len() != mesh.refs.len() {
                return Err("the device's volume ratios have another length".into());
            }
            device_theta
        } else {
            mesh.weights
                .iter()
                .zip(&mesh.volumes)
                .zip(jacobian.chunks_exact(8))
                .map(|((weights, volume), j)| {
                    let mut current = 0.0;
                    for (weight, j) in weights.iter().zip(j) {
                        current += weight * j;
                    }
                    current / volume
                })
                .collect()
        };
        // Each aggregate's pressure and curvature, as `add_responses` forms
        // them.
        let mut shares = vec![0.0; mesh.refs.len()];
        let mut states = Vec::with_capacity(mesh.aggregates.len());
        for aggregate in &mesh.aggregates {
            let solid = system.bodies[aggregate.body].solid;
            let (mut current, mut reference) = (0.0, 0.0);
            for &member in &aggregate.members {
                let element = mesh.refs[member].element;
                let volume = solid.weight(element) * mesh.volumes[member];
                reference += volume;
                current += volume * theta[member];
            }
            let theta_a = current / reference;
            let log_theta = theta_a.ln();
            let kappa = aggregate.bulk_modulus;
            let pressure = kappa * log_theta / theta_a;
            let second = kappa * (1.0 - log_theta) / (theta_a * theta_a);
            for &member in &aggregate.members {
                shares[member] = pressure * mesh.volumes[member];
            }
            states.push((
                reference * 0.5 * kappa * log_theta * log_theta,
                second / reference,
            ));
        }
        // Each brick's volume law: its stiffness gains `alpha dθ dθᵀ +
        // beta ∇²θ` and its force `beta dθ`; its energy `own`.
        let mut own_energy = vec![0.0; mesh.refs.len()];
        for (index, brick) in mesh.refs.iter().enumerate() {
            let (alpha, beta) = match brick.volume {
                VolumeLaw::Own(kappa) => {
                    let volume = mesh.volumes[index];
                    let theta = theta[index];
                    let log_theta = theta.ln();
                    let pressure = kappa * log_theta / theta;
                    let curvature = kappa * (1.0 - log_theta) / (theta * theta);
                    own_energy[index] = volume * 0.5 * kappa * log_theta * log_theta;
                    (volume * curvature, volume * pressure)
                }
                VolumeLaw::Shared => (0.0, shares[index]),
            };
            self.coefficients[2 * index] = alpha;
            self.coefficients[2 * index + 1] = beta;
        }
        HOST_NANOS.fetch_add(host.elapsed().as_nanos() as u64, Ordering::Relaxed);
        add_part(8, volumes_started);
        super::super::host_phases::add(
            super::super::host_phases::Phase::DevicePrepare,
            prepare_started,
        );

        // The bricks' forces summed into the nodes' on the device (lane
        // GPU3; the host's sums, bit for bit); each brick's volume
        // derivative only for the aggregates' vectors of the stiffness.
        // Lane GPU7: the Prony term's scaled fibre laws on the host before
        // the bricks are launched, so that the Prony laws follow the bricks
        // (and, for the positive stiffness, the bricks' positive part) on
        // the device's stream while the host makes the contact plan, as
        // they followed them after it before.
        if let (Some(plan), false) = (&self.prony, prony_fibres_on_device) {
            let host = Instant::now();
            let Some(term) = system
                .terms
                .get(plan.term)
                .and_then(|term| term.viscoelastic())
            else {
                return Err("the Prony term went missing".into());
            };
            prony_fibre_responses(term, plan, &stretch, &mut self.prony_fibre);
            HOST_NANOS.fetch_add(host.elapsed().as_nanos() as u64, Ordering::Relaxed);
            add_part(9, host);
        }
        mesh.bricks
            .launch_respond_summed(fibre_law, &self.coefficients, with_stiffness)
            .map_err(|error| error.to_string())?;
        // Lane GPU9: the aggregates' vectors from the volume derivatives,
        // on the device, for the assembly.
        if vectors_on_device {
            mesh.bricks
                .launch_vectors()
                .map_err(|error| error.to_string())?;
            DEVICE_VECTORS.fetch_add(1, Ordering::Relaxed);
        }
        // The positive stiffness: each brick's negative curvature removed
        // (`Solid::respond` and `Solid::add_responses` with
        // `Curvature::Positive`).
        if positive {
            mesh.bricks.positive().map_err(|error| error.to_string())?;
        }
        // The Prony laws' bricks, after the bricks' own (they add to their
        // blocks).
        if self.prony.is_some() {
            if prony_fibres_on_device {
                mesh.bricks
                    .launch_prony_device_fibres(with_stiffness, positive)
                    .map_err(|error| error.to_string())?;
                DEVICE_PRONY_FIBRES.fetch_add(1, Ordering::Relaxed);
            } else {
                mesh.bricks
                    .launch_prony(&self.prony_fibre, with_stiffness, positive)
                    .map_err(|error| error.to_string())?;
            }
        }
        // Lane GPU7: the viscosity's bricks, after the Prony laws' (they add
        // to the same blocks).
        if self.voigt.is_some() {
            mesh.bricks
                .launch_voigt(with_stiffness, curvature == super::Curvature::Exact)
                .map_err(|error| error.to_string())?;
        }
        // Lane GPU6: the contact plan on the host while the device forms
        // the bricks' responses (the stream orders the contact forces after
        // them; nothing here reads the responses).
        let contact_started = Instant::now();
        let contact = match (self.contacts.as_mut(), activity) {
            (Some(contacts), Some((energies, obstacle_active, tether_active, plane_active))) => {
                let plan_started = Instant::now();
                let planned = contacts.plan(
                    system,
                    &obstacle_active,
                    &tether_active,
                    &plane_active,
                    stiffness.as_deref(),
                );
                super::super::host_phases::add(
                    super::super::host_phases::Phase::ContactPlan,
                    plan_started,
                );
                let (plan, outside_keys) = planned?;
                let forces = mesh
                    .bricks
                    .contact_forces(&plan)
                    .map_err(|error| error.to_string())?
                    .to_vec();
                if let (Some(_), Some(pattern), true) = (
                    cover_margin(),
                    stiffness.as_deref(),
                    self.cover.is_none() && resident_wanted(),
                ) {
                    let started = Instant::now();
                    let near = mesh
                        .bricks
                        .contact_near()
                        .map_err(|error| error.to_string())?;
                    candidates = Some(contacts.candidate_keys(
                        system,
                        near.obstacle,
                        near.plane,
                        pattern,
                    )?);
                    add_part(5, started);
                }
                CONTACT_EVALUATIONS.fetch_add(1, Ordering::Relaxed);
                CONTACT_PRESSING.fetch_add(plan.items.len() as u64, Ordering::Relaxed);
                Some((energies, plan, forces, outside_keys))
            }
            _ => None,
        };
        add_part(0, contact_started);
        let fetch_started = Instant::now();
        let responses = mesh
            .bricks
            .fetch_respond_summed(
                with_stiffness && !mesh.aggregates.is_empty() && !vectors_on_device,
            )
            .map_err(|error| error.to_string())?;
        let brick_energy = responses.energy.to_vec();
        let node_forces = responses.gradient.to_vec();
        let dilatation = responses.dilatation.to_vec();
        if node_forces.len() != 3 * x.len() {
            return Err("the device's node forces have another length".into());
        }
        // Lane GPU9: a term's forces are added to the nodes on the device
        // when it has bricks there (without, the host adds nothing).
        let prony_summed = paths.node_sums && self.prony.is_some() && mesh.bricks.has_prony();
        let voigt_summed = paths.node_sums && self.voigt.is_some() && mesh.bricks.has_voigt();
        // The Prony laws' energies and forces, launched above.
        // Lane GPU9: with the node sums on the device only the energies
        // come back; the forces are added there (below).
        let prony = match &self.prony {
            Some(_) if prony_summed => {
                let energy = mesh
                    .bricks
                    .fetch_prony_energy()
                    .map_err(|error| error.to_string())?;
                Some((energy.to_vec(), Vec::new()))
            }
            Some(_) => {
                let out = mesh
                    .bricks
                    .fetch_prony()
                    .map_err(|error| error.to_string())?;
                Some((out.energy.to_vec(), out.gradient.to_vec()))
            }
            None => None,
        };
        // The viscosity's energies and forces; a brick whose start shape is
        // inverted at a point is reported as the CPU's term reports it.
        let voigt = match &self.voigt {
            Some(plan) => {
                let out = if voigt_summed {
                    mesh.bricks.fetch_voigt_energy()
                } else {
                    mesh.bricks.fetch_voigt()
                }
                .map_err(|error| error.to_string())?;
                if out.first_inverted.is_some() {
                    let Some(term) = system.terms.get(plan.term) else {
                        return Err("the viscous term went missing".into());
                    };
                    let mut scratch = vec![Vector3::zeros(); x.len()];
                    return match term.accumulate(x, &mut scratch, None, curvature) {
                        Err(error) => Ok(Err(error)),
                        Ok(_) => {
                            Err("the device found an inverted start shape the CPU does not".into())
                        }
                    };
                }
                VOIGT_EVALUATIONS.fetch_add(1, Ordering::Relaxed);
                Some((out.energy.to_vec(), out.gradient.to_vec()))
            }
            None => None,
        };
        add_part(10, fetch_started);
        let host = Instant::now();
        let sums_started = host;
        // The bricks' energies and forces, body by body in the order of the
        // bricks, as `add_brick_responses` adds them.
        let mut energy = 0.0;
        let mut gradient: Vec<Vector3<f64>> = node_forces
            .chunks_exact(3)
            .map(|force| Vector3::new(force[0], force[1], force[2]))
            .collect();
        let mut vectors = vec![0.0; 3 * mesh.vector_count];
        let mut next_aggregate = 0;
        let mut start = 0;
        for (body_index, body) in system.bodies.iter().enumerate() {
            let count = body.solid.elements().len();
            let mut body_energy = 0.0;
            for index in start..start + count {
                let brick = &mesh.refs[index];
                let weight = body.solid.weight(brick.element);
                let total_energy = brick_energy[index] + own_energy[index];
                body_energy += weight * total_energy;
            }
            // The body's aggregates: their energies, and the derivative of
            // each one's tissue volume at its nodes.
            while let Some(aggregate) = mesh.aggregates.get(next_aggregate) {
                if aggregate.body != body_index {
                    break;
                }
                body_energy += states[next_aggregate].0;
                if with_stiffness && !vectors_on_device {
                    for &member in &aggregate.members {
                        let element = mesh.refs[member].element;
                        let factor = body.solid.weight(element) * mesh.volumes[member];
                        let nodes = &body.solid.elements()[element].nodes;
                        for (a, node) in nodes.iter().enumerate() {
                            if let Ok(slot) = aggregate.nodes.binary_search(node) {
                                let at = 24 * member + 3 * a;
                                let place = 3 * (aggregate.first_vector + slot);
                                for axis in 0..3 {
                                    vectors[place + axis] += dilatation[at + axis] * factor;
                                }
                            }
                        }
                    }
                }
                next_aggregate += 1;
            }
            energy += body_energy;
            start += count;
        }
        // The other terms, as on the CPU, in groups side by side; the
        // Prony term's sums from the GPU in its place among them.
        let prony_term = self.prony.as_ref().map(|plan| plan.term);
        let voigt_term = self.voigt.as_ref().map(|plan| plan.term);
        let on_device: Vec<bool> = (0..system.terms.len())
            .map(|index| {
                Some(index) == prony_term
                    || Some(index) == voigt_term
                    || self
                        .contacts
                        .as_ref()
                        .is_some_and(|contacts| contacts.energy_slot[index].is_some())
            })
            .collect();
        let terms_started = Instant::now();
        let terms = match evaluate_terms(system, x, with_stiffness, curvature, &on_device) {
            Ok(terms) => terms,
            Err(error) => return Ok(Err(error)),
        };
        add_part(1, terms_started);
        // Lane GPU9: the terms whose forces the device adds to the nodes,
        // in the order of the terms; each round trip takes the running sum
        // up and adds one term's forces, or two when no group of the
        // host's terms is added between them.
        let mut summed: Vec<(usize, biomech_cuda::SummedTerm)> = Vec::new();
        if let (Some(index), true, Some(_)) = (voigt_term, voigt_summed, &voigt) {
            summed.push((index, biomech_cuda::SummedTerm::Viscosity));
        }
        if let (Some(index), true, Some(_)) = (prony_term, prony_summed, &prony) {
            summed.push((index, biomech_cuda::SummedTerm::Prony));
        }
        summed.sort_unstable_by_key(|&(index, _)| index);
        let mut next_summed = 0;
        let mut group = 0;
        for (index, term_energy) in terms.energies.iter().enumerate() {
            if summed
                .get(next_summed)
                .is_some_and(|&(first, _)| first == index)
            {
                let mut kinds = vec![summed[next_summed].1];
                if let Some(&(second, kind)) = summed.get(next_summed + 1) {
                    let between = terms.group_starts[group..]
                        .iter()
                        .any(|&start| index < start && start < second);
                    if !between {
                        kinds.push(kind);
                    }
                }
                next_summed += kinds.len();
                let running: Vec<f64> = gradient.iter().flat_map(|f| [f.x, f.y, f.z]).collect();
                let sums = mesh
                    .bricks
                    .term_node_sums(&running, &kinds)
                    .map_err(|error| error.to_string())?;
                for (place, force) in gradient.iter_mut().zip(sums.chunks_exact(3)) {
                    *place = Vector3::new(force[0], force[1], force[2]);
                }
                NODE_SUMS.fetch_add(1, Ordering::Relaxed);
                NODE_SUM_TERMS.fetch_add(kinds.len() as u64, Ordering::Relaxed);
            }
            if Some(index) == prony_term {
                if let (Some(plan), Some((prony_energy, prony_gradient))) = (&self.prony, &prony) {
                    let Some(term) = system.terms.get(index).and_then(|term| term.viscoelastic())
                    else {
                        return Err("the Prony term went missing".into());
                    };
                    let forces = (!prony_summed).then_some(&prony_gradient[..]);
                    energy += prony_sums(term, plan, prony_energy, forces, &mut gradient);
                }
                continue;
            }
            if Some(index) == voigt_term {
                if let (Some(plan), Some((voigt_energy, voigt_gradient))) = (&self.voigt, &voigt) {
                    let Some(term) = system.terms.get(index).and_then(|term| term.voigt()) else {
                        return Err("the viscous term went missing".into());
                    };
                    let forces = (!voigt_summed).then_some(&voigt_gradient[..]);
                    energy += voigt_sums(term, plan, voigt_energy, forces, &mut gradient);
                }
                continue;
            }
            if let (Some(contacts), Some((energies, _, _, _))) = (&self.contacts, &contact) {
                if let Some(slot) = contacts.energy_slot[index] {
                    energy += energies.get(slot).copied().unwrap_or(f64::NAN);
                    continue;
                }
            }
            if terms.group_starts.get(group) == Some(&index) {
                for (sum, part) in gradient.iter_mut().zip(&terms.gradients[group]) {
                    *sum += part;
                }
                group += 1;
            }
            energy += term_energy;
        }
        // The contact terms' forces after the host's terms'.
        if let Some((_, plan, forces, _)) = &contact {
            for (&node, force) in plan.force_rows.iter().zip(forces.chunks_exact(3)) {
                let place = gradient
                    .get_mut(node as usize)
                    .ok_or("a contact force's node is out of range")?;
                *place += Vector3::new(force[0], force[1], force[2]);
            }
        }
        super::super::host_phases::add(super::super::host_phases::Phase::DeviceSums, sums_started);
        if let Some(out) = stiffness {
            let full = system.full_pattern_ref();
            // The aggregates' one curvature each, clamped at zero for the
            // positive stiffness (`AggregateCurvature::add_to`).
            let curvature: Vec<f64> = states
                .iter()
                .map(|&(_, second)| if positive { second.max(0.0) } else { second })
                .collect();
            // The terms' blocks: those in the pattern are added on the GPU
            // before the reduction, the others spread here after it.
            let sort_started = Instant::now();
            let (slots, values, outside) = sort_blocks(full, &terms.blocks)?;
            add_part(2, sort_started);
            TERM_BLOCKS_INSIDE.fetch_add(slots.len() as u64, Ordering::Relaxed);
            let fits = self
                .pattern
                .as_ref()
                .is_some_and(|pattern| pattern.matches(out));
            if !fits || out.pattern_block_count() != mesh.bricks.reduced_blocks() {
                return Err("the search's matrix has another pattern".into());
            }
            // Lane GPU4: the contact terms' blocks over the unknowns; those
            // in the pattern wait on the device for the assembly, those
            // outside it join the host's (below).
            if contact.is_some() && mesh.contact_pattern_owner != self.owner {
                if self.contact_pattern.is_none() {
                    self.contact_pattern = Some(row_pattern(out)?);
                }
                if let Some((start, columns)) = &self.contact_pattern {
                    mesh.bricks
                        .set_contact_pattern(start, columns)
                        .map_err(|error| error.to_string())?;
                }
                mesh.contact_pattern_owner = self.owner;
            }
            let contact_keys = contact.as_ref().map(|(_, _, _, keys)| keys);
            if resident_wanted() {
                // Lane GPU3: the reduced matrix stays on the GPU. The
                // spread blocks that fall outside its pattern are kept here,
                // as before; those inside it are added there, each block's
                // parts in the order the host would add them.
                let spread_started = Instant::now();
                out.clear();
                SPREAD_BLOCKS.fetch_add(outside.len() as u64, Ordering::Relaxed);
                let order = SpreadOrder::new(&system.extension, &outside, out.node_count());
                let touched = spread_outside_only(&system.extension, &outside, &order, out);
                SPREAD_TOUCHED.fetch_add(touched.len() as u64, Ordering::Relaxed);
                SPREAD_EXTRA.fetch_add(out.extra_block_count() as u64, Ordering::Relaxed);
                add_part(3, spread_started);
                // The contact's blocks outside the pattern: kept on the GPU
                // with the host's terms' there added to them (lane GPU5),
                // else copied back and added after the host's, as GPU4 did.
                let contact_blocks_started = Instant::now();
                if let Some(keys) = contact_keys {
                    if outside_kept_wanted() && (!keys.is_empty() || out.extra_block_count() > 0) {
                        let host = out.take_host_extra();
                        let host_keys: Vec<(usize, usize)> =
                            host.iter().map(|(key, _)| *key).collect();
                        let known = self.merge.as_ref().is_some_and(|merged| {
                            (Arc::ptr_eq(&merged.contact, keys) || merged.contact == *keys)
                                && merged.host == host_keys
                        });
                        if !known {
                            self.merge = Some(merge_outside(host_keys, keys)?);
                        }
                        let Some(merged) = self.merge.as_ref() else {
                            return Err("no merge of the blocks outside the pattern".into());
                        };
                        let values: Vec<f64> = host
                            .iter()
                            .flat_map(|(_, block)| block.as_slice().iter().copied())
                            .collect();
                        let kept = mesh
                            .bricks
                            .contact_blocks_kept(biomech_cuda::OutsideMerge {
                                from_host: &merged.from_host,
                                from_device: &merged.from_device,
                                host: &values,
                            })
                            .map_err(|error| error.to_string())?;
                        if !out.keep_outside_on_device(Arc::clone(&merged.union), kept) {
                            return Err("the blocks outside the pattern do not fit".into());
                        }
                        OUTSIDE_ON_DEVICE.fetch_add(1, Ordering::Relaxed);
                    } else {
                        for (row, column, block) in contact_outside_blocks(&mut mesh.bricks, keys)?
                        {
                            out.add(row, column, &block);
                        }
                    }
                    CONTACT_OUTSIDE.fetch_add(keys.len() as u64, Ordering::Relaxed);
                }
                add_part(4, contact_blocks_started);
                // Lane GPU5: the system's covering places, its first
                // stiffness's candidates with the places it fills; every
                // matrix it assembles carries them for the analysis.
                if let Some(candidates) = candidates.take() {
                    let filled = out.extra_blocks();
                    let cover = super::super::sparse::sorted_union(&candidates, &filled);
                    COVER_CANDIDATES.fetch_add(candidates.len() as u64, Ordering::Relaxed);
                    COVER_MADE.fetch_add(1, Ordering::Relaxed);
                    self.cover = Some(Arc::new(cover));
                }
                if let Some(cover) = &self.cover {
                    out.set_cover(Arc::clone(cover));
                }
                if self
                    .scratch
                    .as_ref()
                    .is_none_or(|scratch| !pattern_fits(scratch, out))
                {
                    self.scratch = Some(system.stiffness_pattern());
                }
                let Some(scratch) = self.scratch.as_mut() else {
                    return Err("no scratch matrix".into());
                };
                HOST_NANOS.fetch_add(host.elapsed().as_nanos() as u64, Ordering::Relaxed);
                ASSEMBLIES.fetch_add(1, Ordering::Relaxed);
                // The touched reduced blocks come back, gain the parts that
                // fall in them one after another, as the host's copy of the
                // matrix would (`spread_outside`), and go back.
                let mut finish = |blocks: &mut [f64]| {
                    scratch.clear();
                    {
                        let pattern = scratch.pattern_blocks_mut();
                        for (slot, block) in touched.iter().zip(blocks.chunks_exact(9)) {
                            if let Some(place) = pattern.get_mut(*slot as usize) {
                                *place = nalgebra::Matrix3::from_column_slice(block);
                            }
                        }
                    }
                    spread_inside_only(&system.extension, &outside, &order, scratch);
                    let pattern = scratch.pattern_blocks();
                    for (slot, block) in touched.iter().zip(blocks.chunks_exact_mut(9)) {
                        if let Some(place) = pattern.get(*slot as usize) {
                            block.copy_from_slice(place.as_slice());
                        }
                    }
                };
                let kept = mesh
                    .bricks
                    .assemble_resident(
                        &curvature,
                        if vectors_on_device { &[] } else { &vectors },
                        &slots,
                        &values,
                        &touched,
                        &mut finish,
                    )
                    .map_err(|error| error.to_string())?;
                let host = Instant::now();
                if !out.keep_on_device(kept) {
                    return Err("the device's matrix has another size".into());
                }
                system.extension.carry(&mut gradient);
                HOST_NANOS.fetch_add(host.elapsed().as_nanos() as u64, Ordering::Relaxed);
                return Ok(Ok(Evaluation { energy, gradient }));
            }
            let contact_blocks_started = Instant::now();
            let contact_outside = match contact_keys {
                Some(keys) => {
                    CONTACT_OUTSIDE.fetch_add(keys.len() as u64, Ordering::Relaxed);
                    contact_outside_blocks(&mut mesh.bricks, keys)?
                }
                None => Vec::new(),
            };
            add_part(4, contact_blocks_started);
            HOST_NANOS.fetch_add(host.elapsed().as_nanos() as u64, Ordering::Relaxed);
            ASSEMBLIES.fetch_add(1, Ordering::Relaxed);
            mesh.bricks
                .assemble(
                    &curvature,
                    if vectors_on_device { &[] } else { &vectors },
                    &slots,
                    &values,
                    &mut self.reduced,
                )
                .map_err(|error| error.to_string())?;
            let host = Instant::now();
            out.clear();
            let copy = |(block, values): (&mut nalgebra::Matrix3<f64>, &[f64])| {
                block.as_mut_slice().copy_from_slice(values);
            };
            #[cfg(feature = "parallel")]
            {
                use rayon::prelude::*;
                out.pattern_blocks_mut()
                    .par_iter_mut()
                    .zip(self.reduced.par_chunks_exact(9))
                    .with_min_len(BLOCKS_PER_TASK)
                    .for_each(copy);
            }
            #[cfg(not(feature = "parallel"))]
            out.pattern_blocks_mut()
                .iter_mut()
                .zip(self.reduced.chunks_exact(9))
                .for_each(copy);
            spread_outside(&system.extension, &outside, out);
            for (row, column, block) in &contact_outside {
                out.add(*row, *column, block);
            }
            system.extension.carry(&mut gradient);
            HOST_NANOS.fetch_add(host.elapsed().as_nanos() as u64, Ordering::Relaxed);
        } else {
            system.extension.carry(&mut gradient);
            HOST_NANOS.fetch_add(host.elapsed().as_nanos() as u64, Ordering::Relaxed);
        }
        Ok(Ok(Evaluation { energy, gradient }))
    }
}

/// The contact terms' blocks for the plan last given (lane GPU4): those in
/// the pattern left on the device for the next assembly, those outside it
/// (at `keys`) copied back.
fn contact_outside_blocks(
    bricks: &mut biomech_cuda::Bricks,
    keys: &[(usize, usize)],
) -> Result<Vec<(usize, usize, nalgebra::Matrix3<f64>)>, String> {
    let blocks = bricks.contact_blocks().map_err(|error| error.to_string())?;
    if blocks.values.len() != 9 * keys.len() {
        return Err("the contact blocks are short".into());
    }
    Ok(keys
        .iter()
        .zip(blocks.values.chunks_exact(9))
        .map(|(&(row, column), values)| (row, column, nalgebra::Matrix3::from_column_slice(values)))
        .collect())
}

/// What the device makes of a system's contact terms at one shape (lane
/// GPU4; [`System::device_contact_parts`]).
#[derive(Clone, Debug, Default)]
pub struct DeviceContactParts {
    /// Each term's energy, by its index among the system's terms; `None`
    /// for a term the host evaluates.
    pub energies: Vec<Option<f64>>,
    /// The device's terms' force on each node, in the system's numbering.
    pub forces: Vec<Vector3<f64>>,
    /// Their blocks over the unknowns: row, column and value, in the order
    /// of the rows and columns.
    pub blocks: Vec<(usize, usize, nalgebra::Matrix3<f64>)>,
}

impl System<'_> {
    /// The contact terms the CUDA back end evaluates on the GPU (lane
    /// GPU4), evaluated there alone at `x` with `curvature`, for checks
    /// against each term's own [`EnergyTerm::accumulate`]. `Err` with a
    /// reason when the device cannot.
    pub fn device_contact_parts(
        &self,
        x: &[Vector3<f64>],
        curvature: super::Curvature,
    ) -> Result<DeviceContactParts, String> {
        let mut device = DeviceSystem::new(self)?;
        let Some(contacts) = device.contacts.as_mut() else {
            return Ok(DeviceContactParts {
                energies: vec![None; self.terms.len()],
                ..DeviceContactParts::default()
            });
        };
        let mut guard = device
            .mesh
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mesh: &mut Mesh = &mut guard;
        let positions: Vec<f64> = x.iter().flat_map(|p| [p.x, p.y, p.z]).collect();
        mesh.bricks
            .points(&positions)
            .map_err(|error| error.to_string())?;
        mesh.bricks
            .set_contacts(&contacts.set())
            .map_err(|error| error.to_string())?;
        mesh.contact_owner = device.owner;
        let activity = mesh
            .bricks
            .contact_activity(curvature == super::Curvature::Exact)
            .map_err(|error| error.to_string())?;
        let device_energies = activity.energies.to_vec();
        let pattern = self.stiffness_pattern();
        let (plan, keys) = contacts.plan(
            self,
            activity.obstacle_active,
            activity.tether_active,
            activity.plane_active,
            Some(&pattern),
        )?;
        let forces = mesh
            .bricks
            .contact_forces(&plan)
            .map_err(|error| error.to_string())?
            .to_vec();
        let (start, columns) = row_pattern(&pattern)?;
        mesh.bricks
            .set_contact_pattern(&start, &columns)
            .map_err(|error| error.to_string())?;
        mesh.contact_pattern_owner = device.owner;
        let mut blocks = Vec::new();
        {
            let outside = mesh
                .bricks
                .contact_blocks()
                .map_err(|error| error.to_string())?;
            for (&(row, column), values) in keys.iter().zip(outside.values.chunks_exact(9)) {
                blocks.push((row, column, nalgebra::Matrix3::from_column_slice(values)));
            }
        }
        let (slots, values) = mesh
            .bricks
            .contact_pending_blocks()
            .map_err(|error| error.to_string())?;
        let place: Vec<(usize, usize)> = (0..pattern.node_count())
            .flat_map(|row| {
                let (_, own) = pattern.row_pattern(row);
                own.iter()
                    .map(move |&column| (row, column))
                    .collect::<Vec<_>>()
            })
            .collect();
        for (slot, value) in slots.iter().zip(values.chunks_exact(9)) {
            let (row, column) = place[*slot as usize];
            blocks.push((row, column, nalgebra::Matrix3::from_column_slice(value)));
        }
        blocks.sort_by_key(|&(row, column, _)| (row, column));
        let mut all_forces = vec![Vector3::zeros(); x.len()];
        for (&node, force) in plan.force_rows.iter().zip(forces.chunks_exact(3)) {
            all_forces[node as usize] = Vector3::new(force[0], force[1], force[2]);
        }
        Ok(DeviceContactParts {
            energies: contacts
                .energy_slot
                .iter()
                .map(|slot| slot.and_then(|slot| device_energies.get(slot).copied()))
                .collect(),
            forces: all_forces,
            blocks,
        })
    }
}

/// Whether `a` and `b` have one pattern.
fn pattern_fits(a: &BlockMatrix, b: &BlockMatrix) -> bool {
    a.pattern_block_count() == b.pattern_block_count() && a.pattern().matches(b)
}

/// Rows of the full matrix given to one task while the reduction's parts
/// are found ([`reduction_parts`]).
const ROWS_PER_TASK: usize = 128;

/// How each block of `reduced` is made from the blocks of `full`
/// (`Eᵀ K E`, `E` the map `extension` gives), in compressed rows: block `s`
/// is `Σ weights[p] · full block sources[p]` over `p` in `start[s] ..
/// start[s + 1]`. The same parts, in the same order, as
/// [`super::super::extension::Extension::reduction`] finds them (the full
/// matrix's blocks in the order of its slots, each spread over its row's
/// and column's unknowns in turn); found here on several threads, rows in
/// bands, and sorted by block keeping that order.
fn reduction_parts(
    full: &BlockMatrix,
    reduced: &BlockMatrix,
    extension: &super::super::extension::Extension,
) -> Result<Parts, String> {
    let rows = full.node_count();
    let band = |first: usize| -> Result<Band, String> {
        let mut parts = Vec::new();
        for row in first..(first + ROWS_PER_TASK).min(rows) {
            let (start, columns) = full.row_pattern(row);
            let (targets, row_weights, row_count) = extension.targets(row);
            for (offset, &column) in columns.iter().enumerate() {
                let source = u32::try_from(start + offset).map_err(|_| "too many blocks")?;
                let (columns_to, column_weights, column_count) = extension.targets(column);
                for a in 0..row_count {
                    for b in 0..column_count {
                        let slot = reduced
                            .slot(targets[a], columns_to[b])
                            .ok_or("the reduction has parts outside its pattern")?;
                        parts.push((
                            u32::try_from(slot).map_err(|_| "too many blocks")?,
                            source,
                            row_weights[a] * column_weights[b],
                        ));
                    }
                }
            }
        }
        Ok(parts)
    };
    let firsts: Vec<usize> = (0..rows).step_by(ROWS_PER_TASK).collect();
    #[cfg(feature = "parallel")]
    let bands: Vec<Result<Band, String>> = {
        use rayon::prelude::*;
        firsts.par_iter().map(|&first| band(first)).collect()
    };
    #[cfg(not(feature = "parallel"))]
    let bands: Vec<Result<Band, String>> = firsts.iter().map(|&first| band(first)).collect();
    let bands = bands.into_iter().collect::<Result<Vec<_>, _>>()?;
    let slots = reduced.pattern_block_count();
    let mut start = vec![0_u32; slots + 1];
    for &(slot, _, _) in bands.iter().flatten() {
        start[slot as usize + 1] += 1;
    }
    for slot in 0..slots {
        start[slot + 1] = start[slot + 1]
            .checked_add(start[slot])
            .ok_or("too many parts")?;
    }
    let total = start[slots] as usize;
    let mut sources = vec![0_u32; total];
    let mut weights = vec![0.0; total];
    let mut next = start.clone();
    for &(slot, source, weight) in bands.iter().flatten() {
        let place = next[slot as usize] as usize;
        sources[place] = source;
        weights[place] = weight;
        next[slot as usize] += 1;
    }
    Ok((start, sources, weights))
}

/// Bands of the reduced matrix's rows the terms' blocks outside the
/// pattern are spread over, side by side.
const SPREAD_BANDS: usize = 64;

/// Adds `blocks` (outside the full pattern, in the order of rows and
/// columns) to the reduced matrix `out`, each spread over the unknowns its
/// row and column stand for as [`super::super::extension::Extension`]
/// spreads them; in bands of rows side by side (each block's parts in the
/// order the blocks come), as the CPU's reduction does.
fn spread_outside(
    extension: &super::super::extension::Extension,
    blocks: &[Entry],
    out: &mut BlockMatrix,
) {
    #[cfg(feature = "parallel")]
    {
        // Each block's rows of the reduced matrix (the unknowns its row
        // stands for), sorted by row keeping the order of the blocks and of
        // their rows: a band then visits only its own rows' parts, in the
        // order in which the plain spread adds them, so each block of the
        // result is the same sum (instead of every band reading every
        // block: 64 bands over 60-100 thousand contact blocks took 20 ms
        // of an assembly).
        let rows = out.node_count();
        let mut counts = vec![0_usize; rows + 1];
        for (row, _, _) in blocks {
            let (targets, _, count) = extension.targets(*row);
            for &target in &targets[..count] {
                if let Some(slot) = counts.get_mut(target + 1) {
                    *slot += 1;
                }
            }
        }
        for row in 0..rows {
            counts[row + 1] += counts[row];
        }
        let mut next = counts.clone();
        let mut parts = vec![(0_usize, 0_usize); counts[rows]];
        for (index, (row, _, _)) in blocks.iter().enumerate() {
            let (targets, _, count) = extension.targets(*row);
            for (a, &target) in targets[..count].iter().enumerate() {
                if let Some(place) = next.get_mut(target) {
                    if let Some(part) = parts.get_mut(*place) {
                        *part = (index, a);
                    }
                    *place += 1;
                }
            }
        }
        let done = out.add_in_bands(SPREAD_BANDS, |band| {
            let range = band.rows();
            let (Some(&first), Some(&last)) = (counts.get(range.start), counts.get(range.end))
            else {
                return;
            };
            for &(index, a) in &parts[first..last] {
                let (row, column, block) = &blocks[index];
                let (targets, row_weights, _) = extension.targets(*row);
                let (columns, column_weights, column_count) = extension.targets(*column);
                for b in 0..column_count {
                    band.add(
                        targets[a],
                        columns[b],
                        &(block * (row_weights[a] * column_weights[b])),
                    );
                }
            }
        });
        if done.is_some() {
            return;
        }
    }
    for (row, column, block) in blocks {
        extension.spread(*row, *column, block, out);
    }
}

/// The order [`spread_outside`] spreads blocks in: each block's target
/// rows sorted by row, keeping the order of the blocks and of their rows,
/// so that a band of rows visits its own parts in the order of the plain
/// spread (lane GPU3; built once for both passes of a resident matrix).
struct SpreadOrder {
    counts: Vec<usize>,
    order: Vec<(usize, usize)>,
}

impl SpreadOrder {
    fn new(extension: &super::super::extension::Extension, blocks: &[Entry], rows: usize) -> Self {
        let mut counts = vec![0_usize; rows + 1];
        for (row, _, _) in blocks {
            let (targets, _, count) = extension.targets(*row);
            for &target in &targets[..count] {
                if let Some(slot) = counts.get_mut(target + 1) {
                    *slot += 1;
                }
            }
        }
        for row in 0..rows {
            counts[row + 1] += counts[row];
        }
        let mut next = counts.clone();
        let mut order = vec![(0_usize, 0_usize); counts[rows]];
        for (index, (row, _, _)) in blocks.iter().enumerate() {
            let (targets, _, count) = extension.targets(*row);
            for (a, &target) in targets[..count].iter().enumerate() {
                if let Some(place) = next.get_mut(target) {
                    if let Some(part) = order.get_mut(*place) {
                        *part = (index, a);
                    }
                    *place += 1;
                }
            }
        }
        Self { counts, order }
    }

    /// The parts (block, row target) of the rows `rows`.
    fn parts(&self, rows: std::ops::Range<usize>) -> &[(usize, usize)] {
        match (self.counts.get(rows.start), self.counts.get(rows.end)) {
            (Some(&first), Some(&last)) => &self.order[first..last],
            _ => &[],
        }
    }
}

/// The first of the two passes of [`spread_outside`] for a matrix kept on
/// the GPU (lane GPU3): the parts that fall outside `out`'s pattern are
/// added to `out` (extra blocks, exactly as [`spread_outside`] adds them);
/// the slots of those inside it are returned, in increasing order, each
/// once. `out` must hold no blocks outside its pattern.
fn spread_outside_only(
    extension: &super::super::extension::Extension,
    blocks: &[Entry],
    order: &SpreadOrder,
    out: &mut BlockMatrix,
) -> Vec<u32> {
    #[cfg(feature = "parallel")]
    {
        type BandSlots = (usize, Vec<u32>);
        let found: Mutex<Vec<BandSlots>> = Mutex::new(Vec::new());
        let done = out.add_in_bands(SPREAD_BANDS, |band| {
            let range = band.rows();
            let mut own = Vec::new();
            for &(index, a) in order.parts(range.clone()) {
                let (row, column, block) = &blocks[index];
                let (targets, row_weights, _) = extension.targets(*row);
                let (columns, column_weights, column_count) = extension.targets(*column);
                for b in 0..column_count {
                    match band.slot(targets[a], columns[b]) {
                        Some(slot) => own.push(slot as u32),
                        None => band.add(
                            targets[a],
                            columns[b],
                            &(block * (row_weights[a] * column_weights[b])),
                        ),
                    }
                }
            }
            if !own.is_empty() {
                own.sort_unstable();
                own.dedup();
                found
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .push((range.start, own));
            }
        });
        if done.is_some() {
            let mut bands = found
                .into_inner()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            // Bands hold disjoint, increasing ranges of slots.
            bands.sort_by_key(|(first, _)| *first);
            return bands.into_iter().flat_map(|(_, own)| own).collect();
        }
    }
    let _ = order;
    let mut touched = Vec::new();
    for (row, column, block) in blocks {
        let (targets, row_weights, row_count) = extension.targets(*row);
        let (columns, column_weights, column_count) = extension.targets(*column);
        for a in 0..row_count {
            for b in 0..column_count {
                match out.slot(targets[a], columns[b]) {
                    Some(slot) => touched.push(slot as u32),
                    None => out.add(
                        targets[a],
                        columns[b],
                        &(block * (row_weights[a] * column_weights[b])),
                    ),
                }
            }
        }
    }
    touched.sort_unstable();
    touched.dedup();
    touched
}

/// The second pass: the parts that fall inside the pattern of `matrix`
/// (which holds no blocks outside it) added to its blocks, each block's
/// parts in the order [`spread_outside`] adds them; the parts outside it
/// are left out (the first pass added them).
fn spread_inside_only(
    extension: &super::super::extension::Extension,
    blocks: &[Entry],
    order: &SpreadOrder,
    matrix: &mut BlockMatrix,
) {
    #[cfg(feature = "parallel")]
    {
        let done = matrix.add_in_bands(SPREAD_BANDS, |band| {
            for &(index, a) in order.parts(band.rows()) {
                let (row, column, block) = &blocks[index];
                let (targets, row_weights, _) = extension.targets(*row);
                let (columns, column_weights, column_count) = extension.targets(*column);
                for b in 0..column_count {
                    if band.slot(targets[a], columns[b]).is_some() {
                        band.add(
                            targets[a],
                            columns[b],
                            &(block * (row_weights[a] * column_weights[b])),
                        );
                    }
                }
            }
        });
        if done.is_some() {
            return;
        }
    }
    let _ = order;
    for (row, column, block) in blocks {
        let (targets, row_weights, row_count) = extension.targets(*row);
        let (columns, column_weights, column_count) = extension.targets(*column);
        for a in 0..row_count {
            for b in 0..column_count {
                if matrix.slot(targets[a], columns[b]).is_some() {
                    matrix.add(
                        targets[a],
                        columns[b],
                        &(block * (row_weights[a] * column_weights[b])),
                    );
                }
            }
        }
    }
}

/// The terms' blocks spread on the host for matrices kept on the GPU, and
/// the reduced blocks they touched, over the process (lane GPU3).
static SPREAD_TOUCHED: AtomicU64 = AtomicU64::new(0);
static SPREAD_BLOCKS: AtomicU64 = AtomicU64::new(0);
/// Evaluations whose contact terms ran on the device, the items that
/// pressed in them, and their blocks outside the pattern (lane GPU4).
static CONTACT_EVALUATIONS: AtomicU64 = AtomicU64::new(0);
static CONTACT_PRESSING: AtomicU64 = AtomicU64::new(0);
static CONTACT_OUTSIDE: AtomicU64 = AtomicU64::new(0);

/// The pattern of `matrix` as row starts and columns.
fn row_pattern(matrix: &BlockMatrix) -> Result<(Vec<u32>, Vec<u32>), String> {
    let rows = matrix.node_count();
    let mut start = Vec::with_capacity(rows + 1);
    let mut columns = Vec::with_capacity(matrix.pattern_block_count());
    start.push(0_u32);
    let to_u32 =
        |value: usize| u32::try_from(value).map_err(|_| "the pattern is too large".to_owned());
    for row in 0..rows {
        let (_, own) = matrix.row_pattern(row);
        for &column in own {
            columns.push(to_u32(column)?);
        }
        start.push(to_u32(columns.len())?);
    }
    Ok((start, columns))
}

/// Evaluations whose fibre laws ran on the device (lane GPU3).
static DEVICE_LAWS: AtomicU64 = AtomicU64::new(0);
/// The terms' blocks inside the full pattern, added on the device.
static TERM_BLOCKS_INSIDE: AtomicU64 = AtomicU64::new(0);

/// `KENOMA_CUDA_TERM_PROFILE=1`: each kind of term the host evaluates is
/// timed and its new blocks counted (lane GPU4; it changes no result).
fn term_profile_wanted() -> bool {
    static WANTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WANTED.get_or_init(|| {
        std::env::var("KENOMA_CUDA_TERM_PROFILE").is_ok_and(|value| value.trim() == "1")
    })
}

/// Per kind of term: evaluations, nanoseconds, blocks it added outside a
/// group's diagonal (a block another term of its group made first is not
/// counted).
type TermProfile = std::collections::BTreeMap<&'static str, [u64; 3]>;

fn term_profile() -> &'static Mutex<TermProfile> {
    static PROFILE: std::sync::OnceLock<Mutex<TermProfile>> = std::sync::OnceLock::new();
    PROFILE.get_or_init(|| Mutex::new(TermProfile::new()))
}

fn record_term(kind: &'static str, started: Instant, blocks: usize) {
    let nanos = started.elapsed().as_nanos() as u64;
    let mut profile = term_profile()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let entry = profile.entry(kind).or_insert([0; 3]);
    entry[0] += 1;
    entry[1] += nanos;
    entry[2] += blocks as u64;
}

/// The profile of the host's terms so far (`KENOMA_CUDA_TERM_PROFILE`),
/// a line per kind; empty when not asked for.
fn term_work() -> String {
    let profile = term_profile()
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    profile
        .iter()
        .map(|(kind, [count, nanos, blocks])| {
            format!(
                "  host term {kind}: {count} evaluations, {:.2} s, {blocks} new blocks\n",
                *nanos as f64 * 1e-9
            )
        })
        .collect::<String>()
}

/// Blocks in the pattern (slots and values) and outside it.
type Sorted = (Vec<u32>, Vec<f64>, Vec<Entry>);

/// Blocks sorted, keeping their order, by one task.
const BLOCKS_PER_TASK: usize = 2048;

/// `blocks` split into those in `full`'s pattern (their slots, and their
/// values, 9 each, column major) and the others, each in its order.
fn sort_blocks(full: &BlockMatrix, blocks: &[Entry]) -> Result<Sorted, String> {
    let sort = |chunk: &[Entry]| -> Result<Sorted, String> {
        let mut sorted: Sorted = (Vec::new(), Vec::new(), Vec::new());
        for (row, column, block) in chunk {
            match full.slot(*row, *column) {
                Some(slot) => {
                    sorted
                        .0
                        .push(u32::try_from(slot).map_err(|_| "too many blocks")?);
                    sorted.1.extend_from_slice(block.as_slice());
                }
                None => sorted.2.push((*row, *column, *block)),
            }
        }
        Ok(sorted)
    };
    #[cfg(feature = "parallel")]
    let parts: Vec<Result<Sorted, String>> = {
        use rayon::prelude::*;
        blocks.par_chunks(BLOCKS_PER_TASK).map(sort).collect()
    };
    #[cfg(not(feature = "parallel"))]
    let parts: Vec<Result<Sorted, String>> = blocks.chunks(BLOCKS_PER_TASK).map(sort).collect();
    let mut all: Sorted = (Vec::new(), Vec::new(), Vec::new());
    for part in parts {
        let (slots, values, outside) = part?;
        all.0.extend(slots);
        all.1.extend(values);
        all.2.extend(outside);
    }
    Ok(all)
}

/// A block of a matrix: its row, its column and its value.
type Entry = (usize, usize, nalgebra::Matrix3<f64>);

/// Bands of rows the groups' blocks are summed in, side by side.
const MERGE_BANDS: usize = 64;

/// The sum of several lists of blocks (each in the order of rows and
/// columns, each block once), each block's parts added in the order of the
/// lists; in the order of rows and columns. Formed in bands of rows side by
/// side.
fn merge_blocks(lists: &[Vec<Entry>], rows: usize) -> Vec<Entry> {
    let size = rows.div_ceil(MERGE_BANDS).max(1);
    let band = |first: usize| -> Vec<Entry> {
        let last = first + size;
        let mut parts: Vec<Entry> = Vec::new();
        for list in lists {
            let from = list.partition_point(|&(row, _, _)| row < first);
            let to = list.partition_point(|&(row, _, _)| row < last);
            parts.extend_from_slice(&list[from..to]);
        }
        // A stable sort keeps each block's parts in the order of the lists.
        parts.sort_by_key(|&(row, column, _)| (row, column));
        let mut out: Vec<Entry> = Vec::with_capacity(parts.len());
        for (row, column, block) in parts {
            match out.last_mut() {
                Some(last) if last.0 == row && last.1 == column => last.2 += block,
                _ => out.push((row, column, block)),
            }
        }
        out
    };
    let firsts: Vec<usize> = (0..rows).step_by(size).collect();
    #[cfg(feature = "parallel")]
    let bands: Vec<Vec<Entry>> = {
        use rayon::prelude::*;
        firsts.par_iter().map(|&first| band(first)).collect()
    };
    #[cfg(not(feature = "parallel"))]
    let bands: Vec<Vec<Entry>> = firsts.iter().map(|&first| band(first)).collect();
    bands.into_iter().flatten().collect()
}

/// The host's terms' results ([`evaluate_terms`]).
struct TermSums {
    /// Each term's energy, in the order of the terms (zero for the Prony
    /// term the GPU evaluates).
    energies: Vec<f64>,
    /// The index of each group's first term, and each group's forces.
    group_starts: Vec<usize>,
    gradients: Vec<Vec<Vector3<f64>>>,
    /// Their blocks, each `(row, column)` once, summed group by group, in
    /// the order of rows and columns.
    blocks: Vec<Entry>,
}

/// Every term but `skip` evaluated at `x`, in groups side by side (the
/// terms dealt to them in turn; each group's terms one after another, as
/// the CPU adds them), each group into forces and, when asked, blocks of
/// its own.
fn evaluate_terms(
    system: &System<'_>,
    x: &[Vector3<f64>],
    with_stiffness: bool,
    curvature: super::Curvature,
    skip: &[bool],
) -> Result<TermSums, SolidError> {
    let count = system.terms.len();
    let indices: Vec<usize> = (0..count)
        .filter(|&index| !skip.get(index).copied().unwrap_or(false))
        .collect();
    #[cfg(feature = "parallel")]
    let threads = rayon::current_num_threads();
    #[cfg(not(feature = "parallel"))]
    let threads = 1;
    let groups = (threads * TERM_GROUPS_PER_THREAD).clamp(1, indices.len().max(1));
    // The terms dealt to the groups in turn, so that runs of similar terms
    // (the pairs' contacts) are shared among them; each group's terms in
    // their order, and the groups' first terms in increasing order.
    let mut dealt: Vec<Vec<usize>> = vec![Vec::new(); groups];
    for (place, &index) in indices.iter().enumerate() {
        dealt[place % groups].push(index);
    }
    dealt.retain(|group| !group.is_empty());
    let chunks: Vec<&[usize]> = dealt.iter().map(Vec::as_slice).collect();
    type Group = (Vec<(usize, f64)>, Vec<Vector3<f64>>, Vec<Entry>);
    // Each group's matrix: every node's own block in its pattern, the rest
    // kept apart.
    let template = with_stiffness.then(|| BlockMatrix::for_elements::<[usize; 0]>(x.len(), &[]));
    let evaluate = |chunk: &&[usize]| -> Result<Group, SolidError> {
        let mut gradient = vec![Vector3::zeros(); x.len()];
        let mut matrix = template.clone();
        let mut energies = Vec::with_capacity(chunk.len());
        let profile = term_profile_wanted();
        for &index in chunk.iter() {
            let term: &dyn EnergyTerm = system.terms[index];
            let started = profile.then(Instant::now);
            let before = matrix.as_ref().map_or(0, BlockMatrix::extra_block_count);
            let value = term.accumulate(x, &mut gradient, matrix.as_mut(), curvature)?;
            if let Some(started) = started {
                let after = matrix.as_ref().map_or(0, BlockMatrix::extra_block_count);
                record_term(term.kind(), started, after.saturating_sub(before));
            }
            energies.push((index, value));
        }
        // The group's blocks no term left zero, in the order of their rows
        // and columns. (A zero block a term touched outside the pattern is
        // left out too: the CPU's matrix holds it, with nothing in it; the
        // factorisation's pattern differs by it, its values do not.)
        let mut entries: Vec<Entry> = match &matrix {
            Some(matrix) => matrix
                .blocks()
                .filter(|(_, _, block)| block.iter().any(|&value| value != 0.0))
                .map(|(row, column, block)| (row, column, *block))
                .collect(),
            None => Vec::new(),
        };
        entries.sort_unstable_by_key(|&(row, column, _)| (row, column));
        Ok((energies, gradient, entries))
    };
    #[cfg(feature = "parallel")]
    let results: Vec<Result<Group, SolidError>> = {
        use rayon::prelude::*;
        chunks.par_iter().map(evaluate).collect()
    };
    #[cfg(not(feature = "parallel"))]
    let results: Vec<Result<Group, SolidError>> = chunks.iter().map(evaluate).collect();
    let mut sums = TermSums {
        energies: vec![0.0; count],
        group_starts: Vec::with_capacity(results.len()),
        gradients: Vec::with_capacity(results.len()),
        blocks: Vec::new(),
    };
    let mut lists = Vec::with_capacity(results.len());
    for (chunk, result) in chunks.iter().zip(results) {
        let (energies, gradient, entries) = result?;
        for (index, value) in energies {
            sums.energies[index] = value;
        }
        sums.group_starts
            .push(chunk.first().copied().unwrap_or(count));
        sums.gradients.push(gradient);
        lists.push(entries);
    }
    sums.blocks = merge_blocks(&lists, x.len());
    Ok(sums)
}

/// The Prony laws' plan for `system` on `bricks`: `None` when the system
/// has no Prony term, or when its term's bodies are not the system's own
/// bodies (its term is then evaluated on the host).
/// The Prony laws of a system's bricks as the GPU takes them
/// ([`biomech_cuda::Bricks::set_prony`]).
struct PronyLaws {
    flags: Vec<i32>,
    values: Vec<f64>,
    units: Vec<f64>,
    volumes: Vec<f64>,
    history: Vec<f64>,
    /// Lane GPU9: `(node, 8 b + a)` in the order [`prony_sums`] adds the
    /// bricks' forces; per brick whether it has fibre branches and the
    /// step's scale, per point the linear term ([`prony_fibre_responses`]'s
    /// numbers).
    sums: Vec<(usize, u32)>,
    branched: Vec<i32>,
    scale: Vec<f64>,
    linear: Vec<f64>,
}

/// Every brick without Prony laws (a system without the term).
fn clear_prony(bricks: &mut biomech_cuda::Bricks) -> Result<(), biomech_cuda::CudaError> {
    let count = bricks.brick_count();
    bricks.set_prony(
        &vec![0; count],
        &vec![0.0; 4 * count],
        &vec![0.0; 3 * count],
        &vec![0.0; 8 * count],
        &vec![0.0; 72 * count],
    )
}

fn prony_plan(system: &System<'_>) -> Result<Option<(PronyPlan, PronyLaws)>, String> {
    let found: Vec<(usize, &Viscoelastic<'_>)> = system
        .terms
        .iter()
        .enumerate()
        .filter_map(|(index, term)| term.viscoelastic().map(|term| (index, term)))
        .collect();
    let [(index, term)] = found.as_slice() else {
        return Ok(None);
    };
    let count: usize = system
        .bodies
        .iter()
        .map(|body| body.solid.elements().len())
        .sum();
    let mut flags = vec![0_i32; count];
    let mut values = vec![0.0; 4 * count];
    let mut units = vec![0.0; 3 * count];
    let mut point_volumes = vec![0.0; 8 * count];
    let mut history = vec![0.0; 72 * count];
    let mut sums = Vec::with_capacity(8 * count);
    let mut branched = vec![0_i32; count];
    let mut scale = vec![0.0; count];
    let mut linear = vec![0.0; 8 * count];
    let mut bodies = Vec::new();
    // The system's index of each body's first brick.
    let mut firsts = Vec::with_capacity(system.bodies.len());
    let mut first = 0;
    for body in &system.bodies {
        firsts.push(first);
        first += body.solid.elements().len();
    }
    for part in &term.bodies {
        let Some(body) = system
            .bodies
            .iter()
            .position(|body| body.offset == part.offset && std::ptr::eq(body.solid, part.solid))
        else {
            return Ok(None);
        };
        let solid = part.solid;
        let elements = solid.elements();
        if !part.law.valid(elements.len()) {
            // The CPU's term reports this; it is evaluated there.
            return Ok(None);
        }
        let (matrix_scale, branch_scale, matrix_history, fibre_scale, fibre_linear) =
            part.step.parts();
        let start = firsts[body];
        bodies.push((body, start));
        for (index, element) in elements.iter().enumerate() {
            let reference = part.law.matrix_reference[index];
            let modulus = part.law.fibre_modulus[index];
            if reference == 0.0 && modulus == 0.0 {
                continue;
            }
            let at = start + index;
            for (a, &node) in element.nodes.iter().enumerate() {
                let corner = u32::try_from(8 * at + a).map_err(|_| "too many corners")?;
                sums.push((node + part.offset, corner));
            }
            let (_, material) = solid.brick_and_material(index);
            if part.law.fibre.is_some() && modulus > 0.0 && material.fibre_law.is_some() {
                branched[at] = 1;
                scale[at] = fibre_scale;
                for g in 0..8 {
                    linear[8 * at + g] = fibre_linear.get(8 * index + g).copied().unwrap_or(0.0);
                }
            }
            let mut flag = 0;
            if let (Some(law), true) = (&part.law.matrix, reference > 0.0) {
                flag |= 1;
                if law.branches == BranchStrain::Green {
                    flag |= 2;
                }
                values[4 * at] = reference * matrix_scale;
                values[4 * at + 1] = law.shape.transverse_ratio;
                values[4 * at + 2] = reference * branch_scale;
            }
            if part.law.fibre.is_some() && modulus > 0.0 && material.fibre_law.is_some() {
                flag |= 4;
            }
            let norm = element.fibre.norm();
            if norm > 0.0 && norm.is_finite() {
                flag |= 8;
                let unit = element.fibre / norm;
                units[3 * at..3 * at + 3].copy_from_slice(unit.as_slice());
            }
            // A brick with neither part contributes nothing (the CPU skips
            // it too).
            if flag & 5 == 0 {
                continue;
            }
            flags[at] = flag;
            point_volumes[8 * at..8 * at + 8].copy_from_slice(&solid.point_volumes(index));
            for g in 0..8 {
                let h = matrix_history
                    .get(8 * index + g)
                    .copied()
                    .unwrap_or_default();
                // Row-major.
                for i in 0..3 {
                    for j in 0..3 {
                        history[9 * (8 * at + g) + 3 * i + j] = h[(i, j)];
                    }
                }
            }
        }
    }
    Ok(Some((
        PronyPlan {
            term: *index,
            bodies,
        },
        PronyLaws {
            flags,
            values,
            units,
            volumes: point_volumes,
            history,
            sums,
            branched,
            scale,
            linear,
        },
    )))
}

/// The scaled fibre law of the Prony term's fibre branches at each Gauss
/// point of its bricks with fibre branches (as `ViscoelasticBody::brick`
/// gives it to `isochoric_response`), at the point's isochoric fibre
/// stretch.
fn prony_fibre_responses(
    term: &Viscoelastic<'_>,
    plan: &PronyPlan,
    stretch: &[f64],
    out: &mut [f64],
) {
    out.fill(0.0);
    for (part, &(_, start)) in term.bodies.iter().zip(&plan.bodies) {
        let (_, _, _, fibre_scale, fibre_linear) = part.step.parts();
        let solid = part.solid;
        for index in 0..solid.elements().len() {
            if !(part.law.fibre.is_some() && part.law.fibre_modulus[index] > 0.0) {
                continue;
            }
            let (_, material) = solid.brick_and_material(index);
            let Some(law) = material.fibre_law.as_deref() else {
                continue;
            };
            let at = start + index;
            for g in 0..8 {
                let scaled = Scaled {
                    law,
                    scale: fibre_scale,
                    linear: fibre_linear.get(8 * index + g).copied().unwrap_or(0.0),
                };
                let response = scaled.response(stretch[8 * at + g], 0.0);
                out[3 * (8 * at + g)] = response.energy;
                out[3 * (8 * at + g) + 1] = response.stress;
                out[3 * (8 * at + g) + 2] = response.stiffness;
            }
        }
    }
}

/// The system's Kelvin–Voigt viscosity term on the device (lane GPU7): its
/// index among the system's terms, and each of its bodies' system index
/// and first brick.
struct VoigtPlan {
    term: usize,
    bodies: Vec<(usize, usize)>,
}

/// The viscosity's data for [`biomech_cuda::Bricks::set_voigt`], over
/// every brick of the system.
struct VoigtLaws {
    viscosity: Vec<f64>,
    volumes: Vec<f64>,
    rates: Vec<f64>,
    shifts: Vec<f64>,
    start: Vec<f64>,
    geometric: bool,
    /// Lane GPU9: `(node, 8 b + a)` in the order [`voigt_sums`] adds the
    /// bricks' forces.
    sums: Vec<(usize, u32)>,
}

/// `KENOMA_CUDA_VOIGT=off` keeps the viscosity on the host (lane GPU7).
pub(super) const VOIGT_VARIABLE: &str = "KENOMA_CUDA_VOIGT";

fn voigt_wanted() -> bool {
    static WANTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WANTED.get_or_init(|| {
        !std::env::var(VOIGT_VARIABLE).is_ok_and(|value| value.trim().eq_ignore_ascii_case("off"))
    })
}

/// The system's one viscosity term as the device takes it, or `None` (no
/// such term, more than one, `KENOMA_CUDA_VOIGT=off`, or data the CPU's
/// term would report as wrong, which it then reports).
fn voigt_plan(system: &System<'_>) -> Result<Option<(VoigtPlan, VoigtLaws)>, String> {
    if !voigt_wanted() {
        return Ok(None);
    }
    let found: Vec<(usize, &super::super::viscosity::Voigt<'_>)> = system
        .terms
        .iter()
        .enumerate()
        .filter_map(|(index, term)| term.voigt().map(|term| (index, term)))
        .collect();
    let [(index, term)] = found.as_slice() else {
        return Ok(None);
    };
    if term.start.len() != system.node_count()
        || !(term.time_step.is_finite() && term.time_step > 0.0)
    {
        return Ok(None);
    }
    let count: usize = system
        .bodies
        .iter()
        .map(|body| body.solid.elements().len())
        .sum();
    let mut laws = VoigtLaws {
        viscosity: vec![0.0; count],
        volumes: vec![0.0; 8 * count],
        rates: vec![0.0; 8 * count],
        shifts: vec![0.0; 72 * count],
        start: term.start.iter().flat_map(|p| [p.x, p.y, p.z]).collect(),
        geometric: term.geometric,
        sums: Vec::new(),
    };
    let mut firsts = Vec::with_capacity(system.bodies.len());
    let mut first = 0;
    for body in &system.bodies {
        firsts.push(first);
        first += body.solid.elements().len();
    }
    let mut bodies = Vec::new();
    for part in &term.bodies {
        let Some(body) = system
            .bodies
            .iter()
            .position(|body| body.offset == part.offset && std::ptr::eq(body.solid, part.solid))
        else {
            return Ok(None);
        };
        let elements = part.solid.elements();
        if part.viscosities.len() != elements.len()
            || part
                .rates
                .is_some_and(|rates| rates.len() != elements.len())
        {
            return Ok(None);
        }
        let start = firsts[body];
        bodies.push((body, start));
        for (index, element) in elements.iter().enumerate() {
            let viscosity = part.viscosities[index];
            if viscosity == 0.0 {
                continue;
            }
            let at = start + index;
            for (a, &node) in element.nodes.iter().enumerate() {
                let corner = u32::try_from(8 * at + a).map_err(|_| "too many corners")?;
                laws.sums.push((node + part.offset, corner));
            }
            laws.viscosity[at] = viscosity;
            laws.volumes[8 * at..8 * at + 8].copy_from_slice(&part.solid.point_volumes(index));
            for (g, (k, shift)) in term.point_rates(part, index).into_iter().enumerate() {
                let p = 8 * at + g;
                laws.rates[p] = k;
                for row in 0..3 {
                    for column in 0..3 {
                        laws.shifts[9 * p + 3 * row + column] = shift[(row, column)];
                    }
                }
            }
        }
    }
    Ok(Some((
        VoigtPlan {
            term: *index,
            bodies,
        },
        laws,
    )))
}

/// Adds the viscosity's forces to `gradient` from each brick's (as the
/// CPU's term adds them: body by body, brick by brick) and returns its
/// energy.
fn voigt_sums(
    term: &super::super::viscosity::Voigt<'_>,
    plan: &VoigtPlan,
    energies: &[f64],
    forces: Option<&[f64]>,
    gradient: &mut [Vector3<f64>],
) -> f64 {
    let mut energy = 0.0;
    for (part, &(_, start)) in term.bodies.iter().zip(&plan.bodies) {
        for (index, element) in part.solid.elements().iter().enumerate() {
            if part.viscosities[index] == 0.0 {
                continue;
            }
            let at = start + index;
            energy += energies[at];
            // Lane GPU9: without forces they were added on the device.
            let Some(forces) = forces else {
                continue;
            };
            for (a, &node) in element.nodes.iter().enumerate() {
                let place = 24 * at + 3 * a;
                gradient[node + part.offset] +=
                    Vector3::new(forces[place], forces[place + 1], forces[place + 2]);
            }
        }
    }
    energy
}

/// Adds the Prony term's forces to `gradient` from each brick's (as the
/// CPU's term adds them: body by body, brick by brick) and returns its
/// energy.
fn prony_sums(
    term: &Viscoelastic<'_>,
    plan: &PronyPlan,
    energies: &[f64],
    forces: Option<&[f64]>,
    gradient: &mut [Vector3<f64>],
) -> f64 {
    let mut energy = 0.0;
    for (part, &(_, start)) in term.bodies.iter().zip(&plan.bodies) {
        for (index, element) in part.solid.elements().iter().enumerate() {
            if part.law.matrix_reference[index] == 0.0 && part.law.fibre_modulus[index] == 0.0 {
                continue;
            }
            let at = start + index;
            energy += energies[at];
            // Lane GPU9: without forces they were added on the device.
            let Some(forces) = forces else {
                continue;
            };
            for (a, &node) in element.nodes.iter().enumerate() {
                let place = 24 * at + 3 * a;
                gradient[node + part.offset] +=
                    Vector3::new(forces[place], forces[place + 1], forces[place + 2]);
            }
        }
    }
    energy
}

/// Whether the fibre laws may run on the device (lane GPU3):
/// `KENOMA_CUDA_FIBRES=off` keeps them on the host, as lane GPU2 did.
fn laws_wanted() -> bool {
    static WANTED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *WANTED.get_or_init(|| {
        std::env::var("KENOMA_CUDA_FIBRES").map_or(true, |value| {
            !matches!(
                value.trim().to_ascii_lowercase().as_str(),
                "off" | "0" | "no"
            )
        })
    })
}

/// Each brick's fibre law as the device takes it (kind and
/// `biomech_cuda::FIBRE_PARAMETERS` numbers), or `None` when a brick's law
/// has no device form.
fn device_laws(system: &System<'_>, refs: &[BrickRef]) -> Option<(Vec<i32>, Vec<f64>)> {
    let width = biomech_cuda::FIBRE_PARAMETERS;
    let mut kinds = vec![0_i32; refs.len()];
    let mut parameters = vec![0.0; width * refs.len()];
    for (index, brick) in refs.iter().enumerate() {
        let body = system.bodies.get(brick.body)?;
        let (_, material) = body.solid.brick_and_material(brick.element);
        let Some(law) = material.fibre_law.as_deref() else {
            continue;
        };
        let place = &mut parameters[width * index..width * (index + 1)];
        match law.device_law()? {
            super::super::material::DeviceFibreLaw::Belly(values) => {
                kinds[index] = 1;
                place[..values.len()].copy_from_slice(&values);
            }
            super::super::material::DeviceFibreLaw::Tendon(values) => {
                kinds[index] = 2;
                place[..values.len()].copy_from_slice(&values);
            }
            super::super::material::DeviceFibreLaw::ToeLinearTendon(values) => {
                kinds[index] = 3;
                place[..values.len()].copy_from_slice(&values);
            }
        }
    }
    Some((kinds, parameters))
}

/// The fibre laws' inputs for the device: each brick's activation (as
/// [`fibre_responses`] reads it) and time step (0 without a fibre
/// history), and each point's stretch at the step's start (empty when no
/// body has a history).
fn law_inputs(system: &System<'_>, refs: &[BrickRef]) -> (Vec<f64>, Vec<f64>, Vec<f64>) {
    let mut activation = vec![0.0; refs.len()];
    let mut steps = vec![0.0; refs.len()];
    let stepped = system.bodies.iter().any(|body| body.history.is_some());
    let mut previous = if stepped {
        vec![1.0; 8 * refs.len()]
    } else {
        Vec::new()
    };
    for (index, brick) in refs.iter().enumerate() {
        let body = &system.bodies[brick.body];
        let element = &body.solid.elements()[brick.element];
        activation[index] = body
            .activations
            .get(element.activation_group)
            .copied()
            .unwrap_or(0.0);
        if let Some(history) = body.history {
            steps[index] = history.time_step();
            if let Some(stretches) = history.stretches().get(brick.element) {
                previous[8 * index..8 * index + 8].copy_from_slice(&stretches[..8]);
            }
        }
    }
    (activation, steps, previous)
}

/// The fibre law's energy, stress and stiffness at each Gauss point of
/// each brick with fibres, at its isochoric fibre stretch, over the time
/// step of its body's fibre history when it has one (as
/// [`super::super::material::OverStep`] gives them to the CPU's element).
fn fibre_responses(system: &System<'_>, refs: &[BrickRef], stretch: &[f64], out: &mut [f64]) {
    let respond = |(index, slot): (usize, &mut [f64])| {
        let Some(brick) = refs.get(index) else {
            return;
        };
        let body = &system.bodies[brick.body];
        let element = &body.solid.elements()[brick.element];
        let (_, material) = body.solid.brick_and_material(brick.element);
        let Some(law) = material.fibre_law.as_deref() else {
            slot.fill(0.0);
            return;
        };
        let activation = body
            .activations
            .get(element.activation_group)
            .copied()
            .unwrap_or(0.0);
        for g in 0..8 {
            let lambda = stretch[8 * index + g];
            let response: FibreResponse = match body.history {
                Some(history) => law.response_over_step(
                    lambda,
                    activation,
                    history.stretches()[brick.element][g],
                    history.time_step(),
                ),
                None => (law as &dyn FibreLaw).response(lambda, activation),
            };
            slot[3 * g] = response.energy;
            slot[3 * g + 1] = response.stress;
            slot[3 * g + 2] = response.stiffness;
        }
    };
    #[cfg(feature = "parallel")]
    {
        use rayon::prelude::*;
        out.par_chunks_mut(24)
            .enumerate()
            .with_min_len(64)
            .for_each(respond);
    }
    #[cfg(not(feature = "parallel"))]
    out.chunks_mut(24).enumerate().for_each(respond);
}

#[cfg(test)]
mod tests {
    use nalgebra::Vector3;

    use super::super::super::extension::{Extension, TiedNode};
    use super::super::super::solid::{Material, Solid};
    use super::super::System;
    use super::reduction_parts;

    /// The GPU's plan of the reduction holds the CPU's reduction's parts,
    /// in its order, with its weights, bit for bit.
    #[test]
    fn the_reduction_plan_is_the_cpus_reduction() -> Result<(), Box<dyn std::error::Error>> {
        let solid = Solid::block(
            Vector3::zeros(),
            Vector3::new(0.03, 0.02, 0.02),
            [6, 4, 4],
            Material {
                shear_modulus: 1000.0,
                bulk_modulus: 1e5,
                fibre_law: None,
            },
            Vector3::z(),
        )?;
        let count = solid.node_count();
        // Tie the nodes of the face x = 0 to the corners of the cube beside
        // them, with uneven weights.
        let index = |i: usize, j: usize, k: usize| i + 7 * (j + 5 * k);
        let mut tied = Vec::new();
        for k in 0..4 {
            for j in 0..4 {
                let masters = std::array::from_fn(|corner| {
                    index(
                        1 + (corner & 1),
                        j + ((corner >> 1) & 1),
                        k + ((corner >> 2) & 1),
                    )
                });
                let mut weights = [0.1; 8];
                weights[0] = 0.3;
                weights[7] = 0.0;
                weights[6] = 0.2;
                tied.push(TiedNode {
                    node: index(0, j, k),
                    masters,
                    weights,
                });
            }
        }
        let solid = solid.with_extension(Extension::new(count, tied)?)?;
        let activations = [0.0];
        let mut system = System::new();
        system.add_body(&solid, &activations, None);
        let (start, sources, weights) = reduction_parts(
            system.full_pattern_ref(),
            system.reduced_pattern(),
            &system.extension,
        )?;
        let (cpu_start, cpu_sources, cpu_weights) = system.reduction().parts();
        assert!(cpu_start
            .iter()
            .map(|&value| value as u32)
            .eq(start.iter().copied()));
        assert_eq!(cpu_sources, &sources[..]);
        assert!(cpu_weights
            .iter()
            .zip(&weights)
            .all(|(a, b)| a.to_bits() == b.to_bits()));
        assert_eq!(cpu_weights.len(), weights.len());
        // Given to the CPU, the plan reduces a matrix as the CPU's own
        // reduction does, bit for bit.
        let full = system.full_pattern_ref();
        let reduced = system.reduced_pattern();
        let plan = super::super::super::extension::Reduction::from_parts(
            full, reduced, &start, sources, weights,
        )
        .ok_or("the plan does not fit")?;
        let mut matrix = full.clone();
        for (slot, block) in matrix.pattern_blocks_mut().iter_mut().enumerate() {
            *block = nalgebra::Matrix3::from_fn(|i, j| ((slot * 7 + i * 3 + j) % 13) as f64 - 6.5);
        }
        let (mut a, mut b) = (reduced.clone(), reduced.clone());
        system
            .reduction()
            .reduce(&system.extension, &matrix, &mut a);
        plan.reduce(&system.extension, &matrix, &mut b);
        assert!(a
            .blocks()
            .zip(b.blocks())
            .all(|(p, q)| p.0 == q.0 && p.1 == q.1 && p.2 == q.2));
        Ok(())
    }
}
