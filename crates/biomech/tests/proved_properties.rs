//! Sampled checks of the properties proved in `proofs/`.
//!
//! Every test here pairs with one machine-checked theorem; the comment above
//! each test names it and `proofs/claims.toml` records the pairing. The
//! theorem proves the property for the real-number equations. The test
//! exercises the same property on the implementation at many sampled inputs,
//! so a change to the code that breaks a proved law is caught even though the
//! proof never reads the Rust source.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::convert::Infallible;
use std::error::Error;
use std::f64::consts::{PI, SQRT_2};

use biomech::bone::beam::{reference_point, station_strain, BeamSettings, SectionLoad};
use biomech::bone::frame::{forearm_twist, Joining};
use biomech::bone::material::CorticalBone;
use biomech::bone::section::{
    station_fractions, BoneSection, Member, SegmentGeometry, Solid as BoneSolid,
    Station as BoneStation, Torsion, Wall,
};
use biomech::control::{box_constrained_quadratic, share_load};
use biomech::convergence::{observed_order, richardson};
use biomech::geometry::mesh::TriangleMesh;
use biomech::geometry::sdf::{SdfSettings, SignedDistanceGrid};
use biomech::integrate::{dopri5, rk4_step, tr_bdf2, Tolerance};
use biomech::interfaces::barrier::{barrier, barrier_curvature, barrier_slope, time_of_impact};
use biomech::interfaces::patch_test::{nodal_forces, Method, Patch, Tested};
use biomech::interfaces::plane::{Elastic as InterfaceElastic, PlaneState};
use biomech::ligament::LigamentLaw;
use biomech::multibody::{Joint, LinkSpec, Multibody, MultibodyError};
use biomech::muscle::activation::activation_rate;
use biomech::muscle::curves::{
    active_force_length, force_velocity, force_velocity_inverse, tendon_energy, tendon_force,
    tendon_length, PassiveForceLength,
};
use biomech::muscle::unit::{MuscleError, MuscleParameters};
use biomech::path::{MusclePath, PathError, PathPoint, PathWrap, Sliding};
use biomech::plane::analysis::{displacement_at, solve};
use biomech::plane::mesh::Mesh;
use biomech::plane::shape::{quadratic, Layout, QUAD9_NODES};
use biomech::plane::{Elastic, Kind};
use biomech::shape::fourier::FourierSection;
use biomech::shape::hex::{
    bernstein_coefficients, jacobian, quality, CORNERS_POSITIVE_INSIDE_NEGATIVE,
};
use biomech::shape::map::{
    boundary_surface, push_forward, BentBar, BroadBlock, CubeMap, FibreTemplate, Spindle,
};
use biomech::shape::sweep::{ring_surface, slice_along_x, Station};
use biomech::spatial::rotation_about;
use biomech::tissue::contact::contact_pressure;
use biomech::tissue::contact::smooth_interpolant;
use biomech::tissue::duplication::SplitLattice;
use biomech::tissue::dynamics::{
    BodyMass, GroupMass, Inertia, Integrator, MassMatrix, NodeMotion, Prediction, Weight,
};
use biomech::tissue::element::{Brick, ElementMaterial};
use biomech::tissue::fibre_field::FibreField;
use biomech::tissue::lattice::trilinear_weights;
use biomech::tissue::lattice::{trilinear_gradients, Lattice, LatticeSettings};
use biomech::tissue::material::{isochoric_response, FibreLaw, FibreResponse};
use biomech::tissue::membrane::{ring_vertex_imbalance, thickness_stretch, PressedRing, SheetLaw};
use biomech::tissue::rod::{beam_stress, rectangle, resultants};
use biomech::tissue::solid::Element;
use biomech::tissue::solid::{Curvature, Material, Solid, SolidError};
use biomech::tissue::stress::{self as tissue_stress, Recovery, RecoveryMethod};
use biomech::tissue::system::{EnergyTerm, NodeSpring, NodeSprings};
use biomech::tissue::tie::{Tie, TiedPoint};
use biomech::tissue::viscosity::{damping_ratio_of_decrement, RateRule, ViscousBody, Voigt};
use biomech::wrap::{wrap, Obstacle, Sense};
use nalgebra::{DMatrix, DVector, Matrix2, Matrix3, Vector2, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

/// `count + 1` evenly spaced values from `from` to `to`.
fn grid(from: f64, to: f64, count: u32) -> impl Iterator<Item = f64> {
    (0..=count).map(move |i| from + (to - from) * f64::from(i) / f64::from(count))
}

/// Central-difference estimate of the derivative of `f` at `x`.
fn central(f: impl Fn(f64) -> f64, x: f64, h: f64) -> f64 {
    (f(x + h) - f(x - h)) / (2.0 * h)
}

/// Composite Simpson estimate of the integral of `f` from `a` to `b`.
fn simpson(f: impl Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    let intervals = 2000;
    let h = (b - a) / f64::from(intervals);
    let mut sum = f(a) + f(b);
    for i in 1..intervals {
        let weight = if i % 2 == 1 { 4.0 } else { 2.0 };
        sum += weight * f(a + h * f64::from(i));
    }
    sum * h / 3.0
}

// ---------------------------------------------------------------- muscle ----

/// Tendon strain parameters sampled; the model's default is 0.049.
const TENDON_STRAINS: [f64; 4] = [0.02, 0.033, 0.049, 0.1];
/// Passive strain parameters sampled; the published curve's is 0.6 and the
/// arm's line muscles' 0.50 (passive round M1).
const PASSIVE_STRAINS: [f64; 5] = [0.3, 0.45, 0.5, 0.6, 0.9];
/// Passive shapes sampled: the published curve's 4 and the arm's 9.86.
const PASSIVE_SHAPES: [f64; 2] = [4.0, 9.86];

/// Every sampled passive curve.
fn passive_curves() -> impl Iterator<Item = PassiveForceLength> {
    PASSIVE_SHAPES.into_iter().flat_map(|shape| {
        PASSIVE_STRAINS
            .into_iter()
            .map(move |strain_at_one| PassiveForceLength {
                shape,
                strain_at_one,
            })
    })
}
/// Sum of the three peak coefficients `b1` of `ACTIVE` in `curves.rs`.
const ACTIVE_PEAK_SUM: f64 = 0.8150671134243542 + 0.433004984392647 + 0.1;
/// The fibre length at which the width `b3 + b4 * l` of the second Gaussian of
/// the active curve is exactly zero in double precision.
const ZERO_WIDTH_LENGTH: f64 = 0.149_468_896_994_696_2;

// Kenoma.Muscle.forceVelocity_strictMono
#[test]
fn force_velocity_rises_strictly_with_velocity() {
    let mut last = f64::NEG_INFINITY;
    for v in grid(-20.0, 20.0, 8000) {
        let now = force_velocity(v).0;
        assert!(now > last, "not increasing at v = {v}");
        last = now;
    }
}

// Kenoma.Muscle.forceVelocity_inverse
#[test]
fn force_velocity_inverse_undoes_force_velocity_both_ways() {
    for v in grid(-5.0, 5.0, 2000) {
        let back = force_velocity_inverse(force_velocity(v).0);
        assert!(
            (back - v).abs() < 1e-10 * v.abs().max(1.0),
            "v = {v}, got {back}"
        );
    }
    for multiplier in grid(-1.0, 2.5, 2000) {
        let back = force_velocity(force_velocity_inverse(multiplier)).0;
        assert!(
            (back - multiplier).abs() < 1e-12,
            "multiplier = {multiplier}, got {back}"
        );
    }
}

// Kenoma.Muscle.hasDerivAt_forceVelocity
#[test]
fn force_velocity_slope_is_its_derivative() {
    for v in grid(-3.0, 3.0, 600) {
        let numeric = central(|x| force_velocity(x).0, v, 1e-6);
        let slope = force_velocity(v).1;
        assert!(
            (numeric - slope).abs() < 1e-7 * slope.abs().max(1.0),
            "v = {v}: numeric {numeric}, slope {slope}"
        );
    }
}

// Kenoma.Muscle.tendonForce_strictMono
#[test]
fn tendon_force_rises_strictly_with_length() {
    for strain in TENDON_STRAINS {
        let mut last = f64::NEG_INFINITY;
        for l in grid(0.9, 1.15, 5000) {
            let now = tendon_force(l, strain).0;
            assert!(now > last, "strain {strain}: not increasing at l = {l}");
            last = now;
        }
    }
}

// Kenoma.Muscle.tendonForce_reference_points
#[test]
fn tendon_force_is_zero_at_slack_and_one_at_the_strain_parameter() {
    for strain in grid(0.01, 0.2, 190) {
        assert_eq!(tendon_force(1.0, strain).0, 0.0, "strain {strain}");
        assert!(
            (tendon_force(1.0 + strain, strain).0 - 1.0).abs() < 1e-12,
            "strain {strain}"
        );
    }
}

// Kenoma.Muscle.tendonLength_inverse
#[test]
fn tendon_length_undoes_tendon_force_both_ways() {
    for strain in TENDON_STRAINS {
        for l in grid(0.95, 1.12, 1000) {
            let back = tendon_length(tendon_force(l, strain).0, strain);
            assert!(
                (back - l).abs() < 1e-11,
                "strain {strain}, l = {l}, got {back}"
            );
        }
        // Every force the curve can produce lies above −c3 = −0.2.
        for force in grid(-0.19, 5.0, 1000) {
            let back = tendon_force(tendon_length(force, strain), strain).0;
            assert!(
                (back - force).abs() < 1e-12 * force.abs().max(1.0),
                "strain {strain}, force = {force}, got {back}"
            );
        }
    }
}

// Kenoma.Muscle.hasDerivAt_tendonForce
#[test]
fn tendon_force_slope_is_its_derivative() {
    for strain in TENDON_STRAINS {
        for l in grid(0.97, 1.1, 260) {
            let numeric = central(|x| tendon_force(x, strain).0, l, 1e-6);
            let slope = tendon_force(l, strain).1;
            assert!(
                (numeric - slope).abs() < 1e-6 * slope.abs().max(1.0),
                "strain {strain}, l = {l}: numeric {numeric}, slope {slope}"
            );
        }
    }
}

// Kenoma.Muscle.tendonEnergy_antiderivative
#[test]
fn tendon_energy_is_the_area_under_tendon_force() {
    for strain in TENDON_STRAINS {
        assert_eq!(tendon_energy(1.0, strain), 0.0, "strain {strain}");
        for l in grid(0.98, 1.08, 100) {
            let force = tendon_force(l, strain).0;
            let numeric = central(|x| tendon_energy(x, strain), l, 1e-6);
            assert!(
                (numeric - force).abs() < 1e-7 * force.abs().max(1.0),
                "strain {strain}, l = {l}: dE/dl {numeric}, force {force}"
            );
            let energy = tendon_energy(l, strain);
            let area = simpson(|x| tendon_force(x, strain).0, 1.0, l);
            assert!(
                (energy - area).abs() < 1e-9 * energy.abs().max(1.0),
                "strain {strain}, l = {l}: energy {energy}, area {area}"
            );
        }
    }
}

// Kenoma.Muscle.passiveForceLength_strictMono
#[test]
fn passive_force_rises_strictly_with_length() {
    for curve in passive_curves() {
        let mut last = f64::NEG_INFINITY;
        for l in grid(0.0, 2.0, 4000) {
            let now = curve.value(l).0;
            assert!(now > last, "{curve:?}: not increasing at l = {l}");
            last = now;
        }
    }
}

// Kenoma.Muscle.passiveForceLength_reference_points
#[test]
fn passive_force_is_zero_at_a_fifth_and_one_at_the_strain_parameter() {
    for shape in PASSIVE_SHAPES {
        for strain_at_one in grid(0.2, 1.2, 200) {
            let curve = PassiveForceLength {
                shape,
                strain_at_one,
            };
            assert_eq!(curve.value(0.2).0, 0.0, "{curve:?}");
            assert!(
                (curve.value(1.0 + strain_at_one).0 - 1.0).abs() < 1e-12,
                "{curve:?}"
            );
        }
    }
}

// Kenoma.Muscle.hasDerivAt_passiveForceLength
#[test]
fn passive_force_slope_is_its_derivative() {
    for curve in passive_curves() {
        for l in grid(0.3, 1.8, 300) {
            let numeric = central(|x| curve.value(x).0, l, 1e-6);
            let slope = curve.value(l).1;
            assert!(
                (numeric - slope).abs() < 1e-6 * slope.abs().max(1.0),
                "{curve:?}, l = {l}: numeric {numeric}, slope {slope}"
            );
        }
    }
}

// Kenoma.Muscle.passiveEnergy_antiderivative
#[test]
fn passive_energy_is_the_area_under_passive_force() {
    for curve in passive_curves() {
        assert_eq!(curve.energy(0.2), 0.0, "{curve:?}");
        for l in grid(0.25, 1.7, 145) {
            let force = curve.value(l).0;
            let numeric = central(|x| curve.energy(x), l, 1e-6);
            assert!(
                (numeric - force).abs() < 1e-7 * force.abs().max(1.0),
                "{curve:?}, l = {l}: dE/dl {numeric}, force {force}"
            );
            let energy = curve.energy(l);
            let area = simpson(|x| curve.value(x).0, 0.2, l);
            assert!(
                (energy - area).abs() < 1e-7 * energy.abs().max(1.0),
                "{curve:?}, l = {l}: energy {energy}, area {area}"
            );
        }
    }
}

// Kenoma.Muscle.activeForceLength_bounds
#[test]
fn active_force_length_is_positive_and_bounded() {
    let lengths = grid(-10.0, 10.0, 40_000).chain([ZERO_WIDTH_LENGTH]);
    for l in lengths {
        let value = active_force_length(l).0;
        assert!(
            value > 0.0 && value <= ACTIVE_PEAK_SUM,
            "l = {l}: multiplier {value}"
        );
    }
}

// Kenoma.Muscle.hasDerivAt_activeForceLength
#[test]
fn active_force_length_slope_is_its_derivative() {
    // Every length of 0.15 or more keeps both length-dependent widths non-zero.
    for l in grid(0.15, 2.5, 470) {
        let numeric = central(|x| active_force_length(x).0, l, 1e-6);
        let slope = active_force_length(l).1;
        assert!(
            (numeric - slope).abs() < 1e-6 * slope.abs().max(1.0),
            "l = {l}: numeric {numeric}, slope {slope}"
        );
    }
}

// Kenoma.Muscle.continuous_activeForceLength
#[test]
fn active_force_length_is_continuous_where_a_width_vanishes() {
    // At this length the second Gaussian divides by a width of exactly zero.
    // Its value there must be the limit from both sides: no jump and no NaN.
    let at = active_force_length(ZERO_WIDTH_LENGTH).0;
    assert!(at.is_finite() && at > 0.0, "value {at}");
    for delta in [1e-3, 1e-6, 1e-9, 1e-12, 1e-15] {
        for side in [-1.0, 1.0] {
            let near = active_force_length(ZERO_WIDTH_LENGTH + side * delta).0;
            assert!(
                (near - at).abs() <= 0.1 * delta + 1e-15,
                "jump of {} at distance {delta}",
                near - at
            );
        }
    }
    for neighbour in [ZERO_WIDTH_LENGTH.next_down(), ZERO_WIDTH_LENGTH.next_up()] {
        assert!((active_force_length(neighbour).0 - at).abs() <= 1e-15);
    }
    // Across the whole neighbourhood the curve moves in small steps.
    let mut last = active_force_length(0.1).0;
    for l in grid(0.1, 0.2, 100_000).skip(1) {
        let now = active_force_length(l).0;
        assert!(
            (now - last).abs() < 1e-6,
            "step of {} at l = {l}",
            now - last
        );
        last = now;
    }
}

/// Activation and deactivation time constants sampled, in seconds.
const TIME_CONSTANTS: [(f64, f64); 3] = [(0.015, 0.06), (0.01, 0.04), (0.5, 0.2)];
/// Smoothing factors sampled, from no blending to a sharp switch.
const SMOOTHINGS: [f64; 4] = [0.0, 0.1, 10.0, 1.0e3];

// Kenoma.Muscle.activationRate_sign
#[test]
fn activation_moves_towards_excitation() {
    for (rise, fall) in TIME_CONSTANTS {
        for smoothing in SMOOTHINGS {
            for a in grid(0.0, 1.5, 60) {
                for e in grid(-0.5, 1.5, 80) {
                    let rate = activation_rate(a, e, rise, fall, smoothing);
                    if a < e {
                        assert!(rate > 0.0, "a = {a}, e = {e}: rate {rate}");
                    } else if a > e {
                        assert!(rate < 0.0, "a = {a}, e = {e}: rate {rate}");
                    } else {
                        assert_eq!(rate, 0.0, "a = e = {a}");
                    }
                }
                assert_eq!(activation_rate(a, a, rise, fall, smoothing), 0.0);
            }
        }
    }
}

// Kenoma.Muscle.activation_stays_in_unit_interval
#[test]
fn activation_rate_points_inward_at_zero_and_one() -> TestResult {
    for (rise, fall) in TIME_CONSTANTS {
        for smoothing in SMOOTHINGS {
            for e in grid(0.0, 1.0, 200) {
                assert!(activation_rate(0.0, e, rise, fall, smoothing) >= 0.0);
                assert!(activation_rate(1.0, e, rise, fall, smoothing) <= 0.0);
            }
        }
    }
    // Driven by a square wave between no and full excitation, the integrated
    // activation never leaves the interval.
    let (rise, fall, smoothing) = (0.015, 0.06, 10.0);
    let mut activation = DVector::from_element(1, 0.0);
    for step in 0..20_000 {
        let excitation = if (step / 2500) % 2 == 0 { 1.0 } else { 0.0 };
        let mut rate = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, Infallible> {
            Ok(DVector::from_element(
                1,
                activation_rate(y[0], excitation, rise, fall, smoothing),
            ))
        };
        activation = rk4_step(&mut rate, 0.0, &activation, 1e-4)?;
        assert!(
            (0.0..=1.0).contains(&activation[0]),
            "activation {} at step {step}",
            activation[0]
        );
    }
    Ok(())
}

// Kenoma.Muscle.pennation_fibre_velocity
#[test]
fn fibre_velocity_is_cos_pennation_times_along_tendon_velocity() -> TestResult {
    for pennation in [0.0, 0.2, 0.5, 1.0] {
        let muscle = MuscleParameters::new(1000.0, 0.1, 0.2, pennation);
        for mt_length in grid(0.24, 0.36, 60) {
            for mt_velocity in [-0.4, 0.15, 0.9] {
                let state = muscle.rigid_tendon(mt_length, mt_velocity, 0.5)?;
                let cos = state.pennation_angle.cos();
                assert!(cos > 0.0 && cos <= 1.0, "cos {cos}");
                assert!((state.fiber_velocity - mt_velocity * cos).abs() < 1e-12);
                // The fibre length a moment earlier and later, the tendon being rigid.
                let dt = 1e-6;
                let later = muscle
                    .rigid_tendon(mt_length + mt_velocity * dt, mt_velocity, 0.5)?
                    .fiber_length;
                let earlier = muscle
                    .rigid_tendon(mt_length - mt_velocity * dt, mt_velocity, 0.5)?
                    .fiber_length;
                let numeric = (later - earlier) / (2.0 * dt);
                assert!(
                    (numeric - state.fiber_velocity).abs() < 1e-8,
                    "pennation {pennation}, length {mt_length}: numeric {numeric}, reported {}",
                    state.fiber_velocity
                );
            }
        }
    }
    Ok(())
}

/// Fibre force along the tendon, in units of the maximum isometric force,
/// when the tendon carries the normalised force `force` and is not changing
/// length: the quantity `equilibrium` balances against `force`. A tendon
/// stretched to carry `force` leaves the fibres the room that a rigid tendon
/// leaves in a unit shorter by the stretch, so `rigid_tendon` evaluates it.
fn fibre_force_along_tendon(
    muscle: &MuscleParameters,
    mt_length: f64,
    mt_velocity: f64,
    activation: f64,
    force: f64,
) -> Result<f64, MuscleError> {
    let stretch = muscle.tendon_slack_length
        * (tendon_length(force, muscle.tendon_strain_at_one_norm_force) - 1.0);
    let state = muscle.rigid_tendon(mt_length - stretch, mt_velocity, activation)?;
    Ok(state.tendon_force / muscle.max_isometric_force)
}

/// The largest normalised tendon force, up to 5, whose tendon still leaves
/// the fibres a little room along the tendon.
fn largest_fitting_force(muscle: &MuscleParameters, mt_length: f64) -> f64 {
    tendon_force(
        0.999 * mt_length / muscle.tendon_slack_length,
        muscle.tendon_strain_at_one_norm_force,
    )
    .0
    .min(5.0)
}

/// `(force, fibre force along the tendon)` on an even grid of tendon forces
/// from zero to `top`.
fn balance_samples(
    muscle: &MuscleParameters,
    (mt_length, mt_velocity, activation): (f64, f64, f64),
    top: f64,
) -> Result<Vec<(f64, f64)>, MuscleError> {
    grid(0.0, top, 4000)
        .map(|force| {
            fibre_force_along_tendon(muscle, mt_length, mt_velocity, activation, force)
                .map(|fibre| (force, fibre))
        })
        .collect()
}

/// How many times `force − fibre force` changes from negative to non-negative
/// or back along the samples.
fn sign_changes(samples: &[(f64, f64)]) -> usize {
    samples
        .windows(2)
        .filter(|pair| (pair[0].0 - pair[0].1 < 0.0) != (pair[1].0 - pair[1].1 < 0.0))
        .count()
}

// Kenoma.Muscle.equilibrium_exists
#[test]
fn equilibrium_finds_a_balance_point_whenever_its_bracket_is_valid() -> TestResult {
    let mut balanced = 0;
    let mut slack = 0;
    for pennation in [0.0, 0.3, 0.8] {
        let muscle = MuscleParameters::new(800.0, 0.12, 0.25, pennation);
        let peak = muscle.max_isometric_force;
        for mt_length in grid(0.22, 0.45, 45) {
            for mt_velocity in [-0.5, 0.0, 0.4] {
                for activation in [0.0, 0.01, 0.4, 1.0] {
                    match muscle.equilibrium(mt_length, mt_velocity, activation) {
                        Ok(state) if state.tendon_force > 0.0 => {
                            // The state returned is a root of the residual: the
                            // fibre force along the tendon equals the tendon
                            // force, and the tendon force is the one its
                            // length gives on the tendon curve.
                            let along = (state.active_fiber_force + state.passive_fiber_force)
                                * state.pennation_angle.cos();
                            assert!(
                                (along - state.tendon_force).abs() < 1e-9 * peak,
                                "length {mt_length}, velocity {mt_velocity}, activation \
                                 {activation}: fibre {along} N, tendon {} N",
                                state.tendon_force
                            );
                            let from_curve = peak
                                * tendon_force(
                                    state.tendon_length / muscle.tendon_slack_length,
                                    muscle.tendon_strain_at_one_norm_force,
                                )
                                .0;
                            assert!((from_curve - state.tendon_force).abs() < 1e-9 * peak);
                            balanced += 1;
                        }
                        Ok(state) => {
                            // Reported slack: at slack length the fibres do not pull.
                            assert_eq!(state.tendon_force, 0.0);
                            let pull = fibre_force_along_tendon(
                                &muscle,
                                mt_length,
                                mt_velocity,
                                activation,
                                0.0,
                            )?;
                            assert!(pull <= 1e-15, "slack reported with pull {pull}");
                            slack += 1;
                        }
                        Err(MuscleError::TooShort { .. }) => {
                            assert!(mt_length <= muscle.tendon_slack_length);
                        }
                        Err(error) => return Err(error.into()),
                    }
                }
            }
        }
    }
    assert!(
        balanced > 1000 && slack > 10,
        "{balanced} balanced, {slack} slack"
    );
    Ok(())
}

// Kenoma.Muscle.equilibrium_unique_of_antitone
#[test]
fn equilibrium_is_the_only_root_when_fibre_force_falls_with_tendon_force() -> TestResult {
    let mut checked = 0;
    for pennation in [0.0, 0.4] {
        let muscle = MuscleParameters::new(500.0, 0.1, 0.2, pennation);
        for mt_length in grid(0.25, 0.34, 18) {
            for mt_velocity in [-0.3, 0.0] {
                for activation in [0.0, 0.3, 1.0] {
                    let inputs = (mt_length, mt_velocity, activation);
                    let top = largest_fitting_force(&muscle, mt_length);
                    let samples = balance_samples(&muscle, inputs, top)?;
                    // The theorem's condition, on the samples: a larger tendon
                    // force never increases the fibre force along the tendon.
                    if samples.windows(2).any(|pair| pair[1].1 > pair[0].1) {
                        continue;
                    }
                    assert!(sign_changes(&samples) <= 1, "{inputs:?}");
                    let state = muscle.equilibrium(mt_length, mt_velocity, activation)?;
                    if state.tendon_force > 0.0 {
                        // The answer sits in the one cell where the sign changes.
                        let force = state.tendon_force / muscle.max_isometric_force;
                        let cell = samples
                            .windows(2)
                            .find(|pair| pair[0].0 <= force && force <= pair[1].0)
                            .ok_or("equilibrium force outside the sampled bracket")?;
                        assert!(
                            cell[0].0 - cell[0].1 <= 0.0 && cell[1].0 - cell[1].1 >= 0.0,
                            "{inputs:?}"
                        );
                        checked += 1;
                    }
                }
            }
        }
    }
    assert!(
        checked > 50,
        "only {checked} cases met the theorem's condition"
    );

    // Without that condition the root need not be unique. A tendon thirty
    // times the optimal fibre length, far beyond any human muscle, with fully
    // active fibres on the falling side of the active curve, has three balance
    // points; `equilibrium` returns one of them.
    let long_tendon = MuscleParameters::new(500.0, 0.04, 1.2, 0.0);
    let inputs = (1.2 + 0.102, 0.0, 1.0);
    let samples = balance_samples(&long_tendon, inputs, 2.0)?;
    assert!(samples.windows(2).any(|pair| pair[1].1 > pair[0].1));
    assert_eq!(sign_changes(&samples), 3);
    let state = long_tendon.equilibrium(inputs.0, inputs.1, inputs.2)?;
    let force = state.tendon_force / long_tendon.max_isometric_force;
    let fibre = fibre_force_along_tendon(&long_tendon, inputs.0, inputs.1, inputs.2, force)?;
    assert!(
        (force - fibre).abs() < 1e-9,
        "force {force}, fibre force {fibre}"
    );
    Ok(())
}

// Kenoma.Muscle.equilibrium_unique_zero_pennation
#[test]
fn unpennated_equilibrium_is_unique_on_the_rising_side() -> TestResult {
    let muscle = MuscleParameters::new(500.0, 0.1, 0.2, 0.0);
    let (optimal, slack_length) = (muscle.optimal_fiber_length, muscle.tendon_slack_length);
    let mut checked = 0;
    for mt_length in grid(0.245, 0.3, 22) {
        for mt_velocity in [-0.2, 0.0, 0.3] {
            for activation in [0.0, 0.2, 0.6, 1.0] {
                let inputs = (mt_length, mt_velocity, activation);
                let top = largest_fitting_force(&muscle, mt_length);
                // Normalised fibre lengths the bracket spans, longest at zero force.
                let longest = (mt_length - slack_length) / optimal;
                let shortest = (mt_length
                    - slack_length * tendon_length(top, muscle.tendon_strain_at_one_norm_force))
                    / optimal;
                // The theorem's condition, on samples: fibre force does not
                // fall as the fibre lengthens over those lengths.
                let fibre_force = |x: f64| -> Result<f64, MuscleError> {
                    Ok(muscle
                        .rigid_tendon(slack_length + x * optimal, mt_velocity, activation)?
                        .tendon_force)
                };
                let by_length = grid(shortest, longest, 2000)
                    .map(fibre_force)
                    .collect::<Result<Vec<f64>, MuscleError>>()?;
                if by_length.windows(2).any(|pair| pair[1] < pair[0]) {
                    continue;
                }
                let samples = balance_samples(&muscle, inputs, top)?;
                assert!(sign_changes(&samples) <= 1, "{inputs:?}");
                let state = muscle.equilibrium(mt_length, mt_velocity, activation)?;
                if state.tendon_force > 0.0 {
                    assert_eq!(sign_changes(&samples), 1, "{inputs:?}");
                    let force = state.tendon_force / muscle.max_isometric_force;
                    let fibre = fibre_force_along_tendon(
                        &muscle,
                        mt_length,
                        mt_velocity,
                        activation,
                        force,
                    )?;
                    assert!((force - fibre).abs() < 1e-9, "{inputs:?}");
                    checked += 1;
                }
            }
        }
    }
    assert!(
        checked > 100,
        "only {checked} cases met the theorem's condition"
    );
    Ok(())
}

// Kenoma.Muscle.tendonForceRate_balances
#[test]
fn tendon_force_rate_velocity_balances_fibre_and_tendon_force() -> TestResult {
    for pennation in [0.0, 0.4] {
        let muscle = MuscleParameters::new(600.0, 0.1, 0.18, pennation);
        let peak = muscle.max_isometric_force;
        for mt_length in grid(0.25, 0.31, 12) {
            for activation in [0.05, 0.5, 1.0] {
                for force in grid(0.02, 1.4, 23) {
                    let (_, state) = muscle.tendon_force_rate(mt_length, 0.1, activation, force)?;
                    let along = (state.active_fiber_force + state.passive_fiber_force)
                        * state.pennation_angle.cos();
                    assert!(
                        (along - force * peak).abs() < 1e-9 * peak,
                        "length {mt_length}, activation {activation}, force {force}: fibre \
                         force along the tendon {along} N"
                    );
                }
            }
        }
    }
    Ok(())
}

// -------------------------------------------------------------- ligament ----

/// Ligament laws sampled: `(zero-load length, N/m, toe strain)`.
const LIGAMENTS: [(f64, f64, f64); 3] = [
    (0.02, 36_150.0, 0.03),
    (0.035, 12_000.0, 0.015),
    (0.012, 80_000.0, 0.06),
];

// Kenoma.Ligament.force_nonneg_and_monotone
#[test]
fn ligament_force_is_never_negative_and_never_falls() {
    for (rest, newtons_per_metre, toe) in LIGAMENTS {
        let law = LigamentLaw::from_linear_stiffness(rest, newtons_per_metre, toe);
        let mut last = 0.0;
        for length in grid(0.5 * rest, 1.4 * rest, 9000) {
            let force = law.state(length).force;
            assert!(force >= 0.0, "length {length}: force {force}");
            assert!(force >= last, "length {length}: force fell to {force}");
            last = force;
        }
    }
}

// Kenoma.Ligament.stiffness_is_derivative_and_continuous
#[test]
fn ligament_stiffness_is_the_derivative_of_force_without_jumps() {
    for (rest, newtons_per_metre, toe) in LIGAMENTS {
        let law = LigamentLaw::from_linear_stiffness(rest, newtons_per_metre, toe);
        let force = |length: f64| law.state(length).force;
        let step = 1e-9;
        for length in grid(0.9 * rest, 1.3 * rest, 400) {
            let numeric = central(force, length, step);
            let stiffness = law.state(length).stiffness;
            assert!(
                (numeric - stiffness).abs() < 1e-3 * newtons_per_metre,
                "length {length}: numeric {numeric}, stiffness {stiffness}"
            );
        }
        // At the two joins the slope from the left and from the right both
        // equal the reported stiffness, and the stiffness itself has no jump.
        for join in [rest, rest * (1.0 + 2.0 * toe)] {
            let stiffness = law.state(join).stiffness;
            let from_left = (force(join) - force(join - step)) / step;
            let from_right = (force(join + step) - force(join)) / step;
            assert!((from_left - stiffness).abs() < 1e-3 * newtons_per_metre);
            assert!((from_right - stiffness).abs() < 1e-3 * newtons_per_metre);
            let jump = law.state(join + step).stiffness - law.state(join - step).stiffness;
            assert!(
                jump.abs() < 1e-5 * newtons_per_metre,
                "stiffness jumps by {jump}"
            );
        }
    }
}

// Kenoma.Ligament.energy_antiderivative
#[test]
fn ligament_energy_is_the_area_under_force() {
    for (rest, newtons_per_metre, toe) in LIGAMENTS {
        let law = LigamentLaw::from_linear_stiffness(rest, newtons_per_metre, toe);
        for length in grid(0.5 * rest, rest, 50) {
            assert_eq!(law.state(length).energy, 0.0);
        }
        let largest = law.state(1.3 * rest).force;
        for length in grid(0.95 * rest, 1.3 * rest, 350) {
            let state = law.state(length);
            let numeric = central(|x| law.state(x).energy, length, 1e-8);
            assert!(
                (numeric - state.force).abs() < 1e-5 * largest,
                "length {length}: dE/dl {numeric}, force {}",
                state.force
            );
        }
        // The energy is the area under the force curve, across both joins.
        let end = 1.3 * rest;
        let toe_end = rest * (1.0 + 2.0 * toe);
        let area = simpson(|x| law.state(x).force, rest, toe_end)
            + simpson(|x| law.state(x).force, toe_end, end);
        let energy = law.state(end).energy;
        assert!(
            (energy - area).abs() < 1e-10 * energy,
            "energy {energy}, area {area}"
        );
    }
}

// ------------------------------------------------------------------ path ----

fn link(name: &str, parent: Option<usize>, joint: Joint, origin: Vector3<f64>) -> LinkSpec {
    LinkSpec {
        name: name.into(),
        parent,
        joint,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: origin,
        mass: 1.0,
        com: Vector3::new(0.0, -0.1, 0.0),
        inertia_about_com: Matrix3::identity() * 0.01,
    }
}

fn q(values: &[f64]) -> DVector<f64> {
    DVector::from_column_slice(values)
}

/// A fixed upper arm with a forearm on a hinge about z at the elbow, 0.3 m down.
fn planar_elbow() -> Result<Multibody, MultibodyError> {
    Multibody::new(
        &[
            link("upper", None, Joint::Fixed, Vector3::zeros()),
            link(
                "fore",
                Some(0),
                Joint::Revolute { axis: Vector3::z() },
                Vector3::new(0.0, -0.3, 0.0),
            ),
        ],
        Vector3::zeros(),
    )
}

/// A straight path from `a` up the upper arm from the elbow to `b` down the forearm.
fn planar_flexor(a: f64, b: f64) -> Result<MusclePath, PathError> {
    MusclePath::new(vec![
        PathPoint {
            link: 0,
            location: Vector3::new(0.0, -0.3 + a, 0.0),
        },
        PathPoint {
            link: 1,
            location: Vector3::new(0.0, -b, 0.0),
        },
    ])
}

/// Attachment distances `(a, b)` sampled for the planar path, in metres.
const PLANAR_ATTACHMENTS: [(f64, f64); 3] = [(0.25, 0.04), (0.1, 0.08), (0.05, 0.05)];

// Kenoma.Path.planar_path_length
#[test]
fn planar_path_length_is_the_triangle_formula() -> TestResult {
    let skeleton = planar_elbow()?;
    for (a, b) in PLANAR_ATTACHMENTS {
        let path = planar_flexor(a, b)?;
        for degrees in grid(5.0, 175.0, 170) {
            let theta = degrees.to_radians();
            let state = path.state(&skeleton, &q(&[theta]))?;
            let expected = (a * a + b * b + 2.0 * a * b * theta.cos()).sqrt();
            assert!(
                (state.length - expected).abs() < 1e-13,
                "a {a}, b {b}, {degrees} degrees: length {}, formula {expected}",
                state.length
            );
        }
    }
    Ok(())
}

// Kenoma.Path.planar_path_moment_arm
#[test]
fn planar_moment_arm_is_minus_the_slope_of_length() -> TestResult {
    let skeleton = planar_elbow()?;
    for (a, b) in PLANAR_ATTACHMENTS {
        let path = planar_flexor(a, b)?;
        for degrees in grid(5.0, 175.0, 170) {
            let theta = degrees.to_radians();
            let state = path.state(&skeleton, &q(&[theta]))?;
            let length = (a * a + b * b + 2.0 * a * b * theta.cos()).sqrt();
            let expected = a * b * theta.sin() / length;
            assert!(
                (state.moment_arms[0] - expected).abs() < 1e-12,
                "a {a}, b {b}, {degrees} degrees: moment arm {}, formula {expected}",
                state.moment_arms[0]
            );
            let step = 1e-6;
            let slope = (path.state(&skeleton, &q(&[theta + step]))?.length
                - path.state(&skeleton, &q(&[theta - step]))?.length)
                / (2.0 * step);
            assert!((state.moment_arms[0] + slope).abs() < 1e-9);
        }
    }
    Ok(())
}

// Kenoma.Path.span_length_rate
#[test]
fn moment_arms_are_minus_the_change_of_length_for_a_spatial_path() -> TestResult {
    // An upper arm on a shoulder hinge and a forearm on an elbow hinge whose
    // axis is tilted, so the spans move in three dimensions.
    let tilted = rotation_about(&Vector3::x(), 0.3) * Vector3::z();
    let skeleton = Multibody::new(
        &[
            link(
                "upper",
                None,
                Joint::Revolute { axis: Vector3::z() },
                Vector3::zeros(),
            ),
            link(
                "fore",
                Some(0),
                Joint::Revolute { axis: tilted },
                Vector3::new(0.0, -0.3, 0.0),
            ),
        ],
        Vector3::new(0.0, -9.81, 0.0),
    )?;
    let point = |link: usize, x: f64, y: f64, z: f64| PathPoint {
        link,
        location: Vector3::new(x, y, z),
    };
    let path = MusclePath::new(vec![
        point(0, 0.03, 0.02, 0.01),
        point(0, 0.025, -0.22, -0.01),
        point(1, 0.015, -0.05, 0.012),
        point(1, 0.0, -0.2, 0.0),
    ])?;
    for shoulder in grid(-1.0, 1.5, 5) {
        for elbow in grid(0.1, 2.2, 7) {
            let pose = q(&[shoulder, elbow]);
            let state = path.state(&skeleton, &pose)?;
            for coordinate in 0..2 {
                let step = 1e-6;
                let (mut plus, mut minus) = (pose.clone(), pose.clone());
                plus[coordinate] += step;
                minus[coordinate] -= step;
                let slope = (path.state(&skeleton, &plus)?.length
                    - path.state(&skeleton, &minus)?.length)
                    / (2.0 * step);
                assert!(
                    (state.moment_arms[coordinate] + slope).abs() < 1e-9,
                    "pose ({shoulder}, {elbow}), coordinate {coordinate}: moment arm {}, \
                     -dL/dq {}",
                    state.moment_arms[coordinate],
                    -slope
                );
            }
        }
    }
    Ok(())
}

// Kenoma.Path.tangent_point
#[test]
fn wrap_tangent_points_are_on_the_surface_and_tangent() -> TestResult {
    let centre = Vector3::new(0.1, -0.2, 0.05);
    let mut wrapped = 0;
    for radius in [0.015, 0.03] {
        let sphere = Obstacle::Sphere {
            center: centre,
            radius,
        };
        let cylinder = Obstacle::Cylinder {
            point: centre,
            axis: Vector3::z(),
            radius,
            sense: Sense::Shortest,
        };
        for (dp, ds) in [(0.08, 0.08), (0.05, 0.11), (0.2, 0.035)] {
            for phi in grid(1.2, 3.1, 19) {
                let p = centre + Vector3::new(dp, 0.0, 0.01);
                let s = centre + Vector3::new(ds * phi.cos(), ds * phi.sin(), -0.02);
                if let Some(found) = wrap(&p, &s, &sphere)? {
                    for (end, tangent) in [(p, found.first), (s, found.second)] {
                        let radial = tangent - centre;
                        let distance = (end - centre).norm();
                        assert!((radial.norm() - radius).abs() < 1e-14);
                        assert!((tangent - end).dot(&radial).abs() < 1e-14);
                        assert!(
                            ((tangent - end).norm_squared()
                                - (distance * distance - radius * radius))
                                .abs()
                                < 1e-14
                        );
                    }
                    wrapped += 1;
                }
                if let Some(found) = wrap(&p, &s, &cylinder)? {
                    // Seen along the axis the cylinder is a circle; the same
                    // three facts hold for the shadows of the two segments.
                    let flat = |v: Vector3<f64>| Vector3::new(v.x, v.y, 0.0);
                    for (end, tangent) in [(p, found.first), (s, found.second)] {
                        let radial = flat(tangent - centre);
                        let distance = flat(end - centre).norm();
                        let segment = flat(tangent - end);
                        assert!((radial.norm() - radius).abs() < 1e-14);
                        assert!(segment.dot(&radial).abs() < 1e-14);
                        assert!(
                            (segment.norm_squared() - (distance * distance - radius * radius))
                                .abs()
                                < 1e-14
                        );
                    }
                    wrapped += 1;
                }
            }
        }
    }
    assert!(wrapped > 60, "only {wrapped} wrapped paths were sampled");
    Ok(())
}

/// Length of the path from `p` to `s` past `obstacle`, wrapped or straight.
fn path_length(
    p: &Vector3<f64>,
    s: &Vector3<f64>,
    obstacle: &Obstacle,
) -> Result<(f64, bool), Box<dyn Error>> {
    Ok(match wrap(p, s, obstacle)? {
        Some(found) => (
            (p - found.first).norm() + found.arc_length + (found.second - s).norm(),
            true,
        ),
        None => ((p - s).norm(), false),
    })
}

// Kenoma.Path.wrap_length_continuous_at_first_contact
#[test]
fn wrapped_length_meets_straight_length_at_first_contact() -> TestResult {
    for radius in [0.01, 0.02, 0.035] {
        let obstacle = Obstacle::Sphere {
            center: Vector3::zeros(),
            radius,
        };
        for (dp, ds) in [(0.1, 0.1), (0.06, 0.15), (0.3, 0.04)] {
            // The angle between the points at which the straight line first
            // touches the sphere, and the length both formulas give there.
            let contact = (radius / dp).acos() + (radius / ds).acos();
            let at_contact =
                (dp * dp - radius * radius).sqrt() + (ds * ds - radius * radius).sqrt();
            let p = Vector3::new(dp, 0.0, 0.0);
            let s = |phi: f64| Vector3::new(ds * phi.cos(), ds * phi.sin(), 0.0);
            for offset in [1e-4, 1e-6, 1e-8] {
                let (clear, clear_wraps) = path_length(&p, &s(contact - offset), &obstacle)?;
                let (touching, touching_wraps) = path_length(&p, &s(contact + offset), &obstacle)?;
                assert!(
                    !clear_wraps && touching_wraps,
                    "the path should start to wrap at the contact angle"
                );
                // Both lengths approach the same value as the offset shrinks.
                assert!((clear - at_contact).abs() < ds * offset);
                assert!((touching - at_contact).abs() < ds * offset);
            }
        }
    }
    Ok(())
}

// Kenoma.Path.cylinder_path_unrolls
#[test]
fn cylinder_wrap_unrolls_to_a_straight_line() -> TestResult {
    let mut wrapped = 0;
    for radius in [0.012, 0.02] {
        for (dp, ds) in [(0.07, 0.07), (0.05, 0.12)] {
            for height in [-0.06, 0.0, 0.05] {
                for phi in grid(2.0, 3.1, 11) {
                    let obstacle = Obstacle::Cylinder {
                        point: Vector3::zeros(),
                        axis: Vector3::z(),
                        radius,
                        sense: Sense::Shortest,
                    };
                    let p = Vector3::new(dp, 0.0, 0.01);
                    let s = Vector3::new(ds * phi.cos(), ds * phi.sin(), 0.01 + height);
                    let arc = phi - (radius / dp).acos() - (radius / ds).acos();
                    let (length, wraps) = path_length(&p, &s, &obstacle)?;
                    assert_eq!(wraps, arc > 0.0);
                    if wraps {
                        let flat = (dp * dp - radius * radius).sqrt()
                            + radius * arc
                            + (ds * ds - radius * radius).sqrt();
                        assert!(
                            (length - flat.hypot(height)).abs() < 1e-14,
                            "length {length}, unrolled {}",
                            flat.hypot(height)
                        );
                        wrapped += 1;
                    }
                }
            }
        }
    }
    assert!(wrapped > 50, "only {wrapped} wrapped paths were sampled");
    Ok(())
}

// ---------------------------------------------------------- time stepping ----

/// Energy per unit mass of the oscillator `x'' = −ω² x`.
fn oscillator_energy(omega: f64, [x, v]: [f64; 2]) -> f64 {
    0.5 * v * v + 0.5 * omega * omega * x * x
}

/// The explicit Euler rule of the time-stepping lab (`TimeSteppingLab::step`,
/// method 0): `[angle + h * speed, speed + h * acceleration]`.
fn explicit_euler([x, v]: [f64; 2], h: f64, acceleration: impl Fn(f64) -> f64) -> [f64; 2] {
    [x + h * v, v + h * acceleration(x)]
}

/// The semi-implicit Euler rule of the time-stepping lab (method 1): the new
/// speed first, then the angle with the new speed.
fn semi_implicit_euler([x, v]: [f64; 2], h: f64, acceleration: impl Fn(f64) -> f64) -> [f64; 2] {
    let new_speed = v + h * acceleration(x);
    [x + h * new_speed, new_speed]
}

/// Frequencies (rad/s) and steps (s) sampled for the two Euler rules.
const OSCILLATORS: [(f64, f64); 4] = [(1.0, 0.1), (5.3, 0.02), (5.3, 0.3), (40.0, 0.01)];

// Kenoma.TimeStepping.explicitEuler_energy
#[test]
fn explicit_euler_multiplies_oscillator_energy_by_one_plus_h2w2() {
    for (omega, h) in OSCILLATORS {
        let factor = 1.0 + h * h * omega * omega;
        for start in [[1.0, 0.0], [0.3, -2.0], [-0.7, 4.1]] {
            let mut state = start;
            for step in 1..=50 {
                let before = oscillator_energy(omega, state);
                state = explicit_euler(state, h, |x| -omega * omega * x);
                let after = oscillator_energy(omega, state);
                assert!((after / before - factor).abs() < 1e-13 * factor);
                let total = after / oscillator_energy(omega, start);
                assert!((total / factor.powi(step) - 1.0).abs() < 1e-12);
            }
        }
    }
}

// Kenoma.TimeStepping.semiImplicitEuler_modifiedEnergy
#[test]
fn semi_implicit_euler_conserves_the_modified_energy() {
    for (omega, h) in OSCILLATORS {
        let modified =
            |[x, v]: [f64; 2]| oscillator_energy(omega, [x, v]) - 0.5 * h * omega * omega * x * v;
        for start in [[1.0, 0.0], [0.3, -2.0], [-0.7, 4.1]] {
            let initial = modified(start);
            let mut state = start;
            for _ in 0..5000 {
                state = semi_implicit_euler(state, h, |x| -omega * omega * x);
                assert!(
                    (modified(state) - initial).abs() < 1e-11 * initial.abs(),
                    "modified energy moved from {initial} to {}",
                    modified(state)
                );
            }
        }
    }
}

// Kenoma.TimeStepping.semiImplicitEuler_energy_bounded
#[test]
fn semi_implicit_euler_energy_stays_within_its_bound() {
    for (omega, h) in [
        (1.0, 0.1),
        (5.3, 0.02),
        (5.3, 0.3),
        (40.0, 0.01),
        (2.0, 0.95),
    ] {
        assert!(h * omega < 2.0);
        let bound = (2.0 + h * omega) / (2.0 - h * omega);
        for start in [[1.0, 0.0], [0.3, -2.0], [-0.7, 4.1]] {
            let initial = oscillator_energy(omega, start);
            let mut state = start;
            let mut largest: f64 = 0.0;
            for _ in 0..20_000 {
                state = semi_implicit_euler(state, h, |x| -omega * omega * x);
                largest = largest.max(oscillator_energy(omega, state) / initial);
            }
            assert!(
                largest <= bound * (1.0 + 1e-9),
                "energy reached {largest} times its start; the bound is {bound}"
            );
        }
    }
}

// Kenoma.TimeStepping.rk4_linear_step
#[test]
fn rk4_step_on_the_linear_test_equation_is_the_quartic_taylor_polynomial() -> TestResult {
    for lambda in [-3.0, -0.5, 0.7, 2.0] {
        for h in [0.01, 0.1, 0.5, 1.0] {
            let mut derivative =
                |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, Infallible> { Ok(y * lambda) };
            let start = 1.7;
            let next = rk4_step(&mut derivative, 0.0, &DVector::from_element(1, start), h)?;
            let z = h * lambda;
            let expected = (1.0 + z + z.powi(2) / 2.0 + z.powi(3) / 6.0 + z.powi(4) / 24.0) * start;
            assert!(
                (next[0] - expected).abs() < 1e-14 * expected.abs().max(1.0),
                "lambda {lambda}, h {h}: step gave {}, polynomial {expected}",
                next[0]
            );
        }
    }
    Ok(())
}

// Kenoma.TimeStepping.rk4_oscillator_energy
#[test]
fn rk4_step_multiplies_oscillator_energy_by_its_closed_form_factor() -> TestResult {
    let omega = 3.0;
    let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, Infallible> {
        Ok(DVector::from_vec(vec![y[1], -omega * omega * y[0]]))
    };
    for theta in grid(0.01, 2.0 * SQRT_2, 280) {
        let h = theta / omega;
        let factor = 1.0 - theta.powi(6) / 72.0 + theta.powi(8) / 576.0;
        assert!(
            factor <= 1.0 + 1e-12,
            "factor {factor} at h omega = {theta}"
        );
        for start in [[1.0, 0.0], [0.3, -2.0]] {
            let next = rk4_step(&mut derivative, 0.0, &DVector::from_vec(start.to_vec()), h)?;
            let ratio =
                oscillator_energy(omega, [next[0], next[1]]) / oscillator_energy(omega, start);
            assert!(
                (ratio - factor).abs() < 1e-13,
                "h omega = {theta}: energy ratio {ratio}, closed form {factor}"
            );
        }
    }
    Ok(())
}

/// The points `(t, y)` an integrator accepted, starting with the initial one.
type Steps = Vec<(f64, f64)>;

// Kenoma.TimeStepping.dopri5_linear_step
#[test]
fn dopri5_steps_on_the_linear_test_equation_follow_the_stability_polynomial() -> TestResult {
    let tolerance = Tolerance {
        absolute: 1e-9,
        relative: 1e-6,
    };
    for (lambda, end) in [(-1.0, 10.0), (-7.0, 3.0), (0.4, 6.0)] {
        let mut derivative =
            |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, Infallible> { Ok(y * lambda) };
        let mut steps: Steps = vec![(0.0, 1.0)];
        dopri5(
            &mut derivative,
            0.0,
            end,
            &DVector::from_element(1, 1.0),
            tolerance,
            &mut |t, y| steps.push((t, y[0])),
        )?;
        assert!(steps.len() > 10);
        let polynomial = |z: f64| {
            1.0 + z
                + z.powi(2) / 2.0
                + z.powi(3) / 6.0
                + z.powi(4) / 24.0
                + z.powi(5) / 120.0
                + z.powi(6) / 600.0
        };
        let estimate = |z: f64| {
            -97.0 * z.powi(5) / 120_000.0 + 13.0 * z.powi(6) / 40_000.0 - z.powi(7) / 24_000.0
        };
        for pair in steps.windows(2) {
            let ((t0, y0), (t1, y1)) = (pair[0], pair[1]);
            let expected = polynomial(lambda * (t1 - t0)) * y0;
            assert!(
                (y1 - expected).abs() < 1e-12 * y0.abs(),
                "lambda {lambda}: step from t = {t0} gave {y1}, polynomial {expected}"
            );
        }
        // The size of each following step is set by the error estimate of
        // the step before it, through the rule 0.9 · error^(−1/5).
        let mut compared = 0;
        for triple in steps.windows(3) {
            let ((t0, y0), (t1, y1), (t2, _)) = (triple[0], triple[1], triple[2]);
            if t2 >= end {
                continue; // the last step is cut to land on the end time
            }
            let h = t1 - t0;
            let scale = tolerance.absolute + tolerance.relative * y0.abs().max(y1.abs());
            let error = (estimate(lambda * h) * y0).abs() / scale;
            assert!(error <= 1.0, "an accepted step had error {error}");
            let expected = h * (0.9 * error.powf(-0.2)).clamp(0.2, 5.0);
            assert!(
                ((t2 - t1) / expected - 1.0).abs() < 1e-6,
                "lambda {lambda}: step after t = {t1} was {}, the rule gives {expected}",
                t2 - t1
            );
            compared += 1;
        }
        assert!(compared > 5);
    }
    Ok(())
}

// Kenoma.TimeStepping.dopri5_integrates_polynomials
#[test]
fn dopri5_integrates_quartic_forcing_exactly() -> TestResult {
    let tolerance = Tolerance {
        absolute: 1e-3,
        relative: 1e-3,
    };
    for power in 0..=4 {
        let mut derivative = |t: f64, _: &DVector<f64>| -> Result<DVector<f64>, Infallible> {
            Ok(DVector::from_element(1, t.powi(power)))
        };
        let (start, end, initial) = (0.3, 2.1, -0.4);
        let mut steps: Steps = vec![(start, initial)];
        dopri5(
            &mut derivative,
            start,
            end,
            &DVector::from_element(1, initial),
            tolerance,
            &mut |t, y| steps.push((t, y[0])),
        )?;
        let antiderivative = |t: f64| t.powi(power + 1) / f64::from(power + 1);
        // Every accepted step is exact, however coarse the tolerance.
        for pair in steps.windows(2) {
            let ((t0, y0), (t1, y1)) = (pair[0], pair[1]);
            let exact = y0 + antiderivative(t1) - antiderivative(t0);
            assert!(
                (y1 - exact).abs() < 1e-13,
                "power {power}: step from t = {t0} gave {y1}, exact {exact}"
            );
        }
    }
    Ok(())
}

/// `d` of `tr_bdf2`: `gamma / 2` with `gamma = 2 − √2`.
const TR_BDF2_D: f64 = 1.0 - SQRT_2 / 2.0;

/// The TR-BDF2 stability function at a real `z`.
fn tr_bdf2_stability(z: f64) -> f64 {
    (1.0 + (SQRT_2 - 1.0) * z) / (1.0 - TR_BDF2_D * z).powi(2)
}

/// Modulus of the TR-BDF2 stability function at `z = re + i·im`.
fn tr_bdf2_modulus(re: f64, im: f64) -> f64 {
    let a = SQRT_2 - 1.0;
    let numerator = (1.0 + a * re).hypot(a * im);
    let denominator = (1.0 - TR_BDF2_D * re).powi(2) + (TR_BDF2_D * im).powi(2);
    numerator / denominator
}

/// The state after the first step `tr_bdf2` takes from `start`, of size `h`.
///
/// The integrator's first trial step is a hundredth of the interval, and the
/// tolerance here is loose enough for that trial to be accepted whatever the
/// stiffness, so the step size is chosen by the caller, not by the error
/// control. The tolerance is still close enough to the size of the state for
/// the stage equations to be solved to rounding error: `tr_bdf2` measures its
/// Newton updates against the tolerance, so a state far below the tolerance
/// is advanced by stages accepted after a single pass, which meets the
/// tolerance but does not follow the stability function step by step.
fn tr_bdf2_first_step(
    derivative: &mut impl FnMut(f64, &DVector<f64>) -> Result<DVector<f64>, Infallible>,
    start: &DVector<f64>,
    h: f64,
) -> Result<DVector<f64>, Box<dyn Error>> {
    let tolerance = Tolerance {
        absolute: 10.0 * start.norm(),
        relative: 0.0,
    };
    let mut first: Option<(f64, DVector<f64>)> = None;
    tr_bdf2(derivative, 0.0, 100.0 * h, start, tolerance, &mut |t, y| {
        if first.is_none() {
            first = Some((t, y.clone()));
        }
    })?;
    let (time, state) = first.ok_or("no step was accepted")?;
    if (time / h - 1.0).abs() > 1e-12 {
        return Err(format!("the first step was {time}, not {h}").into());
    }
    Ok(state)
}

/// Step sizes, as `z = h·lambda`, sampled for single steps: from gentle to very stiff.
fn stiffness_samples() -> impl Iterator<Item = f64> {
    grid(-1.5, 5.0, 130).map(|exponent| -(10.0_f64.powf(exponent)))
}

// Kenoma.TimeStepping.trbdf2_linear_step
#[test]
fn tr_bdf2_steps_on_the_linear_test_equation_follow_the_stability_function() -> TestResult {
    // Single steps of every stiffness.
    for z in stiffness_samples() {
        for lambda in [-1.0, -250.0] {
            let mut derivative =
                |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, Infallible> { Ok(y * lambda) };
            let start = DVector::from_element(1, 1.3);
            let next = tr_bdf2_first_step(&mut derivative, &start, z / lambda)?;
            let expected = tr_bdf2_stability(z) * start[0];
            assert!(
                (next[0] - expected).abs() < 1e-6 * expected.abs(),
                "z = {z}: step gave {}, stability function {expected}",
                next[0]
            );
        }
    }

    // Whole integrations with the step chosen by the error control. Each
    // accepted step follows the stability function, and each following step
    // size is set by the error estimate of the step before it, through the
    // rule 0.9 · error^(−1/3).
    let tolerance = Tolerance {
        absolute: 1e-7,
        relative: 1e-4,
    };
    let d = TR_BDF2_D;
    for (lambda, end) in [(-1.0, 10.0), (-50.0, 0.2), (-1.0e4, 1.0e-3)] {
        let mut derivative =
            |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, Infallible> { Ok(y * lambda) };
        let mut steps: Steps = vec![(0.0, 1.0)];
        let (_, report) = tr_bdf2(
            &mut derivative,
            0.0,
            end,
            &DVector::from_element(1, 1.0),
            tolerance,
            &mut |t, y| steps.push((t, y[0])),
        )?;
        assert!(steps.len() > 10);
        assert_eq!(report.rejected_steps, 0, "lambda {lambda}");
        for pair in steps.windows(2) {
            let ((t0, y0), (t1, y1)) = (pair[0], pair[1]);
            let expected = tr_bdf2_stability(lambda * (t1 - t0)) * y0;
            assert!(
                (y1 - expected).abs() < 1e-9 * y0.abs(),
                "lambda {lambda}: step from t = {t0} gave {y1}, stability function {expected}"
            );
        }
        let mut compared = 0;
        for triple in steps.windows(3) {
            let ((t0, y0), (t1, y1), (t2, _)) = (triple[0], triple[1], triple[2]);
            if t2 >= end {
                continue; // the last step is cut to land on the end time
            }
            let h = t1 - t0;
            let z = lambda * h;
            // The raw estimate of the theorem, filtered once more through 1/(1 − d z).
            let estimate = SQRT_2 * d * d / 3.0 * z.powi(3) / (1.0 - d * z).powi(3) * y0;
            let scale = tolerance.absolute + tolerance.relative * y0.abs().max(y1.abs());
            let error = estimate.abs() / scale;
            assert!(error <= 1.0, "an accepted step had error {error}");
            let expected = h * (0.9 * error.powf(-1.0 / 3.0)).clamp(0.2, 5.0);
            assert!(
                ((t2 - t1) / expected - 1.0).abs() < 1e-4,
                "lambda {lambda}: step after t = {t1} was {}, the rule gives {expected}",
                t2 - t1
            );
            compared += 1;
        }
        assert!(compared > 5);
    }
    Ok(())
}

// Kenoma.TimeStepping.trbdf2_A_stable
#[test]
fn tr_bdf2_never_amplifies_a_stable_linear_mode() -> TestResult {
    // y' = A y with A = [[σ, −ω], [ω, σ]] has the eigenvalues σ ± iω and turns
    // and shrinks every vector alike, so a step multiplies the length of y by
    // the modulus of the stability function at z = h (σ + iω).
    let start = DVector::from_vec(vec![0.6, 0.8]);
    for (sigma, omega) in [
        (0.0, 1.0),
        (-1.0, 0.0),
        (-1.0, 3.0),
        (-0.01, 1.0),
        (-3.0, 1.0),
    ] {
        let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, Infallible> {
            Ok(DVector::from_vec(vec![
                sigma * y[0] - omega * y[1],
                omega * y[0] + sigma * y[1],
            ]))
        };
        for h in grid(-1.5, 3.5, 100).map(|exponent| 10.0_f64.powf(exponent)) {
            let next = tr_bdf2_first_step(&mut derivative, &start, h)?;
            let modulus = tr_bdf2_modulus(h * sigma, h * omega);
            assert!(modulus <= 1.0);
            assert!(
                next.norm() <= start.norm() * (1.0 + 1e-9),
                "sigma {sigma}, omega {omega}, h {h}: the step grew the solution to {}",
                next.norm()
            );
            assert!(
                (next.norm() - modulus).abs() < 1e-6 * modulus,
                "sigma {sigma}, omega {omega}, h {h}: step ratio {}, modulus {modulus}",
                next.norm()
            );
        }
    }

    // An undamped oscillation integrated at a coarse tolerance never gains
    // amplitude, step after step.
    let tolerance = Tolerance {
        absolute: 1e-3,
        relative: 1e-3,
    };
    for (omega, end) in [(1.0, 30.0), (50.0, 5.0)] {
        let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, Infallible> {
            Ok(DVector::from_vec(vec![-omega * y[1], omega * y[0]]))
        };
        let mut steps: Steps = vec![(0.0, 1.0)];
        tr_bdf2(&mut derivative, 0.0, end, &start, tolerance, &mut |t, y| {
            steps.push((t, y.norm()));
        })?;
        assert!(steps.len() > 20);
        for pair in steps.windows(2) {
            let ((t0, size0), (t1, size1)) = (pair[0], pair[1]);
            let modulus = tr_bdf2_modulus(0.0, (t1 - t0) * omega);
            assert!(size1 <= size0, "omega {omega}: a step grew the oscillation");
            assert!((size1 - modulus * size0).abs() < 1e-9 * size0);
        }
    }

    // The closed form itself, across the left half plane.
    for re in grid(-200.0, 0.0, 200) {
        for im in grid(-200.0, 200.0, 400) {
            assert!(
                tr_bdf2_modulus(re, im) <= 1.0,
                "modulus above one at {re} + {im}i"
            );
        }
    }
    Ok(())
}

// Kenoma.TimeStepping.trbdf2Stability_abs_le_one
#[test]
fn tr_bdf2_decays_on_the_negative_real_axis() -> TestResult {
    // Single steps of every stiffness never grow the solution.
    for z in stiffness_samples() {
        let lambda = -40.0;
        let mut derivative =
            |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, Infallible> { Ok(y * lambda) };
        let start = DVector::from_element(1, -2.0);
        let next = tr_bdf2_first_step(&mut derivative, &start, z / lambda)?;
        assert!(tr_bdf2_stability(z).abs() <= 1.0);
        assert!(
            next[0].abs() <= start[0].abs(),
            "z = {z}: the step grew {} to {}",
            start[0],
            next[0]
        );
    }
    // Nor does any step of a whole integration. The end times keep the
    // solution above the absolute tolerance (see `tr_bdf2_first_step`).
    let tolerance = Tolerance {
        absolute: 1e-8,
        relative: 1e-3,
    };
    for (lambda, end) in [
        (-0.3, 4.0),
        (-20.0, 0.5),
        (-3.0e3, 3.0e-3),
        (-1.0e7, 1.0e-6),
    ] {
        let mut derivative =
            |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, Infallible> { Ok(y * lambda) };
        let mut steps: Steps = vec![(0.0, 1.0)];
        tr_bdf2(
            &mut derivative,
            0.0,
            end,
            &DVector::from_element(1, 1.0),
            tolerance,
            &mut |t, y| steps.push((t, y[0])),
        )?;
        assert!(steps.len() > 5);
        for pair in steps.windows(2) {
            let ((t0, y0), (_, y1)) = (pair[0], pair[1]);
            assert!(
                y1.abs() <= y0.abs(),
                "lambda {lambda}: the step from t = {t0} grew {y0} to {y1}"
            );
        }
    }
    assert!((tr_bdf2_stability(0.0) - 1.0).abs() < 1e-15);
    Ok(())
}

// Kenoma.TimeStepping.trbdf2Stability_tendsto_zero
#[test]
fn tr_bdf2_damps_very_stiff_modes_to_zero() -> TestResult {
    let mut derivative =
        |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, Infallible> { Ok(y * -1.0e9) };
    let start = DVector::from_element(1, 1.0);
    let limit = (SQRT_2 - 1.0) / (TR_BDF2_D * TR_BDF2_D);
    let mut last = f64::INFINITY;
    for exponent in 1..=7 {
        // One step with z = −10^exponent: the stiffer the mode, the less of it
        // is left, about (√2 − 1)/(d² |z|) of it.
        let z = -(10.0_f64.powi(exponent));
        let left = tr_bdf2_first_step(&mut derivative, &start, z / -1.0e9)?[0].abs();
        assert!(
            left < last && left * z.abs() < limit * 1.3,
            "z = {z}: {left} of the mode is left"
        );
        last = left;
    }
    assert!(last < 1e-6);
    // The closed form keeps falling towards zero beyond the steps sampled.
    for exponent in 8..=14 {
        let modulus = tr_bdf2_stability(-(10.0_f64.powi(exponent))).abs();
        assert!(modulus < last);
        last = modulus;
    }
    assert!(last < 1e-13);
    Ok(())
}

/// One step of the tissue's `integrator` on a unit mass on a spring
/// `x'' = −ω² x`, the step's minimisation solved exactly: the minimiser of
/// `½ c (x − x̂)² + ½ ω² x²` (`Integrator::predict`, then
/// `Integrator::advance`). Returns the new position and velocity.
fn tissue_step(
    integrator: Integrator,
    omega: f64,
    h: f64,
    [x, v]: [f64; 2],
    motion: &mut NodeMotion,
) -> [f64; 2] {
    let start = [Vector3::new(x, 0.0, 0.0)];
    motion.velocities[0] = Vector3::new(v, 0.0, 0.0);
    let prediction = integrator.predict(h, &start, motion);
    let c = prediction.coefficient;
    let end = [prediction.anchor[0] * (c / (c + omega * omega))];
    *motion = integrator.advance(h, &start, &end, motion);
    [end[0].x, motion.velocities[0].x]
}

// Kenoma.TimeStepping.backwardEuler_energy
#[test]
fn backward_euler_divides_oscillator_energy_by_one_plus_h2w2() {
    for (omega, h) in OSCILLATORS {
        let factor = 1.0 + h * h * omega * omega;
        for start in [[1.0, 0.0], [0.3, -2.0], [-0.7, 4.1]] {
            let mut motion = NodeMotion::at_rest(1);
            let mut state = start;
            for _ in 0..50 {
                let before = oscillator_energy(omega, state);
                state = tissue_step(Integrator::BackwardEuler, omega, h, state, &mut motion);
                let after = oscillator_energy(omega, state);
                assert!((after * factor / before - 1.0).abs() < 1e-12);
            }
        }
    }
}

// Kenoma.TimeStepping.trapezoidal_energy
#[test]
fn trapezoidal_rule_keeps_the_oscillator_energy() {
    for (omega, h) in OSCILLATORS {
        for start in [[1.0, 0.0], [0.3, -2.0], [-0.7, 4.1]] {
            let initial = oscillator_energy(omega, start);
            let mut motion = NodeMotion::at_rest(1);
            // The rule's acceleration at the start: the spring's.
            motion.accelerations[0] = Vector3::new(-omega * omega * start[0], 0.0, 0.0);
            let mut state = start;
            for _ in 0..5000 {
                state = tissue_step(Integrator::TRAPEZOIDAL, omega, h, state, &mut motion);
                assert!(
                    (oscillator_energy(omega, state) / initial - 1.0).abs() < 1e-10,
                    "energy moved from {initial} to {}",
                    oscillator_energy(omega, state)
                );
            }
        }
    }
}

// Kenoma.TimeStepping.incremental_potential_stationary
#[test]
fn the_step_minimiser_satisfies_the_momentum_equation() -> TestResult {
    // A brick of tissue's lumped masses, its inertia term over a step, and a
    // spring of stiffness k from every node to the origin: at
    // x = c m x̂/(c m + k) the forces of the two terms balance, and the sum
    // of their energies is larger anywhere else.
    let solid = Solid::block(
        Vector3::zeros(),
        Vector3::new(0.01, 0.02, 0.015),
        [1, 1, 1],
        Material {
            shear_modulus: 1.0e3,
            bulk_modulus: 1.0e6,
            fibre_law: None,
        },
        Vector3::x(),
    )?;
    let mass = BodyMass::new(&solid, &[1060.0])?;
    let group = GroupMass::new(&[(Some(&mass), 0)], solid.node_count());
    for (c, k) in [
        (1.0 / 0.005_f64.powi(2), 50.0),
        (4.0e2, 0.0),
        (1.0e6, 3.0e3),
    ] {
        let anchor: Vec<Vector3<f64>> = (0..8)
            .map(|n| Vector3::new(0.01 * n as f64, -0.02, 0.003 * (n * n) as f64))
            .collect();
        let prediction = Prediction {
            coefficient: c,
            anchor: anchor.clone(),
        };
        let inertia = Inertia {
            mass: &group,
            kind: MassMatrix::Lumped,
            prediction: &prediction,
        };
        let springs = NodeSprings {
            springs: (0..8)
                .map(|node| NodeSpring {
                    node,
                    anchor: Vector3::zeros(),
                    stiffness: Vector3::repeat(k),
                })
                .collect(),
        };
        let total = |x: &[Vector3<f64>]| -> Result<(f64, Vec<Vector3<f64>>), SolidError> {
            let mut gradient = vec![Vector3::zeros(); 8];
            let energy = inertia.accumulate(x, &mut gradient, None, Curvature::Exact)?
                + springs.accumulate(x, &mut gradient, None, Curvature::Exact)?;
            Ok((energy, gradient))
        };
        let x: Vec<Vector3<f64>> = (0..8)
            .map(|n| {
                let m = group.lumped()[n];
                anchor[n] * (c * m / (c * m + k))
            })
            .collect();
        let (least, gradient) = total(&x)?;
        let scale: f64 = anchor.iter().map(|a| c * a.norm()).fold(0.0, f64::max);
        for force in &gradient {
            assert!(force.norm() < 1e-12 * scale, "unbalanced {force:?}");
        }
        for trial in 1..=20 {
            let moved: Vec<Vector3<f64>> = x
                .iter()
                .enumerate()
                .map(|(n, p)| p + Vector3::new(1.0, -0.5, 0.25) * (1e-3 * ((n + trial) % 5) as f64))
                .collect();
            assert!(total(&moved)?.0 > least);
        }
    }
    Ok(())
}

// Kenoma.TimeStepping.trapezoidal_damped_energy
#[test]
fn trapezoidal_rule_loses_exactly_the_viscous_mean_work() {
    // One coordinate, mass m, damper c, spring k; the trapezoidal rule with
    // the damper's rate taken by the Newmark rule (`RateRule::Newmark`):
    // v₁ = (2/h)(x₁ − x₀) − v₀. The step solves
    // m a₁ + c v₁ + k x₁ = 0 exactly; the energy falls by c h v̄².
    let (beta, gamma) = (0.25, 0.5);
    for (m, c, k, h) in [
        (1.0, 0.3, 4.0, 0.1),
        (0.02, 0.5, 300.0, 0.005),
        (2.0, 0.0, 9.0, 0.3),
    ] {
        let (mut x, mut v) = (1.0_f64, -0.4_f64);
        let mut a = (-c * v - k * x) / m;
        for _ in 0..40 {
            // x₁ = x̃ + β h² a₁, v₁ = v + h((1−γ)a + γ a₁).
            let predicted = x + h * v + h * h * (0.5 - beta) * a;
            let a1 = -(c * (v + h * (1.0 - gamma) * a) + k * predicted)
                / (m + c * gamma * h + k * beta * h * h);
            let x1 = predicted + beta * h * h * a1;
            let v1 = v + h * ((1.0 - gamma) * a + gamma * a1);
            let energy = |x: f64, v: f64| 0.5 * m * v * v + 0.5 * k * x * x;
            let loss = c * h * (0.5 * (v + v1)).powi(2);
            let change = energy(x1, v1) - energy(x, v);
            assert!(
                (change + loss).abs() < 1e-12 * energy(x, v).max(1e-12),
                "m {m} c {c} k {k} h {h}: change {change}, viscous {loss}"
            );
            (x, v, a) = (x1, v1, a1);
        }
    }
}

// Kenoma.TimeStepping.backwardEuler_damped_energy
#[test]
fn backward_euler_loses_the_damper_s_work_and_its_own_numerical_share() {
    // One coordinate, mass m, damper c, spring k, stepped by the simulator's
    // `Integrator::BackwardEuler`: its inertia term ½ m c_I (x − x̂)², the
    // spring ½ k x² and the damper's backward-rate potential
    // (c/2h)(x − x₀)² (`RateRule::Backward`), minimised exactly. The energy
    // falls by c h v₁² (viscous) plus m Δv²/2 + k Δx²/2 (numerical).
    let integrator = Integrator::BackwardEuler;
    for (m, c, k, h) in [
        (1.0, 0.3, 4.0, 0.1),
        (0.02, 0.5, 300.0, 0.005),
        (2.0, 0.0, 9.0, 0.3),
    ] {
        let mut x = vec![Vector3::new(1.0, 0.0, 0.0)];
        let mut motion = NodeMotion::at_rest(1);
        motion.velocities[0] = Vector3::new(-0.4, 0.0, 0.0);
        let energy = |x: f64, v: f64| 0.5 * m * v * v + 0.5 * k * x * x;
        for _ in 0..40 {
            let Prediction {
                coefficient,
                anchor,
            } = integrator.predict(h, &x, &motion);
            let (x0, v0) = (x[0].x, motion.velocities[0].x);
            let x1 = (m * coefficient * anchor[0].x + c / h * x0) / (m * coefficient + k + c / h);
            let end = vec![Vector3::new(x1, 0.0, 0.0)];
            motion = integrator.advance(h, &x, &end, &motion);
            let v1 = motion.velocities[0].x;
            let viscous = c * h * v1 * v1;
            let numerical = 0.5 * m * (v1 - v0).powi(2) + 0.5 * k * (x1 - x0).powi(2);
            let change = energy(x1, v1) - energy(x0, v0);
            assert!(
                (change + viscous + numerical).abs() < 1e-12 * energy(x0, v0).max(1e-12),
                "m {m} c {c} k {k} h {h}: change {change}, viscous {viscous}, numerical \
                 {numerical}"
            );
            x = end;
        }
    }
}

// --------------------------------------------------------------- control ----

// Kenoma.Control.leastEffort_minimises
#[test]
fn share_load_matches_the_closed_form_split() {
    let capacities: [&[f64]; 5] = [
        &[25.0],
        &[30.0, 10.0],
        &[12.0, 40.0, 7.0],
        &[5.0, 9.0, 14.0, 3.0, 21.0],
        &[18.0, 18.0, 2.5, 33.0, 9.0, 27.0],
    ];
    for capacity in capacities {
        let sum_of_squares: f64 = capacity.iter().map(|k| k * k).sum();
        let strongest = capacity.iter().copied().fold(0.0, f64::max);
        for fraction in [0.1, 0.5, 0.9] {
            // The strongest muscle is asked for `fraction` of its capacity, so
            // no activation reaches its limit and the closed form applies.
            let wanted = fraction * sum_of_squares / strongest;
            let result = share_load(
                &DMatrix::from_row_slice(1, capacity.len(), capacity),
                &DVector::zeros(1),
                &DVector::from_element(1, wanted),
            );
            assert!(result.converged);
            assert!(result.shortfall.norm() < 1e-8 * wanted);
            let closed_form: Vec<f64> = capacity
                .iter()
                .map(|k| wanted * k / sum_of_squares)
                .collect();
            for (found, expected) in result.activations.iter().zip(&closed_form) {
                assert!(
                    (found - expected).abs() < 1e-8,
                    "activation {found}, closed form {expected}"
                );
            }
            // Any other pattern that meets the request costs more, by exactly
            // the squared distance between the two patterns.
            if capacity.len() >= 2 {
                let mut other = result.activations.clone();
                let shift = 0.3 / strongest;
                other[0] += shift * capacity[1];
                other[1] -= shift * capacity[0];
                let delivered: f64 = capacity.iter().zip(other.iter()).map(|(k, a)| k * a).sum();
                assert!((delivered - wanted).abs() < 1e-8 * wanted);
                let extra = other.norm_squared() - result.activations.norm_squared();
                let distance = (&other - &result.activations).norm_squared();
                assert!(extra > 0.0 && (extra - distance).abs() < 1e-8);
            }
        }
    }
}

/// `½ xᵀQx − cᵀx`, the objective of `box_constrained_quadratic`.
fn quadratic_objective(q: &DMatrix<f64>, c: &DVector<f64>, x: &DVector<f64>) -> f64 {
    0.5 * x.dot(&(q * x)) - c.dot(x)
}

// Kenoma.Control.coordinate_step_minimises
#[test]
fn coordinate_update_is_the_best_value_on_its_interval() {
    // One coordinate: a single sweep is one clamped-vertex step.
    let (mut at_lower, mut at_upper, mut inside) = (0, 0, 0);
    for curvature in [0.5, 2.0, 7.0] {
        for linear in grid(-12.0, 12.0, 48) {
            let (q, c) = (
                DMatrix::from_element(1, 1, curvature),
                DVector::from_element(1, linear),
            );
            let (lower, upper) = (-1.0, 2.0);
            let (x, _) = box_constrained_quadratic(
                &q,
                &c,
                (lower, upper),
                &DVector::from_element(1, 0.4),
                0.0,
                1,
            );
            assert!((lower..=upper).contains(&x[0]));
            let best = quadratic_objective(&q, &c, &x);
            for t in grid(lower, upper, 300) {
                let trial = quadratic_objective(&q, &c, &DVector::from_element(1, t));
                assert!(trial >= best - 1e-13, "t = {t} beats the update {}", x[0]);
            }
            if x[0] == lower {
                at_lower += 1;
            } else if x[0] == upper {
                at_upper += 1;
            } else {
                inside += 1;
            }
        }
    }
    assert!(at_lower > 10 && at_upper > 10 && inside > 10);

    // Two coordinates: after one sweep the coordinate updated last is the best
    // value on its interval with the other coordinate held where the sweep put it.
    let q = DMatrix::from_row_slice(2, 2, &[3.0, 1.2, 1.2, 2.0]);
    for c0 in grid(-6.0, 6.0, 12) {
        for c1 in grid(-6.0, 6.0, 12) {
            for start in [[0.0, 0.0], [1.0, 0.3], [0.4, 1.0]] {
                let c = DVector::from_vec(vec![c0, c1]);
                let (x, _) = box_constrained_quadratic(
                    &q,
                    &c,
                    (0.0, 1.0),
                    &DVector::from_vec(start.to_vec()),
                    0.0,
                    1,
                );
                assert!((0.0..=1.0).contains(&x[0]) && (0.0..=1.0).contains(&x[1]));
                let best = quadratic_objective(&q, &c, &x);
                for t in grid(0.0, 1.0, 200) {
                    let trial = quadratic_objective(&q, &c, &DVector::from_vec(vec![x[0], t]));
                    assert!(trial >= best - 1e-13);
                }
            }
        }
    }
}

// Kenoma.Control.sweep_fixed_point_is_minimiser
#[test]
fn converged_box_solve_beats_every_sampled_point_of_the_box() {
    // Q = BᵀB + I is symmetric positive definite with a diagonal above one.
    let b = DMatrix::from_fn(4, 4, |i, j| ((3 * i + 2 * j + 1) as f64 * 0.7).sin());
    let q = b.transpose() * &b + DMatrix::identity(4, 4);
    let mut clamped = 0;
    for case in 0..12 {
        let c = DVector::from_fn(4, |i, _| 2.5 * ((case * 4 + i) as f64 * 1.3).cos());
        let (x, converged) =
            box_constrained_quadratic(&q, &c, (0.0, 1.0), &DVector::zeros(4), 1e-14, 10_000);
        assert!(converged);
        assert!(x.iter().all(|value| (0.0..=1.0).contains(value)));
        clamped += x.iter().filter(|&&v| v == 0.0 || v == 1.0).count();
        // A further sweep leaves the point where it is.
        let (again, _) = box_constrained_quadratic(&q, &c, (0.0, 1.0), &x, 0.0, 1);
        assert!((&again - &x).norm() < 1e-13);
        // No point of the box does better.
        let best = quadratic_objective(&q, &c, &x);
        let levels: Vec<f64> = grid(0.0, 1.0, 6).collect();
        for &y0 in &levels {
            for &y1 in &levels {
                for &y2 in &levels {
                    for &y3 in &levels {
                        let y = DVector::from_vec(vec![y0, y1, y2, y3]);
                        assert!(
                            quadratic_objective(&q, &c, &y) >= best - 1e-12,
                            "case {case}: {y} beats the solution {x}"
                        );
                    }
                }
            }
        }
    }
    assert!(
        clamped > 5,
        "the cases should include solutions on the boundary"
    );
}

// Kenoma.Control.loadSharing_matrix
#[test]
fn share_load_copes_with_dependent_and_powerless_muscles() {
    // Two identical muscles and one with no leverage: MᵀM is singular, and
    // only the added identity keeps the solver's matrices positive definite.
    let capacity = DMatrix::from_row_slice(1, 4, &[30.0, 30.0, 0.0, 10.0]);
    let wanted = 19.0;
    let result = share_load(
        &capacity,
        &DVector::zeros(1),
        &DVector::from_element(1, wanted),
    );
    assert!(result.converged);
    assert!(result.activations.iter().all(|a| a.is_finite()));
    let sum_of_squares = 30.0 * 30.0 + 30.0 * 30.0 + 10.0 * 10.0;
    for (found, k) in result.activations.iter().zip([30.0, 30.0, 0.0, 10.0]) {
        assert!((found - wanted * k / sum_of_squares).abs() < 1e-8);
    }
    assert_eq!(result.activations[2], 0.0);
    assert!((result.activations[0] - result.activations[1]).abs() < 1e-12);

    // The matrix the routine `share_load` replaced built from this capacity,
    // ρ MᵀM + I over the muscles: symmetric, diagonal at least one, and no
    // eigenvalue below one.
    let matrix = &capacity / capacity.amax();
    let q = matrix.transpose() * &matrix * 10.0 + DMatrix::identity(4, 4);
    assert_eq!(q, q.transpose());
    assert!((0..4).all(|i| q[(i, i)] >= 1.0));
    let smallest = q.symmetric_eigenvalues().min();
    assert!(smallest >= 1.0 - 1e-12, "smallest eigenvalue {smallest}");

    // The matrices `share_load` now solves with in the rounds of the method
    // of multipliers: one per guess of which muscles lie between their
    // limits, ρ NᵀN + I over the joints, where the rows of N are the scaled
    // capacities of those muscles. The theorem holds for any N and any ρ
    // that is not negative, so for every guess and for the weights the
    // rounds use (10 at first, raised tenfold up to 1e8 while the shortfall
    // is not yet the least), here on two joints with two identical muscles
    // and one with no leverage. The eigenvalues are computed to rounding of
    // the matrix's size, so the bound is checked to that.
    let capacity = DMatrix::from_row_slice(2, 4, &[30.0, 30.0, 0.0, 10.0, -4.0, -4.0, 0.0, 6.0]);
    for penalty in [10.0_f64, 1e3, 1e5, 1e8] {
        for guess in 0..16_usize {
            let mut q = DMatrix::identity(2, 2);
            for (muscle, column) in capacity.column_iter().enumerate() {
                if guess >> muscle & 1 == 1 {
                    let scaled =
                        DVector::from_fn(2, |joint, _| column[joint] / capacity.row(joint).amax());
                    q += &scaled * scaled.transpose() * penalty;
                }
            }
            assert_eq!(q, q.transpose());
            assert!((0..2).all(|i| q[(i, i)] >= 1.0));
            let smallest = q.symmetric_eigenvalues().min();
            assert!(
                smallest >= 1.0 - 1e-12 * q.amax().max(1.0),
                "weight {penalty}, guess {guess}: smallest eigenvalue {smallest}"
            );
        }
    }
}

// ---------------------------------------------------------------- tissue ----

const SHEAR: f64 = 3.0e3;

fn sample_gradient() -> Matrix3<f64> {
    Matrix3::new(1.12, 0.07, -0.05, 0.03, 0.91, 0.11, -0.08, 0.04, 1.06)
}

/// Stretch `stretch` along z with the sides drawn in to keep the volume.
fn uniaxial(stretch: f64) -> Matrix3<f64> {
    let side = stretch.powf(-0.5);
    Matrix3::from_diagonal(&Vector3::new(side, side, stretch))
}

/// Fibres with a linear passive spring and a constant active stress, as in `tests/tissue.rs`.
struct LinearFibre {
    modulus: f64,
    active_stress: f64,
}

impl FibreLaw for LinearFibre {
    fn response(&self, stretch: f64, activation: f64) -> FibreResponse {
        let e = stretch - 1.0;
        FibreResponse {
            energy: 0.5 * self.modulus * e * e + activation * self.active_stress * e,
            stress: self.modulus * e + activation * self.active_stress,
            stiffness: self.modulus,
        }
    }
}

// Kenoma.Tissue.isochoricI1_scale_invariant
#[test]
fn isochoric_energy_ignores_uniform_scaling() -> TestResult {
    let f = sample_gradient();
    let base = isochoric_response(&f, SHEAR, None)?;
    assert!(base.energy > 1.0);
    for scale in [0.5, 0.9, 1.3, 2.0, 7.5] {
        let scaled = isochoric_response(&(f * scale), SHEAR, None)?;
        assert!(
            (scaled.energy - base.energy).abs() < 1e-11 * base.energy,
            "scale {scale}: energy {} against {}",
            scaled.energy,
            base.energy
        );
        assert!((scaled.volume_ratio - scale.powi(3) * base.volume_ratio).abs() < 1e-12);
    }
    Ok(())
}

// Kenoma.Tissue.isochoricI1_rotation_invariant
#[test]
fn isochoric_energy_ignores_rigid_rotation() -> TestResult {
    let f = sample_gradient();
    let base = isochoric_response(&f, SHEAR, None)?;
    for angle in grid(-3.0, 3.0, 12) {
        for axis in [
            Vector3::new(0.6, 0.0, 0.8),
            Vector3::new(0.0, 1.0, 0.0),
            Vector3::new(2.0 / 3.0, -1.0 / 3.0, 2.0 / 3.0),
        ] {
            let rotation = rotation_about(&axis, angle);
            let rotated = isochoric_response(&(rotation * f), SHEAR, None)?;
            assert!(
                (rotated.energy - base.energy).abs() < 1e-11 * base.energy,
                "angle {angle}: energy {} against {}",
                rotated.energy,
                base.energy
            );
        }
    }
    Ok(())
}

// Kenoma.Tissue.uniaxial_volume_preserving
#[test]
fn volume_preserving_stretch_has_unit_determinant_and_closed_form_energy() -> TestResult {
    for stretch in grid(0.4, 2.5, 210) {
        let response = isochoric_response(&uniaxial(stretch), SHEAR, None)?;
        assert!((response.volume_ratio - 1.0).abs() < 1e-14);
        let expected = 0.5 * SHEAR * (stretch * stretch + 2.0 / stretch - 3.0);
        assert!(
            (response.energy - expected).abs() < 1e-12 * SHEAR,
            "stretch {stretch}: energy {}, closed form {expected}",
            response.energy
        );
    }
    Ok(())
}

// Kenoma.Tissue.lateral_stretch
#[test]
fn lateral_stretch_at_constant_volume_is_the_inverse_square_root() -> TestResult {
    for stretch in grid(0.4, 2.5, 42) {
        // Find, by bisection on the code's own volume ratio, the sideways
        // stretch at which the block keeps its volume.
        let volume = |side: f64| {
            let f = Matrix3::from_diagonal(&Vector3::new(side, side, stretch));
            isochoric_response(&f, SHEAR, None).map(|response| response.volume_ratio)
        };
        let (mut low, mut high) = (0.1, 3.0);
        for _ in 0..200 {
            let middle = 0.5 * (low + high);
            if volume(middle)? < 1.0 {
                low = middle;
            } else {
                high = middle;
            }
        }
        let side = 0.5 * (low + high);
        assert!(
            (side - stretch.powf(-0.5)).abs() < 1e-13,
            "stretch {stretch}: sideways stretch {side}"
        );
    }
    Ok(())
}

/// Rate of change of the stored energy with the stretch along the
/// volume-preserving stretch, from the stress the code returns: the stress
/// contracted with the rate of change of the deformation gradient.
fn stress_along_uniaxial_path(stress: &Matrix3<f64>, stretch: f64) -> f64 {
    let side_rate = -0.5 * stretch.powf(-1.5);
    stress[(0, 0)] * side_rate + stress[(1, 1)] * side_rate + stress[(2, 2)]
}

// Kenoma.Tissue.uniaxial_stress
#[test]
fn uniaxial_stress_is_shear_modulus_times_stretch_minus_inverse_square() -> TestResult {
    for stretch in grid(0.4, 2.5, 210) {
        let response = isochoric_response(&uniaxial(stretch), SHEAR, None)?;
        let found = stress_along_uniaxial_path(&response.stress, stretch);
        let expected = SHEAR * (stretch - stretch.powi(-2));
        assert!(
            (found - expected).abs() < 1e-11 * SHEAR,
            "stretch {stretch}: stress {found}, closed form {expected}"
        );
        let energy = |x: f64| isochoric_response(&uniaxial(x), SHEAR, None).map(|r| r.energy);
        let numeric = (energy(stretch + 1e-6)? - energy(stretch - 1e-6)?) / 2e-6;
        assert!((numeric - expected).abs() < 1e-6 * SHEAR);
    }
    Ok(())
}

// Kenoma.Tissue.uniaxial_energy_minimum
#[test]
fn ground_substance_energy_is_least_at_rest() -> TestResult {
    let at_rest = isochoric_response(&uniaxial(1.0), SHEAR, None)?.energy;
    assert!(at_rest.abs() < 1e-12 * SHEAR);
    for stretch in grid(0.3, 3.0, 2700) {
        let energy = isochoric_response(&uniaxial(stretch), SHEAR, None)?.energy;
        if (stretch - 1.0).abs() > 1e-3 {
            assert!(energy > 0.0, "stretch {stretch}: energy {energy}");
        } else {
            assert!(energy > -1e-12 * SHEAR);
        }
    }
    Ok(())
}

// Kenoma.Tissue.uniaxial_total_stress
#[test]
fn uniaxial_stress_with_linear_fibres_matches_the_closed_form() -> TestResult {
    let law = LinearFibre {
        modulus: 4.0e4,
        active_stress: 1.5e5,
    };
    let along = Vector3::z();
    for activation in [0.0, 0.5, 0.8] {
        for stretch in grid(0.5, 1.8, 130) {
            let response =
                isochoric_response(&uniaxial(stretch), SHEAR, Some((&along, &law, activation)))?;
            // On this path the fibre stretch is the block's stretch.
            assert!((response.fibre_stretch - stretch).abs() < 1e-13);
            let found = stress_along_uniaxial_path(&response.stress, stretch);
            let expected = SHEAR * (stretch - stretch.powi(-2))
                + law.modulus * (stretch - 1.0)
                + activation * law.active_stress;
            assert!(
                (found - expected).abs() < 1e-11 * law.active_stress,
                "activation {activation}, stretch {stretch}: stress {found}, closed form {expected}"
            );
        }
        // Held at rest length, the only stress is the active one.
        let isometric =
            isochoric_response(&uniaxial(1.0), SHEAR, Some((&along, &law, activation)))?;
        let found = stress_along_uniaxial_path(&isometric.stress, 1.0);
        assert!((found - activation * law.active_stress).abs() < 1e-11 * law.active_stress);
    }
    Ok(())
}

/// Corner `n` of a brick in the order `Brick` uses: bit 0 of `n` selects the
/// x side, bit 1 the y side and bit 2 the z side.
fn corner_signs(n: usize) -> [f64; 3] {
    let sign = |bit: usize| if n & bit == 0 { -1.0 } else { 1.0 };
    [sign(1), sign(2), sign(4)]
}

// Kenoma.Tissue.volumetric_derivatives
#[test]
fn volumetric_pressure_and_curvature_are_derivatives_of_the_energy() -> TestResult {
    let size = Vector3::new(0.01, 0.02, 0.015);
    let brick = Brick::axis_aligned(&size)?;
    let volume = brick.reference_volume();
    let bulk = 1.0e6;
    let material = ElementMaterial {
        shear_modulus: SHEAR,
        bulk_modulus: bulk,
        fibre: None,
    };
    let reference: [Vector3<f64>; 8] = std::array::from_fn(|n| {
        let sign = corner_signs(n);
        Vector3::new(
            0.5 * (sign[0] + 1.0) * size.x,
            0.5 * (sign[1] + 1.0) * size.y,
            0.5 * (sign[2] + 1.0) * size.z,
        )
    });
    for scale in [0.9_f64, 0.97, 1.0, 1.04, 1.2] {
        // Uniform swelling by `scale`: the shape-changing part stores nothing,
        // so the element's energy is volume × U(θ) with θ = scale³.
        let x = reference.map(|corner| corner * scale);
        let response = brick.evaluate(&x, &material)?;
        let theta = scale.powi(3);
        assert!((response.volume_ratio - theta).abs() < 1e-12);
        let pressure = bulk * theta.ln() / theta;
        let curvature = bulk * (1.0 - theta.ln()) / (theta * theta);
        // First and second derivative of the energy with the scale, from the
        // element's gradient and Hessian along the direction of swelling.
        let (mut first, mut second) = (0.0, 0.0);
        for a in 0..8 {
            for i in 0..3 {
                first += response.gradient[3 * a + i] * reference[a][i];
                for b in 0..8 {
                    for k in 0..3 {
                        second += reference[a][i]
                            * response.hessian[(3 * a + i, 3 * b + k)]
                            * reference[b][k];
                    }
                }
            }
        }
        let theta_rate = 3.0 * scale * scale;
        let expected_first = volume * pressure * theta_rate;
        let expected_second =
            volume * (curvature * theta_rate * theta_rate + pressure * 6.0 * scale);
        assert!(
            (first - expected_first).abs() < 1e-9 * volume * bulk,
            "scale {scale}: dE/ds {first}, from the pressure {expected_first}"
        );
        assert!(
            (second - expected_second).abs() < 1e-9 * volume * bulk,
            "scale {scale}: d2E/ds2 {second}, from the curvature {expected_second}"
        );
    }
    Ok(())
}

// Kenoma.Tissue.det_derivative_entry
#[test]
fn volume_ratio_gradient_matches_the_determinant_derivative() -> TestResult {
    // A skewed brick in a general deformed shape, with no shear stiffness, so
    // that the element's force is its pressure times the gradient of the mean
    // volume ratio, which the code builds from J F⁻ᵀ.
    let reference: [Vector3<f64>; 8] = std::array::from_fn(|n| {
        let sign = corner_signs(n);
        Vector3::new(
            0.006 * sign[0] + 0.0007 * sign[1] * sign[2],
            0.005 * sign[1] - 0.0004 * sign[0],
            0.004 * sign[2] + 0.0003 * sign[0] * sign[1],
        )
    });
    let gradient = Matrix3::new(1.1, 0.06, -0.04, 0.02, 0.93, 0.08, -0.05, 0.03, 1.04);
    let x: [Vector3<f64>; 8] = std::array::from_fn(|n| {
        let wobble = Vector3::new(
            (n as f64 * 1.7).sin(),
            (n as f64 * 2.3).cos(),
            (n as f64 * 0.9).sin(),
        ) * 2.0e-4;
        gradient * reference[n] + wobble
    });
    let brick = Brick::new(&reference)?;
    let bulk = 1.0e6;
    let material = ElementMaterial {
        shear_modulus: 0.0,
        bulk_modulus: bulk,
        fibre: None,
    };
    let response = brick.evaluate(&x, &material)?;
    let theta = response.volume_ratio;
    let pressure = bulk * theta.ln() / theta;
    assert!(pressure.abs() > 1.0e3);
    let step = 1e-7;
    for index in 0..24 {
        let moved = |amount: f64| {
            let mut out = x;
            out[index / 3][index % 3] += amount;
            brick
                .evaluate(&out, &material)
                .map(|response| response.volume_ratio)
        };
        let theta_slope = (moved(step)? - moved(-step)?) / (2.0 * step);
        let expected = brick.reference_volume() * pressure * theta_slope;
        assert!(
            (response.gradient[index] - expected).abs() < 1e-6 * response.gradient.norm(),
            "coordinate {index}: force {}, pressure times volume slope {expected}",
            response.gradient[index]
        );
    }
    Ok(())
}

// Kenoma.Tissue.neoHookean_stress_entry
#[test]
fn ground_substance_stress_is_the_gradient_of_its_energy() -> TestResult {
    let samples = [
        sample_gradient(),
        uniaxial(1.4) * rotation_about(&Vector3::new(0.6, 0.0, 0.8), 0.7),
        Matrix3::new(0.8, 0.3, 0.0, -0.2, 1.3, 0.1, 0.05, -0.1, 0.95),
    ];
    for f in samples {
        let response = isochoric_response(&f, SHEAR, None)?;
        let volume_ratio = f.determinant();
        let inverse = f.try_inverse().ok_or("singular sample")?;
        let scale = volume_ratio.powf(-2.0 / 3.0);
        let first_invariant = scale * f.norm_squared();
        for i in 0..3 {
            for j in 0..3 {
                // The entry the theorem derives.
                let expected = 0.5
                    * SHEAR
                    * (scale * 2.0 * f[(i, j)] - 2.0 / 3.0 * first_invariant * inverse[(j, i)]);
                assert!(
                    (response.stress[(i, j)] - expected).abs() < 1e-12 * SHEAR,
                    "P[{i}][{j}] = {}, closed form {expected}",
                    response.stress[(i, j)]
                );
                // And the energy really changes at that rate with the entry.
                let energy = |amount: f64| {
                    let mut moved = f;
                    moved[(i, j)] += amount;
                    isochoric_response(&moved, SHEAR, None).map(|r| r.energy)
                };
                let numeric = (energy(1e-6)? - energy(-1e-6)?) / 2e-6;
                assert!((numeric - expected).abs() < 1e-6 * SHEAR);
            }
        }
    }
    Ok(())
}

/// A block of two by one by one bricks of relaxed muscle with viscosity
/// 25 Pa·s, for the viscous term's tests.
fn viscous_block() -> Result<Solid, SolidError> {
    Solid::block(
        Vector3::zeros(),
        Vector3::new(0.02, 0.01, 0.012),
        [2, 1, 1],
        Material {
            shear_modulus: 5230.0,
            bulk_modulus: 5.23e6,
            fibre_law: None,
        },
        Vector3::x(),
    )
}

/// The viscous term's energy and gradient for a step from `start` to `x`.
fn voigt_at(
    solid: &Solid,
    start: &[Vector3<f64>],
    x: &[Vector3<f64>],
    rule: RateRule,
) -> Result<(f64, Vec<Vector3<f64>>), SolidError> {
    let viscosities = vec![25.0; solid.elements().len()];
    let term = Voigt {
        bodies: vec![ViscousBody {
            solid,
            offset: 0,
            viscosities: &viscosities,
            rates: None,
        }],
        start,
        time_step: 0.005,
        rule,
        geometric: true,
    };
    let mut gradient = vec![Vector3::zeros(); x.len()];
    let energy = term.accumulate(x, &mut gradient, None, Curvature::Exact)?;
    Ok((energy, gradient))
}

/// A smooth, uneven deformation of the reference shape, scaled by `size`.
fn deformed(reference: &[Vector3<f64>], size: f64) -> Vec<Vector3<f64>> {
    reference
        .iter()
        .map(|p| {
            p + Vector3::new(
                size * (0.3 * p.y + 2.0 * p.x * p.z / 0.02),
                size * (-0.2 * p.x + 0.1 * p.z),
                size * (0.15 * p.x + 3.0 * p.y * p.y / 0.01),
            )
        })
        .collect()
}

// Kenoma.Tissue.voigt_bracket_nonneg
#[test]
fn voigt_dissipation_is_never_negative() -> TestResult {
    let solid = viscous_block()?;
    let reference = solid.reference();
    for start_size in [0.0, 0.1, -0.2] {
        let start = deformed(reference, start_size);
        for size in [-0.5, -0.05, 0.02, 0.3, 0.8] {
            for rule in [
                RateRule::Backward,
                RateRule::Newmark {
                    beta: 0.25,
                    gamma: 0.5,
                },
            ] {
                let (energy, _) = voigt_at(&solid, &start, &deformed(reference, size), rule)?;
                assert!(energy >= 0.0, "energy {energy}");
            }
        }
    }
    Ok(())
}

// Kenoma.Tissue.green_rigid
#[test]
fn voigt_damping_ignores_a_rigid_motion() -> TestResult {
    let solid = viscous_block()?;
    let start = deformed(solid.reference(), 0.2);
    for angle in [0.01, 0.7, 2.9] {
        let turn = rotation_about(&Vector3::new(0.3, -1.0, 0.5).normalize(), angle);
        let moved: Vec<Vector3<f64>> = start
            .iter()
            .map(|p| turn * p + Vector3::new(0.1, 0.02, -0.3))
            .collect();
        let (energy, gradient) = voigt_at(&solid, &start, &moved, RateRule::Backward)?;
        let force = gradient.iter().map(|g| g.norm()).fold(0.0, f64::max);
        assert!(energy.abs() < 1e-16, "energy {energy} J at {angle} rad");
        assert!(force < 1e-12, "force {force} N at {angle} rad");
    }
    Ok(())
}

// Kenoma.Tissue.decrement_damping_ratio
#[test]
fn a_decrement_returns_the_damping_ratio_it_came_from() {
    // δ = 2πζ/√(1 − ζ²) for ζ across [0, 1), then back through
    // `damping_ratio_of_decrement`; and the sampled decay of a damped
    // oscillator x = e^(−ζωt) cos(ω_d t) read back to its ζ.
    for i in 0..100 {
        let zeta = f64::from(i) / 100.0;
        let decrement = 2.0 * PI * zeta / (1.0 - zeta * zeta).sqrt();
        let back = damping_ratio_of_decrement(decrement);
        assert!((back - zeta).abs() < 1e-14, "ζ {zeta}: {back}");
    }
    let (omega, zeta) = (2.0 * PI * 13.4, 0.2_f64);
    let damped = omega * (1.0 - zeta * zeta).sqrt();
    let period = 2.0 * PI / damped;
    // Successive peaks of the same sign are one period apart.
    let peak = |n: f64| (-zeta * omega * n * period).exp();
    let decrement = (peak(0.0) / peak(1.0)).ln();
    assert!((damping_ratio_of_decrement(decrement) - zeta).abs() < 1e-12);
}

// ----------------------------------------------------------------- rigid ----

const G: f64 = 9.81;

/// A point mass `mass` hanging `length` below a hinge about the z axis.
fn pendulum_link(parent: Option<usize>, origin: Vector3<f64>, mass: f64, length: f64) -> LinkSpec {
    LinkSpec {
        name: format!("link{}", parent.map_or(0, |p| p + 1)),
        parent,
        joint: Joint::Revolute { axis: Vector3::z() },
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: origin,
        mass,
        com: Vector3::new(0.0, -length, 0.0),
        inertia_about_com: Matrix3::zeros(),
    }
}

fn double_pendulum(m1: f64, m2: f64, l1: f64, l2: f64) -> Result<Multibody, MultibodyError> {
    Multibody::new(
        &[
            pendulum_link(None, Vector3::zeros(), m1, l1),
            pendulum_link(Some(0), Vector3::new(0.0, -l1, 0.0), m2, l2),
        ],
        Vector3::new(0.0, -G, 0.0),
    )
}

/// Masses and rod lengths `(m1, m2, l1, l2)` sampled for the double pendulum.
const DOUBLE_PENDULUMS: [(f64, f64, f64, f64); 3] = [
    (1.3, 0.8, 0.31, 0.27),
    (0.05, 4.0, 0.6, 0.1),
    (7.0, 0.02, 0.15, 0.45),
];

// Kenoma.Rigid.massMatrix_is_kinetic_energy
#[test]
fn double_pendulum_kinetic_energy_matches_point_mass_velocities() -> TestResult {
    for (m1, m2, l1, l2) in DOUBLE_PENDULUMS {
        let model = double_pendulum(m1, m2, l1, l2)?;
        for q1 in grid(-2.5, 2.5, 5) {
            for q2 in grid(-3.0, 3.0, 12) {
                for (w1, w2) in [(1.1, -2.3), (0.2, 3.0), (-1.7, 0.4)] {
                    // Velocities of the two masses from their positions
                    // (l sin q, −l cos q) along each rod.
                    let v1 = [l1 * w1 * q1.cos(), l1 * w1 * q1.sin()];
                    let v2 = [
                        v1[0] + l2 * (w1 + w2) * (q1 + q2).cos(),
                        v1[1] + l2 * (w1 + w2) * (q1 + q2).sin(),
                    ];
                    let by_masses = 0.5 * m1 * (v1[0] * v1[0] + v1[1] * v1[1])
                        + 0.5 * m2 * (v2[0] * v2[0] + v2[1] * v2[1]);
                    let (pose, speed) = (q(&[q1, q2]), q(&[w1, w2]));
                    let mass = model.mass_matrix(&pose)?;
                    let by_matrix = 0.5 * speed.dot(&(&mass * &speed));
                    let by_links = model.kinetic_energy(&pose, &speed)?;
                    let scale = by_masses.max(1.0);
                    assert!((by_matrix - by_masses).abs() < 1e-12 * scale);
                    assert!((by_links - by_masses).abs() < 1e-12 * scale);
                }
            }
        }
    }
    Ok(())
}

// Kenoma.Rigid.massMatrix_posDef
#[test]
fn double_pendulum_mass_matrix_is_positive_definite_at_every_angle() -> TestResult {
    for (m1, m2, l1, l2) in DOUBLE_PENDULUMS {
        let model = double_pendulum(m1, m2, l1, l2)?;
        for q2 in grid(-PI, PI, 720) {
            let pose = q(&[0.4, q2]);
            let mass = model.mass_matrix(&pose)?;
            let c2 = q2.cos();
            let closed_form = DMatrix::from_row_slice(
                2,
                2,
                &[
                    (m1 + m2) * l1 * l1 + m2 * l2 * l2 + 2.0 * m2 * l1 * l2 * c2,
                    m2 * l2 * l2 + m2 * l1 * l2 * c2,
                    m2 * l2 * l2 + m2 * l1 * l2 * c2,
                    m2 * l2 * l2,
                ],
            );
            assert!((&mass - &closed_form).norm() < 1e-12 * closed_form.norm());
            assert_eq!(mass[(0, 1)], mass[(1, 0)]);
            let determinant = mass[(0, 0)] * mass[(1, 1)] - mass[(0, 1)] * mass[(1, 0)];
            let expected = m2 * l1 * l1 * l2 * l2 * (m1 + m2 * q2.sin().powi(2));
            assert!(expected > 0.0);
            assert!(
                (determinant - expected).abs() < 1e-9 * expected,
                "q2 = {q2}: determinant {determinant}, closed form {expected}"
            );
            assert!(mass[(0, 0)] > 0.0 && determinant > 0.0);
            // So the solve inside `forward_dynamics` cannot fail.
            assert!(mass.clone().cholesky().is_some());
            model.forward_dynamics(&pose, &q(&[0.3, -0.2]), &q(&[0.0, 0.0]), &[])?;
        }
    }
    Ok(())
}

// Kenoma.Rigid.pendulum_energy_conserved
#[test]
fn pendulum_energy_does_not_change_along_the_equation_of_motion() -> TestResult {
    let (mass, length) = (2.0, 0.35);
    let model = Multibody::new(
        &[pendulum_link(None, Vector3::zeros(), mass, length)],
        Vector3::new(0.0, -G, 0.0),
    )?;
    let energy = |angle: f64, speed: f64| -> Result<f64, MultibodyError> {
        Ok(model.kinetic_energy(&q(&[angle]), &q(&[speed]))?
            + model.potential_energy(&q(&[angle]))?)
    };
    let acceleration = |angle: f64, speed: f64| -> Result<f64, MultibodyError> {
        Ok(model.forward_dynamics(&q(&[angle]), &q(&[speed]), &q(&[0.0]), &[])?[0])
    };
    for angle in grid(-3.0, 3.0, 60) {
        for speed in [-4.0, -0.5, 0.0, 1.3, 6.0] {
            // The code's energy is the one of the theorem,
            let closed_form =
                0.5 * mass * length * length * speed * speed - mass * G * length * angle.cos();
            assert!((energy(angle, speed)? - closed_form).abs() < 1e-12);
            // its acceleration is the pendulum equation's,
            let qdd = acceleration(angle, speed)?;
            assert!((qdd + G / length * angle.sin()).abs() < 1e-12);
            // and so the energy's rate of change along the motion is zero.
            let rate =
                mass * length * length * speed * qdd + mass * G * length * angle.sin() * speed;
            assert!(rate.abs() < 1e-11, "energy rate {rate}");
        }
    }
    // A swing integrated with a fine step keeps its energy.
    let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, MultibodyError> {
        Ok(q(&[y[1], acceleration(y[0], y[1])?]))
    };
    let mut state = q(&[2.0, 0.0]);
    let initial = energy(state[0], state[1])?;
    for step in 0..20_000 {
        state = rk4_step(&mut derivative, f64::from(step) * 1e-4, &state, 1e-4)?;
    }
    let drift = (energy(state[0], state[1])? - initial).abs();
    assert!(drift < 1e-10, "energy drifted by {drift} J");
    Ok(())
}

// ------------------------------------------------------------- shapes ----

/// A small deterministic generator of numbers in [−1, 1), so that the
/// sampled checks below are the same on every run.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 11) as f64 / (1u64 << 53) as f64) * 2.0 - 1.0
    }
}

