//! The bricks evaluated and the stiffness assembled on the GPU (feature
//! `cuda`, lane GPU2) against the CPU's: the same system evaluated on each
//! back end gives the same energy, forces and reduced stiffness to rounding.
//!
//! The system is a round bar on a fine lattice whose outer nodes are tied
//! (so the reduction to the unknowns runs), with a volume law per aggregate,
//! Gauss-point shares, muscle fibres (the static law, and the rate law over
//! a time step) and a term besides the bricks (springs, one of them outside
//! the bricks' pattern). Without a CUDA device the tests say so and pass:
//! there is nothing to compare.

#![cfg(feature = "cuda")]
#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::muscle::curves::{ForceVelocity, PassiveForceLength};
use biomech::tissue::backend::{self, SolverBackend};
use biomech::tissue::belly::BellyArchitecture;
use biomech::tissue::extension::Aggregation;
use biomech::tissue::fibre::{MuscleFibre, TendonFibre, ToeLinearTendon};
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::prony::{
    advance, BodyLaw, BodyState, BodyStep, BranchStrain, FibreBranches, MatrixLaw, MatrixShape,
    PronySeries, PronyTerm, Viscoelastic, ViscoelasticBody,
};
use biomech::tissue::rate::RateMuscleFibre;
use biomech::tissue::solid::{Curvature, FibreHistory, Material, Solid, SolidError};
use biomech::tissue::sparse::BlockMatrix;
use biomech::tissue::system::{EnergyTerm, Evaluation, NodeSpring, NodeSprings, System};
use nalgebra::{Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

/// A spring between two nodes that declares no coupling, so that its
/// blocks between the two fall outside the stiffness's pattern (as contact
/// between bodies does) and must be spread over the unknowns.
struct Link {
    a: usize,
    b: usize,
    stiffness: f64,
}

impl EnergyTerm for Link {
    fn accumulate(
        &self,
        x: &[Vector3<f64>],
        gradient: &mut [Vector3<f64>],
        stiffness: Option<&mut BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, SolidError> {
        let stretch = x[self.a] - x[self.b];
        gradient[self.a] += stretch * self.stiffness;
        gradient[self.b] -= stretch * self.stiffness;
        if let Some(matrix) = stiffness {
            let k = Matrix3::identity() * self.stiffness;
            matrix.add(self.a, self.a, &k);
            matrix.add(self.b, self.b, &k);
            matrix.add(self.a, self.b, &(-k));
            matrix.add(self.b, self.a, &(-k));
        }
        Ok(0.5 * self.stiffness * stretch.norm_squared())
    }
}

/// A round bar 26 mm across and 100 mm long on 2.5 mm cubes (about 10,000
/// unknowns, above the device assembly's threshold), its outer nodes tied.
fn bar() -> Result<(Lattice, Aggregation), Box<dyn Error>> {
    let heights = tissue_shapes::evenly(0.0, 0.10, 41);
    let mesh = tissue_shapes::revolved(&heights, |_| 0.013, 64)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(0.0025))?;
    let aggregation = Aggregation::of(&lattice, &[])?;
    Ok((lattice, aggregation))
}

fn muscle() -> MuscleFibre {
    MuscleFibre {
        peak_stress: 3.0e5,
        reference_norm_length: 1.05,
        passive_strain_at_peak: 0.6,
        velocity_multiplier: 1.0,
    }
}

/// The bar's solid: half its cubes muscle with fibres along a tilted axis
/// (the rate law when `rate`), the rest ground substance alone, with one
/// volume law per aggregate and uneven Gauss-point shares.
fn solid(
    lattice: &Lattice,
    aggregation: &Aggregation,
    rate: bool,
) -> Result<Solid, Box<dyn Error>> {
    solid_with(lattice, aggregation, rate, false, None)
}

/// [`solid`], with the arm's laws when `belly` (lane GPU3: a belly's fibres
/// on the muscle cubes, tendon fibres on the rest, both of which the GPU
/// evaluates itself); with `toe_linear`, the tendon tissue's own law
/// (tissue round T27) with that toe strain on the rest instead.
fn solid_with(
    lattice: &Lattice,
    aggregation: &Aggregation,
    rate: bool,
    belly: bool,
    toe_linear: Option<f64>,
) -> Result<Solid, Box<dyn Error>> {
    type Law = Box<dyn biomech::tissue::material::FibreLaw + Send + Sync>;
    let fibre_law: Law = if belly {
        Box::new(
            BellyArchitecture {
                peak_force: 400.0,
                optimal_fibre_length: 0.1,
                pennation_at_optimal: 0.2,
                reference_norm_length: 1.1,
                belly_length: 0.22,
                passive: PassiveForceLength::DE_GROOTE_2016,
                max_shortening_velocity: 10.0,
                force_velocity: ForceVelocity::DE_GROOTE_2016,
            }
            .fibre(1.2e-3)?,
        )
    } else if rate {
        Box::new(RateMuscleFibre {
            fibre: muscle(),
            max_shortening_velocity: 10.0,
        })
    } else {
        Box::new(muscle())
    };
    let other: Option<Law> = belly.then(|| {
        if let Some(toe_strain) = toe_linear {
            Box::new(ToeLinearTendon {
                modulus: 8.0e8,
                toe_strain,
                toe_shape: 4.7,
                reference_norm_length: 1.002,
            }) as Law
        } else {
            Box::new(TendonFibre {
                reference_stress: 2.0e7,
                strain_at_reference_stress: 0.049,
                reference_norm_length: 1.002,
            }) as Law
        }
    });
    let materials = vec![
        Material {
            shear_modulus: 5230.0,
            bulk_modulus: 1.0e6,
            fibre_law: Some(fibre_law),
        },
        Material {
            shear_modulus: 2000.0,
            bulk_modulus: 1.0e6,
            fibre_law: other,
        },
    ];
    let direction = Vector3::new(0.1, 0.2, 1.0).normalize();
    let tissue = |cell: usize| CellTissue {
        material: usize::from(lattice.cell_corner(cell).x < -0.002),
        fibre: direction,
        activation_group: 0,
    };
    let solid = lattice
        .solid(materials, tissue)?
        .with_extension(aggregation.extension.clone())?
        .with_aggregates(&aggregation.roots)?;
    let count = solid.elements().len();
    let shares = (0..count)
        .map(|element| {
            std::array::from_fn(|g| 1.0 + 0.3 * ((element * 7 + g * 3) % 5) as f64 / 4.0 - 0.15)
        })
        .collect();
    Ok(solid.with_point_shares(shares)?)
}

/// A shape away from the reference with the tied nodes in their places.
fn bent(lattice: &Lattice, aggregation: &Aggregation, amount: f64) -> Vec<Vector3<f64>> {
    let mut x: Vec<Vector3<f64>> = lattice
        .nodes()
        .iter()
        .map(|p| {
            p + Vector3::new(
                amount * 0.02 * p.z,
                amount * 0.01 * p.x,
                amount * (0.05 * p.z + 3.0 * p.x * p.x),
            )
        })
        .collect();
    aggregation.extension.place(&mut x);
    x
}

/// The evaluation on `backend`, with the reduced stiffness.
fn evaluate(
    backend: SolverBackend,
    system: &System<'_>,
    x: &[Vector3<f64>],
    curvature: Curvature,
) -> Result<(Evaluation, BlockMatrix), Box<dyn Error>> {
    backend::on_this_thread(backend, || {
        let mut stiffness = system.stiffness_pattern();
        let evaluation = system.evaluate(x, Some(&mut stiffness), curvature)?;
        Ok((evaluation, stiffness))
    })
}

/// Largest difference between two lists of vectors over the largest size
/// in either.
fn relative_vectors(a: &[Vector3<f64>], b: &[Vector3<f64>]) -> f64 {
    let size = a.iter().chain(b).map(|v| v.amax()).fold(0.0, f64::max);
    let difference = a
        .iter()
        .zip(b)
        .map(|(p, q)| (p - q).amax())
        .fold(0.0, f64::max);
    difference / size
}

/// Largest difference between two matrices' blocks over their largest
/// entry; the matrices must hold the same blocks.
fn relative_matrices(a: &BlockMatrix, b: &BlockMatrix) -> Result<f64, Box<dyn Error>> {
    let left: Vec<_> = a.blocks().collect();
    let right: Vec<_> = b.blocks().collect();
    if left.len() != right.len() {
        return Err(format!("{} blocks against {}", left.len(), right.len()).into());
    }
    let mut size = 0.0_f64;
    let mut difference = 0.0_f64;
    for ((r1, c1, m1), (r2, c2, m2)) in left.iter().zip(&right) {
        if (r1, c1) != (r2, c2) {
            return Err(format!("block ({r1}, {c1}) against ({r2}, {c2})").into());
        }
        size = size.max(m1.amax()).max(m2.amax());
        difference = difference.max((*m1 - *m2).amax());
    }
    Ok(difference / size)
}

/// Rounding of sums of a few thousand terms of mixed sign, relative to the
/// largest: the GPU forms some sums in another order and its `pow`, `sqrt`
/// and division may differ from the CPU's in the last digit.
const ROUNDING: f64 = 1e-11;

/// The bound for the positive stiffness: two eigendecompositions agree to
/// rounding in the eigenvalues they keep, but each brick's rigid motions
/// give eigenvalues of zero that each may round to either side of it, and
/// one clamps what the other keeps; such an eigenvalue is a rounding of
/// the brick's largest, about 10⁻¹⁵ of it, times the 24 of a brick.
const CLAMPED: f64 = 1e-12;

/// The bound for a stiffness with a part by central differences of step
/// `h = 10⁻⁶` (the Prony matrix's transversely isotropic part): rounding
/// of `ε |P| / h`, about 10⁻¹⁰ of that part.
const DIFFERENCED: f64 = 1e-10;

/// Which energy terms the compared system has besides its bricks.
#[derive(Clone, Copy, PartialEq)]
enum Terms {
    Springs,
    /// Springs and the Prony laws of a step (matrix with Green or
    /// isochoric branches and a transversely isotropic shape; fibre
    /// branches on the muscle bricks).
    Prony(BranchStrain),
}

/// A Prony series of the matrix, per unit of the reference modulus.
fn series(equilibrium: f64) -> PronySeries {
    PronySeries {
        equilibrium,
        terms: [(1e-3, 0.8), (1e-2, 0.5), (0.1, 0.3)]
            .iter()
            .map(|&(time, modulus)| PronyTerm { time, modulus })
            .collect(),
    }
}

fn compare(rate: bool, terms: Terms) -> TestResult {
    compare_with(rate, terms, false, None)
}

fn compare_with(rate: bool, terms: Terms, belly: bool, toe_linear: Option<f64>) -> TestResult {
    if backend::check(SolverBackend::Cuda).is_err() {
        eprintln!("no CUDA device: nothing to compare");
        return Ok(());
    }
    let (lattice, aggregation) = bar()?;
    let solid = solid_with(&lattice, &aggregation, rate, belly, toe_linear)?;
    let activations = [0.4];
    let previous = bent(&lattice, &aggregation, 0.8);
    let x = bent(&lattice, &aggregation, 1.0);
    let history: Option<FibreHistory> = if rate {
        Some(solid.fibre_history(&previous, 0.005)?)
    } else {
        None
    };
    let first = *aggregation
        .roots
        .iter()
        .flatten()
        .next()
        .ok_or("no aggregate")?;
    let corner = solid.elements()[first].nodes[0];
    let far = solid.elements()[solid.elements().len() - 1].nodes[7];
    let springs = NodeSprings {
        springs: vec![
            NodeSpring {
                node: corner,
                anchor: lattice.nodes()[corner] + Vector3::new(0.001, 0.0, 0.0),
                stiffness: Vector3::new(50.0, 20.0, 10.0),
            },
            NodeSpring {
                node: far,
                anchor: lattice.nodes()[far],
                stiffness: Vector3::new(5.0, 5.0, 5.0),
            },
        ],
    };
    let count = solid.elements().len();
    let law = BodyLaw {
        matrix: Some(MatrixLaw {
            series: series(0.1),
            shape: MatrixShape {
                transverse_ratio: 0.6,
            },
            branches: match terms {
                Terms::Prony(branches) => branches,
                Terms::Springs => BranchStrain::Green,
            },
        }),
        matrix_reference: (0..count)
            .map(|element| if element % 7 == 3 { 0.0 } else { 4000.0 })
            .collect(),
        fibre: Some(FibreBranches {
            series: series(0.0),
            relaxed: 0.9,
        }),
        fibre_modulus: (0..count)
            .map(|element| if element % 5 == 1 { 0.0 } else { 2.0e5 })
            .collect(),
    };
    // A step whose branches carry stress from the one before it.
    let start = bent(&lattice, &aggregation, 0.5);
    let relaxed = BodyState::relaxed(&law);
    let before = BodyStep::begin(&law, &relaxed, &solid, &start, Some(0.005))?;
    let state = advance(&law, &relaxed, &before, &solid, &start, &previous)?;
    let step = BodyStep::begin(&law, &state, &solid, &previous, Some(0.005))?;
    let prony = Viscoelastic {
        bodies: vec![ViscoelasticBody {
            solid: &solid,
            offset: 0,
            law: &law,
            step: &step,
        }],
    };
    // One tied node linked to a node far from it.
    let tied = aggregation.extension.tied()[0].node;
    let link = Link {
        a: tied,
        b: far,
        stiffness: 30.0,
    };
    let mut system = System::new();
    system.add_body(&solid, &activations, history.as_ref());
    system.add_term(&springs);
    system.add_term(&link);
    if matches!(terms, Terms::Prony(_)) {
        system.add_term(&prony);
    }
    let (cpu, cpu_matrix) = evaluate(SolverBackend::Cpu, &system, &x, Curvature::Exact)?;
    let before = backend::cuda_evaluations();
    let (gpu, gpu_matrix) = evaluate(SolverBackend::Cuda, &system, &x, Curvature::Exact)?;
    assert!(
        backend::cuda_evaluations() > before,
        "the evaluation was not made on the GPU"
    );
    let energy = (cpu.energy - gpu.energy).abs() / cpu.energy.abs();
    let forces = relative_vectors(&cpu.gradient, &gpu.gradient);
    let stiffness = relative_matrices(&cpu_matrix, &gpu_matrix)?;
    let label = match terms {
        Terms::Springs => "springs",
        Terms::Prony(BranchStrain::Green) => "Prony (Green)",
        Terms::Prony(BranchStrain::Isochoric) => "Prony (isochoric)",
    };
    println!(
        "rate {rate}, {label}: {} unknowns, energy {:.3e} J; relative differences: energy {energy:.2e}, \
         forces {forces:.2e}, stiffness {stiffness:.2e}",
        3 * (x.len() - aggregation.extension.tied().len()),
        cpu.energy
    );
    println!("{}", backend::cuda_work().unwrap_or_default());
    assert!(energy < ROUNDING, "energy differs by {energy:e}");
    assert!(forces < ROUNDING, "forces differ by {forces:e}");
    // The Prony matrix's transversely isotropic part has a stiffness by
    // central differences (step 10⁻⁶) on both back ends, which turns a
    // rounding difference in its stress into one 10⁶ times larger
    // relative to that part.
    let bound = match terms {
        Terms::Springs => ROUNDING,
        Terms::Prony(_) => DIFFERENCED,
    };
    assert!(stiffness < bound, "stiffness differs by {stiffness:e}");
    // The positive stiffness (the search's fallback): each brick's negative
    // curvature removed, by Jacobi rotations on the GPU and nalgebra's
    // eigendecomposition on the CPU.
    let (_, cpu_positive) = evaluate(SolverBackend::Cpu, &system, &x, Curvature::Positive)?;
    let (_, gpu_positive) = evaluate(SolverBackend::Cuda, &system, &x, Curvature::Positive)?;
    let positive = relative_matrices(&cpu_positive, &gpu_positive)?;
    let clamped = relative_matrices(&cpu_matrix, &cpu_positive)?;
    println!(
        "positive stiffness: relative difference {positive:.2e} (the clamp changed the exact \
         stiffness by {clamped:.2e})"
    );
    assert!(
        clamped > 1e-6,
        "no brick was clamped: the test shows nothing"
    );
    assert!(
        positive < CLAMPED,
        "positive stiffness differs by {positive:e}"
    );
    // The forces alone (a line search's trial) are the forces with the
    // stiffness.
    let alone = backend::on_this_thread(SolverBackend::Cuda, || {
        system.evaluate(&x, None, Curvature::Exact)
    })?;
    assert_eq!(alone.energy.to_bits(), gpu.energy.to_bits());
    assert!(alone
        .gradient
        .iter()
        .zip(&gpu.gradient)
        .all(|(a, b)| a == b));
    kernel_forms(&system, &x)?;
    resident_operations(&system, &x, &aggregation)
}

/// Lane GPU7: the bricks' and Prony laws' kernels in their three forms
/// (`biomech_cuda::BrickForm`). The shared form, the default, gives the
/// reference form's energy, forces and exact stiffness bit for bit, and
/// its positive stiffness (Jacobi rotations in a parallel order) to
/// rounding; the single form gives the same energy and forces bit for bit
/// and its stiffness to single precision.
fn kernel_forms(system: &System<'_>, x: &[Vector3<f64>]) -> TestResult {
    use biomech_cuda::{set_brick_form, BrickForm};
    let mut made = Vec::new();
    for form in [BrickForm::Reference, BrickForm::Shared, BrickForm::Single] {
        set_brick_form(Some(form));
        let exact = evaluate(SolverBackend::Cuda, system, x, Curvature::Exact);
        let positive = evaluate(SolverBackend::Cuda, system, x, Curvature::Positive);
        set_brick_form(None);
        made.push((exact?, positive?));
    }
    let bits = |matrix: &BlockMatrix| -> Vec<u64> {
        matrix
            .blocks()
            .flat_map(|(_, _, block)| {
                block
                    .iter()
                    .map(|value| value.to_bits())
                    .collect::<Vec<_>>()
            })
            .collect()
    };
    let same_forces = |a: &Evaluation, b: &Evaluation| {
        a.energy.to_bits() == b.energy.to_bits()
            && a.gradient.iter().zip(&b.gradient).all(|(p, q)| {
                p.iter()
                    .zip(q.iter())
                    .all(|(u, v)| u.to_bits() == v.to_bits())
            })
    };
    let [(reference, reference_positive), (shared, shared_positive), (single, single_positive)] =
        &made[..]
    else {
        return Err("three forms".into());
    };
    assert!(
        same_forces(&reference.0, &shared.0),
        "the shared form's forces differ"
    );
    assert_eq!(
        bits(&reference.1),
        bits(&shared.1),
        "the shared form's stiffness differs"
    );
    assert!(same_forces(&reference_positive.0, &shared_positive.0));
    // The positive part's Jacobi rotations in another (parallel) order:
    // the same matrix to rounding.
    let rotated = relative_matrices(&reference_positive.1, &shared_positive.1)?;
    assert!(
        rotated < CLAMPED,
        "the shared form's positive stiffness differs by {rotated:e}"
    );
    assert!(
        same_forces(&reference.0, &single.0),
        "the single form's forces differ"
    );
    let exact = relative_matrices(&reference.1, &single.1)?;
    let positive = relative_matrices(&reference_positive.1, &single_positive.1)?;
    println!(
        "kernel forms: shared bit for bit (positive stiffness within {rotated:.2e}); single: \
         forces bit for bit, stiffness within {exact:.2e} (positive {positive:.2e}) of the largest \
         entry"
    );
    // Single precision's rounding (6 × 10⁻⁸) over sums of a few dozen
    // terms, relative to the largest entry.
    assert!(
        exact < SINGLE && positive < SINGLE,
        "single: {exact:e}, {positive:e}"
    );
    Ok(())
}

/// The bound for the single form's stiffness against the reference's:
/// sums of a few dozen products rounded to 32 bits (unit 6 × 10⁻⁸), and
/// the Prony stiffness's central differences, which are 64-bit before
/// their rounding.
const SINGLE: f64 = 1e-5;

/// Lane GPU3: a stiffness kept on the GPU, and what the search does with
/// it there (its product with a vector, its largest diagonal entry, shifts
/// of its diagonal, its factorisation), give exactly what the host gives
/// with the same matrix copied back.
fn resident_operations(
    system: &System<'_>,
    x: &[Vector3<f64>],
    aggregation: &Aggregation,
) -> TestResult {
    let (_, kept) = evaluate(SolverBackend::Cuda, system, x, Curvature::Exact)?;
    let probe: Vec<Vector3<f64>> = (0..x.len())
        .map(|n| Vector3::new((n as f64 * 0.37).sin(), 1.0, -0.5 + (n % 7) as f64))
        .collect();
    let shifts = [(1, 2.0), (1, 0.5), (4, -1.0), (x.len() - 1, 1e3)];
    // On the device first (before anything copies the matrix back).
    let product = kept.multiply(&probe);
    let largest = kept.largest_diagonal();
    let mut shifted = kept.clone();
    shifted.add_to_diagonal(3.5);
    shifted.add_identity_to_nodes(&shifts);
    let shifted_product = shifted.multiply(&probe);
    // The same on the host, with the blocks copied back.
    let mut host = system.stiffness_pattern();
    for (row, column, block) in kept.blocks() {
        host.add(row, column, block);
    }
    let same = |a: &[Vector3<f64>], b: &[Vector3<f64>]| a.iter().zip(b).all(|(p, q)| p == q);
    assert!(
        same(&product, &host.multiply(&probe)),
        "the products differ"
    );
    assert_eq!(largest, host.largest_diagonal());
    let mut host_shifted = host.clone();
    host_shifted.add_to_diagonal(3.5);
    host_shifted.add_identity_to_nodes(&shifts);
    assert!(
        same(&shifted_product, &host_shifted.multiply(&probe)),
        "the shifted products differ"
    );
    assert!(shifted
        .blocks()
        .zip(host_shifted.blocks())
        .all(|(a, b)| a.0 == b.0 && a.1 == b.1 && a.2 == b.2));
    // The factorisation gathers the kept matrix on the device; the host's
    // copy is gathered on the host: one matrix, one solution.
    let mut held = vec![[false; 3]; x.len()];
    for entry in aggregation.extension.tied() {
        held[entry.node] = [true; 3];
    }
    let rhs: Vec<Vector3<f64>> = probe.iter().map(|v| v * 1e-3).collect();
    let solved = backend::on_this_thread(SolverBackend::Cuda, || {
        let solver = biomech::tissue::direct::DirectSolver::analyse(&shifted, &held)?;
        Some((
            solver.solve(&shifted, &rhs),
            solver.solve(&host_shifted, &rhs),
        ))
    });
    match solved {
        Some((Some(a), Some(b))) => assert!(
            a.iter().zip(&b).all(|(p, q)| p == q),
            "the solutions differ"
        ),
        Some((None, None)) => println!("not positive definite on either"),
        other => panic!(
            "the two factorisations disagree: {:?}",
            other.map(|(a, b)| (a.is_some(), b.is_some()))
        ),
    }
    // What the device did (its products and the matrices read back).
    println!("{}", backend::cuda_work().unwrap_or_default());
    Ok(())
}

#[test]
fn the_gpu_evaluates_the_bricks_as_the_cpu_does() -> TestResult {
    compare(false, Terms::Springs)
}

/// Lane GPU7: the Kelvin–Voigt viscosity of a step on the GPU against the
/// CPU's term: energy, forces and stiffness to rounding, with the backward
/// rate and with the Newmark rule from carried strain rates, with and
/// without the geometric part, exact and positive.
#[test]
fn the_gpu_evaluates_the_viscosity_as_the_cpu_does() -> TestResult {
    use biomech::tissue::viscosity::{PointRate, RateRule, ViscousBody, Voigt};
    if backend::check(SolverBackend::Cuda).is_err() {
        eprintln!("no CUDA device: nothing to compare");
        return Ok(());
    }
    let (lattice, aggregation) = bar()?;
    let solid = solid(&lattice, &aggregation, false)?;
    let activations = [0.4];
    let start = bent(&lattice, &aggregation, 0.8);
    let x = bent(&lattice, &aggregation, 1.0);
    let count = solid.elements().len();
    // Some bricks undamped, the rest at a few viscosities.
    let viscosities: Vec<f64> = (0..count)
        .map(|element| match element % 4 {
            0 => 0.0,
            1 => 5.0,
            _ => 20.0,
        })
        .collect();
    let rates: Vec<[PointRate; 8]> = (0..count)
        .map(|element| {
            std::array::from_fn(|g| {
                let scale = 0.01 * ((element + g) % 7) as f64;
                PointRate {
                    rate: Matrix3::new(1.0, 0.2, 0.1, 0.2, -0.5, 0.05, 0.1, 0.05, 0.3) * scale,
                    acceleration: Matrix3::new(0.3, 0.0, 0.1, 0.0, 0.2, 0.0, 0.1, 0.0, -0.4)
                        * (10.0 * scale),
                }
            })
        })
        .collect();
    let mut worst: f64 = 0.0;
    for (rule, with_rates) in [
        (RateRule::Backward, false),
        (
            RateRule::Newmark {
                beta: 0.444_444_444_444_444_4,
                gamma: 0.833_333_333_333_333_3,
            },
            true,
        ),
    ] {
        for geometric in [true, false] {
            let voigt = Voigt {
                bodies: vec![ViscousBody {
                    solid: &solid,
                    offset: 0,
                    viscosities: &viscosities,
                    rates: with_rates.then_some(rates.as_slice()),
                }],
                start: &start,
                time_step: 0.005,
                rule,
                geometric,
            };
            let mut system = System::new();
            system.add_body(&solid, &activations, None);
            system.add_term(&voigt);
            for curvature in [Curvature::Exact, Curvature::Positive] {
                let (cpu, cpu_matrix) = evaluate(SolverBackend::Cpu, &system, &x, curvature)?;
                let before = viscous_on_device();
                let (gpu, gpu_matrix) = evaluate(SolverBackend::Cuda, &system, &x, curvature)?;
                assert!(
                    viscous_on_device() > before,
                    "the viscosity was not evaluated on the GPU"
                );
                let energy = (cpu.energy - gpu.energy).abs() / cpu.energy.abs();
                let forces = relative_vectors(&cpu.gradient, &gpu.gradient);
                let stiffness = relative_matrices(&cpu_matrix, &gpu_matrix)?;
                println!(
                    "viscosity ({rule:?}, geometric {geometric}, {curvature:?}): relative \
                     differences energy {energy:.2e}, forces {forces:.2e}, stiffness {stiffness:.2e}"
                );
                assert!(energy < ROUNDING, "energy differs by {energy:e}");
                assert!(forces < ROUNDING, "forces differ by {forces:e}");
                // The positive stiffness clamps each brick's own part; the
                // viscosity's is added after, positive semi-definite.
                let bound = if curvature == Curvature::Exact {
                    ROUNDING
                } else {
                    CLAMPED
                };
                assert!(stiffness < bound, "stiffness differs by {stiffness:e}");
                worst = worst.max(forces).max(stiffness);
            }
        }
    }
    println!("viscosity: largest relative difference {worst:.2e}");
    Ok(())
}

/// The device's count of evaluations with the viscosity there, read from
/// the back end's work line.
fn viscous_on_device() -> u64 {
    backend::cuda_work()
        .and_then(|work| {
            let (_, after) = work.split_once("viscosity on the device: evaluations ")?;
            after
                .split(|c: char| !c.is_ascii_digit())
                .next()?
                .parse()
                .ok()
        })
        .unwrap_or(0)
}

#[test]
fn the_gpu_evaluates_the_prony_laws_as_the_cpu_does() -> TestResult {
    compare(true, Terms::Prony(BranchStrain::Green))?;
    compare(true, Terms::Prony(BranchStrain::Isochoric))
}

#[test]
fn the_gpu_evaluates_the_bricks_over_a_time_step_as_the_cpu_does() -> TestResult {
    compare(true, Terms::Springs)
}

/// Lane GPU3: the arm's fibre laws (a belly's fibres held still and over a
/// time step, tendon fibres) evaluated on the GPU itself, with the Prony
/// laws' fibre branches on them.
#[test]
fn the_gpu_evaluates_the_belly_and_tendon_laws_as_the_cpu_does() -> TestResult {
    compare_with(false, Terms::Springs, true, None)?;
    compare_with(true, Terms::Springs, true, None)?;
    compare_with(true, Terms::Prony(BranchStrain::Green), true, None)
}

/// Tissue round T27: the tendon tissue's own toe–linear law on the GPU
/// against the CPU, held still, over a time step, and under the Prony
/// laws' fibre branches. The bent bar's tendon is stretched about 4–5 %
/// from slack, so a toe strain of 0.004 puts it in the linear region and
/// one of 0.2 in the toe.
#[test]
fn the_gpu_evaluates_the_toe_linear_tendon_law_as_the_cpu_does() -> TestResult {
    for toe_strain in [0.004, 0.2] {
        compare_with(false, Terms::Springs, true, Some(toe_strain))?;
        compare_with(true, Terms::Springs, true, Some(toe_strain))?;
        compare_with(
            true,
            Terms::Prony(BranchStrain::Green),
            true,
            Some(toe_strain),
        )?;
    }
    Ok(())
}

#[test]
fn an_inverted_brick_is_reported_on_the_gpu_as_on_the_cpu() -> TestResult {
    if backend::check(SolverBackend::Cuda).is_err() {
        eprintln!("no CUDA device: nothing to compare");
        return Ok(());
    }
    let (lattice, aggregation) = bar()?;
    let solid = solid(&lattice, &aggregation, false)?;
    let activations = [0.4];
    let mut x = bent(&lattice, &aggregation, 1.0);
    // Turn one interior brick inside out.
    let element = solid.elements().len() / 2;
    let nodes = solid.elements()[element].nodes;
    let (a, b) = (nodes[0], nodes[7]);
    x.swap(a, b);
    aggregation.extension.place(&mut x);
    let mut system = System::new();
    system.add_body(&solid, &activations, None);
    let cpu = backend::on_this_thread(SolverBackend::Cpu, || {
        system.evaluate(&x, None, Curvature::Exact)
    });
    let before = backend::cuda_evaluations();
    let gpu = backend::on_this_thread(SolverBackend::Cuda, || {
        system.evaluate(&x, None, Curvature::Exact)
    });
    assert!(
        backend::cuda_evaluations() > before,
        "not evaluated on the GPU"
    );
    match (cpu, gpu) {
        (Err(c), Err(g)) => {
            println!("CPU: {c}; GPU: {g}");
            assert_eq!(
                std::mem::discriminant(&c),
                std::mem::discriminant(&g),
                "the two report different kinds of failure"
            );
        }
        (c, g) => panic!("both should fail: CPU {:?}, GPU {:?}", c.is_ok(), g.is_ok()),
    }
    Ok(())
}
