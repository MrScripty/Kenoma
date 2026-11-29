//! Contact frozen within each time step and a consistent start (round P15,
//! `biomech::tissue::coupled::ContactInTime`, `TissuePath::consistent_start`):
//!
//! - a block of relaxed muscle dropped 1 mm onto a rigid plate (r13b
//!   section 8.4 item 5): with the contact lagged, every update between
//!   steps is booked, and the ledger's contact-update line is exactly their
//!   sum; limited, no update creates energy; the in-solve updates are the
//!   comparison;
//! - P9's block released from the shape a sideways weight gave it: started
//!   with the consistent acceleration, the first step's numerical line
//!   falls to the size of the steps after it.
//!
//! `--nocapture` prints the tables.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

mod tissue_shapes;

use std::error::Error;

use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::tissue::attached::Attachment;
use biomech::tissue::contact::ContactSettings;
use biomech::tissue::coupled::{
    Augmentation, ContactInTime, CoupledTissue, CouplingSettings, EnergyStep, LinkObstacle,
    TissueBody, TouchSurface,
};
use biomech::tissue::dynamics::{InertiaOptions, Integrator, MassMatrix, TissueDynamics};
use biomech::tissue::lattice::{CellTissue, Lattice, LatticeSettings};
use biomech::tissue::solid::{Material, NewtonOptions, Solid};
use nalgebra::{DVector, Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

/// Relaxed muscle (`eby2015`; density Mendez and Keys 1960 via Ward and
/// Lieber 2005), as in `tests/tissue_damping.rs`.
const SHEAR: f64 = 5230.0;
const DENSITY: f64 = 1060.0;
const GRAVITY: f64 = 9.80665;
/// The dropped block: 16 mm a side on 4 mm cubes, 1 mm above the plate.
const SIDE: f64 = 0.016;
const SPACING: f64 = 0.004;
const DROP: f64 = 0.001;

fn one_fixed_link() -> Result<Multibody, Box<dyn Error>> {
    Ok(Multibody::new(
        &[LinkSpec {
            name: "plate".into(),
            parent: None,
            joint: Joint::Prismatic { axis: Vector3::x() },
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: Vector3::zeros(),
            mass: 1.0,
            com: Vector3::zeros(),
            inertia_about_com: Matrix3::identity() * 1e-3,
        }],
        Vector3::zeros(),
    )?)
}

fn at(x: f64) -> DVector<f64> {
    DVector::from_element(1, x)
}

/// The free block above a plate fixed to the link (its top at z = 0), with
/// its mass, weight and inertia, and the augmented contact of the arm's
/// solves (tolerance a tenth of the penalty's design depth, four updates).
fn dropped_block(
    integrator: Integrator,
    how: ContactInTime,
) -> Result<CoupledTissue, Box<dyn Error>> {
    let mesh =
        tissue_shapes::box_surface(Vector3::new(0.0, 0.0, DROP), Vector3::repeat(SIDE), [8; 3])?;
    let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(SPACING))?;
    let solid = lattice.solid(
        vec![Material {
            shear_modulus: SHEAR,
            bulk_modulus: 100.0 * SHEAR,
            fibre_law: None,
        }],
        |_| CellTissue {
            material: 0,
            fibre: Vector3::z(),
            activation_group: 0,
        },
    )?;
    let bricks = solid.elements().len();
    let surface = lattice.embed_surface(&mesh)?;
    let active = vec![true; surface.points.len()];
    let start = lattice.nodes().to_vec();
    let body = TissueBody {
        solid,
        attachments: Vec::<Attachment>::new(),
        touch: Some(TouchSurface {
            lattice,
            surface,
            active,
            triangles: Vec::new(),
            distance: None,
        }),
        start,
    };
    let plate = tissue_shapes::box_surface(
        Vector3::new(-0.02, -0.02, -0.02),
        Vector3::new(0.056, 0.056, 0.02),
        [1, 1, 1],
    )?;
    let obstacle = LinkObstacle {
        link: 0,
        distance: SignedDistanceGrid::build(
            &plate,
            &SdfSettings {
                spacing: 0.002,
                padding: 0.01,
                narrow_band: None,
            },
        )?,
    };
    // The penalty for ten times the block's weight on its footprint.
    let penalty = ContactSettings::for_pressure(10.0 * DENSITY * GRAVITY * SIDE, SPACING).stiffness;
    let settings = CouplingSettings {
        newton: NewtonOptions {
            force_tolerance: 1e-8,
            max_iterations: 200,
            linear_tolerance: 1e-12,
            max_linear_iterations: 10_000,
        },
        obstacle_stiffness: penalty,
        body_stiffness: penalty,
        tie_stiffness: penalty,
        max_halvings: 4,
    };
    let mut tissue = CoupledTissue::new(vec![body], vec![obstacle], &[], &[], settings)?;
    tissue.set_densities(0, &vec![DENSITY; bricks])?;
    tissue.augmentation = Augmentation {
        tolerance: 0.1 * biomech::tissue::contact::DEFAULT_PENETRATION_FRACTION * SPACING,
        max_updates: 4,
    };
    tissue.dynamics = TissueDynamics {
        gravity: Some(Vector3::new(0.0, 0.0, -GRAVITY)),
        inertia: Some(InertiaOptions {
            integrator,
            mass: MassMatrix::Lumped,
        }),
    };
    tissue.path.contact_in_time = how;
    tissue.ledger = Some(Vec::new());
    Ok(tissue)
}