// Kenoma.Shape.fourier_section_area
#[test]
fn fourier_section_area_is_half_the_integral_of_r_squared() -> TestResult {
    let mut random = Lcg(7);
    for harmonics in 0..6 {
        for _ in 0..20 {
            let section = FourierSection {
                mean: 0.01 + 0.005 * random.next(),
                cosines: (0..harmonics).map(|_| 0.002 * random.next()).collect(),
                sines: (0..harmonics).map(|_| 0.002 * random.next()).collect(),
            };
            let integral = 0.5 * simpson(|t| section.radius(t).powi(2), 0.0, 2.0 * PI);
            let area = section.area();
            assert!(
                (integral - area).abs() < 1e-12 * area,
                "{integral} against {area}"
            );
        }
    }
    Ok(())
}

// Kenoma.Shape.cavalieri_volume
#[test]
fn cavalieri_sum_matches_the_enclosed_volume() -> TestResult {
    // A prism: every section is the same, and the midpoint sum is exact.
    let oval = FourierSection {
        mean: 0.012,
        cosines: vec![0.0, 0.003],
        sines: vec![0.0, 0.0],
    };
    let prism = ring_surface(
        &[(0.0, [0.0, 0.0], oval.clone()), (0.12, [0.0, 0.0], oval)],
        180,
        [Vector3::zeros(), Vector3::new(0.12, 0.0, 0.0)],
    )?;
    let slices = slice_along_x(&prism, 0.005, 72)?;
    let volume = prism.signed_volume();
    assert!((slices.midpoint_volume() / volume - 1.0).abs() < 1e-9);
    // A body of revolution whose radius changes along it: the midpoint sum
    // closes on the volume as the slabs get thinner.
    let stations: Vec<Station> = (0..=480)
        .map(|i| {
            let x = 0.12 * f64::from(i) / 480.0;
            (
                x,
                [0.0, 0.0],
                FourierSection::circle(0.004 + 0.01 * (PI * x / 0.12).sin()),
            )
        })
        .collect();
    let spindle = ring_surface(
        &stations,
        180,
        [Vector3::zeros(), Vector3::new(0.12, 0.0, 0.0)],
    )?;
    let volume = spindle.signed_volume();
    let error = |slab: f64| -> Result<f64, Box<dyn Error>> {
        Ok((slice_along_x(&spindle, slab, 72)?.midpoint_volume() - volume).abs() / volume)
    };
    let (coarse, fine) = (error(0.008)?, error(0.004)?);
    assert!(coarse < 2e-3 && fine < coarse / 3.0, "{coarse} then {fine}");
    Ok(())
}

