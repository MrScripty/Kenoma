//! Sampled checks of the properties proved in `proofs/` about the arm
//! model's own laws: the grip-force law, the per-study activation rule, the
//! fitted specific tension, the forearm's tension-only rods and binding
//! tissue to bone by area.
//!
//! Every test here pairs with one machine-checked theorem; the comment above
//! each test names it and `proofs/claims.toml` records the pairing. The
//! theorem proves the property for the real-number equations; the test
//! exercises it on the implementation at many sampled inputs. The laws of
//! `biomech` itself are checked in `crates/biomech/tests/proved_properties.rs`.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;

use biomech::geometry::mesh::TriangleMesh;
use biomech::ligament::LigamentLaw;
use biomech::model::Tendon;
use biomech::tissue::lattice::{Lattice, LatticeSettings};
use biomech_arm::definition::ArmDefinition;
use biomech_arm::forearm_paths::{MEMBRANE_STIFFNESS, MEMBRANE_TOE_STRAIN, RESTRAINTS};
use biomech_arm::grasp::{GripLaw, HandleContact, HandleDefinition};
use biomech_arm::strength::{
    fitted_factor, Direction, Effort, Group, Protocol, SeoGrip, REST, VOLUNTARY,
};
use biomech_arm::tissue_binding::{area_by_cube, nodes_by_area};
use biomech_arm::{Arm, ATLAS_ARM_JSON};
use nalgebra::Vector3;

type TestResult = Result<(), Box<dyn Error>>;

/// `count + 1` evenly spaced values from `from` to `to`.
fn grid(from: f64, to: f64, count: u32) -> impl Iterator<Item = f64> {
    (0..=count).map(move |i| from + (to - from) * f64::from(i) / f64::from(count))
}

/// Central-difference estimate of the derivative of `f` at `x`.
fn central(f: impl Fn(f64) -> f64, x: f64, h: f64) -> f64 {
    (f(x + h) - f(x - h)) / (2.0 * h)
}

/// A small linear congruential generator: reproducible samples in [-1, 1).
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

fn definition() -> Result<ArmDefinition, Box<dyn Error>> {
    Ok(serde_json::from_str(ATLAS_ARM_JSON)?)
}

/// The atlas arm's handle.
fn handle() -> Result<HandleDefinition, Box<dyn Error>> {
    Ok(definition()?
        .grasp
        .ok_or("the atlas arm has no grasp")?
        .handle)
}

/// The grip laws sampled: the default, and the law of movements of
/// 0.4 to 2 s, whose offset is not zero.
fn laws() -> Vec<GripLaw> {
    let mut laws = vec![GripLaw::default()];
    laws.extend([0.4, 0.6, 1.0, 2.0].map(|t| GripLaw::default().for_movement(t)));
    laws
}

// ---------------------------------------------------------------- the grip

// Kenoma.Grasp.squeeze_bounds
#[test]
fn the_grip_law_keeps_the_squeeze_between_its_guard_and_ceiling() -> TestResult {
    let handle = handle()?;
    let mut random = Lcg(3);
    for law in laws() {
        for mass in [0.2, 1.0, 2.0, 5.0, 20.0] {
            let weight = 9.81 * mass;
            let guard = law.guard * law.gain(&handle) * weight;
            for _ in 0..200 {
                let across = weight * 6.0 * (0.5 + 0.5 * random.next());
                let along = weight * 4.0 * random.next();
                let squeeze = law.squeeze(&handle, mass, weight, across, along);
                assert!(squeeze <= law.ceiling, "{squeeze} above {}", law.ceiling);
                if guard <= law.ceiling {
                    assert!(squeeze >= guard, "{squeeze} below the guard {guard}");
                }
            }
        }
    }
    Ok(())
}

