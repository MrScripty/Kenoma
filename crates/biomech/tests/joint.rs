//! Passive force elements: ligament bundles and cartilage contact, checked
//! against closed-form cases, against their own energy, and in motion.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;
use std::f64::consts::PI;
use std::sync::Arc;

use biomech::integrate::{dopri5, Tolerance};
use biomech::joint::contact::{
    sphere_cap_patch, ArticularSurface, ContactPair, Foundation, FoundationLaw, PatchPoint,
    Profile, Revolution,
};
use biomech::joint::ligament::LigamentBundle;
use biomech::joint::statics::{StaticProblem, StaticSettings, StaticsError};
use biomech::joint::{element_forces, six_coordinate_joint, ForceElement, SkeletonState};
use biomech::ligament::LigamentLaw;
use biomech::model::{Model, ModelError, Tendon};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::path::{MusclePath, PathPoint, PathWrap};
use biomech::wrap::Obstacle;
use nalgebra::{DVector, Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

/// Cartilage of the elbow models cited in `contact.rs`: E = 0.7 MPa, ν = 0.495.
fn foundation(thickness: f64) -> Foundation {
    Foundation {
        youngs_modulus: 0.7e6,
        poisson_ratio: 0.495,
        thickness,
        law: FoundationLaw::SmallStrain,
    }
}

fn link(name: &str, parent: Option<usize>, joint: Joint, mass: f64) -> LinkSpec {
    LinkSpec {
        name: name.into(),
        parent,
        joint,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::zeros(),
        mass,
        com: Vector3::zeros(),
        inertia_about_com: Matrix3::identity() * (mass * 1e-4),
    }
}

/// A fixed base and a body that slides along y.
fn slider(mass: f64, gravity: f64) -> Result<Multibody, Box<dyn Error>> {
    Ok(Multibody::new(
        &[
            link("base", None, Joint::Fixed, 0.0),
            link(
                "ball",
                Some(0),
                Joint::Prismatic { axis: Vector3::y() },
                mass,
            ),
        ],
        Vector3::new(0.0, -gravity, 0.0),
    )?)
}

fn at_rest<'a>(
    skeleton: &'a Multibody,
    q: &'a DVector<f64>,
    kinematics: &'a biomech::multibody::Kinematics,
) -> SkeletonState<'a> {
    SkeletonState {
        skeleton,
        q,
        kinematics,
        motion: None,
    }
}