/// The three bodies of the laboratory "fibre-template" and the five templates.
fn cube_maps() -> (Spindle, BentBar, BroadBlock, [FibreTemplate; 5]) {
    (
        Spindle {
            length: 0.12,
            end_half_width: 0.005,
            belly_half_width: 0.015,
            end_half_depth: 0.004,
            belly_half_depth: 0.01,
        },
        BentBar {
            bend_radius: 0.06,
            angle: 0.5 * PI,
            half_width: 0.012,
            half_depth: 0.01,
        },
        BroadBlock {
            length: 0.12,
            origin_width: 0.05,
            insertion_width: 0.02,
            end_thickness: 0.008,
            belly_thickness: 0.02,
        },
        [
            FibreTemplate::Parallel,
            FibreTemplate::Unipennate { angle: 0.4 },
            FibreTemplate::Bipennate { angle: 0.7 },
            FibreTemplate::Curved { rise: 0.3 },
            FibreTemplate::Fanned { convergence: 0.8 },
        ],
    )
}

// Kenoma.Shape.push_forward_nonzero
#[test]
fn pushed_fibres_are_defined_where_the_map_does_not_squash() -> TestResult {
    let (spindle, bent, broad, templates) = cube_maps();
    let maps: [&dyn CubeMapDyn; 3] = [&spindle, &bent, &broad];
    let mut random = Lcg(11);
    for map in maps {
        for _ in 0..200 {
            let p =
                Vector3::new(random.next(), random.next(), random.next()).map(|c| 0.5 + 0.5 * c);
            let j = map.jacobian_at(&p);
            assert!(j.determinant() > 0.0);
            for template in &templates {
                // det J > 0 and t ≠ 0, so J t ≠ 0 and the fibre is defined.
                assert!((j * template.direction(&p)).norm() > 0.0);
                assert!(map.pushed(template, &p).is_some());
            }
        }
    }
    Ok(())
}

