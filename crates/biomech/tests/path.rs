//! Muscle path length and leverage checked against geometry and virtual work.

#![allow(clippy::indexing_slicing)] // see the crate root for the reason

use std::error::Error;

use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::path::{MusclePath, PathError, PathPoint};
use biomech::spatial::rotation_about;
use nalgebra::{DVector, Matrix3, Vector3};

type TestResult = Result<(), Box<dyn Error>>;

fn link(name: &str, parent: Option<usize>, axis: Vector3<f64>, origin: Vector3<f64>) -> LinkSpec {
    LinkSpec {
        name: name.into(),
        parent,
        joint: Joint::Revolute { axis },
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: origin,
        mass: 1.0,
        com: Vector3::new(0.0, -0.1, 0.0),
        inertia_about_com: Matrix3::identity() * 0.01,
    }
}

/// Upper arm hanging from a shoulder hinge with a forearm on an elbow hinge
/// whose axis is tilted, so the geometry is genuinely three-dimensional.
fn two_joint_arm() -> Result<Multibody, Box<dyn Error>> {
    let tilted = rotation_about(&Vector3::x(), 0.3) * Vector3::z();
    Ok(Multibody::new(
        &[
            link("upper", None, Vector3::z(), Vector3::zeros()),
            link("fore", Some(0), tilted, Vector3::new(0.0, -0.3, 0.0)),
        ],
        Vector3::new(0.0, -9.81, 0.0),
    )?)
}

fn q(values: &[f64]) -> DVector<f64> {
    DVector::from_column_slice(values)
}

#[test]
fn planar_flexor_matches_the_triangle_formula() -> TestResult {
    // Origin a = 0.25 m up the upper arm from the elbow, insertion b = 0.04 m
    // down the forearm, on a plain hinge. With the elbow flexed by θ the
    // straight-line length is √(a² + b² + 2ab cos θ) and its moment arm is
    // a b sin θ / length (law of cosines and its derivative).
    let skeleton = Multibody::new(
        &[
            LinkSpec {
                joint: Joint::Fixed,
                ..link("upper", None, Vector3::z(), Vector3::zeros())
            },
            link("fore", Some(0), Vector3::z(), Vector3::new(0.0, -0.3, 0.0)),
        ],
        Vector3::zeros(),
    )?;
    let (a, b) = (0.25, 0.04);
    let path = MusclePath::new(vec![
        PathPoint {
            link: 0,
            location: Vector3::new(0.0, -0.3 + a, 0.0),
        },
        PathPoint {
            link: 1,
            location: Vector3::new(0.0, -b, 0.0),
        },
    ])?;
    for degrees in [10.0_f64, 45.0, 90.0, 130.0] {
        let theta = degrees.to_radians();
        let state = path.state(&skeleton, &q(&[theta]))?;
        let length = (a * a + b * b + 2.0 * a * b * theta.cos()).sqrt();
        assert!((state.length - length).abs() < 1e-12);
        assert!((state.moment_arms[0] - a * b * theta.sin() / length).abs() < 1e-12);
    }
    Ok(())
}

#[test]
fn moment_arms_equal_minus_the_change_of_length_with_each_coordinate() -> TestResult {
    let skeleton = two_joint_arm()?;
    // A two-joint muscle with a via point, crossing both joints off-axis.
    let path = MusclePath::new(vec![
        PathPoint {
            link: 0,
            location: Vector3::new(0.03, 0.02, 0.01),
        },
        PathPoint {
            link: 0,
            location: Vector3::new(0.025, -0.22, -0.01),
        },
        PathPoint {
            link: 1,
            location: Vector3::new(0.015, -0.05, 0.012),
        },
        PathPoint {
            link: 1,
            location: Vector3::new(0.0, -0.2, 0.0),
        },
    ])?;
    let pose = q(&[0.7, 1.1]);
    let state = path.state(&skeleton, &pose)?;
    let step = 1e-6;
    for coordinate in 0..2 {
        let (mut plus, mut minus) = (pose.clone(), pose.clone());
        plus[coordinate] += step;
        minus[coordinate] -= step;
        let slope = (path.state(&skeleton, &plus)?.length - path.state(&skeleton, &minus)?.length)
            / (2.0 * step);
        assert!(
            (state.moment_arms[coordinate] + slope).abs() < 1e-9,
            "coordinate {coordinate}: moment arm {}, -dL/dq {}",
            state.moment_arms[coordinate],
            -slope
        );
    }
    // The first two points are on the same link, so that span never changes
    // length; only the span crossing the elbow gives the elbow its moment arm.
    assert!(state.moment_arms[1].abs() > 1e-3);
    Ok(())
}