#[test]
fn a_ball_pressed_onto_a_flat_layer_matches_the_closed_form() -> TestResult {
    // A ball of radius R pressed a depth δ into a flat layer of springs of
    // stiffness k = S/h per unit area. With a = √(2Rδ − δ²) the radius of
    // the circle of contact, two discretisations have closed forms.
    //
    // (1) The patch is on the ball and the flat is the analytic surface. A
    //     point of the ball at polar angle φ from the lowest point is
    //     d = δ − R(1 − cos φ) deep and stands for the area R² sin φ dφ dψ:
    //       F = k ∫ d dA = π k R δ²,   U = ½ k ∫ d² dA = π k R δ³ / 3,
    //       area in contact = 2 π R δ.
    // (2) The patch is on the flat and the ball is the analytic surface. A
    //     point at distance ρ from the ball's centre is d = R − ρ deep and
    //     is pushed along the line from the centre:
    //       F = k ∫ d (R − δ)/ρ dA = π k δ² (R − δ),
    //       U = ½ k ∫ d² dA = π k (R δ³/3 − δ⁴/4),   area = π a².
    //
    // Both tend to the bed-of-springs result π k R δ² for δ ≪ R, and in both
    // the force is the derivative of the energy with respect to δ. The peak
    // pressure is k δ.
    let (radius, depth, thickness) = (0.010, 2.0e-4, 1.87e-3);
    let foundation = foundation(thickness);
    let k = foundation.confined_modulus() / thickness;
    let skeleton = slider(1.0, 0.0)?;
    // The ball's centre is at height R − δ above the flat (y = 0).
    let q = DVector::from_element(1, radius - depth);
    let kinematics = skeleton.kinematics(&q)?;
    let state = at_rest(&skeleton, &q, &kinematics);

    let on_ball = ContactPair {
        name: "ball patch on flat".into(),
        surface_link: 0,
        surface: ArticularSurface::Plane {
            point: Vector3::zeros(),
            normal: Vector3::y(),
        },
        patch_link: 1,
        points: sphere_cap_patch(&Vector3::zeros(), radius, &-Vector3::y(), 0.25, (500, 48)),
        foundation,
        damping: 0.0,
        damping_depth: 0.0,
        layers: None,
    };
    let found = on_ball.state(&state)?;
    let force = PI * k * radius * depth * depth;
    // The flat is pushed down, the ball up.
    assert!((-found.force_on_surface.y - force).abs() < 2e-3 * force);
    assert!(found.force_on_surface.xz().norm() < 1e-9 * force);
    assert!((found.energy - PI * k * radius * depth.powi(3) / 3.0).abs() < 2e-3 * found.energy);
    assert!((found.area - 2.0 * PI * radius * depth).abs() < 5e-3 * found.area);
    assert!((found.peak_pressure - k * depth).abs() < 1e-3 * k * depth);
    assert!((found.peak_depth - depth).abs() < 1e-3 * depth);
    println!(
        "ball patch on flat: force {:.4} N (closed form {force:.4}), peak pressure {:.4} MPa \
         (closed form {:.4}), area {:.3} mm² (closed form {:.3})",
        -found.force_on_surface.y,
        found.peak_pressure / 1e6,
        k * depth / 1e6,
        found.area * 1e6,
        2.0 * PI * radius * depth * 1e6
    );

    // A square grid on the flat, 20 µm apart, covering the circle of contact.
    let (cell, half) = (2.0e-5_f64, 110_i32);
    let mut points = Vec::new();
    for i in -half..half {
        for j in -half..half {
            points.push(PatchPoint {
                position: Vector3::new(
                    (f64::from(i) + 0.5) * cell,
                    0.0,
                    (f64::from(j) + 0.5) * cell,
                ),
                area: cell * cell,
            });
        }
    }
    let on_flat = ContactPair {
        name: "flat patch under ball".into(),
        surface_link: 1,
        surface: ArticularSurface::Sphere {
            centre: Vector3::zeros(),
            radius,
        },
        patch_link: 0,
        points,
        foundation,
        damping: 0.0,
        damping_depth: 0.0,
        layers: None,
    };
    let found = on_flat.state(&state)?;
    let force = PI * k * depth * depth * (radius - depth);
    let energy = PI * k * (radius * depth.powi(3) / 3.0 - depth.powi(4) / 4.0);
    let area = PI * (2.0 * radius * depth - depth * depth);
    assert!((found.force_on_surface.y - force).abs() < 2e-3 * force);
    assert!((found.energy - energy).abs() < 2e-3 * energy);
    assert!((found.area - area).abs() < 1e-2 * area);
    assert!((found.peak_pressure - k * depth).abs() < 1e-3 * k * depth);
    println!(
        "flat patch under ball: force {:.4} N (closed form {force:.4}), area {:.3} mm² (closed \
         form {:.3})",
        found.force_on_surface.y,
        found.area * 1e6,
        area * 1e6
    );
    Ok(())
}

/// A pulley-shaped joint surface fixed to the base and a body, free in all
/// six directions, that carries a conforming saddle over it, a socket over a
/// ball beside it, and three ligaments (one wrapped round the ball).
struct Rig {
    skeleton: Multibody,
    elements: Vec<Arc<dyn ForceElement>>,
    contact: Arc<ContactPair>,
    ligaments: Vec<Arc<LigamentBundle>>,
}

