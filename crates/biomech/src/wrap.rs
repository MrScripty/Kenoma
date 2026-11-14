//! The shortest path between two points that passes around an obstacle.
//!
//! A muscle cannot cut through bone. Where the straight line between two path
//! points would, the path instead leaves the first point along a tangent to
//! the obstacle, follows the obstacle's surface along a geodesic (a great
//! circle on a sphere, a helix on a cylinder) and leaves along a second
//! tangent. This is the taut-string path used for muscle wrapping (Garner &
//! Pandy 2000, *Comput. Methods Biomech. Biomed. Engin.* 3:1–30).

use std::f64::consts::{PI, TAU};

use nalgebra::Vector3;

/// Which way round a cylinder the path travels from its first point to its
/// second, as a rotation about the cylinder's axis by the right-hand rule.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sense {
    Positive,
    Negative,
    /// Whichever way is shorter; the path is straight when it clears the cylinder.
    Shortest,
}

/// An obstacle for a muscle path, in the coordinates of the points given to [`wrap`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Obstacle {
    Sphere {
        center: Vector3<f64>,
        radius: f64,
    },
    /// An unbounded circular cylinder through `point` along the unit vector `axis`.
    Cylinder {
        point: Vector3<f64>,
        axis: Vector3<f64>,
        radius: f64,
        sense: Sense,
    },
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum WrapError {
    #[error("a path point lies inside the wrapping obstacle")]
    PointInside,
}

/// The part of a path that lies on an obstacle.
#[derive(Clone, Debug, PartialEq)]
pub struct Wrapped {
    /// Where the path meets the surface, coming from the first point.
    pub first: Vector3<f64>,
    /// Where the path leaves the surface towards the second point.
    pub second: Vector3<f64>,
    /// Length of the path on the surface, in metres.
    pub arc_length: f64,
    /// Points along the surface path from `first` to `second`, for drawing.
    pub arc: Vec<Vector3<f64>>,
}

/// Wrapping around a circle of radius `r` centred on the origin of a plane.
/// `p` is at distance `dp` on the +x axis; `s` is at polar angle `phi_s` and
/// distance `ds`. Returns the direction of travel (+1 counter-clockwise), the
/// polar angle of the first tangent point and the arc angle, or `None` when
/// the path does not touch the circle.
fn around_circle(dp: f64, ds: f64, phi_s: f64, r: f64, sense: Sense) -> Option<(f64, f64, f64)> {
    let (alpha_p, alpha_s) = ((r / dp).acos(), (r / ds).acos());
    let counter = phi_s.rem_euclid(TAU);
    let direction = match sense {
        Sense::Positive => 1.0,
        Sense::Negative => -1.0,
        Sense::Shortest => {
            if counter <= PI {
                1.0
            } else {
                -1.0
            }
        }
    };
    let travel = if direction > 0.0 {
        counter
    } else {
        (TAU - counter).rem_euclid(TAU)
    };
    let arc = travel - alpha_p - alpha_s;
    (arc > 0.0).then_some((direction, direction * alpha_p, arc))
}

fn samples(arc: f64) -> usize {
    ((arc / 0.15).ceil() as usize).max(1)
}