#[test]
fn a_path_within_one_link_has_no_leverage() -> TestResult {
    let skeleton = two_joint_arm()?;
    let path = MusclePath::new(vec![
        PathPoint {
            link: 1,
            location: Vector3::new(0.01, -0.02, 0.0),
        },
        PathPoint {
            link: 1,
            location: Vector3::new(0.0, -0.2, 0.01),
        },
    ])?;
    let state = path.state(&skeleton, &q(&[0.4, 0.9]))?;
    assert!(state.moment_arms.norm() < 1e-14);
    Ok(())
}

#[test]
fn degenerate_paths_are_rejected() -> TestResult {
    let skeleton = two_joint_arm()?;
    assert_eq!(
        MusclePath::new(vec![PathPoint {
            link: 0,
            location: Vector3::zeros()
        }])
        .err(),
        Some(PathError::TooFewPoints)
    );
    let doubled = MusclePath::new(vec![
        PathPoint {
            link: 0,
            location: Vector3::new(0.0, -0.1, 0.0),
        },
        PathPoint {
            link: 0,
            location: Vector3::new(0.0, -0.1, 0.0),
        },
    ])?;
    assert_eq!(
        doubled.state(&skeleton, &q(&[0.0, 0.0])).err(),
        Some(PathError::CoincidentPoints)
    );
    Ok(())
}

#[test]
fn a_muscle_wrapped_round_a_cylinder_on_the_joint_axis_has_the_cylinder_radius_as_moment_arm(
) -> TestResult {
    use biomech::path::PathWrap;
    use biomech::wrap::{Obstacle, Sense};
    // A cord wrapped over a pulley centred on a hinge has a moment arm equal
    // to the pulley's radius at every angle. Here the "pulley" is a wrap
    // cylinder along the elbow axis, like the triceps tendon over the elbow.
    let skeleton = Multibody::new(
        &[
            LinkSpec {
                joint: Joint::Fixed,
                ..link("upper", None, Vector3::z(), Vector3::zeros())
            },
            link("fore", Some(0), Vector3::z(), Vector3::new(0.0, -0.3, 0.0)),
        ],
        Vector3::zeros(),
    )?;
    let radius = 0.022;
    let path = MusclePath::with_wraps(
        vec![
            PathPoint {
                link: 0,
                location: Vector3::new(-0.03, -0.1, 0.0),
            },
            PathPoint {
                link: 1,
                location: Vector3::new(-0.025, -0.06, 0.0),
            },
        ],
        vec![PathWrap {
            after_point: 0,
            link: 0,
            obstacle: Obstacle::Cylinder {
                point: Vector3::new(0.0, -0.3, 0.0),
                axis: Vector3::z(),
                radius,
                // From above the elbow, round the back, to the forearm: a
                // positive turn about +z.
                sense: Sense::Positive,
            },
        }],
    )?;
    for degrees in [20.0_f64, 60.0, 100.0, 130.0] {
        let pose = q(&[degrees.to_radians()]);
        let state = path.state(&skeleton, &pose)?;
        // The path passes behind the elbow, so tension extends it: the moment
        // arm about the flexion coordinate is minus the radius.
        assert!(
            (state.moment_arms[0] + radius).abs() < 1e-12,
            "at {degrees} degrees the moment arm is {}",
            state.moment_arms[0]
        );
        // Virtual work still holds with the wrap in place.
        let step = 1e-6;
        let plus = path
            .state(&skeleton, &q(&[degrees.to_radians() + step]))?
            .length;
        let minus = path
            .state(&skeleton, &q(&[degrees.to_radians() - step]))?
            .length;
        assert!((state.moment_arms[0] + (plus - minus) / (2.0 * step)).abs() < 1e-9);
        assert!(
            state.points.len() > 2,
            "the wrapped path should include surface points"
        );
    }
    Ok(())
}