fn rig(damped: bool, gravity: f64) -> Result<Rig, Box<dyn Error>> {
    let body = LinkSpec {
        name: "body".into(),
        parent: Some(0),
        joint: Joint::Fixed,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::zeros(),
        mass: 1.2,
        com: Vector3::new(0.01, -0.12, 0.004),
        inertia_about_com: Matrix3::from_diagonal(&Vector3::new(6e-3, 4e-4, 6e-3)),
    };
    let axes = [Vector3::x(), Vector3::y(), Vector3::z()];
    let mut links = vec![link("base", None, Joint::Fixed, 0.0)];
    links.extend(six_coordinate_joint(
        1,
        &body,
        &axes,
        &[Vector3::z(), Vector3::x(), Vector3::y()],
    ));
    let skeleton = Multibody::new(&links, Vector3::new(0.0, -gravity, 0.0))?;
    let moving = links.len() - 1;

    let pulley = Revolution {
        point: Vector3::zeros(),
        axis: Vector3::z(),
        profile: Profile {
            centre: -0.006,
            half_width: 0.012,
            coefficients: vec![0.0085, -0.001, 0.0045, 0.0005, -0.0012],
            ramp: 0.0,
        },
        flank: None,
    };
    let (damping, damping_depth) = if damped { (5.0e8, 1e-4) } else { (0.0, 0.0) };
    // The saddle wraps the lower half of the pulley and fits it exactly.
    let saddle = Arc::new(ContactPair {
        name: "pulley".into(),
        surface_link: 0,
        points: pulley.patch((-0.016, 0.004), (-PI, 0.0), &Vector3::x(), (14, 24), 0.0),
        surface: ArticularSurface::Revolution(pulley),
        patch_link: moving,
        foundation: foundation(1.87e-3),
        damping,
        damping_depth,
        layers: None,
    });
    let ball = Vector3::new(0.0, 0.0, 0.016);
    let socket = Arc::new(ContactPair {
        name: "ball".into(),
        surface_link: 0,
        surface: ArticularSurface::Sphere {
            centre: ball,
            radius: 0.011,
        },
        patch_link: moving,
        points: sphere_cap_patch(&ball, 0.011, &-Vector3::y(), 1.0, (6, 16)),
        foundation: foundation(1.85e-3),
        damping,
        damping_depth,
        layers: None,
    });
    let bundle = |name: &str,
                  origin: Vector3<f64>,
                  insertion: Vector3<f64>,
                  wraps: Vec<PathWrap>|
     -> Result<Arc<LigamentBundle>, Box<dyn Error>> {
        let path = MusclePath::with_wraps(
            vec![
                PathPoint {
                    link: 0,
                    location: origin,
                },
                PathPoint {
                    link: moving,
                    location: insertion,
                },
            ],
            wraps,
        )?;
        let length = path.state(&skeleton, &DVector::zeros(6))?.length;
        Ok(Arc::new(LigamentBundle {
            name: name.into(),
            path,
            // Stretched by two per cent in the starting pose.
            law: LigamentLaw::from_linear_stiffness(length / 1.02, 60_000.0, 0.03),
            damping: if damped { 500.0 } else { 0.0 },
        }))
    };
    let ligaments = vec![
        bundle(
            "medial",
            Vector3::new(-0.003, 0.003, -0.030),
            Vector3::new(0.0, -0.017, -0.023),
            Vec::new(),
        )?,
        bundle(
            "lateral",
            Vector3::new(0.0, 0.001, 0.029),
            Vector3::new(0.003, -0.018, 0.027),
            Vec::new(),
        )?,
        bundle(
            "wrapped",
            Vector3::new(-0.004, 0.012, 0.024),
            Vector3::new(-0.006, -0.030, 0.012),
            vec![PathWrap {
                after_point: 0,
                link: 0,
                obstacle: Obstacle::Sphere {
                    center: ball,
                    radius: 0.0115,
                },
            }],
        )?,
    ];
    let mut elements: Vec<Arc<dyn ForceElement>> = vec![saddle.clone(), socket];
    for ligament in &ligaments {
        elements.push(ligament.clone());
    }
    Ok(Rig {
        skeleton,
        elements,
        contact: saddle,
        ligaments,
    })
}

/// A pose with the body pushed into the pulley and tilted, so that contact
/// and all three ligaments are loaded.
fn loaded_pose() -> DVector<f64> {
    DVector::from_vec(vec![1.5e-4, 2.4e-4, -1.0e-4, 0.35, 0.03, -0.02])
}

