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

mod head_neck;
mod rims;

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
    /// A circular cylinder through `point` along the unit vector `axis` that
    /// a cord winds onto and off as the bodies turn, like a tendon on the
    /// shaft of a bone.
    ///
    /// With a fixed sense, the turn about the axis from the first point to
    /// the second is taken between `least_turn` and a full turn more
    /// (radians). Zero gives the [`Obstacle::Cylinder`]'s rule, a turn of
    /// nought to a full turn. A negative value lets the second point fall
    /// that far behind the first, where the cord has unwound and the path is
    /// straight; a positive value lets the cord wind that much more than a
    /// full turn.
    ///
    /// With `ends` the cylinder has a finite length: it reaches from the
    /// first to the second of those heights along the axis, measured from
    /// `point`. The path winds round it while it meets and leaves the
    /// surface between the ends. A path that would touch the surface beyond
    /// an end, or that has an end point inside the cylinder's continuation
    /// beyond an end, is left straight, unless `rims` is set: then it
    /// passes over the rim of that end, the shortest path round the solid
    /// between the ends, whose length changes continuously as the bodies
    /// move (own-mesh stage 6; left straight, the length jumps where the
    /// contact crosses an end). `rims` is not used with `held`.
    ///
    /// With `held` (and a fixed sense) the cord is held on the surface on
    /// both sides, as a retinaculum holds a tendon against the bones of the
    /// wrist: where a free cord would lift off and run straight across the
    /// concave side of a bending joint (bowstring), the held cord keeps its
    /// distance from the axis, so that its moment arm about the axis stays
    /// the radius. The length then falls by the radius times the turn, as
    /// for a cord on a pulley; the surface part has a negative length, the
    /// turn by which the two tangent points have passed each other, and the
    /// cord leaves the surface towards the second point along a tangent.
    Spool {
        point: Vector3<f64>,
        axis: Vector3<f64>,
        radius: f64,
        sense: Sense,
        least_turn: f64,
        ends: Option<(f64, f64)>,
        held: bool,
        rims: bool,
    },
    /// An unbounded elliptic cylinder through `point` along the unit vector
    /// `axis`. Its cross-section is the ellipse with semi-axis `radii.0`
    /// along the unit vector `major` (perpendicular to `axis`) and `radii.1`
    /// along `axis × major`. Like a circular cylinder its surface unrolls
    /// flat, so the path on it is a straight line when unrolled; in the
    /// cross-section it is the two tangents and the arc of the ellipse
    /// between them, taken the shorter way round. Shoulder round 3: the
    /// section of the rib cage's gliding surface that serratus anterior
    /// passes over.
    EllipticCylinder {
        point: Vector3<f64>,
        axis: Vector3<f64>,
        major: Vector3<f64>,
        radii: (f64, f64),
    },
    /// The head of a long bone joined to its neck (shoulder round 6): the
    /// sphere of radius `radius` about `center`, and beyond the circle
    /// where it meets it, the cylinder of radius `neck_radius` (at most
    /// `radius`) on the unit vector `axis` through the centre, `axis`
    /// pointing from the head to the neck. The two meet in a concave crease
    /// at the height `√(radius² − neck_radius²)` along the axis, as the
    /// humerus's neck narrows below its head. The path passes over the
    /// head, round the neck, or over both with a straight piece between
    /// them, whichever is shortest without entering either.
    HeadAndNeck {
        center: Vector3<f64>,
        axis: Vector3<f64>,
        radius: f64,
        neck_radius: f64,
    },
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum WrapError {
    #[error("a path point lies inside the wrapping obstacle")]
    PointInside,
    #[error("the path around {obstacles} obstacles in a row did not settle")]
    NotSettled { obstacles: usize },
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
///
/// With a fixed sense the turn from `p` to `s` is taken in the full turn
/// that starts at `least_turn`: zero means `s` is never behind `p`; a
/// negative value lets `s` fall that far behind `p`, where the path is
/// straight, before it counts as a full turn ahead. With `held` (a fixed
/// sense only) the path stays on the circle where it would have lifted off,
/// and the arc returned is negative (see [`Obstacle::Spool`]).
fn around_circle(
    dp: f64,
    ds: f64,
    phi_s: f64,
    r: f64,
    (sense, least_turn): (Sense, f64),
    held: bool,
) -> Option<(f64, f64, f64)> {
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
    let travel = if sense == Sense::Shortest {
        travel
    } else {
        least_turn + (travel - least_turn).rem_euclid(TAU)
    };
    let arc = travel - alpha_p - alpha_s;
    (arc > 0.0 || (held && sense != Sense::Shortest)).then_some((
        direction,
        direction * alpha_p,
        arc,
    ))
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
            let Some((_, first_angle, arc)) =
                around_circle(dp, ds, phi_s, radius, (Sense::Positive, 0.0), false)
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
        } => around_cylinder(
            p,
            s,
            &point,
            &axis,
            radius,
            (sense, 0.0),
            None,
            (false, false),
        ),
        Obstacle::Spool {
            point,
            axis,
            radius,
            sense,
            least_turn,
            ends,
            held,
            rims,
        } => around_cylinder(
            p,
            s,
            &point,
            &axis,
            radius,
            (sense, least_turn),
            ends,
            (held, rims && !held),
        ),
        Obstacle::EllipticCylinder {
            point,
            axis,
            major,
            radii,
        } => around_elliptic_cylinder(p, s, &point, &axis, &major, radii),
        Obstacle::HeadAndNeck {
            center,
            axis,
            radius,
            neck_radius,
        } => head_neck::around_head_and_neck(
            p,
            s,
            &head_neck::HeadAndNeck {
                center,
                axis,
                radius,
                neck_radius,
            },
        ),
    }
}