// Kenoma.Shape.push_forward_tangent
#[test]
fn pushed_fibres_along_a_face_stay_on_its_image() -> TestResult {
    let (spindle, bent, broad, templates) = cube_maps();
    let maps: [&dyn CubeMapDyn; 3] = [&spindle, &bent, &broad];
    let mut random = Lcg(13);
    let mut checked = 0;
    for map in maps {
        for _ in 0..200 {
            // A point of the face w = 0.
            let p = Vector3::new(0.5 + 0.5 * random.next(), 0.5 + 0.5 * random.next(), 0.0);
            let j = map.jacobian_at(&p);
            let normal = j.column(0).cross(&j.column(1));
            for template in &templates {
                let t = template.direction(&p);
                if t.z != 0.0 {
                    continue;
                }
                checked += 1;
                let pushed = j * t;
                assert!(pushed.dot(&normal).abs() < 1e-12 * pushed.norm() * normal.norm());
            }
        }
    }
    assert_eq!(checked, 3 * 200 * 3);
    Ok(())
}

/// The cube maps behind one object-safe interface for the test above.
trait CubeMapDyn {
    fn jacobian_at(&self, p: &Vector3<f64>) -> Matrix3<f64>;
    fn pushed(&self, template: &FibreTemplate, p: &Vector3<f64>) -> Option<Vector3<f64>>;
}