#[test]
fn element_forces_are_minus_the_gradient_of_their_energy() -> TestResult {
    let rig = rig(false, 0.0)?;
    let energy_and_force = |q: &DVector<f64>| -> Result<(f64, DVector<f64>), Box<dyn Error>> {
        let kinematics = rig.skeleton.kinematics(q)?;
        let state = at_rest(&rig.skeleton, q, &kinematics);
        let (forces, loads) = element_forces(&rig.elements, &state)?;
        Ok((
            loads.iter().map(|load| load.energy).sum(),
            rig.skeleton.generalized_force(q, &forces)?,
        ))
    };
    let q = loaded_pose();
    let (energy, force) = energy_and_force(&q)?;
    assert!(energy > 1e-4, "the pose loads the elements: {energy} J");
    {
        let kinematics = rig.skeleton.kinematics(&q)?;
        let state = at_rest(&rig.skeleton, &q, &kinematics);
        assert!(rig.contact.state(&state)?.area > 1e-5);
        // All three ligaments pull, one in its toe, one past it, and the
        // wrapped one hardest.
        for (ligament, least) in rig.ligaments.iter().zip([0.1, 5.0, 50.0]) {
            let found = ligament.state(&state)?;
            assert!(
                found.tension > least,
                "{}: {} N",
                ligament.name,
                found.tension
            );
        }
    }
    for coordinate in 0..6 {
        let h = if coordinate < 3 { 1e-8 } else { 1e-7 };
        let mut step = DVector::zeros(6);
        step[coordinate] = h;
        let numeric =
            -(energy_and_force(&(&q + &step))?.0 - energy_and_force(&(&q - &step))?.0) / (2.0 * h);
        let scale = force[coordinate].abs().max(1e-3);
        assert!(
            (numeric - force[coordinate]).abs() < 2e-5 * scale,
            "coordinate {coordinate}: −dU/dq = {numeric}, force {}",
            force[coordinate]
        );
    }
    Ok(())
}

/// The model of a rig with its first and last state.
type Run = (Model, DVector<f64>, DVector<f64>);

/// Integrates the rig from `start` for `duration` seconds; the state carries
/// the heat produced by the elements as one extra value.
fn run(rig: &Rig, start: &DVector<f64>, duration: f64) -> Result<Run, Box<dyn Error>> {
    let model = Model::new(rig.skeleton.clone(), Vec::new(), Tendon::Rigid)
        .with_elements(rig.elements.clone());
    let n = model.state_len();
    let mut state = DVector::zeros(n + 1);
    state.rows_mut(0, 6).copy_from(start);
    let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
        let evaluation = model.evaluate(&y.rows(0, n).into_owned(), &[])?;
        let mut dy = DVector::zeros(n + 1);
        dy.rows_mut(0, n).copy_from(&evaluation.derivative);
        dy[n] = evaluation.element_dissipation;
        Ok(dy)
    };
    let end = dopri5(
        &mut derivative,
        0.0,
        duration,
        &state,
        Tolerance {
            absolute: 1e-11,
            relative: 1e-10,
        },
        &mut |_, _| {},
    )?;
    Ok((model, state, end))
}

#[test]
fn energy_is_conserved_with_ligaments_and_contact_and_no_damping() -> TestResult {
    let rig = rig(false, 9.80665)?;
    let (model, start, end) = run(&rig, &loaded_pose(), 0.15)?;
    let n = model.state_len();
    let before = model.energy(&start.rows(0, n).into_owned())?;
    let after = model.energy(&end.rows(0, n).into_owned())?;
    // The body is thrown about by the loaded elements: energy moves between
    // all the stores, and the total stays put.
    assert!(before.contact > 1e-4 && before.ligament > 1e-5);
    assert!(after.kinetic > 1e-4, "kinetic energy {} J", after.kinetic);
    let exchanged = (after.contact - before.contact).abs()
        + (after.ligament - before.ligament).abs()
        + (after.gravitational - before.gravitational).abs()
        + after.kinetic;
    assert!(
        (after.total() - before.total()).abs() < 1e-6 * exchanged,
        "total changed by {} J while {exchanged} J moved between stores",
        after.total() - before.total()
    );
    assert_eq!(end[n], 0.0, "nothing dissipates without damping");
    Ok(())
}