/// Length of the arc of the ellipse `(a cos t, b sin t)` from `from` to
/// `to` (radians, either order): five-point Gauss–Legendre on pieces of at
/// most 0.1 rad, which is exact to rounding for the smooth integrand.
fn ellipse_arc(a: f64, b: f64, from: f64, to: f64) -> f64 {
    const NODES: [(f64, f64); 5] = [
        (0.0, 0.568_888_888_888_888_9),
        (-0.538_469_310_105_683_1, 0.478_628_670_499_366_5),
        (0.538_469_310_105_683_1, 0.478_628_670_499_366_5),
        (-0.906_179_845_938_664, 0.236_926_885_056_189_1),
        (0.906_179_845_938_664, 0.236_926_885_056_189_1),
    ];
    let span = to - from;
    let pieces = ((span.abs() / 0.1).ceil() as usize).max(1);
    let step = span / pieces as f64;
    let mut total = 0.0;
    for k in 0..pieces {
        let middle = from + step * (k as f64 + 0.5);
        for (x, w) in NODES {
            let t = middle + step * 0.5 * x;
            total += w * (a * a * t.sin().powi(2) + b * b * t.cos().powi(2)).sqrt();
        }
    }
    (total * step * 0.5).abs()
}

/// The path round an elliptic cylinder (see [`Obstacle::EllipticCylinder`]).
fn around_elliptic_cylinder(
    p: &Vector3<f64>,
    s: &Vector3<f64>,
    point: &Vector3<f64>,
    axis: &Vector3<f64>,
    major: &Vector3<f64>,
    (ra, rb): (f64, f64),
) -> Result<Option<Wrapped>, WrapError> {
    let minor = axis.cross(major);
    let (a, b) = (p - point, s - point);
    let (zp, zs) = (a.dot(axis), b.dot(axis));
    let (flat_p, flat_s) = (a - axis * zp, b - axis * zs);
    // Scaled so that the ellipse is the unit circle. Tangency, and which
    // side of the obstacle a line passes, are kept by the scaling.
    let (px, py) = (flat_p.dot(major) / ra, flat_p.dot(&minor) / rb);
    let (sx, sy) = (flat_s.dot(major) / ra, flat_s.dot(&minor) / rb);
    let (dp, ds) = (px.hypot(py), sx.hypot(sy));
    if dp <= 1.0 || ds <= 1.0 {
        return Err(WrapError::PointInside);
    }
    let base = py.atan2(px);
    let phi_s = sy.atan2(sx) - base;
    // The line misses the ellipse exactly when it misses the circle.
    if around_circle(dp, ds, phi_s, 1.0, (Sense::Shortest, 0.0), false).is_none() {
        return Ok(None);
    }
    let on_ellipse = |t: f64| major * (ra * t.cos()) + minor * (rb * t.sin());
    // Each way round, in the cross-section: the tangents and the arc; the
    // shorter is the path (the height is shared out along it alike either
    // way, so the shorter section gives the shorter path).
    let mut best: Option<(f64, f64, f64, f64, f64)> = None;
    for sense in [Sense::Positive, Sense::Negative] {
        let Some((direction, first, arc)) = around_circle(dp, ds, phi_s, 1.0, (sense, 0.0), false)
        else {
            continue;
        };
        let (from, to) = (base + first, base + first + direction * arc);
        let lead_in = (flat_p - on_ellipse(from)).norm();
        let on = ellipse_arc(ra, rb, from, to);
        let flat = lead_in + on + (flat_s - on_ellipse(to)).norm();
        if best.is_none_or(|(_, _, _, _, shortest)| flat < shortest) {
            best = Some((from, to, lead_in, on, flat));
        }
    }
    let Some((from, to, lead_in, on_surface, flat_length)) = best else {
        return Ok(None);
    };
    let slope = (zs - zp) / flat_length;
    let count = samples((to - from).abs());
    let at = |t: f64| {
        let travelled = lead_in + ellipse_arc(ra, rb, from, t);
        point + on_ellipse(t) + axis * (zp + slope * travelled)
    };
    Ok(Some(Wrapped {
        first: at(from),
        second: at(to),
        arc_length: on_surface * (1.0 + slope * slope).sqrt(),
        arc: (0..=count)
            .map(|i| at(from + (to - from) * i as f64 / count as f64))
            .collect(),
    }))
}