impl<M: CubeMap> CubeMapDyn for M {
    fn jacobian_at(&self, p: &Vector3<f64>) -> Matrix3<f64> {
        self.jacobian(p)
    }
    fn pushed(&self, template: &FibreTemplate, p: &Vector3<f64>) -> Option<Vector3<f64>> {
        push_forward(self, template, p)
    }
}

// Kenoma.Shape.bernstein_positive
#[test]
fn positive_bernstein_coefficients_bound_the_jacobian_below() -> TestResult {
    let mut random = Lcg(3);
    let cube: [Vector3<f64>; 8] = std::array::from_fn(|c| {
        Vector3::new((c & 1) as f64, ((c >> 1) & 1) as f64, ((c >> 2) & 1) as f64)
    });
    let mut certified = 0;
    for trial in 0..300 {
        let spread = if trial % 2 == 0 { 0.2 } else { 0.45 };
        let corners: [Vector3<f64>; 8] = std::array::from_fn(|c| {
            cube[c] + Vector3::new(random.next(), random.next(), random.next()) * spread
        });
        let bound = bernstein_coefficients(&corners)
            .into_iter()
            .fold(f64::INFINITY, f64::min);
        let mut smallest = f64::INFINITY;
        for i in 0..=10 {
            for k in 0..=10 {
                for l in 0..=10 {
                    let local = Vector3::new(f64::from(i), f64::from(k), f64::from(l)) / 10.0;
                    smallest = smallest.min(jacobian(&corners, &local).determinant());
                }
            }
        }
        // The determinant is never below the smallest coefficient, so a
        // positive smallest coefficient means a positive determinant.
        assert!(smallest >= bound - 1e-12, "{smallest} below {bound}");
        if bound > 0.0 {
            certified += 1;
            assert!(smallest > 0.0);
        }
    }
    assert!(certified > 50, "only {certified} bricks certified");
    // Corners alone are not enough.
    let counterexample: [Vector3<f64>; 8] =
        std::array::from_fn(|c| Vector3::from(CORNERS_POSITIVE_INSIDE_NEGATIVE[c]));
    let q = quality(&counterexample);
    assert!(q.corner_determinant > 0.0 && q.bernstein_bound < 0.0);
    assert!(jacobian(&counterexample, &Vector3::new(0.0, 0.0, 0.5)).determinant() < 0.0);
    Ok(())
}

/// `∫ ∇N_a · D ∇N_b` over the unit cube for the trilinear weights, by the
/// two-point Gauss rule (exact here).
fn trilinear_conduction(d: &Matrix3<f64>) -> [[f64; 8]; 8] {
    let g = 0.5 / 3.0_f64.sqrt();
    let mut k = [[0.0; 8]; 8];
    for point in 0..8 {
        let local = Vector3::new(
            0.5 + if point & 1 == 1 { g } else { -g },
            0.5 + if point & 2 == 2 { g } else { -g },
            0.5 + if point & 4 == 4 { g } else { -g },
        );
        let gradients = trilinear_gradients(&local);
        for a in 0..8 {
            for b in 0..8 {
                k[a][b] += gradients[a].dot(&(d * gradients[b])) / 8.0;
            }
        }
    }
    k
}