// Kenoma.Grasp.squeeze_monotone_in_load
#[test]
fn the_grip_law_never_squeezes_less_for_more_load() -> TestResult {
    let handle = handle()?;
    for law in laws() {
        for mass in [0.5, 2.0, 8.0] {
            let weight = 9.81 * mass;
            for along in grid(-3.0 * weight, 3.0 * weight, 12) {
                let mut previous = f64::NEG_INFINITY;
                for across in grid(0.0, 8.0 * weight, 200) {
                    let squeeze = law.squeeze(&handle, mass, weight, across, along);
                    assert!(
                        squeeze >= previous,
                        "across {across}: {squeeze} < {previous}"
                    );
                    previous = squeeze;
                }
            }
            for across in grid(0.0, 5.0 * weight, 12) {
                let mut previous = f64::NEG_INFINITY;
                for size in grid(0.0, 5.0 * weight, 200) {
                    for along in [size, -size] {
                        let squeeze = law.squeeze(&handle, mass, weight, across, along);
                        assert!(squeeze >= previous, "along {along}: {squeeze} < {previous}");
                    }
                    previous = law.squeeze(&handle, mass, weight, across, size);
                }
            }
        }
    }
    Ok(())
}

// Kenoma.Grasp.squeeze_keeps_the_safety_margin
#[test]
fn the_grip_law_holds_the_load_with_its_safety_factor_below_the_ceiling() -> TestResult {
    let arm = Arm::assemble(definition()?.with_grasp()?, Tendon::Rigid)?;
    let contact = HandleContact::of(&arm)?;
    let handle = handle()?;
    let mut random = Lcg(11);
    let mut checked = 0;
    for law in laws() {
        let gain = law.gain(&handle);
        for mass in [0.2, 1.0, 2.0, 5.0] {
            let weight = 9.81 * mass;
            for _ in 0..200 {
                let across = weight * 3.0 * (0.5 + 0.5 * random.next()) + 1e-3;
                let along = weight * 2.0 * random.next();
                let wanted = gain * across + along.abs() / 2.0 + law.offset(&handle, mass);
                if wanted > law.ceiling {
                    continue;
                }
                checked += 1;
                let squeeze = law.squeeze(&handle, mass, weight, across, along);
                let margin = contact.contact_margin(squeeze, across, along);
                assert!(
                    margin >= law.safety * (1.0 - 1e-12),
                    "mass {mass}, across {across}, along {along}: margin {margin}"
                );
            }
        }
    }
    assert!(checked > 3000, "only {checked} loads within the ceiling");
    Ok(())
}

// Kenoma.Grasp.static_squeeze_is_the_worst_orientation
#[test]
fn the_still_squeeze_is_the_largest_any_orientation_of_the_weight_asks() -> TestResult {
    // A still weight at angle φ to the squeeze: W |sin φ| across it and
    // W cos φ along it. At frequency 0 the offset is 0 and the guard does
    // not bind, so the law asks g W |sin φ| + W |cos φ| / 2.
    let handle = handle()?;
    let law = GripLaw::default();
    for mass in [0.2, 1.0, 2.0, 5.0] {
        let weight = 9.81 * mass;
        let still = law.static_squeeze(&handle, weight);
        let mut largest: f64 = 0.0;
        for phi in grid(0.0, std::f64::consts::TAU, 40_000) {
            let asked = law.squeeze(
                &handle,
                mass,
                weight,
                weight * phi.sin().abs(),
                weight * phi.cos(),
            );
            assert!(
                asked <= still * (1.0 + 1e-12),
                "at {phi}: {asked} > {still}"
            );
            largest = largest.max(asked);
        }
        assert!(
            (largest - still).abs() < 1e-6 * still,
            "{largest} against {still}"
        );
    }
    Ok(())
}

// ------------------------------------------------------- strength studies

/// Every protocol of `strength::Protocol`.
fn protocols() -> Vec<Protocol> {
    vec![
        Protocol::Full,
        Protocol::Delp1996FlexionExtension,
        Protocol::Delp1996Deviation,
        Protocol::HandleGripped,
        Protocol::Seo2008(SeoGrip::Minimum),
        Protocol::Seo2008(SeoGrip::Preferred),
        Protocol::Seo2008(SeoGrip::Maximum),
        Protocol::Decostre2015,
        Protocol::Elbow,
        Protocol::Shoulder,
        Protocol::Grip,
    ]
}

/// Every group of `strength::Group`.
const GROUPS: [Group; 8] = [
    Group::Elbow,
    Group::Biceps,
    Group::TricepsLong,
    Group::FingerFlexorSuperficial,
    Group::FingerFlexorDeep,
    Group::DigitExtensor,
    Group::Forearm,
    Group::Shoulder,
];