/// The drop over `steps` steps of `dt`: the ledger, the updates between
/// steps, the deepest point at each step's end, and the drop's energy.
#[allow(clippy::type_complexity)]
fn drop_onto_the_plate(
    integrator: Integrator,
    how: ContactInTime,
    dt: f64,
    steps: usize,
) -> Result<(Vec<EnergyStep>, CoupledTissue, Vec<f64>, f64), Box<dyn Error>> {
    let skeleton = one_fixed_link()?;
    let mut tissue = dropped_block(integrator, how)?;
    let mass = tissue.body_mass(0).map_or(0.0, |m| m.total());
    let mut deepest = Vec::new();
    for _ in 0..steps {
        let load = tissue.step(&skeleton, &at(0.0), &[vec![0.0]], dt)?;
        deepest.push(load.deepest_in_obstacle);
    }
    let ledger = tissue.ledger.take().unwrap_or_default();
    Ok((ledger, tissue, deepest, mass * GRAVITY * DROP))
}

#[test]
fn a_lagged_contact_books_every_update_and_a_limited_one_creates_no_energy() -> TestResult {
    let (dt, steps) = (0.0025, 48);
    println!(
        "| integrator | contact | contact updates (ledger) | the updates' own record | \
         numerical (contact part) | kinetic at the end | residual | deepest | iterations |"
    );
    println!("|---|---|---|---|---|---|---|---|---|");
    for (name, integrator) in [
        ("trapezoidal", Integrator::TRAPEZOIDAL),
        ("Bossak 0.8", Integrator::bossak(0.8)),
    ] {
        for how in [
            ContactInTime::InSolve,
            ContactInTime::Lagged,
            ContactInTime::LaggedLimited,
            ContactInTime::LaggedRelaxed { fraction: 0.1 },
            ContactInTime::LaggedRelaxed { fraction: 0.01 },
        ] {
            let (ledger, tissue, deepest, released) =
                drop_onto_the_plate(integrator, how, dt, steps)?;
            let total = EnergyStep::total(&ledger);
            let updates = tissue.lagged_updates();
            let booked: f64 = updates.iter().map(|u| u.energy).sum();
            let deepest_any = deepest.iter().copied().fold(0.0, f64::max);
            println!(
                "| {name} | {how:?} | {:+.3e} J | {:+.3e} J | {:+.3e} ({:+.3e}) J | {:.3e} J | \
                 {:+.1e} J | {:.3} mm | {} updates, mean share {:.3} |",
                total.contact_update,
                total.contact_update_in_solve,
                total.numerical,
                total.numerical_contact,
                total.kinetic,
                total.residual,
                deepest_any * 1e3,
                updates.len(),
                updates.iter().map(|u| u.share.unwrap_or(0.0)).sum::<f64>()
                    / updates.len().max(1) as f64
            );
            // The ledger's identity holds whatever the contact does.
            assert!(
                (total.residual + total.newton).abs() < 1e-9 * released,
                "{name} {how:?}: residual {} against the unbalanced work {}",
                total.residual,
                total.newton
            );
            assert!(deepest_any > 0.0, "{name} {how:?}: the block never landed");
            if how.is_lagged() {
                // One update before each step, each booked; the ledger's line
                // is exactly their sum (it values the change at the step's
                // start, where a lagged update is made).
                assert_eq!(updates.len(), steps);
                assert!(
                    (total.contact_update - booked).abs() < 1e-12 * released.max(booked.abs()),
                    "{name} {how:?}: ledger {} against booked {booked}",
                    total.contact_update
                );
                assert!((total.contact_update_in_solve - booked).abs() < 1e-12 * released);
            }
            if how == ContactInTime::LaggedLimited {
                for update in updates {
                    assert!(update.energy <= 0.0, "{name}: {update:?}");
                }
            }
            if let ContactInTime::LaggedRelaxed { fraction } = how {
                // No update creates more than its share of the kinetic
                // energy the step starts with (the last line's).
                for (index, update) in updates.iter().enumerate() {
                    let kinetic = index
                        .checked_sub(1)
                        .and_then(|last| ledger.get(last))
                        .map_or(0.0, |line| line.kinetic);
                    assert!(
                        update.energy <= fraction * kinetic + 1e-15 * released,
                        "{name} {how:?} step {index}: {update:?}, kinetic {kinetic}"
                    );
                }
            }
            if how == ContactInTime::Lagged {
                // Each multiplier update raises the stored energy at a fixed
                // shape (ascent on the dual; see `in_time`).
                assert!(updates.iter().all(|u| u.energy >= 0.0));
                assert!(booked > 0.0);
            }
        }
    }
    Ok(())
}