// Kenoma.Shape.potential_between_boundary_values
#[test]
fn the_fibre_potential_stays_between_its_end_values() -> TestResult {
    // The isotropic trilinear cube couples each corner to every other with a
    // weight that is never negative (an off-diagonal entry never positive),
    // which is the theorem's hypothesis; so does any sum of such cubes
    // weighted by their filled fractions.
    let iso = trilinear_conduction(&Matrix3::identity());
    for (a, row) in iso.iter().enumerate() {
        for (b, entry) in row.iter().enumerate() {
            if a != b {
                assert!(*entry <= 1e-15, "K[{a}][{b}] = {entry}");
            }
        }
    }
    // Conducting 30 times more along one direction, even a lattice axis,
    // gives positive off-diagonal entries (19/12 between corners joined by
    // an edge across it), outside the theorem.
    let along = Vector3::x();
    let aniso = trilinear_conduction(&(Matrix3::identity() + 29.0 * along * along.transpose()));
    assert!((0..8).any(|a| (0..8).any(|b| a != b && aniso[a][b] > 1e-12)));
    // On a body, the potential stays within 0 to 1.
    let bent = BentBar {
        bend_radius: 0.06,
        angle: 0.5 * PI,
        half_width: 0.012,
        half_depth: 0.01,
    };
    let surface = boundary_surface(&bent, [24, 8, 6])?;
    let lattice = Lattice::from_surface(&surface, &LatticeSettings::with_spacing(0.004))?;
    let origin = lattice.nodes_where(|x| x.x < 0.002);
    let insertion = lattice.nodes_where(|x| x.y < 0.002);
    let field = FibreField::solve(&lattice, &origin, &insertion, 0.02)?;
    for u in field.potential() {
        assert!((-1e-9..=1.0 + 1e-9).contains(u), "potential {u}");
    }
    Ok(())
}
// ------------------------------------------------------------ interfaces ----

/// Local coordinates sampled inside a unit cube.
fn cube_samples() -> impl Iterator<Item = Vector3<f64>> {
    grid(0.0, 1.0, 5).flat_map(|x| {
        grid(0.0, 1.0, 4).flat_map(move |y| grid(0.0, 1.0, 3).map(move |z| Vector3::new(x, y, z)))
    })
}

/// Corner `c` of the unit cube in the corner order of `trilinear_weights`.
fn cube_corner(c: usize) -> Vector3<f64> {
    Vector3::new((c & 1) as f64, ((c >> 1) & 1) as f64, ((c >> 2) & 1) as f64)
}

// Kenoma.Interfaces.trilinear_sum
#[test]
fn trilinear_weights_add_up_to_one() {
    for local in cube_samples() {
        let sum: f64 = trilinear_weights(&local).iter().sum();
        assert!((sum - 1.0).abs() < 1e-15, "{local:?}: {sum}");
    }
}

// Kenoma.Interfaces.shared_forces_sum
#[test]
fn shared_corner_forces_add_up_to_the_point_force() {
    let force = Vector3::new(0.3, -1.7, 2.2);
    for local in cube_samples() {
        let total: Vector3<f64> = trilinear_weights(&local).iter().map(|w| force * *w).sum();
        assert!((total - force).norm() < 1e-14 * force.norm());
    }
}

// Kenoma.Interfaces.shared_moments_sum
#[test]
fn shared_corner_forces_have_the_point_force_moment() {
    let force = Vector3::new(0.3, -1.7, 2.2);
    // A cube of side 4 mm placed away from the origin, so the moment is not trivial.
    let place = |c: usize| Vector3::new(0.01, -0.02, 0.005) + cube_corner(c) * 0.004;
    for local in cube_samples() {
        let weights = trilinear_weights(&local);
        let mut moment = Vector3::zeros();
        let mut point = Vector3::zeros();
        for (c, w) in weights.iter().enumerate() {
            moment += place(c).cross(&(force * *w));
            point += place(c) * *w;
        }
        let expected = point.cross(&force);
        assert!((moment - expected).norm() < 1e-15, "{local:?}");
    }
}

/// The penalty energy `½ k A max(0, −g)²` of the theorem.
fn penalty_energy(k: f64, area: f64, gap: f64) -> f64 {
    0.5 * k * area * (-gap).max(0.0).powi(2)
}

// Kenoma.Interfaces.penalty_hasDerivAt
#[test]
fn penalty_force_is_minus_the_slope_of_the_energy() {
    let (k, area) = (2.5e9, 3.0e-6);
    for gap in grid(-1e-3, 1e-3, 200) {
        let slope = central(|g| penalty_energy(k, area, g), gap, 1e-9);
        // The code's pressure with no multiplier, times the area, is minus that slope.
        let force = area * contact_pressure(0.0, k, gap);
        assert!(
            // A central difference across g = 0 is off by k A h / 4 there.
            (force + slope).abs() <= 1e-6 * force.abs() + k * area * 1e-9,
            "g = {gap}"
        );
    }
}

// Kenoma.Interfaces.penalty_force_continuous
#[test]
fn penalty_force_does_not_jump_at_touching() {
    let k = 2.5e9;
    for h in [1e-6, 1e-9, 1e-12] {
        assert_eq!(contact_pressure(0.0, k, h), 0.0);
        assert!(contact_pressure(0.0, k, -h) <= k * h * (1.0 + 1e-12));
    }
    assert_eq!(contact_pressure(0.0, k, 0.0), 0.0);
}

/// A tie between the points at `local` of two cubes, nodes 0–7 and 8–15.
fn tie_at(local: &Vector3<f64>) -> Tie {
    let w = trilinear_weights(local);
    let mut nodes = [0; 16];
    let mut shares = [0.0; 16];
    for c in 0..8 {
        nodes[c] = c;
        shares[c] = w[c];
        nodes[8 + c] = 8 + c;
        shares[8 + c] = -w[c];
    }
    Tie {
        points: vec![TiedPoint {
            nodes,
            shares,
            area: 2.0e-6,
        }],
        stiffness: 1.0e9,
    }
}

// Kenoma.Interfaces.tie_properties
#[test]
fn tie_energy_is_never_negative_and_ignores_a_common_motion() -> TestResult {
    let place = |c: usize, shift: Vector3<f64>| cube_corner(c) * 0.008 + shift;
    for local in cube_samples() {
        let tie = tie_at(&local);
        let energy_of = |x: &[Vector3<f64>]| -> Result<f64, SolidError> {
            let mut gradient = vec![Vector3::zeros(); x.len()];
            tie.accumulate(x, &mut gradient, None, Curvature::Exact)
        };
        // Two cubes in the same place: the tied points coincide, no energy.
        let same: Vec<Vector3<f64>> = (0..16).map(|n| place(n % 8, Vector3::zeros())).collect();
        assert!(energy_of(&same)?.abs() < 1e-30);
        // The second cube moved: positive energy, unchanged by a motion of both.
        let moved = Vector3::new(1e-4, -2e-4, 5e-5);
        let apart: Vec<Vector3<f64>> = (0..16)
            .map(|n| place(n % 8, if n < 8 { Vector3::zeros() } else { moved }))
            .collect();
        let e = energy_of(&apart)?;
        assert!(e > 0.0);
        let common = Vector3::new(0.3, 0.1, -0.2);
        let shifted: Vec<Vector3<f64>> = apart.iter().map(|p| p + common).collect();
        assert!((energy_of(&shifted)? - e).abs() < 1e-9 * e);
    }
    Ok(())
}

/// Two blocks on meshes that do not match, as the laboratory of the chapter
/// "Surfaces that touch everywhere" sets them up.
fn mismatched_patch(columns: (usize, usize)) -> Result<Patch, Box<dyn Error>> {
    let material = InterfaceElastic {
        young: 1.0e4,
        poisson: 0.3,
        thickness: 0.01,
        state: PlaneState::Strain,
    };
    Ok(Patch::new(0.04, 0.01, columns, 2, material, 1000.0, 2.0e7)?)
}

// Kenoma.Interfaces.segment_forces_sum
#[test]
fn nodal_forces_of_a_uniform_pressure_sum_to_pressure_times_area() -> TestResult {
    let methods = [
        Method::OnePass,
        Method::TwoPass,
        Method::GaussPoints,
        Method::Segments,
    ];
    for columns in [(3, 5), (4, 7), (6, 6), (7, 2)] {
        let patch = mismatched_patch(columns)?;
        for method in methods {
            for tested in [Tested::Upper, Tested::Lower] {
                let readings = patch.readings(method, tested);
                let area: f64 = readings.iter().map(|r| r.weight).sum();
                for upper in [true, false] {
                    let total: f64 = nodal_forces(&readings, 1000.0, upper)
                        .iter()
                        .map(|(_, f)| f)
                        .sum();
                    assert!(
                        (total - 1000.0 * area).abs() < 1e-12,
                        "{columns:?} {method:?}"
                    );
                }
            }
        }
    }
    Ok(())
}

// Kenoma.Interfaces.cut_weights_sum
#[test]
fn cut_segments_stand_for_the_whole_face() -> TestResult {
    for columns in [(3, 5), (4, 7), (7, 2)] {
        let patch = mismatched_patch(columns)?;
        for tested in [Tested::Upper, Tested::Lower] {
            let area: f64 = patch
                .readings(Method::Segments, tested)
                .iter()
                .map(|r| r.weight)
                .sum();
            // The face is 40 mm long and 10 mm deep.
            assert!((area - 0.04 * 0.01).abs() < 1e-15);
        }
    }
    Ok(())
}

/// Reaches `d̂` sampled, in metres.
const REACHES: [f64; 3] = [1e-4, 5e-4, 2e-3];

// Kenoma.Interfaces.barrier_hasDerivAt
#[test]
fn barrier_slope_is_the_derivative_of_the_barrier() {
    for reach in REACHES {
        for d in grid(0.02 * reach, 0.98 * reach, 60) {
            let numeric = central(|x| barrier(x, reach), d, 1e-6 * d);
            let exact = barrier_slope(d, reach);
            assert!((numeric - exact).abs() < 1e-6 * exact.abs(), "d = {d}");
        }
    }
}

// Kenoma.Interfaces.barrierSlope_hasDerivAt
#[test]
fn barrier_curvature_is_the_derivative_of_the_slope() {
    for reach in REACHES {
        for d in grid(0.02 * reach, 0.98 * reach, 60) {
            let numeric = central(|x| barrier_slope(x, reach), d, 1e-6 * d);
            let exact = barrier_curvature(d, reach);
            assert!((numeric - exact).abs() < 1e-6 * exact.abs(), "d = {d}");
        }
    }
}

// Kenoma.Interfaces.barrier_vanishes_at_reach
#[test]
fn barrier_and_its_derivatives_are_zero_at_the_reach() {
    for reach in REACHES {
        for d in [reach, 1.01 * reach, 3.0 * reach] {
            assert_eq!(barrier(d, reach), 0.0);
            assert_eq!(barrier_slope(d, reach), 0.0);
            assert_eq!(barrier_curvature(d, reach), 0.0);
        }
    }
}

// Kenoma.Interfaces.barrier_continuousOn
#[test]
fn barrier_and_its_derivatives_approach_zero_at_the_reach() {
    for reach in REACHES {
        for gap in [1e-3, 1e-5, 1e-7] {
            let near = reach * (1.0 - gap);
            let s = reach - near;
            // Near the reach b ≈ s³/d̂, b′ ≈ −3 s²/d̂ and b″ ≈ 6 s/d̂, s = d̂ − d.
            assert!(barrier(near, reach).abs() <= 2.0 * s.powi(3) / reach);
            assert!(barrier_slope(near, reach).abs() <= 4.0 * s * s / reach);
            assert!(barrier_curvature(near, reach).abs() <= 8.0 * s / reach);
        }
    }
}

// Kenoma.Interfaces.barrier_tendsto_atTop
#[test]
fn barrier_grows_without_bound_towards_touching() {
    for reach in REACHES {
        let mut last = 0.0;
        for k in 1..12 {
            let d = reach * 10f64.powi(-k);
            let b = barrier(d, reach);
            assert!(b > last, "the barrier must keep growing");
            assert!(b >= 0.99 * (reach - d).powi(2) * (reach / d).ln());
            last = b;
        }
        assert_eq!(barrier(0.0, reach), f64::INFINITY);
    }
}

// Kenoma.Interfaces.barrier_decreasing_convex
#[test]
fn barrier_is_decreasing_and_convex_inside_its_reach() {
    for reach in REACHES {
        for d in grid(1e-4 * reach, (1.0 - 1e-4) * reach, 400) {
            assert!(barrier_slope(d, reach) < 0.0, "d = {d}");
            assert!(barrier_curvature(d, reach) > 0.0, "d = {d}");
        }
    }
}