/// The path from `p` to `s` around `obstacle`: `None` when the straight line
/// is clear, otherwise the two tangent points and the surface path between them.
pub fn wrap(
    p: &Vector3<f64>,
    s: &Vector3<f64>,
    obstacle: &Obstacle,
) -> Result<Option<Wrapped>, WrapError> {
    match *obstacle {
        Obstacle::Sphere { center, radius } => {
            let (a, b) = (p - center, s - center);
            let (dp, ds) = (a.norm(), b.norm());
            if dp <= radius || ds <= radius {
                return Err(WrapError::PointInside);
            }
            let e1 = a / dp;
            let across = b - e1 * b.dot(&e1);
            if across.norm() <= 1e-12 * ds {
                // Collinear with the centre. On the same side the line is
                // clear; on opposite sides every great circle is equally
                // short, so pick one deterministically.
                if b.dot(&e1) > 0.0 {
                    return Ok(None);
                }
            }
            let e2 = if across.norm() > 1e-12 * ds {
                across.normalize()
            } else {
                let helper = if e1.x.abs() < 0.9 {
                    Vector3::x()
                } else {
                    Vector3::y()
                };
                e1.cross(&helper).normalize()
            };
            let phi_s = b.dot(&e2).atan2(b.dot(&e1));
            let Some((_, first_angle, arc)) = around_circle(dp, ds, phi_s, radius, Sense::Positive)
            else {
                return Ok(None);
            };
            let at = |angle: f64| center + (e1 * angle.cos() + e2 * angle.sin()) * radius;
            let count = samples(arc);
            Ok(Some(Wrapped {
                first: at(first_angle),
                second: at(first_angle + arc),
                arc_length: radius * arc,
                arc: (0..=count)
                    .map(|i| at(first_angle + arc * i as f64 / count as f64))
                    .collect(),
            }))
        }
        Obstacle::Cylinder {
            point,
            axis,
            radius,
            sense,
        } => {
            let (a, b) = (p - point, s - point);
            let (zp, zs) = (a.dot(&axis), b.dot(&axis));
            let (a_flat, b_flat) = (a - axis * zp, b - axis * zs);
            let (dp, ds) = (a_flat.norm(), b_flat.norm());
            if dp <= radius || ds <= radius {
                return Err(WrapError::PointInside);
            }
            // (e1, e2, axis) is right-handed, so counter-clockwise in the
            // (e1, e2) plane is a positive rotation about the axis.
            let e1 = a_flat / dp;
            let e2 = axis.cross(&e1);
            let phi_s = b_flat.dot(&e2).atan2(b_flat.dot(&e1));
            let Some((direction, first_angle, arc)) = around_circle(dp, ds, phi_s, radius, sense)
            else {
                return Ok(None);
            };
            // Unrolled, the whole path is a straight line, so height changes
            // in proportion to distance travelled around the axis.
            let (lead_in, on_surface) = ((dp * dp - radius * radius).sqrt(), radius * arc);
            let flat_length = lead_in + on_surface + (ds * ds - radius * radius).sqrt();
            let slope = (zs - zp) / flat_length;
            let at = |fraction: f64| {
                let angle = first_angle + direction * arc * fraction;
                point
                    + (e1 * angle.cos() + e2 * angle.sin()) * radius
                    + axis * (zp + slope * (lead_in + on_surface * fraction))
            };
            let count = samples(arc);
            Ok(Some(Wrapped {
                first: at(0.0),
                second: at(1.0),
                arc_length: on_surface * (1.0 + slope * slope).sqrt(),
                arc: (0..=count).map(|i| at(i as f64 / count as f64)).collect(),
            }))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn total(p: &Vector3<f64>, s: &Vector3<f64>, obstacle: &Obstacle) -> f64 {
        match wrap(p, s, obstacle) {
            Ok(Some(w)) => (p - w.first).norm() + w.arc_length + (w.second - s).norm(),
            Ok(None) => (p - s).norm(),
            Err(error) => panic!("{error}"),
        }
    }

    #[test]
    fn sphere_path_matches_the_tangent_and_arc_formula() {
        // Two points at distance d from the centre, separated by angle φ:
        // length = 2√(d² − r²) + r(φ − 2 acos(r/d)).
        let (r, d) = (0.03, 0.08);
        let phi: f64 = 2.4;
        let obstacle = Obstacle::Sphere {
            center: Vector3::new(0.1, -0.2, 0.05),
            radius: r,
        };
        let p = Vector3::new(0.1 + d, -0.2, 0.05);
        let s = Vector3::new(0.1 + d * phi.cos(), -0.2, 0.05 + d * phi.sin());
        let expected = 2.0 * (d * d - r * r).sqrt() + r * (phi - 2.0 * (r / d).acos());
        assert!((total(&p, &s, &obstacle) - expected).abs() < 1e-14);
        let wrapped = match wrap(&p, &s, &obstacle) {
            Ok(Some(w)) => w,
            other => panic!("expected a wrap, got {other:?}"),
        };
        // Tangency: the lead-in segment is perpendicular to the radius.
        let centre = Vector3::new(0.1, -0.2, 0.05);
        assert!((wrapped.first - p).dot(&(wrapped.first - centre)).abs() < 1e-14);
        assert!(((wrapped.first - centre).norm() - r).abs() < 1e-14);
    }

    #[test]
    fn a_clear_line_is_left_straight_and_length_is_continuous_at_first_touch() {
        let obstacle = Obstacle::Sphere {
            center: Vector3::zeros(),
            radius: 0.02,
        };
        let p = Vector3::new(-0.1, 0.0, 0.0);
        // A line passing 3 cm from the centre clears the 2 cm sphere.
        assert_eq!(wrap(&p, &Vector3::new(0.1, 0.06, 0.0), &obstacle), Ok(None));
        // Moving the second point so the line just starts to touch changes the
        // length smoothly: compare just-clear and just-touching.
        let touch = 0.1 * (2.0 * (0.02_f64 / 0.1).asin()).tan();
        let clear = total(&p, &Vector3::new(0.1, 2.0 * touch + 1e-7, 0.0), &obstacle);
        let grazing = total(&p, &Vector3::new(0.1, 2.0 * touch - 1e-7, 0.0), &obstacle);
        assert!((clear - grazing).abs() < 1e-6);
    }

    #[test]
    fn cylinder_path_unrolls_to_a_straight_line() {
        // Around the z axis: flat length L = 2√(d² − r²) + r(φ − 2 acos(r/d)),
        // with a height difference h the helical path has length √(L² + h²).
        let (r, d, h) = (0.02, 0.07, 0.05);
        // 2.8 rad apart: more than twice acos(r/d) = 2.56 rad, so the straight line hits the cylinder.
        let phi: f64 = 2.8;
        let obstacle = Obstacle::Cylinder {
            point: Vector3::zeros(),
            axis: Vector3::z(),
            radius: r,
            sense: Sense::Shortest,
        };
        let p = Vector3::new(d, 0.0, 0.0);
        let s = Vector3::new(d * phi.cos(), d * phi.sin(), h);
        let flat = 2.0 * (d * d - r * r).sqrt() + r * (phi - 2.0 * (r / d).acos());
        assert!((total(&p, &s, &obstacle) - flat.hypot(h)).abs() < 1e-14);
    }

    #[test]
    fn a_fixed_sense_goes_the_long_way_when_asked() {
        let (r, d) = (0.02, 0.07);
        // 2.8 rad apart: more than twice acos(r/d) = 2.56 rad, so the straight line hits the cylinder.
        let phi: f64 = 2.8;
        let make = |sense| Obstacle::Cylinder {
            point: Vector3::zeros(),
            axis: Vector3::z(),
            radius: r,
            sense,
        };
        let p = Vector3::new(d, 0.0, 0.0);
        let s = Vector3::new(d * phi.cos(), d * phi.sin(), 0.0);
        let tangents = 2.0 * (d * d - r * r).sqrt() - 2.0 * r * (r / d).acos();
        assert!((total(&p, &s, &make(Sense::Positive)) - (tangents + r * phi)).abs() < 1e-14);
        assert!(
            (total(&p, &s, &make(Sense::Negative)) - (tangents + r * (TAU - phi))).abs() < 1e-14
        );
    }

    #[test]
    fn a_point_inside_the_obstacle_is_an_error() {
        let obstacle = Obstacle::Sphere {
            center: Vector3::zeros(),
            radius: 0.05,
        };
        let inside = wrap(
            &Vector3::new(0.01, 0.0, 0.0),
            &Vector3::new(0.2, 0.0, 0.0),
            &obstacle,
        );
        assert_eq!(inside, Err(WrapError::PointInside));
    }
}