/// The path round a cylinder through `point` along `axis`, winding in the
/// sense given with the turn counted from `least_turn`; with `ends` the
/// cylinder reaches only between those heights along the axis, and a path
/// that would touch it beyond either end is left straight, or with `rims`
/// passes over the end's rim; with `held` the path stays on the surface
/// where it would lift off (see [`Obstacle::Spool`]).
#[allow(clippy::too_many_arguments)]
fn around_cylinder(
    p: &Vector3<f64>,
    s: &Vector3<f64>,
    point: &Vector3<f64>,
    axis: &Vector3<f64>,
    radius: f64,
    winding: (Sense, f64),
    ends: Option<(f64, f64)>,
    (held, rims): (bool, bool),
) -> Result<Option<Wrapped>, WrapError> {
    let (a, b) = (p - point, s - point);
    let (zp, zs) = (a.dot(axis), b.dot(axis));
    let (a_flat, b_flat) = (a - axis * zp, b - axis * zs);
    let (dp, ds) = (a_flat.norm(), b_flat.norm());
    let between_ends = |z: f64| ends.is_none_or(|(low, high)| (low..=high).contains(&z));
    // The path round the unbounded cylinder, if it touches it, and whether
    // it touches it only between the ends.
    let helix = || -> Option<(Wrapped, bool)> {
        if dp <= radius || ds <= radius {
            return None;
        }
        // (e1, e2, axis) is right-handed, so counter-clockwise in the
        // (e1, e2) plane is a positive rotation about the axis.
        let e1 = a_flat / dp;
        let e2 = axis.cross(&e1);
        let phi_s = b_flat.dot(&e2).atan2(b_flat.dot(&e1));
        let (direction, first_angle, arc) = around_circle(dp, ds, phi_s, radius, winding, held)?;
        // Unrolled, the whole path is a straight line, so height changes
        // in proportion to distance travelled around the axis.
        let (lead_in, on_surface) = ((dp * dp - radius * radius).sqrt(), radius * arc);
        let flat_length = lead_in + on_surface + (ds * ds - radius * radius).sqrt();
        let slope = (zs - zp) / flat_length;
        let height = |fraction: f64| zp + slope * (lead_in + on_surface * fraction);
        let within = between_ends(height(0.0)) && between_ends(height(1.0));
        let at = |fraction: f64| {
            let angle = first_angle + direction * arc * fraction;
            point + (e1 * angle.cos() + e2 * angle.sin()) * radius + axis * height(fraction)
        };
        let count = samples(arc);
        Some((
            Wrapped {
                first: at(0.0),
                second: at(1.0),
                arc_length: on_surface * (1.0 + slope * slope).sqrt(),
                arc: (0..=count).map(|i| at(i as f64 / count as f64)).collect(),
            },
            within,
        ))
    };
    // Own-mesh stage 6: with `rims`, where the path round the unbounded
    // cylinder would touch it beyond an end, or an end point lies inside its
    // continuation beyond an end, the path passes over that end's rim
    // (`rims::over_rims`), so its length does not jump where the contact
    // crosses the end. Without, it is left straight there.
    let over_rims =
        || ends.and_then(|reach| rims::over_rims(p, s, point, axis, radius, winding, reach));
    if (dp <= radius && between_ends(zp)) || (ds <= radius && between_ends(zs)) {
        return Err(WrapError::PointInside);
    }
    if dp <= radius || ds <= radius {
        // Inside the cylinder's continuation beyond an end.
        return Ok(if rims { over_rims() } else { None });
    }
    Ok(match helix() {
        None => None,
        Some((wrapped, true)) => Some(wrapped),
        Some((_, false)) => {
            if rims {
                over_rims()
            } else {
                None
            }
        }
    })
}

