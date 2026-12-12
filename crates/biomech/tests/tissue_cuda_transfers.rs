//! Lane GPU9: the CUDA back end's paths that keep work on the device so that
//! its results need not cross (`biomech::tissue::backend::DevicePaths`),
//! against the paths that copy them and against the CPU.
//!
//! - The Prony laws' and the viscosity's forces summed into the nodes on the
//!   device, in the host's order, and the aggregates' vectors made there:
//!   the same energy, forces and stiffness **bit for bit** as when each
//!   brick's results are copied to the host and summed there.
//! - The Prony term's scaled fibre laws evaluated on the device: the CPU's
//!   results to rounding (the device's `exp` may differ by an ulp).
//! - Each system's patterns made from a kept pattern of its bodies: the
//!   patterns made from every group, slot for slot (host code only; no
//!   device needed).
//!
//! The system is GPU2's bar (about 10,000 unknowns, its outer nodes tied,
//! a volume law per aggregate), with a belly's fibres over a time step and
//! tendon fibres, which the device evaluates itself, the Prony laws of a
//! step with fibre branches, a Kelvin–Voigt viscosity, and host terms
//! before, between and after them. All in one test, since the paths are
//! chosen for the whole process. Without a CUDA device it says so and
//! passes.

#![cfg(feature = "cuda")]
#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::muscle::curves::{ForceVelocity, PassiveForceLength};
use biomech::tissue::backend::{self, DevicePaths, SolverBackend};
use biomech::tissue::belly::BellyArchitecture;
use biomech::tissue::extension::Aggregation;
use biomech::tissue::fibre::TendonFibre;
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::prony::{
    advance, BodyLaw, BodyState, BodyStep, BranchStrain, FibreBranches, MatrixLaw, MatrixShape,
    PronySeries, PronyTerm, Viscoelastic, ViscoelasticBody,
};
use biomech::tissue::solid::{Curvature, Material, Solid, SolidError};
use biomech::tissue::sparse::BlockMatrix;
use biomech::tissue::system::{EnergyTerm, Evaluation, NodeSpring, NodeSprings, System};
use biomech::tissue::viscosity::{RateRule, ViscousBody, Voigt};
use nalgebra::{Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

/// Rounding of sums of a few thousand terms, relative to the largest (GPU2's
/// bound for the device against the CPU).
const ROUNDING: f64 = 1e-11;

/// The bound for a stiffness with the Prony matrix's part by central
/// differences of step 10⁻⁶ (GPU2's).
const DIFFERENCED: f64 = 1e-10;

/// The bound for the positive stiffness against the CPU's (GPU2's): each
/// brick's zero eigenvalues may round to either side of zero.
const CLAMPED: f64 = 1e-12;

/// A spring between two nodes declaring no coupling (its blocks between the
/// two fall outside the pattern).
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

/// GPU2's round bar, 26 mm across and 100 mm long on 2.5 mm cubes, its
/// outer nodes tied.
fn bar() -> Result<(Lattice, Aggregation), Box<dyn Error>> {
    let heights = tissue_shapes::evenly(0.0, 0.10, 41);
    let mesh = tissue_shapes::revolved(&heights, |_| 0.013, 64)?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(0.0025))?;
    let aggregation = Aggregation::of(&lattice, &[])?;
    Ok((lattice, aggregation))
}