#[test]
fn a_path_round_two_obstacles_in_one_span_obeys_virtual_work() -> TestResult {
    use biomech::path::PathWrap;
    use biomech::wrap::{Obstacle, Sense};
    // A cord from the upper arm to the forearm that passes in front of a
    // cylinder on the upper arm (the elbow) and then winds round a cylinder
    // along the forearm (a bone that turns), as the biceps tendon does. The
    // skeleton has a shoulder hinge, a tilted elbow hinge, and a forearm that
    // turns about its own length.
    let tilted = rotation_about(&Vector3::x(), 0.3) * Vector3::z();
    let skeleton = Multibody::new(
        &[
            link("upper", None, Vector3::z(), Vector3::zeros()),
            link("fore", Some(0), tilted, Vector3::new(0.0, -0.3, 0.0)),
            link("turning", Some(1), Vector3::y(), Vector3::zeros()),
        ],
        Vector3::new(0.0, -9.81, 0.0),
    )?;
    let path = MusclePath::with_wraps(
        vec![
            PathPoint {
                link: 0,
                location: Vector3::new(0.03, -0.05, 0.01),
            },
            PathPoint {
                link: 2,
                location: Vector3::new(-0.002, -0.05, -0.011),
            },
        ],
        vec![
            PathWrap {
                after_point: 0,
                link: 0,
                obstacle: Obstacle::Cylinder {
                    point: Vector3::new(0.0, -0.3, 0.0),
                    axis: tilted,
                    radius: 0.02,
                    sense: Sense::Negative,
                },
            },
            PathWrap {
                after_point: 0,
                link: 2,
                obstacle: Obstacle::Cylinder {
                    point: Vector3::zeros(),
                    axis: Vector3::y(),
                    radius: 0.009,
                    sense: Sense::Positive,
                },
            },
        ],
    )?;
    assert_eq!(path.wraps().len(), 2);
    let mut both_touched = false;
    for pose in [
        [0.2, 0.1, -0.9],
        [-0.3, 0.4, 0.3],
        [0.5, 1.2, 1.0],
        [0.0, 2.0, -0.4],
    ] {
        let at = q(&pose);
        let state = path.state(&skeleton, &at)?;
        // With both obstacles touched the drawn path has two arcs, each of
        // at least two points, between its two ends.
        both_touched |= state.points.len() >= 6;
        for coordinate in 0..3 {
            let step = 1e-6;
            let (mut plus, mut minus) = (at.clone(), at.clone());
            plus[coordinate] += step;
            minus[coordinate] -= step;
            let slope = (path.state(&skeleton, &plus)?.length
                - path.state(&skeleton, &minus)?.length)
                / (2.0 * step);
            assert!(
                (state.moment_arms[coordinate] + slope).abs() < 1e-8,
                "pose {pose:?}, coordinate {coordinate}: moment arm {} against slope {slope}",
                state.moment_arms[coordinate]
            );
        }
    }
    assert!(both_touched, "no pose wrapped both cylinders");
    Ok(())
}

/// Carpus round 7: a path whose last span is a ligament that goes slack
/// (`MusclePath::with_slack_end`). While the span is longer than its slack
/// length the path is the ordinary one; shorter, the length counts the slack
/// length and the moment arm is that of the path up to the last-but-one
/// point. Either way the moment arm is −∂L/∂q (central difference).
#[test]
fn a_slack_end_counts_its_length_and_pulls_only_when_taut() -> TestResult {
    let skeleton = two_joint_arm()?;
    let points = vec![
        PathPoint {
            link: 0,
            location: Vector3::new(0.02, -0.05, 0.01),
        },
        PathPoint {
            link: 1,
            location: Vector3::new(0.015, -0.02, 0.0),
        },
        PathPoint {
            link: 1,
            location: Vector3::new(0.01, -0.12, 0.005),
        },
    ];
    let whole = MusclePath::new(points.clone())?;
    let first = MusclePath::new(points[..2].to_vec())?;
    let pose = q(&[0.2, 0.7]);
    // The last span lies on one link, so its length (0.100 m) is fixed: a
    // slack length below it leaves it taut in every pose, one above it slack.
    for (slack, taut) in [(0.05, true), (0.2, false)] {
        let path = MusclePath::new(points.clone())?.with_slack_end(slack)?;
        let state = path.state(&skeleton, &pose)?;
        let reference = if taut { &whole } else { &first };
        let expected = reference.state(&skeleton, &pose)?;
        let extra = if taut { 0.0 } else { slack };
        assert!((state.length - expected.length - extra).abs() < 1e-12);
        for j in 0..2 {
            assert!((state.moment_arms[j] - expected.moment_arms[j]).abs() < 1e-12);
            let h = 1e-6;
            let mut up = pose.clone();
            let mut down = pose.clone();
            up[j] += h;
            down[j] -= h;
            let slope = (path.state(&skeleton, &up)?.length - path.state(&skeleton, &down)?.length)
                / (2.0 * h);
            assert!((state.moment_arms[j] + slope).abs() < 1e-7);
        }
    }
    // A length that is not positive is refused.
    assert_eq!(
        MusclePath::new(points)?.with_slack_end(0.0).err(),
        Some(PathError::SlackEnd { after_point: 1 })
    );
    Ok(())
}