/// Sweeps over the obstacles before [`wrap_sequence`] gives up.
const MAX_SWEEPS: usize = 500;
/// A sweep that moves no contact point further than this (metres) ends the search.
const SETTLED: f64 = 1e-13;

/// How far the contact of a path with one obstacle moved between two sweeps.
fn moved(before: &Option<Wrapped>, after: &Option<Wrapped>) -> f64 {
    match (before, after) {
        (None, None) => 0.0,
        (Some(a), Some(b)) => (a.first - b.first).norm().max((a.second - b.second).norm()),
        _ => f64::INFINITY,
    }
}

/// The shortest path from `p` to `s` that passes around several obstacles in
/// the order given: for each obstacle `None` when the path does not touch
/// it, otherwise the part of the path that lies on it.
///
/// The path is found one obstacle at a time: the path around an obstacle is
/// the single-obstacle path ([`wrap`]) between where the path leaves the
/// obstacle before it and where it meets the obstacle after it. Each such
/// step shortens the whole path, so repeating it over all obstacles settles
/// on the taut path, where every straight piece is tangent to the surfaces
/// it joins (Garner & Pandy 2000 solve their two-obstacle sets by iteration
/// in the same way).
pub fn wrap_sequence(
    p: &Vector3<f64>,
    s: &Vector3<f64>,
    obstacles: &[Obstacle],
) -> Result<Vec<Option<Wrapped>>, WrapError> {
    let mut found: Vec<Option<Wrapped>> = vec![None; obstacles.len()];
    for _ in 0..MAX_SWEEPS {
        let mut largest: f64 = 0.0;
        for (index, obstacle) in obstacles.iter().enumerate() {
            let from = found[..index]
                .iter()
                .rev()
                .flatten()
                .next()
                .map_or(*p, |before| before.second);
            let to = found[index + 1..]
                .iter()
                .flatten()
                .next()
                .map_or(*s, |after| after.first);
            let next = wrap(&from, &to, obstacle)?;
            largest = largest.max(moved(&found[index], &next));
            found[index] = next;
        }
        if largest < SETTLED {
            return Ok(found);
        }
    }
    Err(WrapError::NotSettled {
        obstacles: obstacles.len(),
    })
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
    fn an_elliptic_cylinder_with_equal_radii_is_a_cylinder() {
        let (p, s) = (
            Vector3::new(0.05, 0.01, -0.02),
            Vector3::new(-0.04, -0.03, 0.03),
        );
        let round = Obstacle::Cylinder {
            point: Vector3::zeros(),
            axis: Vector3::z(),
            radius: 0.02,
            sense: Sense::Shortest,
        };
        let elliptic = Obstacle::EllipticCylinder {
            point: Vector3::zeros(),
            axis: Vector3::z(),
            major: Vector3::x(),
            radii: (0.02, 0.02),
        };
        let (a, b) = (total(&p, &s, &round), total(&p, &s, &elliptic));
        assert!((a - b).abs() < 1e-12, "{a} {b}");
    }

    #[test]
    fn the_path_round_an_elliptic_cylinder_leaves_along_its_tangents() {
        // The length's rate of change with either end point is the unit
        // vector from where the path leaves the surface to that point (the
        // pull of a taut string), so the tangents, the arc and the
        // quadrature agree.
        let obstacle = Obstacle::EllipticCylinder {
            point: Vector3::new(0.01, 0.0, 0.0),
            axis: Vector3::new(0.1, 0.0, 1.0).normalize(),
            major: Vector3::new(1.0, 0.0, -0.1).normalize(),
            radii: (0.06, 0.035),
        };
        let (p, s) = (
            Vector3::new(0.09, 0.03, 0.01),
            Vector3::new(-0.05, -0.06, 0.04),
        );
        let Ok(Some(found)) = wrap(&p, &s, &obstacle) else {
            panic!("the path should touch the elliptic cylinder");
        };
        let h = 1e-7;
        for (end, leaves) in [(p, found.first), (s, found.second)] {
            let pull = (end - leaves).normalize();
            for k in 0..3 {
                let mut step = Vector3::zeros();
                step[k] = h;
                let (forward, back) = if end == p {
                    (
                        total(&(p + step), &s, &obstacle),
                        total(&(p - step), &s, &obstacle),
                    )
                } else {
                    (
                        total(&p, &(s + step), &obstacle),
                        total(&p, &(s - step), &obstacle),
                    )
                };
                let rate = (forward - back) / (2.0 * h);
                assert!(
                    (rate - pull[k]).abs() < 1e-6,
                    "{k}: {rate} against {}",
                    pull[k]
                );
            }
        }
        // The path round the obstacle is longer than the straight line
        // through it.
        assert!(total(&p, &s, &obstacle) > (p - s).norm());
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
    fn a_cord_that_has_unwound_from_a_spool_is_straight() {
        // A cord winds positively onto a spool as its far end turns. Turned
        // back past the point where the cord lifts off, the cord is straight
        // for as far back as `least_turn` allows; the plain cylinder winds
        // it nearly a full turn instead. Beyond `least_turn` the spool does
        // too.
        let (r, d) = (0.02, 0.07);
        let spool = |least_turn: f64| Obstacle::Spool {
            point: Vector3::zeros(),
            axis: Vector3::z(),
            radius: r,
            sense: Sense::Positive,
            least_turn,
            ends: None,
            held: false,
            rims: false,
        };
        let rod = spool(-1.0);
        let cylinder = Obstacle::Cylinder {
            point: Vector3::zeros(),
            axis: Vector3::z(),
            radius: r,
            sense: Sense::Positive,
        };
        let p = Vector3::new(d, 0.0, 0.0);
        let at = |phi: f64| Vector3::new(d * phi.cos(), d * phi.sin(), 0.0);
        let reach = 2.0 * (r / d).acos();
        // Ahead of the first point both agree: straight until the line
        // touches, wound after.
        let same =
            |phi: f64| (total(&p, &at(phi), &rod) - total(&p, &at(phi), &cylinder)).abs() < 1e-14;
        for phi in [0.2, reach - 0.1, reach + 0.1, 3.5] {
            assert!(same(phi), "at {phi} rad");
        }
        assert_eq!(wrap(&p, &at(reach - 0.1), &rod), Ok(None));
        assert!(matches!(wrap(&p, &at(reach + 0.1), &rod), Ok(Some(_))));
        // Up to one radian behind it the rod's cord is straight.
        for phi in [-0.2, -0.9] {
            assert_eq!(wrap(&p, &at(phi), &rod), Ok(None), "at {phi} rad");
            assert!(total(&p, &at(phi), &cylinder) > 2.0 * r * PI);
        }
        // Further behind, it counts as most of a turn ahead.
        assert!(same(-1.1));
        assert!(matches!(wrap(&p, &at(-1.1), &rod), Ok(Some(_))));
        // With `least_turn` zero the spool is the plain cylinder.
        for phi in [-0.9, 0.2, 3.5] {
            assert_eq!(
                wrap(&p, &at(phi), &spool(0.0)),
                wrap(&p, &at(phi), &cylinder)
            );
        }
        // A positive `least_turn` winds more than a full turn.
        let expected = 2.0 * (d * d - r * r).sqrt() + r * (TAU + 0.5 - reach);
        assert!((total(&p, &at(0.5), &spool(1.0)) - expected).abs() < 1e-12);
    }

    #[test]
    fn a_spool_with_ends_is_a_cylinder_between_them_and_nothing_beyond() {
        let (r, d, h) = (0.02, 0.07, 0.05);
        let phi: f64 = 2.8;
        let rod = |from: f64, to: f64| Obstacle::Spool {
            point: Vector3::zeros(),
            axis: Vector3::z(),
            radius: r,
            sense: Sense::Shortest,
            least_turn: 0.0,
            ends: Some((from, to)),
            held: false,
            rims: false,
        };
        let cylinder = Obstacle::Cylinder {
            point: Vector3::zeros(),
            axis: Vector3::z(),
            radius: r,
            sense: Sense::Shortest,
        };
        let p = Vector3::new(d, 0.0, 0.0);
        let s = Vector3::new(d * phi.cos(), d * phi.sin(), h);
        // The path touches the surface between heights 0 and h.
        assert_eq!(wrap(&p, &s, &rod(-0.01, 0.06)), wrap(&p, &s, &cylinder));
        assert!(total(&p, &s, &cylinder) > (p - s).norm() + 1e-4);
        // A rod that ends below where the path would leave it carries nothing.
        assert_eq!(wrap(&p, &s, &rod(-0.01, 0.02)), Ok(None));
        assert_eq!(wrap(&p, &s, &rod(0.03, 0.06)), Ok(None));
        // A point on the axis beyond the rod's end is not inside it; one
        // between the ends is.
        let above = Vector3::new(0.001, 0.0, 0.1);
        assert_eq!(wrap(&above, &s, &rod(-0.01, 0.06)), Ok(None));
        let within = Vector3::new(0.001, 0.0, 0.03);
        assert_eq!(
            wrap(&within, &s, &rod(-0.01, 0.06)),
            Err(WrapError::PointInside)
        );
    }

    #[test]
    fn a_held_cord_keeps_its_moment_arm_where_a_free_cord_bowstrings() {
        // A cord from a point fixed to one body round a cylinder about the
        // hinge axis to a point on a second body that turns about that axis.
        // Free, it lifts off as the hinge bends towards the cord's side and
        // its moment arm grows; held, the length changes by the radius per
        // radian over the whole range, the moment arm of an ideal pulley.
        let (r, d) = (0.01, 0.025);
        let spool = |held: bool| Obstacle::Spool {
            point: Vector3::zeros(),
            axis: Vector3::z(),
            radius: r,
            sense: Sense::Positive,
            least_turn: -1.5,
            ends: None,
            held,
            rims: false,
        };
        let p = Vector3::new(d, 0.0, 0.0);
        let at = |phi: f64| Vector3::new(d * phi.cos(), d * phi.sin(), 0.0);
        let arm = |obstacle: &Obstacle, phi: f64| {
            let h = 1e-6;
            (total(&p, &at(phi + h), obstacle) - total(&p, &at(phi - h), obstacle)) / (2.0 * h)
        };
        let reach = 2.0 * (r / d).acos();
        // Wound, the two agree.
        for phi in [reach + 0.2, 3.5] {
            assert_eq!(
                wrap(&p, &at(phi), &spool(true)),
                wrap(&p, &at(phi), &spool(false))
            );
            assert!((arm(&spool(true), phi) - r).abs() < 1e-8);
        }
        // Past lift-off the free cord is straight, and its moment arm is the
        // distance from the axis to the chord, larger than the radius.
        for phi in [reach - 0.6, reach - 0.2] {
            assert_eq!(wrap(&p, &at(phi), &spool(false)), Ok(None));
            let chord = d * (phi / 2.0).cos();
            assert!((arm(&spool(false), phi) - chord).abs() < 1e-8);
            assert!(chord > r);
            assert!((arm(&spool(true), phi) - r).abs() < 1e-8, "at {phi} rad");
            let held = match wrap(&p, &at(phi), &spool(true)) {
                Ok(Some(found)) => found,
                other => panic!("expected the held cord on the surface, got {other:?}"),
            };
            assert!(held.arc_length < 0.0);
            // It leaves the surface along a tangent towards the second point.
            assert!((held.second - at(phi)).dot(&held.second).abs() < 1e-14);
            assert!((held.second.norm() - r).abs() < 1e-14);
        }
        // A cord on a cylinder with no fixed sense is never held.
        let shortest = Obstacle::Spool {
            point: Vector3::zeros(),
            axis: Vector3::z(),
            radius: r,
            sense: Sense::Shortest,
            least_turn: 0.0,
            ends: None,
            held: true,
            rims: false,
        };
        assert_eq!(wrap(&p, &at(reach - 0.2), &shortest), Ok(None));
    }

    fn total_around(p: &Vector3<f64>, s: &Vector3<f64>, obstacles: &[Obstacle]) -> f64 {
        let found = match wrap_sequence(p, s, obstacles) {
            Ok(found) => found,
            Err(error) => panic!("{error}"),
        };
        let (mut at, mut length) = (*p, 0.0);
        for wrapped in found.iter().flatten() {
            length += (wrapped.first - at).norm() + wrapped.arc_length;
            at = wrapped.second;
        }
        length + (s - at).norm()
    }

    #[test]
    fn a_path_over_two_pulleys_is_two_quarter_turns_and_three_straight_pieces() {
        // Two cylinders of radius r along z, their axes 2d apart. A cord
        // rises a height m beside the first, passes over the top of both and
        // drops a height m beside the second: flat length 2m + 2d + pi r,
        // and it also climbs h along the axes.
        let (r, d, m, h) = (0.02, 0.05, 0.07, 0.03);
        let pulley = |x: f64| Obstacle::Cylinder {
            point: Vector3::new(x, 0.0, 0.0),
            axis: Vector3::z(),
            radius: r,
            // Left, over the top, to the right is a clockwise turn about +z.
            sense: Sense::Negative,
        };
        let p = Vector3::new(-d - r, -m, 0.0);
        let s = Vector3::new(d + r, -m, h);
        let flat = 2.0 * m + 2.0 * d + PI * r;
        let pulleys = [pulley(-d), pulley(d)];
        let length = total_around(&p, &s, &pulleys);
        assert!((length - flat.hypot(h)).abs() < 1e-12, "{length}");

        // The straight piece between the pulleys is tangent to both.
        let found = match wrap_sequence(&p, &s, &pulleys) {
            Ok(found) => found,
            Err(error) => panic!("{error}"),
        };
        let (Some(Some(first)), Some(Some(second))) = (found.first(), found.get(1)) else {
            panic!("both pulleys should carry the cord");
        };
        let between = second.first - first.second;
        let radial = |at: &Vector3<f64>, x: f64| Vector3::new(at.x - x, at.y, 0.0);
        assert!(between.dot(&radial(&first.second, -d)).abs() < 1e-12);
        assert!(between.dot(&radial(&second.first, d)).abs() < 1e-12);
    }

    #[test]
    fn an_obstacle_clear_of_the_path_changes_nothing() {
        let touched = Obstacle::Sphere {
            center: Vector3::new(0.0, 0.01, 0.0),
            radius: 0.03,
        };
        let clear = Obstacle::Cylinder {
            point: Vector3::new(0.0, -0.2, 0.0),
            axis: Vector3::z(),
            radius: 0.02,
            sense: Sense::Shortest,
        };
        let (p, s) = (
            Vector3::new(-0.1, 0.0, 0.01),
            Vector3::new(0.12, 0.0, -0.02),
        );
        let alone = total(&p, &s, &touched);
        assert!(
            alone > (p - s).norm() + 1e-4,
            "the sphere should be in the way"
        );
        assert_eq!(total_around(&p, &s, &[touched]), alone);
        assert_eq!(total_around(&p, &s, &[clear, touched]), alone);
        assert_eq!(total_around(&p, &s, &[touched, clear]), alone);
        assert_eq!(total_around(&p, &s, &[]), (p - s).norm());
    }

    #[test]
    fn the_path_over_a_sphere_and_a_cylinder_is_the_shortest_through_their_contacts() {
        // Moving the path a little between the two obstacles cannot shorten
        // a taut path: compare with paths forced through nearby points.
        let sphere = Obstacle::Sphere {
            center: Vector3::new(-0.04, 0.0, 0.0),
            radius: 0.025,
        };
        let cylinder = Obstacle::Cylinder {
            point: Vector3::new(0.05, 0.01, 0.0),
            axis: Vector3::new(0.2, 0.1, 1.0).normalize(),
            radius: 0.015,
            sense: Sense::Negative,
        };
        let (p, s) = (
            Vector3::new(-0.12, -0.02, 0.01),
            Vector3::new(0.11, -0.03, 0.02),
        );
        let obstacles = [sphere, cylinder];
        let taut = total_around(&p, &s, &obstacles);
        let found = match wrap_sequence(&p, &s, &obstacles) {
            Ok(found) => found,
            Err(error) => panic!("{error}"),
        };
        let (Some(Some(on_sphere)), Some(Some(on_cylinder))) = (found.first(), found.get(1)) else {
            panic!("both obstacles should carry the path");
        };
        // A path made to pass through a point q between the obstacles: taut
        // from p to q round the sphere, and from q to s round the cylinder.
        let through = |q: &Vector3<f64>| total(&p, q, &sphere) + total(q, &s, &cylinder);
        let middle = (on_sphere.second + on_cylinder.first) / 2.0;
        assert!((through(&middle) - taut).abs() < 1e-12);
        for offset in [Vector3::x(), Vector3::y(), Vector3::z()] {
            for sign in [-1.0, 1.0] {
                let detour = through(&(middle + offset * (sign * 1e-3)));
                assert!(detour >= taut - 1e-13, "{detour} is shorter than {taut}");
            }
        }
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

    /// A shaft of radius 10 mm along z, reaching from 50 mm below its
    /// point to 20 mm above it, with or without `rims`.
    fn shaft(sense: Sense, rims: bool) -> Obstacle {
        Obstacle::Spool {
            point: Vector3::zeros(),
            axis: Vector3::z(),
            radius: 0.01,
            sense,
            least_turn: 0.0,
            ends: Some((-0.05, 0.02)),
            held: false,
            rims,
        }
    }

    #[test]
    fn past_an_end_the_path_passes_over_the_rim_and_its_length_does_not_jump() {
        // Own-mesh stage 6. The first point rises from level with the shaft
        // to 90 mm above its upper end, so the contact of the path round the
        // unbounded cylinder crosses the end. Left straight there, the
        // length jumps; over the rim it changes smoothly.
        let s = Vector3::new(-0.025, 0.004, -0.03);
        let at = |i: usize| Vector3::new(0.03, 0.002, -0.01 + 2e-5 * i as f64);
        for sense in [Sense::Shortest, Sense::Positive] {
            let lengths = |rims: bool| -> Vec<f64> {
                (0..=6000)
                    .map(|i| total(&at(i), &s, &shaft(sense, rims)))
                    .collect()
            };
            let largest_step = |found: &[f64]| {
                found
                    .windows(2)
                    .map(|pair| (pair[1] - pair[0]).abs())
                    .fold(0.0, f64::max)
            };
            let (straight, over) = (lengths(false), lengths(true));
            assert!(
                largest_step(&straight) > 1e-4,
                "the old rule should jump here: {}",
                largest_step(&straight)
            );
            // A step of 20 µm moves a smooth length by at most 20 µm.
            assert!(
                largest_step(&over) <= 2.0e-5 + 1e-12,
                "{}",
                largest_step(&over)
            );
            // While the contact lies between the ends the two rules agree.
            assert!((straight[0] - over[0]).abs() < 1e-15);
            // Over the rim the path is never shorter than round the
            // unbounded shaft, nor than the straight line.
            let unbounded = Obstacle::Cylinder {
                point: Vector3::zeros(),
                axis: Vector3::z(),
                radius: 0.01,
                sense,
            };
            for (i, length) in over.iter().enumerate() {
                assert!(*length <= total(&at(i), &s, &unbounded) + 1e-12);
                assert!(*length >= (at(i) - s).norm() - 1e-15);
            }
        }
    }

    #[test]
    fn the_path_over_a_rim_pulls_its_end_points_as_a_taut_string_does() {
        // The length's rate of change with either end point is the unit
        // vector from where the path leaves the obstacle to that point, so
        // the moment arms read from the pulls are the length's.
        let obstacle = shaft(Sense::Shortest, true);
        let cases = [
            // Above the upper end, round to the side (over the upper rim).
            (
                Vector3::new(0.03, 0.002, 0.05),
                Vector3::new(-0.025, 0.004, -0.03),
            ),
            // Inside the shaft's continuation above its end.
            (
                Vector3::new(0.004, 0.001, 0.04),
                Vector3::new(-0.02, -0.012, -0.02),
            ),
            // Below the lower end to above the upper (over both rims).
            (
                Vector3::new(0.03, 0.002, -0.09),
                Vector3::new(-0.025, 0.004, 0.06),
            ),
        ];
        for (p, s) in cases {
            let Ok(Some(found)) = wrap(&p, &s, &obstacle) else {
                panic!("the path should pass over a rim: {p:?} {s:?}");
            };
            let h = 1e-7;
            for (end, leaves) in [(p, found.first), (s, found.second)] {
                let pull = (end - leaves).normalize();
                for k in 0..3 {
                    let mut step = Vector3::zeros();
                    step[k] = h;
                    let (forward, back) = if end == p {
                        (
                            total(&(p + step), &s, &obstacle),
                            total(&(p - step), &s, &obstacle),
                        )
                    } else {
                        (
                            total(&p, &(s + step), &obstacle),
                            total(&p, &(s - step), &obstacle),
                        )
                    };
                    let rate = (forward - back) / (2.0 * h);
                    assert!(
                        (rate - pull[k]).abs() < 1e-6,
                        "{p:?} {s:?} {k}: {rate} against {}",
                        pull[k]
                    );
                }
            }
            // The rim points lie on the rims, the rest on the surface.
            for point in [found.first, found.second] {
                assert!((point.xy().norm() - 0.01).abs() < 1e-12);
                assert!(point.z <= 0.02 + 1e-12 && point.z >= -0.05 - 1e-12);
            }
        }
    }

    #[test]
    fn a_straight_line_past_an_end_is_left_alone() {
        // Both points above the upper end: the line clears the solid.
        let obstacle = shaft(Sense::Shortest, true);
        let (p, s) = (
            Vector3::new(0.03, 0.0, 0.03),
            Vector3::new(-0.03, 0.001, 0.025),
        );
        assert_eq!(wrap(&p, &s, &obstacle), Ok(None));
    }
}