/// The bar's solid with the arm's laws (GPU3): a belly's fibres on half
/// its cubes, tendon fibres on the rest, a volume law per aggregate and
/// uneven Gauss-point shares; its outer nodes tied when `tied`.
fn solid(
    lattice: &Lattice,
    aggregation: &Aggregation,
    tied: bool,
) -> Result<Solid, Box<dyn Error>> {
    type Law = Box<dyn biomech::tissue::material::FibreLaw + Send + Sync>;
    let belly: Law = Box::new(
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
    );
    let tendon: Law = Box::new(TendonFibre {
        reference_stress: 2.0e7,
        strain_at_reference_stress: 0.049,
        reference_norm_length: 1.002,
    });
    let materials = vec![
        Material {
            shear_modulus: 5230.0,
            bulk_modulus: 1.0e6,
            fibre_law: Some(belly),
        },
        Material {
            shear_modulus: 2000.0,
            bulk_modulus: 1.0e6,
            fibre_law: Some(tendon),
        },
    ];
    let direction = Vector3::new(0.1, 0.2, 1.0).normalize();
    let tissue = |cell: usize| CellTissue {
        material: usize::from(lattice.cell_corner(cell).x < -0.002),
        fibre: direction,
        activation_group: 0,
    };
    let solid = lattice.solid(materials, tissue)?;
    let solid = if tied {
        solid.with_extension(aggregation.extension.clone())?
    } else {
        solid
    };
    let solid = solid.with_aggregates(&aggregation.roots)?;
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

fn series(equilibrium: f64) -> PronySeries {
    PronySeries {
        equilibrium,
        terms: [(1e-3, 0.8), (1e-2, 0.5), (0.1, 0.3)]
            .iter()
            .map(|&(time, modulus)| PronyTerm { time, modulus })
            .collect(),
    }
}

/// The evaluation on `backend` with `paths`, with the reduced stiffness
/// when `stiffness`.
fn evaluate(
    backend: SolverBackend,
    paths: DevicePaths,
    system: &System<'_>,
    x: &[Vector3<f64>],
    curvature: Curvature,
    stiffness: bool,
) -> Result<(Evaluation, Option<BlockMatrix>), Box<dyn Error>> {
    backend::select_device_paths(Some(paths));
    let result = backend::on_this_thread(backend, || {
        let mut matrix = stiffness.then(|| system.stiffness_pattern());
        let evaluation = system.evaluate(x, matrix.as_mut(), curvature)?;
        Ok::<_, SolidError>((evaluation, matrix))
    });
    backend::select_device_paths(None);
    Ok(result?)
}

fn relative_vectors(a: &[Vector3<f64>], b: &[Vector3<f64>]) -> f64 {
    let size = a.iter().chain(b).map(|v| v.amax()).fold(0.0, f64::max);
    let difference = a
        .iter()
        .zip(b)
        .map(|(p, q)| (p - q).amax())
        .fold(0.0, f64::max);
    difference / size
}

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

/// Every bit of an evaluation and its matrix.
fn bits(evaluation: &Evaluation, matrix: Option<&BlockMatrix>) -> Vec<u64> {
    let mut all = vec![evaluation.energy.to_bits()];
    all.extend(
        evaluation
            .gradient
            .iter()
            .flat_map(|f| [f.x.to_bits(), f.y.to_bits(), f.z.to_bits()]),
    );
    if let Some(matrix) = matrix {
        for (row, column, block) in matrix.blocks() {
            all.push(row as u64);
            all.push(column as u64);
            all.extend(block.iter().map(|value| value.to_bits()));
        }
    }
    all
}

/// A count after `label` in the back end's work line.
fn counted(label: &str) -> u64 {
    backend::cuda_work()
        .and_then(|work| {
            let (_, after) = work.split_once(label)?;
            after
                .split(|c: char| !c.is_ascii_digit())
                .next()?
                .parse()
                .ok()
        })
        .unwrap_or(0)
}

const COPIED: DevicePaths = DevicePaths {
    node_sums: false,
    vectors: false,
    prony_fibres: false,
    volume_ratios: false,
};
const KEPT: DevicePaths = DevicePaths {
    node_sums: true,
    vectors: true,
    prony_fibres: false,
    volume_ratios: true,
};
const SCALED: DevicePaths = DevicePaths {
    node_sums: true,
    vectors: true,
    prony_fibres: true,
    volume_ratios: true,
};

#[test]
fn the_device_paths_give_the_copied_paths_bits_and_the_cpus_results() -> TestResult {
    if backend::check(SolverBackend::Cuda).is_err() {
        eprintln!("no CUDA device: nothing to compare");
        return Ok(());
    }
    let (lattice, aggregation) = bar()?;
    let solid = solid(&lattice, &aggregation, true)?;
    let activations = [0.4];
    let start = bent(&lattice, &aggregation, 0.5);
    let previous = bent(&lattice, &aggregation, 0.8);
    let x = bent(&lattice, &aggregation, 1.0);
    let history = solid.fibre_history(&previous, 0.005)?;
    let count = solid.elements().len();
    let first = *aggregation
        .roots
        .iter()
        .flatten()
        .next()
        .ok_or("no aggregate")?;
    let corner = solid.elements()[first].nodes[0];
    let far = solid.elements()[count - 1].nodes[7];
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
    let tied = aggregation.extension.tied()[0].node;
    let link = Link {
        a: tied,
        b: far,
        stiffness: 30.0,
    };
    let law = BodyLaw {
        matrix: Some(MatrixLaw {
            series: series(0.1),
            shape: MatrixShape {
                transverse_ratio: 0.6,
            },
            branches: BranchStrain::Green,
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
    let viscosities: Vec<f64> = (0..count)
        .map(|element| match element % 4 {
            0 => 0.0,
            1 => 5.0,
            _ => 20.0,
        })
        .collect();
    let voigt = Voigt {
        bodies: vec![ViscousBody {
            solid: &solid,
            offset: 0,
            viscosities: &viscosities,
            rates: None,
        }],
        start: &previous,
        time_step: 0.005,
        rule: RateRule::Backward,
        geometric: true,
    };
    // The two device-summed terms side by side (one round trip), and with
    // a host term between them (two).
    let orders: [(&str, [&dyn EnergyTerm; 4]); 2] = [
        ("together", [&springs, &voigt, &prony, &link]),
        ("apart", [&springs, &voigt, &link, &prony]),
    ];
    for (label, terms) in orders {
        let mut system = System::new();
        system.add_body(&solid, &activations, Some(&history));
        for term in terms {
            system.add_term(term);
        }
        for (curvature, stiffness) in [
            (Curvature::Exact, true),
            (Curvature::Positive, true),
            (Curvature::Exact, false),
        ] {
            let sums = counted("node sums ");
            let vectors = counted("aggregate vectors ");
            let scaled = counted("Prony scaled laws ");
            let (copied, copied_matrix) = evaluate(
                SolverBackend::Cuda,
                COPIED,
                &system,
                &x,
                curvature,
                stiffness,
            )?;
            let (kept, kept_matrix) =
                evaluate(SolverBackend::Cuda, KEPT, &system, &x, curvature, stiffness)?;
            assert!(counted("node sums ") > sums, "no node sums on the device");
            if stiffness {
                assert!(
                    counted("aggregate vectors ") > vectors,
                    "no aggregate vectors on the device"
                );
            }
            assert_eq!(counted("Prony scaled laws "), scaled);
            assert!(
                bits(&copied, copied_matrix.as_ref()) == bits(&kept, kept_matrix.as_ref()),
                "{label}, {curvature:?}, stiffness {stiffness}: the kept paths differ from the \
                 copied ones"
            );
            // The scaled laws on the device, against the copied paths and
            // the CPU.
            let (device, device_matrix) = evaluate(
                SolverBackend::Cuda,
                SCALED,
                &system,
                &x,
                curvature,
                stiffness,
            )?;
            assert!(
                counted("Prony scaled laws ") > scaled,
                "no scaled laws on the device"
            );
            let (cpu, cpu_matrix) = evaluate(
                SolverBackend::Cpu,
                COPIED,
                &system,
                &x,
                curvature,
                stiffness,
            )?;
            let energy = (device.energy - kept.energy).abs() / kept.energy.abs();
            let forces = relative_vectors(&device.gradient, &kept.gradient);
            let cpu_energy = (device.energy - cpu.energy).abs() / cpu.energy.abs();
            let cpu_forces = relative_vectors(&device.gradient, &cpu.gradient);
            let (matrix, cpu_matrix_difference) = match (&device_matrix, &kept_matrix, &cpu_matrix)
            {
                (Some(device), Some(kept), Some(cpu)) => (
                    relative_matrices(device, kept)?,
                    relative_matrices(device, cpu)?,
                ),
                _ => (0.0, 0.0),
            };
            println!(
                "{label}, {curvature:?}, stiffness {stiffness}: kept paths bit for bit; scaled \
                 laws on the device against the copied paths: energy {energy:.2e}, forces \
                 {forces:.2e}, stiffness {matrix:.2e}; against the CPU: energy {cpu_energy:.2e}, \
                 forces {cpu_forces:.2e}, stiffness {cpu_matrix_difference:.2e}"
            );
            // GPU2's bounds for the Prony system against the CPU.
            let bound = if curvature == Curvature::Positive {
                CLAMPED
            } else {
                DIFFERENCED
            };
            assert!(
                energy < ROUNDING && cpu_energy < ROUNDING,
                "energy: {energy:e}, {cpu_energy:e}"
            );
            assert!(
                forces < ROUNDING && cpu_forces < ROUNDING,
                "forces: {forces:e}, {cpu_forces:e}"
            );
            assert!(
                matrix < bound && cpu_matrix_difference < bound,
                "stiffness: {matrix:e}, {cpu_matrix_difference:e}"
            );
        }
    }
    Ok(())
}

/// A term that declares couplings between far nodes (as the sheets and
/// tendon lines do) and adds nothing.
struct Couplings(Vec<[usize; 8]>);

impl EnergyTerm for Couplings {
    fn accumulate(
        &self,
        _x: &[Vector3<f64>],
        _gradient: &mut [Vector3<f64>],
        _stiffness: Option<&mut BlockMatrix>,
        _curvature: Curvature,
    ) -> Result<f64, SolidError> {
        Ok(0.0)
    }

    fn couplings(&self) -> Vec<[usize; 8]> {
        self.0.clone()
    }
}

/// Lane GPU9: on the CUDA back end a system's patterns are its bodies'
/// kept patterns with its terms' couplings added; they are the patterns
/// made from every group at once, slot for slot, over every node (no tied
/// nodes) and over the unknowns (tied nodes), for later systems of the same
/// bodies too.
#[test]
fn a_kept_pattern_of_the_bodies_gives_each_systems_pattern() -> TestResult {
    let (lattice, aggregation) = bar()?;
    for tied in [false, true] {
        let solid = solid(&lattice, &aggregation, tied)?;
        let activations = [0.4];
        let count = solid.node_count();
        let couplings = Couplings(vec![
            std::array::from_fn(|k| (k * 997) % count),
            std::array::from_fn(|k| (count - 1 - k * 13) % count),
            // A brick again, as the Prony and viscosity terms declare them:
            // skipped by the kept pattern, adding nothing.
            solid.elements()[0].nodes,
            solid.elements()[solid.elements().len() / 2].nodes,
        ]);
        let pattern = |backend: SolverBackend, with_terms: bool| {
            let mut system = System::new();
            system.add_body(&solid, &activations, None);
            if with_terms {
                system.add_term(&couplings);
            }
            let matrix = backend::on_this_thread(backend, || system.stiffness_pattern());
            matrix
                .blocks()
                .map(|(row, column, _)| (row, column))
                .collect::<Vec<_>>()
        };
        for with_terms in [true, false, true] {
            let made = pattern(SolverBackend::Cpu, with_terms);
            let kept = pattern(SolverBackend::Cuda, with_terms);
            assert!(
                made == kept,
                "tied {tied}, terms {with_terms}: {} blocks made, {} from the kept pattern",
                made.len(),
                kept.len()
            );
        }
    }
    let work = backend::cuda_work().unwrap_or_default();
    let counts = work
        .split_once("bodies' patterns")
        .map_or("", |(_, rest)| rest.split(';').next().unwrap_or(""));
    println!("bodies' patterns{counts}");
    assert!(
        counts.contains("used again")
            && !counts.contains("used again 0")
            && !counts.contains(" 0 a body's brick again"),
        "the kept patterns were not used, or no brick declared again skipped: {counts}"
    );
    Ok(())
}