// Kenoma.Strength.activation_in_unit_interval
#[test]
fn every_studys_activation_lies_between_rest_and_full() -> TestResult {
    // The whole table: every protocol, group, side and direction, at angles
    // across and beyond each range (the end-of-range drive's whole domain),
    // including a range that ends at 40°, where its fraction is undefined.
    let ranges = [[-70.0, 70.0], [-30.0, 25.0], [-40.0, 40.0], [0.0, 150.0]];
    let mut count = 0;
    for protocol in protocols() {
        for group in GROUPS {
            for agonist in [true, false] {
                for direction in [Direction::Positive, Direction::Negative] {
                    for shoulder_flexion in [true, false] {
                        for range in ranges {
                            for angle in grid(-120.0, 160.0, 56) {
                                let effort = Effort {
                                    group,
                                    agonist,
                                    direction,
                                    angle,
                                    range,
                                    shoulder_flexion,
                                };
                                let a = protocol.activation(&effort);
                                assert!(
                                    (REST..=1.0).contains(&a),
                                    "{protocol:?}, {group:?}, agonist {agonist}, \
                                     {direction:?}, {angle}°: {a}"
                                );
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(count > 50_000);
    // The agonists' end-of-range drive falls monotonically to 0.4 of the
    // voluntary activation at the end of the range.
    let range = [-70.0, 75.0];
    for direction in [Direction::Positive, Direction::Negative] {
        let towards_end: Vec<f64> = match direction {
            Direction::Positive => grid(0.0, -100.0, 200).collect(),
            Direction::Negative => grid(0.0, 100.0, 200).collect(),
        };
        let mut previous = f64::INFINITY;
        for angle in towards_end {
            let a = Protocol::Delp1996FlexionExtension.activation(&Effort {
                group: Group::Forearm,
                agonist: true,
                direction,
                angle,
                range,
                shoulder_flexion: false,
            });
            assert!(
                a <= previous + 1e-15,
                "{direction:?} at {angle}°: {a} > {previous}"
            );
            assert!((0.4 * VOLUNTARY - 1e-15..=VOLUNTARY + 1e-15).contains(&a));
            previous = a;
        }
        assert!((previous - 0.4 * VOLUNTARY).abs() < 1e-12, "{previous}");
    }
    Ok(())
}

// Kenoma.Strength.fitted_factor_is_least_squares
#[test]
fn the_fitted_factor_makes_the_weighted_misfit_least() -> TestResult {
    let mut random = Lcg(17);
    for count in [1_usize, 2, 5, 20, 67] {
        for _ in 0..40 {
            let points: Vec<(f64, f64, f64)> = (0..count)
                .map(|_| {
                    let model = 50.0 * (1.2 + random.next());
                    let measured = model * (1.1 + 0.3 * random.next());
                    let weight = 1.0 / (5.0 + 20.0 * (1.0 + random.next())).powi(2);
                    (model, measured, weight)
                })
                .collect();
            let best = fitted_factor(&points).ok_or("no factor")?;
            let misfit =
                |c: f64| -> f64 { points.iter().map(|(m, y, w)| w * (c * m - y).powi(2)).sum() };
            let square: f64 = points.iter().map(|(m, _, w)| w * m * m).sum();
            for step in [1e-3, 1e-2, 0.1, 0.5] {
                for c in [best - step, best + step] {
                    let extra = misfit(c) - misfit(best);
                    assert!(extra >= 0.0, "{c} fits better than {best}");
                    let expected = (c - best).powi(2) * square;
                    assert!(
                        (extra - expected).abs() < 1e-9 * misfit(c).max(expected),
                        "{extra} against {expected}"
                    );
                }
            }
        }
    }
    assert_eq!(fitted_factor(&[(0.0, 3.0, 1.0)]), None);
    assert_eq!(fitted_factor(&[]), None);
    Ok(())
}

// ------------------------------------------------------- the forearm's rods

// Kenoma.Ligament.linear_stiffness_rod
#[test]
fn the_forearms_rods_pull_never_push_at_their_measured_stiffness() -> TestResult {
    // Built as `real_elbow` builds them: the membrane's two rods share the
    // band's stiffness, each restraint its own, and every rod a toe of
    // twice its toe strain (joint round J27: the band's was 1 mm).
    for l0 in [0.02, 0.035, 0.06] {
        let mut rods = vec![(MEMBRANE_STIFFNESS / 2.0, 2.0 * MEMBRANE_TOE_STRAIN * l0)];
        rods.extend(
            RESTRAINTS
                .iter()
                .map(|r| (r.stiffness, 2.0 * r.toe_strain * l0)),
        );
        for (stiffness, toe) in rods {
            let law = LigamentLaw::from_linear_stiffness(l0, stiffness, 0.5 * toe / l0);
            for length in grid(0.8 * l0, l0 + 6.0 * toe, 400) {
                let state = law.state(length);
                assert!(state.force >= 0.0, "pushes at {length}");
                if length <= l0 {
                    assert_eq!(state.force, 0.0, "pulls when slack at {length}");
                }
                if length > l0 + toe * (1.0 + 1e-9) {
                    let line = stiffness * (length - l0 - toe / 2.0);
                    assert!(
                        (state.force - line).abs() < 1e-9 * line.max(1.0),
                        "{} against {line}",
                        state.force
                    );
                    assert!((state.stiffness - stiffness).abs() < 1e-9 * stiffness);
                }
            }
            // Along a motion that stretches and slackens the rod, the energy
            // changes at the force times the rate of lengthening.
            let swing = 2.0 * toe;
            let length = |theta: f64| l0 + toe + swing * theta.sin();
            for theta in grid(-1.5, 1.5, 60) {
                let rate = central(|t| law.state(length(t)).energy, theta, 1e-6);
                let power = law.state(length(theta)).force * swing * theta.cos();
                assert!(
                    (rate - power).abs() < 1e-6 * power.abs().max(stiffness * toe * swing),
                    "at {theta}: {rate} against {power}"
                );
            }
        }
    }
    Ok(())
}

// ------------------------------------------------------------- attachment

/// A closed box `size` metres on a side, its lowest corner at the origin,
/// its faces wound outward.
fn box_mesh(size: f64) -> Result<TriangleMesh, Box<dyn Error>> {
    let v = |x: f64, y: f64, z: f64| Vector3::new(x * size, y * size, z * size);
    let vertices = vec![
        v(0.0, 0.0, 0.0),
        v(1.0, 0.0, 0.0),
        v(1.0, 1.0, 0.0),
        v(0.0, 1.0, 0.0),
        v(0.0, 0.0, 1.0),
        v(1.0, 0.0, 1.0),
        v(1.0, 1.0, 1.0),
        v(0.0, 1.0, 1.0),
    ];
    let triangles = vec![
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [1, 2, 6],
        [1, 6, 5],
        [2, 3, 7],
        [2, 7, 6],
        [3, 0, 4],
        [3, 4, 7],
    ];
    Ok(TriangleMesh::new(vertices, triangles)?)
}

// Kenoma.Attachment.bound_cubes_with_fallback
#[test]
fn binding_by_area_with_its_fallback_binds_at_most_one_cube_or_the_area_over_the_threshold(
) -> TestResult {
    // The bottom face of a box as the footprint, on lattices fine and
    // coarse, with thresholds from none to more than any cube holds (where
    // the fallback binds the one cube holding the most). Each cube has 8
    // corners, so the nodes bound are at most 8 per cube bound.
    for (size, spacing) in [(0.02, 0.008), (0.02, 0.004), (0.03, 0.011), (0.012, 0.005)] {
        let mesh = box_mesh(size)?;
        let lattice = Lattice::from_surface(&mesh, &LatticeSettings::with_spacing(spacing))?;
        let footprint = [0, 1, 2, 3];
        let areas = area_by_cube(&lattice, &mesh, &footprint);
        let total: f64 = areas.values().sum();
        for share in [0.0, 0.05, 0.25, 0.5, 1.0, 2.0, 50.0] {
            let least = share * spacing * spacing;
            let reaching = areas.values().filter(|&&a| a >= least).count();
            let cubes = if reaching == 0 { 1 } else { reaching };
            if least > 0.0 {
                assert!(
                    cubes as f64 <= 1.0_f64.max(total / least) * (1.0 + 1e-12),
                    "{size} m box, {spacing} m cubes, share {share}: {cubes} cubes"
                );
            }
            let nodes = nodes_by_area(&lattice, &mesh, &footprint, share);
            assert!(!nodes.is_empty(), "nothing bound at share {share}");
            assert!(
                nodes.len() <= 8 * cubes,
                "{} nodes from {cubes} cubes",
                nodes.len()
            );
        }
    }
    Ok(())
}