#[test]
fn damped_elements_turn_exactly_the_missing_energy_into_heat() -> TestResult {
    let rig = rig(true, 9.80665)?;
    let (model, start, end) = run(&rig, &loaded_pose(), 0.15)?;
    let n = model.state_len();
    let before = model.energy(&start.rows(0, n).into_owned())?;
    let after = model.energy(&end.rows(0, n).into_owned())?;
    let (lost, heat) = (before.total() - after.total(), end[n]);
    assert!(heat > 1e-5, "heat {heat} J");
    assert!(
        (lost - heat).abs() < 1e-5 * heat,
        "energy lost {lost} J, heat produced {heat} J"
    );
    Ok(())
}

#[test]
fn a_weight_hung_on_a_ligament_settles_where_its_tension_equals_the_weight() -> TestResult {
    let (mass, gravity) = (0.4, 9.80665);
    let skeleton = slider(mass, gravity)?;
    let law = LigamentLaw::from_linear_stiffness(0.02, 36_150.0, 0.03);
    let ligament = Arc::new(LigamentBundle {
        name: "hanger".into(),
        path: MusclePath::new(vec![
            PathPoint {
                link: 0,
                location: Vector3::new(0.0, 0.05, 0.0),
            },
            PathPoint {
                link: 1,
                location: Vector3::zeros(),
            },
        ])?,
        law,
        damping: 0.0,
    });
    let elements: Vec<Arc<dyn ForceElement>> = vec![ligament.clone()];
    let none = |_: &DVector<f64>| -> Result<DVector<f64>, StaticsError> { Ok(DVector::zeros(1)) };
    let problem = StaticProblem {
        skeleton: &skeleton,
        elements: &elements,
        free: &[0],
        step: &[1e-3],
        applied: &none,
    };
    // Start slack by 2 mm.
    let found = problem.solve(&DVector::from_element(1, 0.032), StaticSettings::default())?;
    // In the toe region f = k ε² / (4 ε_l), so ε = √(4 ε_l m g / k).
    let strain = (4.0 * 0.03 * mass * gravity / law.stiffness).sqrt();
    assert!(strain < 0.06, "the weight keeps the ligament in its toe");
    let length = 0.05 - found.q[0];
    assert!(
        (length - 0.02 * (1.0 + strain)).abs() < 1e-9,
        "length {length}"
    );
    let kinematics = skeleton.kinematics(&found.q)?;
    let state = ligament.state(&at_rest(&skeleton, &found.q, &kinematics))?;
    assert!((state.tension - mass * gravity).abs() < 1e-6);
    Ok(())
}

#[test]
fn a_ball_resting_on_cartilage_sinks_until_the_layer_carries_its_weight() -> TestResult {
    let (mass, gravity, radius, thickness) = (5.0, 9.80665, 0.010, 1.87e-3);
    let skeleton = slider(mass, gravity)?;
    let foundation = foundation(thickness);
    let pair: Arc<dyn ForceElement> = Arc::new(ContactPair {
        name: "ball on layer".into(),
        surface_link: 0,
        surface: ArticularSurface::Plane {
            point: Vector3::zeros(),
            normal: Vector3::y(),
        },
        patch_link: 1,
        points: sphere_cap_patch(&Vector3::zeros(), radius, &-Vector3::y(), 0.3, (300, 32)),
        foundation,
        damping: 0.0,
        damping_depth: 0.0,
        layers: None,
    });
    let elements = vec![pair];
    let none = |_: &DVector<f64>| -> Result<DVector<f64>, StaticsError> { Ok(DVector::zeros(1)) };
    let problem = StaticProblem {
        skeleton: &skeleton,
        elements: &elements,
        free: &[0],
        step: &[1e-3],
        applied: &none,
    };
    let found = problem.solve(
        &DVector::from_element(1, radius - 1e-5),
        StaticSettings::default(),
    )?;
    // π k R δ² = m g (see the closed form above).
    let k = foundation.confined_modulus() / thickness;
    let depth = (mass * gravity / (PI * k * radius)).sqrt();
    assert!(
        (radius - found.q[0] - depth).abs() < 2e-3 * depth,
        "sank {} m, closed form {depth} m",
        radius - found.q[0]
    );
    assert!(found.net_force[0].abs() < 1e-5);
    Ok(())
}

