//! A [`System`]'s bricks evaluated and its stiffness assembled on the GPU
//! (feature `cuda`, [`super::backend::SolverBackend::Cuda`]; lane GPU2).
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
//!   stiffness;
//! - **the volume laws.** Each brick's mean volume ratio comes from the
//!   device's volume ratios at its Gauss points; the host forms each
//!   brick's or aggregate's pressure and curvature exactly as
//!   [`Solid::add_responses`] does and gives the device each brick's two
//!   coefficients;
//! - **the forces' sum** over the bricks, in the CPU's order, from each
//!   brick's force (24 numbers) the device returns;
//! - **every other energy term** ([`EnergyTerm`]), evaluated as on the CPU
//!   into a matrix of its own over every node, whose blocks are added on the
//!   device before the reduction; their blocks outside the pattern (contact
//!   between bodies) are spread on the host, as [`Reduction::reduce`] does.
//!
//! The reduced matrix is copied back into the [`BlockMatrix`] the search
//! holds, so the search, the factorisation and every diagnostic see the
//! same matrix as before. What differs from the CPU is the order of a few
//! sums (each brick's own sums are formed in the CPU's order; the bricks'
//! blocks are summed before the aggregates' and the terms' blocks rather
//! than body by body) and the last digits of `pow`, `sqrt` and division on
//! the device: rounding only (`tests/tissue_cuda_bricks.rs`).
//!
//! Only the exact stiffness is assembled here ([`Curvature::Exact`]); the
//! positive stiffness, which removes each brick's negative curvature by an
//! eigendecomposition, is rare in the searches (about one iteration in a
//! hundred) and is formed on the CPU. The bricks' own stiffnesses are
//! therefore not kept ([`KeptStiffness`]): [`System::positive_stiffness`]
//! finds them missing and evaluates the system on the CPU.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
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
            !matches!(value.trim().to_ascii_lowercase().as_str(), "off" | "0" | "no")
        })
    })
}

static HOST_NANOS: AtomicU64 = AtomicU64::new(0);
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
    format!(
        "device bricks: evaluations {} ({} with the stiffness), set-ups {} in {:.2} s; \
         points {} in {:.2} s, responses {} in {:.2} s, assemblies {} in {:.2} s; \
         host's share (laws, sums, terms) {:.2} s",
        read(&EVALUATIONS),
        read(&ASSEMBLIES),
        read(&BUILDS),
        read(&BUILD_NANOS) as f64 * 1e-9,
        points.0,
        points.1,
        respond.0,
        respond.1,
        assemble.0,
        assemble.1,
        read(&HOST_NANOS) as f64 * 1e-9,
    )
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

/// An aggregate of bricks sharing one volume law ([`Solid::with_aggregates`]).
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