/// The block of `tests/tissue_damping.rs` released from the shape a
/// sideways weight gave it: the ledger of `steps` steps.
fn release(consistent: bool, dt: f64, steps: usize) -> Result<Vec<EnergyStep>, Box<dyn Error>> {
    let side = 0.032;
    let solid = Solid::block(
        Vector3::zeros(),
        Vector3::repeat(side),
        [4; 3],
        Material {
            shear_modulus: SHEAR,
            bulk_modulus: 1000.0 * SHEAR,
            fibre_law: None,
        },
        Vector3::y(),
    )?;
    let attachments = solid
        .reference()
        .iter()
        .enumerate()
        .filter(|(_, p)| p.y.abs() < 1e-12)
        .map(|(node, p)| Attachment {
            node,
            link: 0,
            location: *p,
        })
        .collect();
    let start = solid.reference().to_vec();
    let bricks = solid.elements().len();
    let settings = CouplingSettings::without_contact(
        NewtonOptions {
            force_tolerance: 1e-7,
            max_iterations: 100,
            linear_tolerance: 1e-12,
            max_linear_iterations: 10_000,
        },
        4,
    );
    let body = TissueBody {
        solid,
        attachments,
        touch: None,
        start,
    };
    let mut tissue = CoupledTissue::new(vec![body], Vec::new(), &[], &[], settings)?;
    tissue.set_densities(0, &vec![DENSITY; bricks])?;
    tissue.path.consistent_start = consistent;
    let skeleton = one_fixed_link()?;
    tissue.dynamics.gravity = Some(Vector3::new(GRAVITY, 0.0, 0.0));
    tissue.hold(&skeleton, &at(0.0), &[vec![0.0]])?;
    tissue.dynamics = TissueDynamics {
        gravity: None,
        inertia: Some(InertiaOptions {
            integrator: Integrator::TRAPEZOIDAL,
            mass: MassMatrix::Lumped,
        }),
    };
    tissue.ledger = Some(Vec::new());
    for _ in 0..steps {
        tissue.step(&skeleton, &at(0.0), &[vec![0.0]], dt)?;
    }
    Ok(tissue.ledger.take().unwrap_or_default())
}

#[test]
fn a_consistent_start_removes_the_first_step_s_error() -> TestResult {
    // P9: started at rest with no acceleration while out of balance, the
    // trapezoidal rule is half a step late and the first step's numerical
    // line holds that start (2.2e-6 J in P9's run). With the acceleration
    // of the forces at the release it is the size of a later step's.
    let (dt, steps) = (0.0025, 40);
    let mut firsts = Vec::new();
    for consistent in [false, true] {
        let ledger = release(consistent, dt, steps)?;
        let first = ledger.first().map_or(f64::NAN, |line| line.numerical);
        let released = ledger
            .first()
            .map_or(0.0, |line| line.elastic - line.d_elastic);
        let later = ledger
            .iter()
            .skip(1)
            .map(|line| line.numerical.abs())
            .fold(0.0, f64::max);
        let total = EnergyStep::total(&ledger);
        println!(
            "consistent start {consistent}: numerical in the first step {first:+.3e} J, largest \
             in a later step {later:.3e} J, over {steps} steps {:+.3e} J, of {released:.3e} J \
             released",
            total.numerical
        );
        firsts.push((first, later, released));
    }
    let (at_rest, _, released) = firsts[0];
    let (consistent, later, _) = firsts[1];
    assert!(at_rest.abs() > 1e-3 * released, "at rest: {at_rest}");
    assert!(
        consistent.abs() < 0.1 * at_rest.abs()
            && consistent.abs() < 2.0 * later.max(1e-9 * released),
        "consistent: {consistent} against {at_rest} at rest and {later} later"
    );
    Ok(())
}