// Kenoma.Interfaces.safe_step
#[test]
fn a_step_cut_below_the_time_of_impact_never_crosses() {
    for start in [1e-6, 1e-4, 2e-3] {
        for end in grid(-5e-3, 5e-3, 101) {
            match time_of_impact(start, end) {
                Some(t) => {
                    assert!(end <= 0.0 && t > 0.0 && t <= 1.0);
                    for s in grid(0.0, 0.9 * t, 50) {
                        assert!(start + s * (end - start) > 0.0, "{start} → {end} at {s}");
                    }
                }
                None => {
                    assert!(end > 0.0);
                    for s in grid(0.0, 1.0, 50) {
                        assert!(start + s * (end - start) > 0.0);
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- sheets ----

const STRETCHES: [f64; 6] = [0.7, 0.95, 1.0, 1.013, 1.2, 1.6];

// Kenoma.Sheets.thickness_of_incompressible
#[test]
fn a_sheet_that_keeps_its_volume_thins_as_it_stretches() {
    for l1 in STRETCHES {
        for l2 in STRETCHES {
            let l3 = thickness_stretch(l1, l2);
            assert!((l1 * l2 * l3 - 1.0).abs() < 1e-15, "{l1} {l2}");
        }
    }
}

// Kenoma.Sheets.matrix_slope
#[test]
fn the_membrane_matrix_slope_is_the_plane_stress_neo_hookean_stress() {
    let law = SheetLaw {
        thickness: 0.7e-3,
        matrix_c1: 0.3e6,
        fibre_modulus: 0.0,
        fibre_angle: 0.4,
    };
    for l1 in STRETCHES {
        for l2 in STRETCHES {
            let slope = law.response(l1, l2).slope;
            let l3 = thickness_stretch(l1, l2);
            let expected = 2.0 * law.thickness * law.matrix_c1 * (l1 * l1 - l3 * l3);
            assert!((l1 * slope - expected).abs() <= 1e-12 * expected.abs().max(1.0));
            let h = 1e-6;
            let numeric = (law.energy(l1 + h, l2) - law.energy(l1 - h, l2)) / (2.0 * h);
            assert!(
                (slope - numeric).abs() <= 1e-6 * slope.abs().max(1.0),
                "{l1} {l2}"
            );
        }
    }
}

// Kenoma.Sheets.ring_balance_iff
#[test]
fn a_pressed_ring_balances_when_its_tension_is_pressure_times_inradius() -> TestResult {
    for sides in [3, 8, 64, 1000] {
        for (r, p) in [(0.04, 1733.0), (0.01, 50.0), (1.0, 1.0)] {
            let inradius = r * (PI / sides as f64).cos();
            let t = p * inradius;
            // The sides' pull on a node, 2 T sin(π/n), sets the scale.
            let pull = 2.0 * t * (PI / sides as f64).sin();
            assert!(ring_vertex_imbalance(sides, r, t, p).abs() <= 1e-12 * pull);
            // One per cent more tension leaves a per cent of the pull unbalanced.
            let off = ring_vertex_imbalance(sides, r, 1.01 * t, p);
            assert!((off + 0.01 * pull).abs() <= 1e-9 * pull);
        }
    }
    // The ring that the sleeve laboratory balances by Newton's method meets it.
    let ring = PressedRing {
        sides: 64,
        radius: 0.04,
        law: SheetLaw {
            thickness: 0.7e-3,
            matrix_c1: 0.3e6,
            fibre_modulus: 102.0e6,
            fibre_angle: 53f64.to_radians(),
        },
    };
    let state = ring.balance(1733.0)?;
    let r = state.nodes[0][0].hypot(state.nodes[0][1]);
    for (&t, node) in state.tensions.iter().zip(&state.nodes) {
        assert!(ring_vertex_imbalance(64, r, t, 1733.0).abs() <= 1e-8 * t);
        assert!((node[0].hypot(node[1]) - r).abs() < 1e-12);
    }
    Ok(())
}

// Kenoma.Sheets.beam_stress_resultants
#[test]
fn beam_stress_integrates_back_to_its_force_and_moment() {
    for (width, height) in [(0.004, 0.006), (1.0, 0.1), (0.002, 0.02)] {
        let (area, inertia) = rectangle(width, height);
        for (n, m) in [(120.0_f64, 0.05_f64), (-3.0, 2.0), (0.0, -0.4)] {
            // Two Gauss points in each strip: exact for a stress linear in y
            // and its moment, quadratic in y.
            let strips = 7;
            let strip = height / strips as f64;
            let offset = 0.5 * strip / 3f64.sqrt();
            let samples: Vec<(f64, f64, f64)> = (0..strips)
                .flat_map(|k| {
                    let centre = -0.5 * height + (k as f64 + 0.5) * strip;
                    [centre - offset, centre + offset]
                })
                .map(|y| (y, beam_stress(n, m, area, inertia, y), 0.5 * width * strip))
                .collect();
            let (n2, m2) = resultants(&samples);
            let scale = n.abs() + m.abs() / height;
            assert!((n2 - n).abs() <= 1e-12 * scale, "{n2} against {n}");
            assert!((m2 - m).abs() <= 1e-12 * scale * height, "{m2} against {m}");
        }
    }
}

// ------------------------------------------------- how good is the answer ----

// Kenoma.Convergence.observed_order_exact
#[test]
fn observed_order_gives_back_the_order_of_an_exact_power_law() {
    for (u, c, p, h, r) in [
        (3.6, -0.8, 2.0, 0.01, 2.0),
        (-1.0, 4.0, 1.0, 1.0, 2.0),
        (0.0, 2.5, 0.7, 0.3, 3.0),
        (12.0, -0.01, 4.0, 2.0, 1.5),
    ] {
        let at = |size: f64| u + c * size.powf(p);
        let order = observed_order(at(h), at(h / r), at(h / (r * r)), r).unwrap_or(f64::NAN);
        assert!((order - p).abs() < 1e-8 * p, "{order} against {p}");
    }
}

// Kenoma.Convergence.richardson_exact
#[test]
fn richardson_removes_an_error_of_known_order() {
    for (u, c, p, h, r) in [
        (3.6, -0.8, 2.0, 0.01, 2.0),
        (-1.0, 4.0, 1.0, 1.0, 2.0),
        (0.0, 2.5, 0.7, 0.3, 3.0),
    ] {
        let at = |size: f64| u + c * size.powf(p);
        let limit = richardson(at(h / r), at(h / (r * r)), r, p).unwrap_or(f64::NAN);
        assert!(
            (limit - u).abs() < 1e-10 * (1.0 + u.abs() + c.abs()),
            "{limit} against {u}"
        );
    }
}

/// Deformation gradients with positive determinant, including large ones.
fn sampled_gradients() -> Vec<Matrix3<f64>> {
    (0..12)
        .map(|n| {
            let k = f64::from(n);
            Matrix3::new(
                1.0 + 0.3 * (0.7 * k).sin(),
                0.2 * (1.3 * k).cos(),
                -0.15 * (0.4 * k).sin(),
                0.1 * (2.1 * k).sin(),
                0.8 + 0.25 * (0.9 * k).cos(),
                0.12 * (0.5 * k).cos(),
                -0.05 * (1.7 * k).cos(),
                0.18 * (0.3 * k).sin(),
                1.1 + 0.2 * (1.1 * k).sin(),
            )
        })
        .collect()
}

// Kenoma.Stress.piola_mul_transpose_symmetric
#[test]
fn the_cauchy_stress_of_the_ground_substance_and_fibres_is_symmetric() -> TestResult {
    let law = LinearFibre {
        modulus: 3.0e5,
        active_stress: 2.0e5,
    };
    let direction = Vector3::new(0.6, 0.0, 0.8);
    for f in sampled_gradients() {
        for fibre in [None, Some((&direction, &law as &dyn FibreLaw, 0.7))] {
            let point = isochoric_response(&f, 5.0e3, fibre)?;
            let sigma = point.stress * f.transpose();
            let size = sigma.norm().max(1.0);
            assert!((sigma - sigma.transpose()).norm() < 1e-12 * size, "{sigma}");
        }
    }
    Ok(())
}

/// Symmetric stresses with principal values of both signs.
fn sampled_stresses() -> Vec<Matrix3<f64>> {
    sampled_gradients()
        .iter()
        .enumerate()
        .map(|(n, f)| {
            let m = f - Matrix3::identity() * (0.9 + 0.1 * n as f64);
            (m + m.transpose()) * 1.0e4
        })
        .collect()
}

// Kenoma.Stress.fibreNormal_between
#[test]
fn the_normal_stress_along_a_fibre_lies_between_the_principal_stresses() {
    for sigma in sampled_stresses() {
        let principal = tissue_stress::principal(&sigma);
        let (largest, smallest) = (principal[0].0, principal[2].0);
        for n in 0..20 {
            let k = f64::from(n);
            let a = Vector3::new(
                (0.9 * k).sin(),
                (1.7 * k + 0.4).cos(),
                (0.3 * k - 1.0).sin(),
            )
            .normalize();
            let normal = a.dot(&(sigma * a));
            let slack = 1e-9 * sigma.norm();
            assert!(normal >= smallest - slack && normal <= largest + slack);
        }
        // The principal directions themselves reach the ends.
        let along = principal[0].1.dot(&(sigma * principal[0].1));
        assert!((along - largest).abs() < 1e-9 * sigma.norm());
    }
}

// Kenoma.Stress.vonMises_add_pressure
#[test]
fn von_mises_stress_does_not_change_with_the_pressure() {
    for sigma in sampled_stresses() {
        for p in [-3.0e5, -1.0, 0.0, 250.0, 7.0e6] {
            let shifted = sigma + Matrix3::identity() * p;
            let (a, b) = (
                tissue_stress::von_mises(&sigma),
                tissue_stress::von_mises(&shifted),
            );
            assert!((a - b).abs() < 1e-9 * (a + p.abs()), "{a} against {b}");
        }
    }
}

/// A block of 4 mm bricks of passive tissue, `divisions` along x, y and z.
fn tissue_block(divisions: [usize; 3]) -> Result<Solid, SolidError> {
    let side = |n: usize| 0.004 * n as f64;
    Solid::block(
        Vector3::zeros(),
        Vector3::new(side(divisions[0]), side(divisions[1]), side(divisions[2])),
        divisions,
        Material {
            shear_modulus: 1.0e3,
            bulk_modulus: 1.0e6,
            fibre_law: None,
        },
        Vector3::x(),
    )
}

// Kenoma.Stress.nodal_average_checkerboard
#[test]
fn averaging_brick_pressures_to_interior_nodes_cancels_a_checkerboard() -> TestResult {
    let divisions = [4, 3, 3];
    let solid = tissue_block(divisions)?;
    let recovery = Recovery::new(&solid)?;
    let [nx, ny, nz] = divisions;
    let pressures: Vec<f64> = (0..nx * ny * nz)
        .map(|e| {
            let (i, j, k) = (e % nx, (e / nx) % ny, e / (nx * ny));
            if (i + j + k) % 2 == 0 {
                2.5e3
            } else {
                -2.5e3
            }
        })
        .collect();
    let nodal = recovery.average_bricks(&pressures);
    let mut interior = 0;
    for k in 1..nz {
        for j in 1..ny {
            for i in 1..nx {
                let node = i + (nx + 1) * (j + (ny + 1) * k);
                assert!(nodal[node].abs() < 1e-9, "node {node}: {}", nodal[node]);
                interior += 1;
            }
        }
    }
    assert_eq!(interior, 3 * 2 * 2);
    Ok(())
}

// Kenoma.Stress.patch_fit_reproduces
#[test]
fn patch_recovery_gives_back_a_linear_field_at_every_node() -> TestResult {
    let solid = tissue_block([3, 2, 2])?;
    let recovery = Recovery::with(&solid, RecoveryMethod::Patch, 0.02)?;
    let field = |p: &Vector3<f64>| 3.0 + 200.0 * p.x - 150.0 * p.y + 75.0 * p.z;
    // The Gauss points of each brick, in the order of the corners nearest
    // them: corner n has local coordinate +1 along axis b where bit b of n is set.
    let g = 1.0 / 3.0_f64.sqrt();
    let sign = |n: usize, axis: usize| if (n >> axis) & 1 == 1 { 1.0 } else { -1.0 };
    let mut values = Vec::new();
    for element in solid.elements() {
        for point in 0..8 {
            let mut at = Vector3::zeros();
            for (corner, &node) in element.nodes.iter().enumerate() {
                let weight: f64 = (0..3)
                    .map(|axis| 0.5 * (1.0 + sign(corner, axis) * sign(point, axis) * g))
                    .product();
                at += solid.reference()[node] * weight;
            }
            values.push(field(&at));
        }
    }
    let nodal = recovery.recover_points(&values);
    for (node, p) in solid.reference().iter().enumerate() {
        assert!(
            (nodal[node] - field(p)).abs() < 1e-9,
            "node {node}: {} against {}",
            nodal[node],
            field(p)
        );
    }
    Ok(())
}

// Kenoma.Elements.quad9_partition_affine
#[test]
fn nine_node_weights_add_to_one_and_carry_an_affine_field() {
    for s in grid(-1.0, 1.0, 9) {
        for t in grid(-1.0, 1.0, 7) {
            let w = Layout::Quad9.weights([s, t]);
            let sum: f64 = w.value.iter().sum();
            let x: f64 = w
                .value
                .iter()
                .zip(&QUAD9_NODES)
                .map(|(n, p)| n * p[0])
                .sum();
            let y: f64 = w
                .value
                .iter()
                .zip(&QUAD9_NODES)
                .map(|(n, p)| n * p[1])
                .sum();
            assert!((sum - 1.0).abs() < 1e-14 && (x - s).abs() < 1e-14 && (y - t).abs() < 1e-14);
        }
    }
}

// Kenoma.Elements.quad27_partition_affine
#[test]
fn twenty_seven_node_weights_add_to_one_and_carry_an_affine_field() {
    let nodes = [-1.0, 0.0, 1.0];
    for s in grid(-1.0, 1.0, 5) {
        for t in grid(-1.0, 1.0, 4) {
            for u in grid(-1.0, 1.0, 3) {
                let (mut sum, mut x, mut y, mut z) = (0.0, 0.0, 0.0, 0.0);
                for a in nodes {
                    for b in nodes {
                        for c in nodes {
                            let w = quadratic(a, s).0 * quadratic(b, t).0 * quadratic(c, u).0;
                            sum += w;
                            x += w * a;
                            y += w * b;
                            z += w * c;
                        }
                    }
                }
                assert!((sum - 1.0).abs() < 1e-14);
                assert!((x - s).abs() < 1e-14 && (y - t).abs() < 1e-14 && (z - u).abs() < 1e-14);
            }
        }
    }
}

// Kenoma.Elements.meanVolumeRatio_between
#[test]
fn a_brick_s_mean_volume_ratio_lies_between_its_points_volume_ratios() -> TestResult {
    let solid = tissue_block([1, 1, 1])?;
    for (n, f) in sampled_gradients().into_iter().enumerate() {
        // A homogeneous deformation and a bend, so that the points differ.
        let bend = 0.4 + 0.1 * n as f64;
        let x: Vec<Vector3<f64>> = solid
            .reference()
            .iter()
            .map(|p| f * p + Vector3::new(bend * 100.0 * p.y * p.z, 0.0, -bend * 80.0 * p.x * p.y))
            .collect();
        let sampled = tissue_stress::sample(&solid, &x, &[], None)?;
        for element in &sampled.elements {
            let lo = element
                .points
                .iter()
                .map(|p| p.volume_ratio)
                .fold(f64::INFINITY, f64::min);
            let hi = element
                .points
                .iter()
                .map(|p| p.volume_ratio)
                .fold(f64::NEG_INFINITY, f64::max);
            assert!(element.volume_ratio >= lo - 1e-12 && element.volume_ratio <= hi + 1e-12);
            assert!(hi > lo + 1e-6, "the points should differ");
        }
    }
    Ok(())
}

// Kenoma.Elements.meanVolumeRatio_one_not_pointwise
#[test]
fn a_bent_brick_keeps_its_mean_volume_while_its_points_do_not() -> TestResult {
    // u_x = κ x y on a cube centred on the origin: J = 1 + κ y at each point,
    // so the points above and below the middle gain and lose volume and
    // their mean is exactly 1.
    let solid = Solid::block(
        Vector3::new(-0.005, -0.005, -0.005),
        Vector3::new(0.01, 0.01, 0.01),
        [1, 1, 1],
        Material {
            shear_modulus: 1.0e3,
            bulk_modulus: 1.0e6,
            fibre_law: None,
        },
        Vector3::x(),
    )?;
    let kappa = 20.0;
    let x: Vec<Vector3<f64>> = solid
        .reference()
        .iter()
        .map(|p| p + Vector3::new(kappa * p.x * p.y, 0.0, 0.0))
        .collect();
    let sampled = tissue_stress::sample(&solid, &x, &[], None)?;
    let element = sampled.elements.first().ok_or("no brick")?;
    assert!(
        (element.volume_ratio - 1.0).abs() < 1e-12,
        "{}",
        element.volume_ratio
    );
    for point in &element.points {
        assert!(
            (point.volume_ratio - 1.0).abs() > 0.05,
            "{}",
            point.volume_ratio
        );
    }
    Ok(())
}

// Kenoma.Elements.conditionRatio_limits
#[test]
fn keeping_the_volume_at_every_point_puts_more_conditions_on_a_finer_block() -> TestResult {
    let mut last = 0.0;
    for m in [1, 2, 4, 8] {
        let n = 6 * m;
        let solid = tissue_block([n, m, m])?;
        // Clamped on the face x = 0: (m + 1)² nodes do not move.
        let free = 3 * (solid.node_count() - (m + 1) * (m + 1));
        let bricks = solid.elements().len();
        let pointwise = (8 * bricks) as f64 / free as f64;
        let per_brick = bricks as f64 / free as f64;
        let share = (m as f64 / (m as f64 + 1.0)).powi(2);
        assert!((pointwise - 8.0 / 3.0 * share).abs() < 1e-12);
        assert!((per_brick - 1.0 / 3.0 * share).abs() < 1e-12);
        assert!(pointwise > last && pointwise < 8.0 / 3.0 && per_brick < 1.0 / 3.0);
        last = pointwise;
    }
    Ok(())
}

// Kenoma.Elements.tie_continuous
#[test]
fn tied_nodes_keep_a_refined_mesh_in_one_piece() -> TestResult {
    let mesh = Mesh::quadtree(
        Kind::Q4Mean,
        [0.0, 0.0],
        [0.04, 0.02],
        [4, 2],
        2,
        |_| true,
        |c| if c[0] < 0.015 && c[1] < 0.012 { 2 } else { 0 },
    )?;
    assert!(mesh.ties().len() >= 4);
    // A displacement that is not affine, prescribed on the whole boundary.
    let field = |p: [f64; 2]| {
        [
            1e-3 * (40.0 * p[0]).sin() * p[1],
            2e-3 * p[0] * p[0] - 1e-3 * p[1],
        ]
    };
    let on_edge =
        |p: &[f64; 2]| p[0] < 1e-12 || p[0] > 0.04 - 1e-12 || p[1] < 1e-12 || p[1] > 0.02 - 1e-12;
    let prescribed: Vec<[Option<f64>; 2]> = mesh
        .nodes()
        .iter()
        .map(|p| {
            let u = field(*p);
            if on_edge(p) {
                [Some(u[0]), Some(u[1])]
            } else {
                [None, None]
            }
        })
        .collect();
    let material = Elastic::new(1.0e3, 1.0e5)?;
    let loads = vec![[0.0; 2]; mesh.nodes().len()];
    let solution = solve(&mesh, &material, 0.01, &prescribed, &loads)?;
    for tie in mesh.ties() {
        let [a, b] = tie.between;
        let (ua, ub) = (solution.displacement[a], solution.displacement[b]);
        let um = solution.displacement[tie.node];
        for c in 0..2 {
            assert!((um[c] - 0.5 * (ua[c] + ub[c])).abs() < 1e-15);
        }
        // Along the coarse edge the field seen from either side is the same.
        let (pa, pb) = (mesh.nodes()[a], mesh.nodes()[b]);
        let across = if (pa[0] - pb[0]).abs() < 1e-12 {
            [1e-10, 0.0]
        } else {
            [0.0, 1e-10]
        };
        for s in [0.1, 0.3, 0.5, 0.7, 0.9] {
            let p = [pa[0] + s * (pb[0] - pa[0]), pa[1] + s * (pb[1] - pa[1])];
            let one = displacement_at(&mesh, &solution, [p[0] - across[0], p[1] - across[1]]);
            let other = displacement_at(&mesh, &solution, [p[0] + across[0], p[1] + across[1]]);
            let (Some(one), Some(other)) = (one, other) else {
                continue;
            };
            let expected = [ua[0] + s * (ub[0] - ua[0]), ua[1] + s * (ub[1] - ua[1])];
            for c in 0..2 {
                // Within what the 0.1 nm step off the edge changes.
                assert!((one[c] - other[c]).abs() < 1e-11, "{one:?} {other:?}");
                assert!((one[c] - expected[c]).abs() < 1e-11, "{one:?} {expected:?}");
            }
        }
    }
    Ok(())
}

// Kenoma.Elements.bspline_convex
#[test]
fn the_smooth_distance_lies_within_its_nearest_node_values() -> TestResult {
    let vertices = vec![
        Vector3::new(0.0, 0.0, 0.0),
        Vector3::new(0.03, 0.0, 0.0),
        Vector3::new(0.0, 0.03, 0.0),
        Vector3::new(0.0, 0.0, 0.03),
    ];
    let triangles = vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
    let mesh = TriangleMesh::new(vertices, triangles)?;
    let grid = SignedDistanceGrid::build(
        &mesh,
        &SdfSettings {
            spacing: 0.003,
            padding: 0.01,
            narrow_band: None,
        },
    )?;
    let h = grid.spacing();
    let mut checked = 0;
    for n in 0..60 {
        let k = f64::from(n);
        let point = Vector3::new(
            0.01 + 0.012 * (0.7 * k).sin(),
            0.01 + 0.012 * (1.3 * k).cos(),
            0.01 + 0.012 * (0.4 * k + 1.0).sin(),
        );
        let Some((value, _, _)) = smooth_interpolant(&grid, &point) else {
            continue;
        };
        let mut middle = [0_usize; 3];
        for (axis, slot) in middle.iter_mut().enumerate() {
            let along = (point[axis] - grid.origin()[axis]) / h;
            *slot = (along.round() as usize).clamp(1, grid.dimensions()[axis] - 2);
        }
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for c in 0..3 {
            for b in 0..3 {
                for a in 0..3 {
                    let v =
                        grid.node_value([middle[0] + a - 1, middle[1] + b - 1, middle[2] + c - 1]);
                    lo = lo.min(v);
                    hi = hi.max(v);
                }
            }
        }
        assert!(
            value >= lo - 1e-15 && value <= hi + 1e-15,
            "{value} outside {lo}..{hi}"
        );
        checked += 1;
    }
    assert!(checked > 40);
    Ok(())
}

// ---------------------------------------------------------------- lattice ----

/// The corner of the unit cube with corner number `corner` (bits x, y, z).
fn unit_corner(corner: usize) -> Vector3<f64> {
    Vector3::new(
        (corner & 1) as f64,
        ((corner >> 1) & 1) as f64,
        ((corner >> 2) & 1) as f64,
    )
}

/// Positions inside and outside the unit cube.
fn cube_points() -> impl Iterator<Item = Vector3<f64>> {
    grid(-0.5, 1.5, 8).flat_map(|x| {
        grid(-0.25, 1.25, 6)
            .flat_map(move |y| grid(0.0, 1.0, 5).map(move |z| Vector3::new(x, y, z)))
    })
}

/// Lean: `Kenoma.Lattice.weights_sum_to_one`.
#[test]
fn lattice_trilinear_weights_add_up_to_one() {
    for local in cube_points() {
        let sum: f64 = trilinear_weights(&local).iter().sum();
        assert!((sum - 1.0).abs() < 1e-14, "{sum} at {local:?}");
    }
}

/// Lean: `Kenoma.Lattice.weights_reproduce_affine`.
#[test]
fn trilinear_weights_carry_points_with_an_affine_motion() {
    let a = Matrix3::new(1.3, -0.4, 0.2, 0.1, 0.8, -0.7, 0.5, 0.3, 1.1);
    let b = Vector3::new(0.02, -0.01, 0.005);
    for local in cube_points() {
        let carried: Vector3<f64> = trilinear_weights(&local)
            .iter()
            .enumerate()
            .map(|(corner, w)| (a * unit_corner(corner) + b) * *w)
            .sum();
        assert!((carried - (a * local + b)).norm() < 1e-14);
    }
}

/// One brick of tissue, 10 × 20 × 15 mm, with filled fraction `fill` and
/// its tissue shared unevenly among its eighths.
fn cut_brick(fill: f64) -> Result<Solid, SolidError> {
    let corners: Vec<Vector3<f64>> = (0..8)
        .map(|corner| unit_corner(corner).component_mul(&Vector3::new(0.01, 0.02, 0.015)))
        .collect();
    let element = Element {
        nodes: [0, 1, 2, 3, 4, 5, 6, 7],
        material: 0,
        fibre: Vector3::x(),
        activation_group: 0,
        fill,
    };
    let material = Material {
        shear_modulus: 1.0e3,
        bulk_modulus: 1.0e6,
        fibre_law: None,
    };
    Solid::new(corners, vec![element], vec![material])?
        .with_point_shares(vec![[1.7, 0.2, 0.9, 1.4, 0.3, 1.1, 0.6, 1.8]])
}

/// Lean: `Kenoma.Lattice.corner_masses_sum`.
#[test]
fn a_bricks_lumped_masses_add_up_to_its_point_masses() -> TestResult {
    for fill in [1.0, 0.43, 0.05] {
        let solid = cut_brick(fill)?;
        let density = 1060.0;
        let mass = BodyMass::new(&solid, &[density])?;
        let points: f64 = solid.point_volumes(0).iter().map(|v| density * v).sum();
        assert!(
            (mass.total() - points).abs() < 1e-15,
            "{} kg against {points} kg",
            mass.total()
        );
    }
    Ok(())
}

/// Lean: `Kenoma.Lattice.cut_brick_weight`.
#[test]
fn a_cut_bricks_corner_loads_add_up_to_its_weight() -> TestResult {
    let gravity = Vector3::new(0.0, -9.81, 0.0);
    for fill in [1.0, 0.43, 0.05] {
        // Even shares: each of the eight points stands for an eighth.
        let corners: Vec<Vector3<f64>> = (0..8).map(|corner| unit_corner(corner) * 0.008).collect();
        let element = Element {
            nodes: [0, 1, 2, 3, 4, 5, 6, 7],
            material: 0,
            fibre: Vector3::x(),
            activation_group: 0,
            fill,
        };
        let material = Material {
            shear_modulus: 1.0e3,
            bulk_modulus: 1.0e6,
            fibre_law: None,
        };
        let solid = Solid::new(corners.clone(), vec![element], vec![material])?;
        let density = 1060.0;
        let mass = BodyMass::new(&solid, &[density])?;
        let weight = Weight {
            masses: mass.lumped(),
            gravity,
        };
        let mut gradient = vec![Vector3::zeros(); 8];
        weight.accumulate(&corners, &mut gradient, None, Curvature::Exact)?;
        // The loads are minus the gradient of the weight's energy.
        let loads: Vector3<f64> = gradient.iter().map(|g| -g).sum();
        let expected = gravity * (density * fill * 0.008_f64.powi(3));
        assert!(
            (loads - expected).norm() < 1e-15,
            "{loads:?} against {expected:?}"
        );
    }
    Ok(())
}

/// The U of the book's laboratory: two prongs with a 4 mm slot between them.
fn slotted(p: &Vector3<f64>) -> bool {
    let (x, y) = (1000.0 * p.x, 1000.0 * p.y);
    (2.0..22.0).contains(&x)
        && ((2.0..14.0).contains(&y) || ((14.0..78.0).contains(&y) && !(10.0..14.0).contains(&x)))
}

/// Lean: `Kenoma.Lattice.copies_keep_the_fill`.
#[test]
fn copies_of_a_split_brick_keep_its_filled_fraction() -> TestResult {
    let plain = SplitLattice::new(Vector3::zeros(), 0.008, [3, 10, 2], 4, slotted, false)?;
    let split = SplitLattice::new(Vector3::zeros(), 0.008, [3, 10, 2], 4, slotted, true)?;
    assert!(split.split_cube_count() > 0);
    for cube in &plain.copies {
        let copies: f64 = split
            .copies
            .iter()
            .filter(|copy| copy.index == cube.index)
            .map(|copy| copy.fill)
            .sum();
        assert!((copies - cube.fill).abs() < 1e-14, "{:?}", cube.index);
    }
    Ok(())
}

/// Lean: `Kenoma.Lattice.copies_follow_affine_motion`.
#[test]
fn copies_of_a_split_brick_follow_an_affine_motion() -> TestResult {
    let split = SplitLattice::new(Vector3::zeros(), 0.008, [3, 10, 2], 4, slotted, true)?;
    let a = Matrix3::new(1.1, 0.3, -0.2, -0.4, 0.9, 0.1, 0.2, -0.1, 1.2);
    let b = Vector3::new(0.004, -0.002, 0.01);
    let moved: Vec<Vector3<f64>> = split.reference.iter().map(|p| a * p + b).collect();
    let h = split.sample_spacing();
    let counts = split.sample_counts();
    let mut checked = 0;
    for k in 0..counts[2] {
        for j in 0..counts[1] {
            for i in 0..counts[0] {
                let Some(copy) = split.owner([i, j, k]) else {
                    continue;
                };
                let centre = Vector3::new(i as f64 + 0.5, j as f64 + 0.5, k as f64 + 0.5) * h;
                let local = split.local(copy, &centre);
                let carried: Vector3<f64> = trilinear_weights(&local)
                    .iter()
                    .zip(split.copies[copy].nodes)
                    .map(|(w, node)| moved[node] * *w)
                    .sum();
                assert!((carried - (a * centre + b)).norm() < 1e-15);
                checked += 1;
            }
        }
    }
    assert!(checked > 1000);
    Ok(())
}

// ----------------------------------------------------------------- newton ----

/// Lean: `Kenoma.Newton.mass_term_positive_definite`.
#[test]
fn a_large_enough_mass_term_makes_an_indefinite_stiffness_factorise() -> TestResult {
    // A column of six bricks squeezed to 70 % of its height without being
    // let widen: its exact stiffness has a direction of downward curvature.
    let solid = Solid::block(
        Vector3::zeros(),
        Vector3::new(0.008, 0.048, 0.008),
        [1, 6, 1],
        Material {
            shear_modulus: 5.0e3,
            bulk_modulus: 5.0e6,
            fibre_law: None,
        },
        Vector3::y(),
    )?;
    let x: Vec<Vector3<f64>> = solid
        .reference()
        .iter()
        .map(|p| Vector3::new(p.x, 0.7 * p.y, p.z))
        .collect();
    let free: Vec<usize> = (0..solid.node_count())
        .filter(|&n| solid.reference()[n].y > 1e-9 && solid.reference()[n].y < 0.048 - 1e-9)
        .collect();
    let mut index = vec![usize::MAX; solid.node_count()];
    for (slot, &node) in free.iter().enumerate() {
        index[node] = slot;
    }
    let dense = |matrix: &biomech::tissue::sparse::BlockMatrix| -> DMatrix<f64> {
        let mut out = DMatrix::zeros(3 * free.len(), 3 * free.len());
        for (row, column, block) in matrix.blocks() {
            if index[row] == usize::MAX || index[column] == usize::MAX {
                continue;
            }
            for a in 0..3 {
                for b in 0..3 {
                    out[(3 * index[row] + a, 3 * index[column] + b)] += block[(a, b)];
                }
            }
        }
        out
    };
    let mut stiffness = solid.stiffness_pattern();
    solid.assemble(&x, &[0.0], Some(&mut stiffness))?;
    let k = dense(&stiffness);
    let lowest = k.clone().symmetric_eigenvalues().min();
    assert!(
        lowest < 0.0,
        "the squeezed column should curve downward somewhere"
    );
    assert!(k.clone().cholesky().is_none());
    let c = -lowest;
    let mass = BodyMass::new(&solid, &vec![1060.0; solid.elements().len()])?;
    let group = GroupMass::new(&[(Some(&mass), 0)], solid.node_count());
    let m = free
        .iter()
        .map(|&n| group.lumped()[n])
        .fold(f64::INFINITY, f64::min);
    for margin in [1.01, 1.5, 4.0] {
        // The step's coefficient 1/Δt² chosen so that m/Δt² = margin × c.
        let coefficient = margin * c / m;
        let prediction = Prediction {
            coefficient,
            anchor: x.clone(),
        };
        let inertia = Inertia {
            mass: &group,
            kind: MassMatrix::Lumped,
            prediction: &prediction,
        };
        let mut with_mass = solid.stiffness_pattern();
        solid.assemble(&x, &[0.0], Some(&mut with_mass))?;
        let mut gradient = vec![Vector3::zeros(); solid.node_count()];
        inertia.accumulate(&x, &mut gradient, Some(&mut with_mass), Curvature::Exact)?;
        let shifted = dense(&with_mass);
        assert!(shifted.clone().cholesky().is_some(), "margin {margin}");
        // Sampled directions: the curvature is at least (m/Δt² − c) |d|².
        for seed in 0..20 {
            let d = DVector::from_fn(shifted.nrows(), |i, _| {
                ((i * 7919 + seed * 104_729) % 1000) as f64 / 500.0 - 1.0
            });
            let curvature = d.dot(&(&shifted * &d));
            assert!(curvature >= (coefficient * m - c) * d.dot(&d) * (1.0 - 1e-9));
        }
    }
    Ok(())
}

// ------------------------------------------------- held tendons and friction

/// Length of the path from `p` to `s` round `obstacle`, as `wrap` gives it.
fn wrapped_total(p: &Vector3<f64>, s: &Vector3<f64>, obstacle: &Obstacle) -> f64 {
    match wrap(p, s, obstacle) {
        Ok(Some(found)) => (found.first - p).norm() + found.arc_length + (s - found.second).norm(),
        Ok(None) => (s - p).norm(),
        Err(error) => panic!("{error}"),
    }
}

// Kenoma.Path.held_wrap_length_rate
#[test]
fn a_held_cord_lengthens_at_its_radius_per_radian_of_turn() -> TestResult {
    // A cord from a point fixed to one body round a held cylinder about the
    // hinge's axis to a point on a body that turns about it. Wound on the
    // cylinder or turned past where a free cord would lift off, its length
    // changes by the radius per radian.
    for (r, d) in [(0.01, 0.025), (0.012, 0.04), (0.008, 0.02)] {
        let spool = Obstacle::Spool {
            point: Vector3::zeros(),
            axis: Vector3::z(),
            radius: r,
            sense: Sense::Positive,
            least_turn: -1.5,
            ends: None,
            held: true,
            rims: false,
        };
        let p = Vector3::new(d, 0.0, 0.0);
        let at = |phi: f64| Vector3::new(d * phi.cos(), d * phi.sin(), 0.0);
        let reach = 2.0 * (r / d).acos();
        for phi in grid(reach - 1.2, reach + 2.0, 40) {
            let rate = central(|x| wrapped_total(&p, &at(x), &spool), phi, 1e-6);
            assert!((rate - r).abs() < 1e-7, "r {r}, d {d}, at {phi}: {rate}");
        }
    }
    Ok(())
}

// Kenoma.Path.capstan_factor
#[test]
fn friction_past_a_wrap_scales_the_tension_by_the_capstan_factor() -> TestResult {
    // A path over a cylinder at the elbow, origin on the upper arm and
    // insertion on the forearm. With friction μ at the wrap, the pull on the
    // forearm is the frictionless pull times exp(−μ θ s), θ the wrap's arc
    // angle: never more when the tendon slides towards the muscle (s > 0).
    let skeleton = planar_elbow()?;
    let radius = 0.015;
    let obstacle = Obstacle::Cylinder {
        point: Vector3::new(0.0, -0.3, 0.0),
        axis: Vector3::z(),
        radius,
        sense: Sense::Shortest,
    };
    let path = MusclePath::with_wraps(
        vec![
            PathPoint {
                link: 0,
                location: Vector3::new(-0.02, -0.1, 0.0),
            },
            PathPoint {
                link: 1,
                location: Vector3::new(-0.02, -0.08, 0.0),
            },
        ],
        vec![PathWrap {
            after_point: 0,
            link: 0,
            obstacle,
        }],
    )?;
    let mut wrapped = 0;
    for theta in grid(0.0, 2.6, 52) {
        let pose = q(&[theta]);
        let kinematics = skeleton.kinematics(&pose)?;
        let origin = Vector3::new(-0.02, -0.1, 0.0);
        let insertion = kinematics.point(1, &Vector3::new(-0.02, -0.08, 0.0))?;
        let Some(found) = wrap(&origin, &insertion, &obstacle)? else {
            continue;
        };
        wrapped += 1;
        let turn = found.arc_length / radius;
        let plain = path.unit_tension_forces(&skeleton, &kinematics)?;
        for (mu, direction) in [(0.03, 1.0), (0.1, 1.0), (0.1, -1.0), (0.3, 0.5)] {
            let sliding = path.unit_tension_forces_sliding(
                &skeleton,
                &kinematics,
                Some(Sliding {
                    friction: &[mu],
                    direction,
                }),
            )?;
            let factor = (-mu * turn * direction).exp();
            let expected = plain.forces[1] * factor;
            assert!(
                (sliding.forces[1] - expected).norm() < 1e-12 * plain.forces[1].norm().max(1.0),
                "at {theta} rad, μ {mu}, s {direction}"
            );
            if direction > 0.0 {
                assert!(sliding.forces[1].norm() <= plain.forces[1].norm() * (1.0 + 1e-12));
            }
        }
    }
    assert!(wrapped >= 3, "the path wrapped in only {wrapped} poses");
    Ok(())
}

// ------------------------------------------------- bone as a hollow beam

/// A circular section of radius `r` with a cortex `t` thick, as
/// `bone::section` would cut it from a round tube.
fn round_section(r: f64, t: f64) -> BoneSection {
    let corners = 720;
    let outline = (0..corners)
        .map(|k| {
            let a = 2.0 * PI * f64::from(k) / f64::from(corners);
            Vector2::new(r * a.cos(), r * a.sin())
        })
        .collect();
    let inner = (r - t).max(0.0);
    BoneSection {
        fraction: 0.5,
        area: PI * r * r,
        perimeter: 2.0 * PI * r,
        centre: Vector3::zeros(),
        solid_moment: Matrix2::identity() * (PI * r.powi(4) / 4.0),
        outline,
        thickness: t,
        cortical_area: PI * (r * r - inner * inner),
    }
}

// Kenoma.Bone.round_tube_hollow_factor
#[test]
fn a_round_tubes_hollow_factor_gives_its_exact_second_moment() -> TestResult {
    for r in [0.006, 0.01, 0.012] {
        for t in grid(0.0005, 0.9 * r, 12) {
            let section = round_section(r, t);
            let inner = r - t;
            let exact = PI * (r.powi(4) - inner.powi(4)) / 4.0;
            let found = section.moment();
            assert!(
                (found[(0, 0)] - exact).abs() < 1e-12 * exact,
                "r {r}, t {t}"
            );
            assert!((found[(1, 1)] - exact).abs() < 1e-12 * exact);
            // The hollow of ratio s leaves exactly the cortex's area.
            let s = section.hollow_ratio();
            let left = PI * r * r - PI * (s * r).powi(2);
            assert!((left - section.cortical_area).abs() < 1e-12 * section.area);
        }
    }
    Ok(())
}

// Kenoma.Bone.hollow_factor_bounds
#[test]
fn a_hollow_section_keeps_at_least_its_area_share_of_stiffness() -> TestResult {
    let r = 0.01;
    let mut previous: Option<(f64, f64)> = None;
    // Thicker walls first: the hollow ratio s grows as the wall thins.
    for t in grid(r, 0.0002, 60) {
        let section = round_section(r, t);
        let (s, factor) = (section.hollow_ratio(), section.hollow_factor());
        assert!(
            factor >= 1.0 - s * s - 1e-15 && factor <= 1.0 + 1e-15,
            "t {t}"
        );
        if let Some((s0, f0)) = previous {
            assert!(s >= s0 - 1e-15);
            assert!(factor <= f0 + 1e-15);
        }
        previous = Some((s, factor));
    }
    Ok(())
}

// ------------------------------------------------------------ attachment ----

// Kenoma.Attachment.bound_cubes_area_bound
//
// Binding by area (`biomech_arm::tissue_binding::nodes_by_area`) binds a cube
// when it holds at least t = share × h² of the footprint's area. Sampled
// here on footprints shared among cubes at random; the lab test
// `binding_by_area_binds_no_more_cubes_than_its_area_allows`
// (`crates/biomech_labs/tests/arm_whole_and_attachment.rs`) checks the same
// bound on the rule itself.
#[test]
fn binding_by_area_binds_at_most_the_footprint_over_the_threshold() -> TestResult {
    let mut random = Lcg(13);
    let face = 0.008 * 0.008;
    for cubes in [1_usize, 3, 10, 54, 200] {
        for _ in 0..40 {
            // Areas in each cube, some of them slivers.
            let areas: Vec<f64> = (0..cubes)
                .map(|_| face * (0.5 + 0.5 * random.next()).powi(3))
                .collect();
            let total: f64 = areas.iter().sum();
            for share in [0.0, 0.02, 0.1, 0.25, 0.5, 1.0] {
                let least = share * face;
                let bound = areas.iter().filter(|&&area| area >= least).count();
                assert!(
                    bound as f64 * least <= total * (1.0 + 1e-12),
                    "{cubes} cubes, share {share}"
                );
            }
        }
    }
    Ok(())
}

// ------------------------------------------- bone: wall, torsion, strain, frame

/// A closed cylinder along z of radius `r` from 0 to `length`, `sides`
/// faces round it, wound outward.
fn closed_cylinder(r: f64, length: f64, sides: u32) -> Result<TriangleMesh, Box<dyn Error>> {
    let mut vertices = vec![Vector3::zeros(), Vector3::new(0.0, 0.0, length)];
    for k in 0..sides {
        let a = 2.0 * PI * f64::from(k) / f64::from(sides);
        vertices.push(Vector3::new(r * a.cos(), r * a.sin(), 0.0));
        vertices.push(Vector3::new(r * a.cos(), r * a.sin(), length));
    }
    let mut triangles = Vec::new();
    for k in 0..sides {
        let (b0, t0) = (2 + 2 * k, 3 + 2 * k);
        let (b1, t1) = (2 + 2 * ((k + 1) % sides), 3 + 2 * ((k + 1) % sides));
        triangles.extend([[0, b1, b0], [1, t0, t1], [b0, b1, t1], [b0, t1, t0]]);
    }
    Ok(TriangleMesh::new(vertices, triangles)?)
}

/// [`round_section`] with its centre at `centre`.
fn round_section_at(r: f64, t: f64, centre: Vector3<f64>) -> BoneSection {
    BoneSection {
        centre,
        ..round_section(r, t)
    }
}

/// A segment along z, `length` long, with the members' sections
/// `sections(position)` at each of `positions` (m from the origin).
fn straight_segment(
    length: f64,
    positions: &[f64],
    sections: impl Fn(f64) -> Vec<Option<BoneSection>>,
) -> SegmentGeometry {
    let count = sections(0.0).len();
    SegmentGeometry {
        axis: Vector3::z(),
        e1: Vector3::x(),
        e2: Vector3::y(),
        origin: Vector3::zeros(),
        length,
        spans: vec![[0.0, length]; count],
        solid: BoneSolid {
            volume: 0.0,
            centroid: Vector3::zeros(),
            inertia: Matrix3::zeros(),
        },
        stations: positions
            .iter()
            .map(|&position| BoneStation {
                position,
                fraction: position / length,
                point: Vector3::new(0.0, 0.0, position),
                sections: sections(position),
            })
            .collect(),
    }
}

// Kenoma.Bone.round_wall_is_the_annulus
#[test]
fn the_wall_rule_cuts_a_round_outline_to_its_annulus() -> TestResult {
    // The cortex `cut` gives a cylinder's sections, min(A, P t − π t²), is
    // the annulus inside the outline, and the hollow ratio is (R − t)/R.
    // The outline is a polygon of 720 sides, whose area and perimeter differ
    // from the circle's by about (2π/720)²/6, 1.3e-5.
    let (r, length) = (0.01, 0.2);
    let mesh = closed_cylinder(r, length, 720)?;
    for t in [0.0005, 0.002, 0.004, 0.008] {
        let geometry = SegmentGeometry::new(
            &[Member {
                mesh: mesh.clone(),
                wall: Wall::uniform(t, t),
            }],
            &Vector3::z(),
            &station_fractions(4),
        )?;
        for station in &geometry.stations {
            let section = station.sections[0].as_ref().ok_or("no section")?;
            let annulus = PI * (r * r - (r - t) * (r - t));
            assert!(
                (section.cortical_area - annulus).abs() < 1e-4 * annulus,
                "t {t}: {} against {annulus}",
                section.cortical_area
            );
            let s = section.hollow_ratio();
            assert!((s - (r - t) / r).abs() < 1e-4, "t {t}: s {s}");
        }
    }
    Ok(())
}

// Kenoma.Bone.round_tube_bredt_below_polar
#[test]
fn bredts_constant_of_a_round_tube_is_the_thin_tubes_and_below_its_polar_moment() -> TestResult {
    // Walls up to 95 % of the radius: for a nearly solid section the hollow
    // ratio √(1 − A_c/A) magnifies the quotient's rounding (1e-16 becomes
    // 1e-8), which is the arithmetic, not the formula.
    for r in [0.006, 0.01, 0.012] {
        for t in grid(0.0002, 0.95 * r, 30) {
            let section = round_section(r, t);
            let inner = r - t;
            let mid = 0.5 * (r + inner);
            let bredt = section.torsion_constant(Torsion::Bredt);
            let polar = section.torsion_constant(Torsion::Polar);
            let thin = 2.0 * PI * mid.powi(3) * t;
            let exact = PI * (r.powi(4) - inner.powi(4)) / 2.0;
            assert!(
                (bredt - thin).abs() < 1e-10 * thin,
                "r {r}, t {t}: {bredt} {thin}"
            );
            assert!(
                (polar - exact).abs() < 1e-10 * exact,
                "r {r}, t {t}: {polar} {exact}"
            );
            assert!(
                bredt <= polar * (1.0 + 1e-12),
                "r {r}, t {t}: {bredt} > {polar}"
            );
        }
    }
    Ok(())
}

// Kenoma.Bone.shared_curvature_carries_the_load
#[test]
fn the_beam_strain_carries_the_stations_force_and_moment() -> TestResult {
    // Two round tubes side by side at one station, of different sizes and
    // walls. The strain `station_strain` sets up, integrated over the two
    // hollow sections, gives back the axial force and the bending moment
    // about the reference point. The quadrature (two Gauss points across
    // the wall, 64 angles round it) is exact for the polynomials involved.
    let tubes = [
        (0.008, 0.0025, Vector3::new(-0.011, 0.003, 0.0)),
        (0.006, 0.0015, Vector3::new(0.012, -0.004, 0.0)),
    ];
    let geometry = straight_segment(0.25, &[0.0, 0.1, 0.25], |_| {
        tubes
            .iter()
            .map(|(r, t, c)| Some(round_section_at(*r, *t, *c)))
            .collect()
    });
    let station = &geometry.stations[1];
    let settings = BeamSettings {
        material: CorticalBone::central(),
        torsion: Torsion::Polar,
    };
    let e = settings.material.longitudinal;
    let centre = reference_point(station).ok_or("no reference point")?;
    let gauss = [0.5 - 0.5 / 3.0_f64.sqrt(), 0.5 + 0.5 / 3.0_f64.sqrt()];
    let mut random = Lcg(29);
    for _ in 0..30 {
        let load = SectionLoad {
            force: Vector3::new(random.next(), random.next(), random.next()) * 800.0,
            moment: Vector3::new(random.next(), random.next(), random.next()) * 20.0,
        };
        let strain = station_strain(&geometry, station, &load, &settings)?;
        // The gradient g in the plane: the curvature is g × axis.
        let g = geometry.axis.cross(&strain.curvature);
        let (mut force, mut moment) = (0.0, Vector2::zeros());
        for (section, (r, _, _)) in station.sections.iter().flatten().zip(&tubes) {
            let inner = section.hollow_ratio() * r;
            let offset = Vector2::new(section.centre.x - centre.x, section.centre.y - centre.y);
            for x in gauss {
                let rho = inner + (r - inner) * x;
                for k in 0..64 {
                    let a = 2.0 * PI * f64::from(k) / 64.0;
                    let local = Vector2::new(rho * a.cos(), rho * a.sin());
                    let area = 0.5 * (r - inner) * rho * 2.0 * PI / 64.0;
                    let stress = e * (strain.axial + g.x * local.x + g.y * local.y);
                    force += stress * area;
                    moment += (offset + local) * (stress * area);
                }
            }
        }
        let axial_force = -load.force.dot(&geometry.axis);
        let turned = geometry.axis.cross(&strain.bending);
        assert!(
            (force - axial_force).abs() < 1e-9 * 800.0,
            "{force} against {axial_force}"
        );
        assert!(
            (moment.x - turned.x).abs() < 1e-9 * 20.0 && (moment.y - turned.y).abs() < 1e-9 * 20.0,
            "{moment} against {turned}"
        );
    }
    Ok(())
}

/// Two equal round bars along z, `spacing` apart across x, cut at
/// `count + 1` stations: the twist per unit torque `forearm_twist` gives
/// with their ends joined rigidly, and the closed form of
/// `two_bar_frame_twist`.
fn two_bar_twist(
    r: f64,
    wall: f64,
    spacing: f64,
    count: u32,
) -> Result<(f64, f64), Box<dyn Error>> {
    let length = 0.25;
    let positions: Vec<f64> = grid(0.0, length, count).collect();
    let a = 0.5 * spacing;
    let geometry = straight_segment(length, &positions, |z| {
        vec![
            Some(round_section_at(r, wall, Vector3::new(-a, 0.0, z))),
            Some(round_section_at(r, wall, Vector3::new(a, 0.0, z))),
        ]
    });
    let settings = BeamSettings {
        material: CorticalBone::central(),
        torsion: Torsion::Polar,
    };
    let found = forearm_twist(&geometry, &settings, &Joining::RigidEnds)?;
    let section = round_section(r, wall);
    let ei = settings.material.longitudinal * section.moment()[(0, 0)];
    let gj = settings.material.shear * section.torsion_constant(Torsion::Polar);
    let closed = 1.0 / (2.0 * gj / length + 24.0 * ei * a * a / length.powi(3));
    Ok((found, closed))
}

// Kenoma.Bone.two_bar_frame_twist
#[test]
fn two_bars_joined_at_their_ends_twist_as_the_frames_closed_form() -> TestResult {
    // The ties are stiff penalty springs (10⁵ times the stiffest term), so
    // the frame agrees with the closed form to the penalty's error, not to
    // rounding.
    for (r, wall, spacing) in [
        (0.005, 0.002, 0.024),
        (0.004, 0.0015, 0.06),
        (0.006, 0.006, 0.04),
    ] {
        let (found, closed) = two_bar_twist(r, wall, spacing, 40)?;
        assert!(
            (found / closed - 1.0).abs() < 1e-3,
            "r {r}, spacing {spacing}: {found} against {closed}"
        );
    }
    Ok(())
}

// Kenoma.Bone.element_exact_for_cubics
#[test]
fn the_frames_twist_does_not_depend_on_how_many_elements_it_has() -> TestResult {
    // The bars bend as a cubic, which the element carries exactly: one
    // element per bar gives the twist forty do, to the ties' penalty error.
    for (r, wall, spacing) in [(0.005, 0.002, 0.024), (0.004, 0.0015, 0.06)] {
        let (one, closed) = two_bar_twist(r, wall, spacing, 1)?;
        for count in [2, 3, 7, 40] {
            let (found, _) = two_bar_twist(r, wall, spacing, count)?;
            assert!(
                (found / one - 1.0).abs() < 1e-3,
                "{count} elements: {found} against one element's {one}"
            );
        }
        assert!((one / closed - 1.0).abs() < 1e-3, "{one} {closed}");
    }
    Ok(())
}

// --------------------------------------------- the head of a bone and its neck

/// The joined surface of `wrap::head_neck`'s own tests: a head of radius
/// 21 mm and a neck of 13 mm on a skew axis.
const HEAD: f64 = 0.021;
const NECK: f64 = 0.013;

fn head_and_neck() -> (Vector3<f64>, Vector3<f64>, Obstacle) {
    let center = Vector3::new(0.001, -0.002, 0.003);
    let axis = Vector3::new(0.1, -1.0, 0.05).normalize();
    (
        center,
        axis,
        Obstacle::HeadAndNeck {
            center,
            axis,
            radius: HEAD,
            neck_radius: NECK,
        },
    )
}

/// The point at height `h` along the axis from the head's centre, `out`
/// from the axis, at bearing `angle` about it.
fn on_head_and_neck(h: f64, out: f64, angle: f64) -> Vector3<f64> {
    let (center, axis, _) = head_and_neck();
    let e1 = (Vector3::x() - axis * axis.x).normalize();
    let e2 = axis.cross(&e1);
    center + axis * h + (e1 * angle.cos() + e2 * angle.sin()) * out
}

/// Height along the axis and distance from it of `x`.
fn height_and_reach(x: &Vector3<f64>) -> (f64, f64) {
    let (center, axis, _) = head_and_neck();
    let r = x - center;
    let h = r.dot(&axis);
    (h, (r - axis * h).norm())
}

// Kenoma.Path.axis_cylinder_moment_arm
#[test]
fn a_cord_round_the_neck_has_the_necks_radius_for_its_moment_arm() -> TestResult {
    // Both ends beyond the crease, the path round the neck. Turning the far
    // end about the neck's axis changes the length at r √(L² − Δh²) / L:
    // the radius exactly when the ends are level.
    let crease = (HEAD * HEAD - NECK * NECK).sqrt();
    let (_, _, obstacle) = head_and_neck();
    for (hp, hs) in [(0.03, 0.03), (0.025, 0.04), (0.05, 0.022), (0.035, 0.035)] {
        assert!(hp > crease && hs > crease);
        let p = on_head_and_neck(hp, 0.03, 0.2);
        for angle in grid(2.7, 3.2, 10) {
            let at = |a: f64| on_head_and_neck(hs, 0.028, a);
            let s = at(angle);
            let Some(found) = wrap(&p, &s, &obstacle)? else {
                return Err(format!("no wrap at {angle} rad").into());
            };
            assert!(found.arc_length > 0.0);
            let rate = central(|a| wrapped_total(&p, &at(a), &obstacle), angle, 1e-6);
            let length = wrapped_total(&p, &s, &obstacle);
            let rise = hs - hp;
            let expected = NECK * (length * length - rise * rise).sqrt() / length;
            assert!(
                (rate.abs() - expected).abs() < 1e-6,
                "heights {hp} {hs}, at {angle} rad: {rate} against {expected}"
            );
            assert!(rate.abs() <= NECK + 1e-6);
            if rise == 0.0 {
                assert!((rate.abs() - NECK).abs() < 1e-6);
            }
        }
    }
    Ok(())
}

// Kenoma.Path.clamped_projection_is_nearest
#[test]
fn a_wrapped_paths_straight_pieces_keep_outside_the_head_and_neck() -> TestResult {
    // The straight pieces at each end of the path, sampled densely, keep
    // outside the sphere and, beyond the crease, outside the neck: the
    // nearest point of each piece was tested, so every point passes.
    let crease = (HEAD * HEAD - NECK * NECK).sqrt();
    let (center, _, obstacle) = head_and_neck();
    let p = on_head_and_neck(-0.01, 0.05, 0.1);
    let mut pieces = 0;
    for k in 0..=60 {
        let angle = 0.5 + 2.5 * f64::from(k) / 60.0;
        for h in [0.0, 0.012, 0.02, 0.03] {
            let s = on_head_and_neck(h, 0.03, angle);
            let Some(found) = wrap(&p, &s, &obstacle)? else {
                continue;
            };
            for (from, to) in [(p, found.first), (found.second, s)] {
                pieces += 1;
                for i in 0..=400 {
                    let x = from + (to - from) * (f64::from(i) / 400.0);
                    assert!(
                        (x - center).norm() >= HEAD - 1e-8,
                        "into the head at {angle}, {h}"
                    );
                    let (height, reach) = height_and_reach(&x);
                    if height >= crease {
                        assert!(reach >= NECK - 1e-8, "into the neck at {angle}, {h}");
                    }
                }
            }
        }
    }
    assert!(pieces > 100, "only {pieces} pieces");
    Ok(())
}

// Kenoma.Path.crease_divides_the_surface
#[test]
fn a_wrapped_path_lies_on_the_head_below_the_crease_and_on_the_neck_beyond_it() -> TestResult {
    // Every point of the path on the surface is outside or on the sphere
    // and, beyond the crease, outside or on the neck: the helix beyond the
    // crease misses the head, and the sphere's arc keeps below the crease.
    let crease = (HEAD * HEAD - NECK * NECK).sqrt();
    let (center, _, obstacle) = head_and_neck();
    let (mut on_neck, mut on_head) = (0, 0);
    for p in [
        on_head_and_neck(-0.01, 0.05, 0.1),
        on_head_and_neck(-0.005, 0.045, 0.0),
        on_head_and_neck(0.03, 0.03, 0.2),
    ] {
        for k in 0..=40 {
            let angle = 0.5 + 2.5 * f64::from(k) / 40.0;
            for h in [-0.012, 0.0, 0.012, 0.02, 0.03, 0.045] {
                let s = on_head_and_neck(h, 0.03, angle);
                let Some(found) = wrap(&p, &s, &obstacle)? else {
                    continue;
                };
                for x in &found.arc {
                    let distance = (x - center).norm();
                    let (height, reach) = height_and_reach(x);
                    assert!(distance >= HEAD - 1e-9, "inside the head: {distance}");
                    if height >= crease {
                        assert!(reach >= NECK - 1e-9, "inside the neck: {reach}");
                    }
                    if (reach - NECK).abs() < 1e-9 && height > crease + 1e-6 {
                        on_neck += 1;
                    }
                    if (distance - HEAD).abs() < 1e-9 {
                        assert!(height <= crease + 1e-6, "on the head beyond the crease");
                        on_head += 1;
                    }
                }
            }
        }
    }
    assert!(
        on_neck > 100 && on_head > 100,
        "{on_neck} on the neck, {on_head} on the head"
    );
    Ok(())
}