/// The device's copy of a system's bricks and the host's working memory.
pub(super) struct DeviceSystem {
    bricks: biomech_cuda::Bricks,
    refs: Vec<BrickRef>,
    /// Each brick's corners, in the system's numbering.
    corner_nodes: Vec<[u32; 8]>,
    /// Whether the matrix's plan is on the device ([`Self::ensure_plan`]).
    planned: bool,
    /// Each brick's volume (its Gauss points' volumes times their shares,
    /// summed in order) and its Gauss points' volumes.
    volumes: Vec<f64>,
    weights: Vec<[f64; 8]>,
    aggregates: Vec<Aggregate>,
    vector_count: usize,
    /// The pattern of the matrix the search holds, when no node is tied
    /// (with tied nodes the reduction knows its pattern).
    pattern: Option<Pattern>,
    /// The Prony laws' term evaluated on the GPU, if the system has one.
    prony: Option<PronyPlan>,
    /// Working memory.
    fibre_law: Vec<f64>,
    prony_fibre: Vec<f64>,
    coefficients: Vec<f64>,
    reduced: Vec<f64>,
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
    pub(super) fn device_wanted(
        &self,
        curvature: super::Curvature,
        stiffness: bool,
        keep: bool,
    ) -> bool {
        if super::super::backend::selected() != super::super::backend::SolverBackend::Cuda
            || !assembly_wanted()
        {
            return false;
        }
        if stiffness && !keep && curvature != super::Curvature::Exact {
            return false;
        }
        let free = 3 * (self.node_count - self.extension.tied().len());
        free >= super::super::backend::cuda_min_unknowns() && !self.bodies.is_empty()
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
        keep: Option<&mut [KeptBricks]>,
    ) -> Option<Result<Evaluation, SolidError>> {
        let device = self.device()?;
        let mut device = device.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        match device.evaluate(self, x, stiffness) {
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
        let device = biomech_cuda::device().map_err(|error| error.to_string())?;
        let t0 = Instant::now();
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
                    *shared.get_mut(member).ok_or("an aggregate's brick is missing")? =
                        aggregates.len();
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
                    nodes.push(
                        u32::try_from(node + body.offset).map_err(|_| "too many nodes")?,
                    );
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
        super::super::tmpprof::add("B: mesh lists", t0);
        let t0 = Instant::now();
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
        super::super::tmpprof::add("B: upload", t0);
        let t0 = Instant::now();
        let prony = prony_plan(system, &mut bricks)?;
        super::super::tmpprof::add("B: prony", t0);
        let count = refs.len();
        Ok(Self {
            reduced: Vec::new(),
            bricks,
            refs,
            corner_nodes,
            planned: false,
            volumes,
            weights: point_weights,
            aggregates,
            vector_count,
            pattern: None,
            prony,
            fibre_law: vec![0.0; 24 * count],
            prony_fibre: vec![0.0; 24 * count],
            coefficients: vec![0.0; 2 * count],
        })
    }

    /// Works out and uploads the plan of the system's matrix (which block
    /// is made of which parts, and its reduction), once, when the stiffness
    /// is first wanted.
    fn ensure_plan(&mut self, system: &System<'_>) -> Result<(), String> {
        if self.planned {
            return Ok(());
        }
        let t0 = Instant::now();
        let full = system.full_pattern_ref();
        super::super::tmpprof::add("B: full pattern", t0);
        let t0 = Instant::now();
        let reduction = (!system.extension.is_empty()).then(|| system.reduction());
        super::super::tmpprof::add("B: reduction", t0);
        let t0 = Instant::now();
        let (reduce_start, reduce_sources, reduce_weights) = match reduction {
            Some(reduction) => {
                if !reduction.outside_is_empty() {
                    return Err("the reduction has parts outside its pattern".into());
                }
                let (start, sources, weights) = reduction.parts();
                (
                    start
                        .iter()
                        .map(|&value| u32::try_from(value).map_err(|_| "too many parts"))
                        .collect::<Result<Vec<_>, _>>()?,
                    sources.to_vec(),
                    weights.to_vec(),
                )
            }
            // No tied nodes: the reduced matrix is the full one, each block
            // its own single part.
            None => {
                let count = full.pattern_block_count();
                let identity: Vec<u32> = (0..count)
                    .map(|slot| u32::try_from(slot).map_err(|_| "too many blocks"))
                    .collect::<Result<_, _>>()?;
                let mut start = identity.clone();
                start.push(u32::try_from(count).map_err(|_| "too many blocks")?);
                (start, identity, vec![1.0; count])
            }
        };


        // Which brick blocks make each block of the full matrix, in the
        // order of the bodies and their bricks.
        let slots = full.pattern_block_count();
        let mut counts = vec![0_u32; slots + 1];
        let mut targets = Vec::with_capacity(64 * self.refs.len());
        for corners in &self.corner_nodes {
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
        for (group, aggregate) in self.aggregates.iter().enumerate() {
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

        super::super::tmpprof::add("B: plan lists", t0);
        let t0 = Instant::now();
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
        self.bricks
            .set_plan(&plan)
            .map_err(|error| error.to_string())?;
        super::super::tmpprof::add("B: plan upload", t0);
        self.reduced = vec![0.0; 9 * self.bricks.reduced_blocks()];
        self.pattern = system.extension.is_empty().then(|| full.pattern());
        self.planned = true;
        Ok(())
    }

    /// The system's energy and gradient at `x` and, when asked, its reduced
    /// exact stiffness; `Err` with a reason when the GPU failed.
    fn evaluate(
        &mut self,
        system: &System<'_>,
        x: &[Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
    ) -> Result<Result<Evaluation, SolidError>, String> {
        let with_stiffness = stiffness.is_some();
        let mut lap = super::super::tmpprof::Lap::new(if with_stiffness { "DK: " } else { "DF: " });
        if with_stiffness {
            let started = Instant::now();
            self.ensure_plan(system)?;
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
        let points = self
            .bricks
            .points(&positions)
            .map_err(|error| error.to_string())?;
        lap.mark("points");
        let host = Instant::now();
        if let Some(first) = points.first_inverted {
            let brick = self.refs.get(first).ok_or("an inverted brick out of range")?;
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
        let stretch = points.stretch.to_vec();
        fibre_responses(system, &self.refs, &stretch, &mut self.fibre_law);
        let theta: Vec<f64> = self
            .weights
            .iter()
            .zip(&self.volumes)
            .zip(jacobian.chunks_exact(8))
            .map(|((weights, volume), j)| {
                let mut current = 0.0;
                for (weight, j) in weights.iter().zip(j) {
                    current += weight * j;
                }
                current / volume
            })
            .collect();
        // Each aggregate's pressure and curvature, as `add_responses` forms
        // them.
        let mut shares = vec![0.0; self.refs.len()];
        let mut states = Vec::with_capacity(self.aggregates.len());
        for aggregate in &self.aggregates {
            let solid = system.bodies[aggregate.body].solid;
            let (mut current, mut reference) = (0.0, 0.0);
            for &member in &aggregate.members {
                let element = self.refs[member].element;
                let volume = solid.weight(element) * self.volumes[member];
                reference += volume;
                current += volume * theta[member];
            }
            let theta_a = current / reference;
            let log_theta = theta_a.ln();
            let kappa = aggregate.bulk_modulus;
            let pressure = kappa * log_theta / theta_a;
            let second = kappa * (1.0 - log_theta) / (theta_a * theta_a);
            for &member in &aggregate.members {
                shares[member] = pressure * self.volumes[member];
            }
            states.push((
                reference * 0.5 * kappa * log_theta * log_theta,
                second / reference,
            ));
        }
        // Each brick's volume law: its stiffness gains `alpha dθ dθᵀ +
        // beta ∇²θ` and its force `beta dθ`; its energy `own`.
        let mut own_energy = vec![0.0; self.refs.len()];
        for (index, brick) in self.refs.iter().enumerate() {
            let (alpha, beta) = match brick.volume {
                VolumeLaw::Own(kappa) => {
                    let volume = self.volumes[index];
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
        lap.mark("host laws");
        HOST_NANOS.fetch_add(host.elapsed().as_nanos() as u64, Ordering::Relaxed);

        let responses = self
            .bricks
            .respond(&self.fibre_law, &self.coefficients, with_stiffness)
            .map_err(|error| error.to_string())?;
        let brick_energy = responses.energy.to_vec();
        let brick_gradient = responses.gradient.to_vec();
        let dilatation = responses.dilatation.to_vec();
        lap.mark("respond");
        // The Prony laws' bricks, after the bricks' own (they add to their
        // blocks).
        let prony = match &self.prony {
            Some(plan) => {
                let host = Instant::now();
                let Some(term) = system.terms.get(plan.term).and_then(|term| term.viscoelastic())
                else {
                    return Err("the Prony term went missing".into());
                };
                prony_fibre_responses(term, plan, &stretch, &mut self.prony_fibre);
                HOST_NANOS.fetch_add(host.elapsed().as_nanos() as u64, Ordering::Relaxed);
                let out = self
                    .bricks
                    .prony(&self.prony_fibre, with_stiffness)
                    .map_err(|error| error.to_string())?;
                Some((out.energy.to_vec(), out.gradient.to_vec()))
            }
            None => None,
        };
        let host = Instant::now();
        lap.mark("prony");
        // The bricks' energies and forces, body by body in the order of the
        // bricks, as `add_brick_responses` adds them.
        let mut energy = 0.0;
        let mut gradient = vec![Vector3::zeros(); x.len()];
        let mut vectors = vec![0.0; 3 * self.vector_count];
        let mut next_aggregate = 0;
        let mut start = 0;
        for (body_index, body) in system.bodies.iter().enumerate() {
            let count = body.solid.elements().len();
            let mut body_energy = 0.0;
            for index in start..start + count {
                let brick = &self.refs[index];
                let weight = body.solid.weight(brick.element);
                let beta = self.coefficients[2 * index + 1];
                let total_energy = brick_energy[index] + own_energy[index];
                body_energy += weight * total_energy;
                let element = &body.solid.elements()[brick.element];
                for (a, &node) in element.nodes.iter().enumerate() {
                    let at = 24 * index + 3 * a;
                    let force = Vector3::new(
                        brick_gradient[at],
                        brick_gradient[at + 1],
                        brick_gradient[at + 2],
                    );
                    let change = Vector3::new(dilatation[at], dilatation[at + 1], dilatation[at + 2]);
                    let total = force + change * beta;
                    gradient[node + body.offset] += total * weight;
                }
            }
            // The body's aggregates: their energies, and the derivative of
            // each one's tissue volume at its nodes.
            while let Some(aggregate) = self.aggregates.get(next_aggregate) {
                if aggregate.body != body_index {
                    break;
                }
                body_energy += states[next_aggregate].0;
                if with_stiffness {
                    for &member in &aggregate.members {
                        let element = self.refs[member].element;
                        let factor = body.solid.weight(element) * self.volumes[member];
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
        lap.mark("brick sums");
        let terms = match evaluate_terms(system, x, with_stiffness, prony_term) {
            Ok(terms) => terms,
            Err(error) => return Ok(Err(error)),
        };
        let mut group = 0;
        for (index, term_energy) in terms.energies.iter().enumerate() {
            if Some(index) == prony_term {
                if let (Some(plan), Some((prony_energy, prony_gradient))) = (&self.prony, &prony) {
                    let Some(term) = system.terms.get(index).and_then(|term| term.viscoelastic())
                    else {
                        return Err("the Prony term went missing".into());
                    };
                    energy += prony_sums(term, plan, prony_energy, prony_gradient, &mut gradient);
                }
                continue;
            }
            if terms.group_starts.get(group) == Some(&index) {
                for (sum, part) in gradient.iter_mut().zip(&terms.gradients[group]) {
                    *sum += part;
                }
                group += 1;
            }
            energy += term_energy;
        }
        lap.mark("terms");
        if let Some(out) = stiffness {
            let full = system.full_pattern_ref();
            let curvature: Vec<f64> = states.iter().map(|&(_, second)| second).collect();
            // The terms' blocks: those in the pattern are added on the GPU
            // before the reduction, the others spread here after it.
            let mut slots = Vec::new();
            let mut values = Vec::new();
            let mut outside = Vec::new();
            for (row, column, block) in terms.blocks.iter() {
                match full.slot(*row, *column) {
                    Some(slot) => {
                        slots.push(u32::try_from(slot).map_err(|_| "too many blocks")?);
                        values.extend_from_slice(block.as_slice());
                    }
                    None => outside.push((*row, *column, *block)),
                }
            }
            HOST_NANOS.fetch_add(host.elapsed().as_nanos() as u64, Ordering::Relaxed);
            ASSEMBLIES.fetch_add(1, Ordering::Relaxed);
            lap.mark("slots");
            self.bricks
                .assemble(&curvature, &vectors, &slots, &values, &mut self.reduced)
                .map_err(|error| error.to_string())?;
            lap.mark("assemble");
            let host = Instant::now();
            let fits = match &self.pattern {
                Some(pattern) => pattern.matches(out),
                None => system.reduction().fits(full, out),
            };
            if !fits || out.pattern_block_count() != self.bricks.reduced_blocks() {
                return Err("the search's matrix has another pattern".into());
            }
            out.clear();
            for (block, values) in out
                .pattern_blocks_mut()
                .iter_mut()
                .zip(self.reduced.chunks_exact(9))
            {
                block.as_mut_slice().copy_from_slice(values);
            }
            for (row, column, block) in &outside {
                if system.extension.is_empty() {
                    out.add(*row, *column, block);
                } else {
                    system.extension.spread(*row, *column, block, out);
                }
            }
            system.extension.carry(&mut gradient);
            HOST_NANOS.fetch_add(host.elapsed().as_nanos() as u64, Ordering::Relaxed);
        } else {
            lap.mark("copy back");
            system.extension.carry(&mut gradient);
            HOST_NANOS.fetch_add(host.elapsed().as_nanos() as u64, Ordering::Relaxed);
        }
        Ok(Ok(Evaluation { energy, gradient }))
    }
}

/// The host's terms' results ([`evaluate_terms`]).
struct TermSums {
    /// Each term's energy, in the order of the terms (zero for the Prony
    /// term the GPU evaluates).
    energies: Vec<f64>,
    /// The index of each group's first term, and each group's forces.
    group_starts: Vec<usize>,
    gradients: Vec<Vec<Vector3<f64>>>,
    /// Their blocks, each `(row, column)` once, summed group by group.
    blocks: Vec<(usize, usize, nalgebra::Matrix3<f64>)>,
}

/// Every term but `skip` evaluated at `x`, in contiguous groups side by
/// side (each group's terms one after another, as the CPU adds them), each
/// group into forces and, when asked, blocks of its own.
fn evaluate_terms(
    system: &System<'_>,
    x: &[Vector3<f64>],
    with_stiffness: bool,
    skip: Option<usize>,
) -> Result<TermSums, SolidError> {
    let count = system.terms.len();
    let indices: Vec<usize> = (0..count).filter(|&index| Some(index) != skip).collect();
    #[cfg(feature = "parallel")]
    let threads = rayon::current_num_threads();
    #[cfg(not(feature = "parallel"))]
    let threads = 1;
    let groups = (threads * TERM_GROUPS_PER_THREAD).clamp(1, indices.len().max(1));
    let size = indices.len().div_ceil(groups).max(1);
    let chunks: Vec<&[usize]> = indices.chunks(size).collect();
    type Group = (Vec<(usize, f64)>, Vec<Vector3<f64>>, Option<BlockMatrix>);
    let evaluate = |chunk: &&[usize]| -> Result<Group, SolidError> {
        let mut gradient = vec![Vector3::zeros(); x.len()];
        let mut matrix =
            with_stiffness.then(|| BlockMatrix::for_elements::<[usize; 0]>(x.len(), &[]));
        let mut energies = Vec::with_capacity(chunk.len());
        for &index in chunk.iter() {
            let term: &dyn EnergyTerm = system.terms[index];
            let value = term.accumulate(
                x,
                &mut gradient,
                matrix.as_mut(),
                super::super::solid::Curvature::Exact,
            )?;
            energies.push((index, value));
        }
        Ok((energies, gradient, matrix))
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
    let mut place: std::collections::HashMap<(usize, usize), usize> =
        std::collections::HashMap::new();
    for (chunk, result) in chunks.iter().zip(results) {
        let (energies, gradient, matrix) = result?;
        for (index, value) in energies {
            sums.energies[index] = value;
        }
        sums.group_starts.push(chunk.first().copied().unwrap_or(count));
        sums.gradients.push(gradient);
        if let Some(matrix) = matrix {
            // Every node's own block is in the group matrix's pattern; the
            // rest are its blocks outside it. Blocks no term touched are
            // zero and left out.
            for (row, column, block) in matrix.blocks() {
                if block.iter().all(|&value| value == 0.0) {
                    continue;
                }
                match place.get(&(row, column)) {
                    Some(&at) => sums.blocks[at].2 += block,
                    None => {
                        place.insert((row, column), sums.blocks.len());
                        sums.blocks.push((row, column, *block));
                    }
                }
            }
        }
    }
    Ok(sums)
}

/// The Prony laws' plan for `system` on `bricks`: `None` when the system
/// has no Prony term, or when its term's bodies are not the system's own
/// bodies (its term is then evaluated on the host).
fn prony_plan(
    system: &System<'_>,
    bricks: &mut biomech_cuda::Bricks,
) -> Result<Option<PronyPlan>, String> {
    let found: Vec<(usize, &Viscoelastic<'_>)> = system
        .terms
        .iter()
        .enumerate()
        .filter_map(|(index, term)| term.viscoelastic().map(|term| (index, term)))
        .collect();
    let [(index, term)] = found.as_slice() else {
        return Ok(None);
    };
    let count = bricks.brick_count();
    let mut flags = vec![0_i32; count];
    let mut values = vec![0.0; 4 * count];
    let mut units = vec![0.0; 3 * count];
    let mut point_volumes = vec![0.0; 8 * count];
    let mut history = vec![0.0; 72 * count];
    let mut bodies = Vec::new();
    // The system's index of each body's first brick.
    let mut firsts = Vec::with_capacity(system.bodies.len());
    let mut first = 0;
    for body in &system.bodies {
        firsts.push(first);
        first += body.solid.elements().len();
    }
    for part in &term.bodies {
        let Some(body) = system.bodies.iter().position(|body| {
            body.offset == part.offset && std::ptr::eq(body.solid, part.solid)
        }) else {
            return Ok(None);
        };
        let solid = part.solid;
        let elements = solid.elements();
        if !part.law.valid(elements.len()) {
            // The CPU's term reports this; it is evaluated there.
            return Ok(None);
        }
        let (matrix_scale, branch_scale, matrix_history, _, _) = part.step.parts();
        let start = firsts[body];
        bodies.push((body, start));
        for (index, element) in elements.iter().enumerate() {
            let reference = part.law.matrix_reference[index];
            let modulus = part.law.fibre_modulus[index];
            if reference == 0.0 && modulus == 0.0 {
                continue;
            }
            let at = start + index;
            let (_, material) = solid.brick_and_material(index);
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
    bricks
        .set_prony(&flags, &values, &units, &point_volumes, &history)
        .map_err(|error| error.to_string())?;
    Ok(Some(PronyPlan {
        term: *index,
        bodies,
    }))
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

/// Adds the Prony term's forces to `gradient` from each brick's (as the
/// CPU's term adds them: body by body, brick by brick) and returns its
/// energy.
fn prony_sums(
    term: &Viscoelastic<'_>,
    plan: &PronyPlan,
    energies: &[f64],
    forces: &[f64],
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
            for (a, &node) in element.nodes.iter().enumerate() {
                let place = 24 * at + 3 * a;
                gradient[node + part.offset] +=
                    Vector3::new(forces[place], forces[place + 1], forces[place + 2]);
            }
        }
    }
    energy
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