#[test]
fn a_given_coordinate_reports_the_force_needed_to_hold_it() -> TestResult {
    // The six-coordinate body with its turn about the pulley's axis given:
    // the other five settle, and the net force along the given coordinate is
    // what the elements and gravity exert there.
    let rig = rig(false, 9.80665)?;
    let none = |_: &DVector<f64>| -> Result<DVector<f64>, StaticsError> { Ok(DVector::zeros(6)) };
    let problem = StaticProblem {
        skeleton: &rig.skeleton,
        elements: &rig.elements,
        free: &[0, 1, 2, 4, 5],
        step: &[1e-3, 1e-3, 1e-3, 0.05, 0.05],
        applied: &none,
    };
    let mut start = DVector::zeros(6);
    start[3] = 0.6;
    let found = problem.solve(&start, StaticSettings::default())?;
    assert_eq!(found.q[3], 0.6);
    for coordinate in [0, 1, 2, 4, 5] {
        let step = if coordinate < 3 { 1e-3 } else { 0.05 };
        assert!((found.net_force[coordinate] * step).abs() <= 1e-9);
    }
    // Gravity tries to swing the body back down: the centre of mass hangs
    // 0.12 m below the axis, turned 0.6 rad forward.
    assert!(
        found.net_force[3] < -0.3,
        "moment about the axis {} N·m",
        found.net_force[3]
    );
    // Ligaments and weight together leave the body within a millimetre of
    // where the saddle fits the pulley.
    assert!(found.q[1].abs() < 1e-3, "moved {} m", found.q[1]);
    Ok(())
}

#[test]
fn cartilage_of_varying_thickness_pushes_along_minus_the_gradient_of_its_energy() -> TestResult {
    // A ball patch pressed into a flat whose layer thickens along x (joint
    // round 8, `layers`): the force on the ball must be minus the
    // derivative of the stored energy as the ball moves, sideways included.
    use biomech::joint::layers::{LayerField, Layers};
    let (radius, depth) = (0.010, 3.0e-4);
    let skeleton = slider(1.0, 0.0)?;
    let q = DVector::from_element(1, radius - depth);
    let kinematics = skeleton.kinematics(&q)?;
    let state = at_rest(&skeleton, &q, &kinematics);
    let field = LayerField {
        point: Vector3::zeros(),
        axis: Vector3::x(),
        zero_direction: Vector3::y(),
        along: vec![-0.006, 0.004],
        angles: vec![0.0],
        values: vec![0.9e-3, 1.6e-3],
    };
    let points = sphere_cap_patch(&Vector3::zeros(), radius, &-Vector3::y(), 0.3, (60, 24));
    let pair = |shift: Vector3<f64>| ContactPair {
        name: "ball on a layer thickening along x".into(),
        surface_link: 0,
        surface: ArticularSurface::Plane {
            point: Vector3::zeros(),
            normal: Vector3::y(),
        },
        patch_link: 1,
        points: points
            .iter()
            .map(|p| PatchPoint {
                position: p.position + shift,
                area: p.area,
            })
            .collect(),
        foundation: Foundation {
            youngs_modulus: 6.0e6,
            poisson_ratio: 0.4,
            thickness: 1.0e-3,
            law: FoundationLaw::LargeStrain,
        },
        damping: 0.0,
        damping_depth: 0.0,
        layers: Some(Layers {
            patch: points.iter().map(|_| 0.3e-3).collect(),
            surface: field.clone(),
        }),
    };
    let found = pair(Vector3::zeros()).state(&state)?;
    let h = 1e-7;
    for axis in [0, 1] {
        let mut step = Vector3::zeros();
        step[axis] = h;
        let numeric =
            (pair(step).state(&state)?.energy - pair(-step).state(&state)?.energy) / (2.0 * h);
        // The patch feels minus the force on the surface.
        let on_patch = -found.force_on_surface[axis];
        assert!(
            (on_patch + numeric).abs() < 2e-3 * found.force_on_surface.norm(),
            "axis {axis}: force {on_patch} against -dU/dx {}",
            -numeric
        );
    }
    // The sideways push is real.
    assert!(found.force_on_surface.x.abs() > 1e-3 * found.force_on_surface.norm());
    Ok(())
}
