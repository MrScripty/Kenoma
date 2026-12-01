//! The path past a cylinder of finite length over its ends' rims (own-mesh
//! stage 6, [`Obstacle::Spool`](super::Obstacle::Spool) with `rims`).
//!
//! A cord pressed round the shaft of a bone that ends, as the biceps's
//! tendon is round the radius's tuberosity below the narrower neck, does not
//! jump off the shaft when its contact would reach beyond the end: it bends
//! over the end's rim and runs on, past the end, where there is no surface
//! to wrap. The rule it replaces, "left straight" beyond an end, made the
//! length jump where the contact crossed an end (own-mesh stage 5).
//!
//! An end point beyond an end reaches the cylinder at a point of that end's
//! rim: straight to it, as the straight piece lies wholly beyond the end. An
//! end point between the ends reaches it along a tangent, as round the
//! unbounded cylinder. Between the two the path is a helix on the surface
//! (a straight line once the surface is unrolled), wound in the spool's
//! sense within its turn's window, as round the unbounded cylinder; where
//! the rim point has passed the other end point's tangent point it leaves
//! the rim straight for that point. Each rim point is found where the
//! length is least: the length's rate of change with the rim point's angle,
//! known in closed form, is found to change sign by bisection, so the point
//! is exact to rounding and the length's rate of change with either end
//! point is the pull of a taut string. Where the contact reaches the end
//! the rim point is the tangent point, so the length is continuous with the
//! helix round the unbounded cylinder; where the straight line between the
//! end points stops entering the solid the rim point lies on that line, so
//! the length is continuous with the straight line too. The length still
//! jumps where the turn about the axis leaves the spool's window, as round
//! the unbounded cylinder.

use std::f64::consts::{PI, TAU};

use nalgebra::Vector3;

use super::{samples, Sense, Wrapped};

/// How a path's end point reaches the cylinder.
#[derive(Clone, Copy, PartialEq)]
enum Reach {
    /// Along a tangent to the surface, between the ends.
    Tangent,
    /// Straight to the rim of the end at this height.
    Rim(f64),
}

/// The cylinder's frame: the first end point's bearing about the axis is
/// `e1`, and angles are counted from it in the path's direction of travel.
struct Frame {
    axis: Vector3<f64>,
    e1: Vector3<f64>,
    e2: Vector3<f64>,
    radius: f64,
    direction: f64,
}

impl Frame {
    /// The point of the surface at `angle` and `height` (from the
    /// cylinder's point).
    fn at(&self, angle: f64, height: f64) -> Vector3<f64> {
        let turned = self.direction * angle;
        (self.e1 * turned.cos() + self.e2 * turned.sin()) * self.radius + self.axis * height
    }

    /// The rate of change of [`Frame::at`] with the angle.
    fn along(&self, angle: f64) -> Vector3<f64> {
        let turned = self.direction * angle;
        (self.e2 * turned.cos() - self.e1 * turned.sin()) * (self.radius * self.direction)
    }
}

/// The distance from `from` to the rim point at `angle` and `height`, and
/// its rate of change with the angle.
fn to_rim(frame: &Frame, from: &Vector3<f64>, angle: f64, height: f64) -> (f64, f64) {
    let span = frame.at(angle, height) - from;
    let distance = span.norm();
    let rate = if distance > 0.0 {
        span.dot(&frame.along(angle)) / distance
    } else {
        0.0
    };
    (distance, rate)
}

/// The least of a function of one angle on `[low, high]`, given its value
/// and rate of change: the best of 48 samples, then bisection on the rate
/// of change where it changes sign beside that sample.
fn least(function: impl Fn(f64) -> (f64, f64), low: f64, high: f64) -> f64 {
    const SAMPLES: usize = 48;
    if high <= low {
        return low;
    }
    let step = (high - low) / SAMPLES as f64;
    let at = |i: usize| {
        if i == SAMPLES {
            high
        } else {
            low + step * i as f64
        }
    };
    let mut best = 0;
    let mut best_value = f64::INFINITY;
    for i in 0..=SAMPLES {
        let value = function(at(i)).0;
        if value < best_value {
            (best, best_value) = (i, value);
        }
    }
    let (mut left, mut right) = (at(best.saturating_sub(1)), at((best + 1).min(SAMPLES)));
    let (rate_left, rate_right) = (function(left).1, function(right).1);
    if !(rate_left < 0.0 && rate_right > 0.0) {
        // No turn inside the bracket: the sample itself, an end of the range.
        return at(best);
    }
    for _ in 0..200 {
        let middle = 0.5 * (left + right);
        if middle <= left || middle >= right {
            break;
        }
        if function(middle).1 < 0.0 {
            left = middle;
        } else {
            right = middle;
        }
    }
    0.5 * (left + right)
}

/// Whether the straight line from `a` to `b` (from the cylinder's point)
/// enters the solid cylinder between the heights `low` and `high`.
fn straight_enters(
    a: &Vector3<f64>,
    b: &Vector3<f64>,
    axis: &Vector3<f64>,
    radius: f64,
    (low, high): (f64, f64),
) -> bool {
    let (za, zb) = (a.dot(axis), b.dot(axis));
    let (flat_a, flat_b) = (a - axis * za, b - axis * zb);
    let across = flat_b - flat_a;
    // |flat_a + t across|² ≤ radius² for t in [t0, t1].
    let qa = across.norm_squared();
    let qb = 2.0 * flat_a.dot(&across);
    let qc = flat_a.norm_squared() - radius * radius;
    let (t0, t1) = if qa <= f64::EPSILON * radius * radius {
        if qc > 0.0 {
            return false;
        }
        (0.0, 1.0)
    } else {
        let discriminant = qb * qb - 4.0 * qa * qc;
        if discriminant <= 0.0 {
            return false;
        }
        let root = discriminant.sqrt();
        ((-qb - root) / (2.0 * qa), (-qb + root) / (2.0 * qa))
    };
    let (t0, t1) = (t0.max(0.0), t1.min(1.0));
    if t0 > t1 {
        return false;
    }
    let (z0, z1) = (za + (zb - za) * t0, za + (zb - za) * t1);
    z0.min(z1) < high && z0.max(z1) > low
}

/// Which end an end point at `height` lies beyond, if any.
fn beyond(height: f64, (low, high): (f64, f64)) -> Option<f64> {
    if height > high {
        Some(high)
    } else if height < low {
        Some(low)
    } else {
        None
    }
}

/// The path from `p` to `s` round the cylinder through `point` along the
/// unit `axis` of `radius` between the heights `ends`, winding as `winding`
/// says ([`Obstacle::Spool`](super::Obstacle::Spool)), when the path round
/// the unbounded cylinder would touch it beyond an end or an end point lies
/// inside its continuation beyond an end. `None` when the straight line is
/// clear of the solid.
pub(super) fn over_rims(
    p: &Vector3<f64>,
    s: &Vector3<f64>,
    point: &Vector3<f64>,
    axis: &Vector3<f64>,
    radius: f64,
    (sense, least_turn): (Sense, f64),
    ends: (f64, f64),
) -> Option<Wrapped> {
    let (a, b) = (p - point, s - point);
    if !straight_enters(&a, &b, axis, radius, ends) {
        return None;
    }
    let (zp, zs) = (a.dot(axis), b.dot(axis));
    let (a_flat, b_flat) = (a - axis * zp, b - axis * zs);
    let (dp, ds) = (a_flat.norm(), b_flat.norm());
    let e1 = if dp > 1e-12 * radius {
        a_flat / dp
    } else {
        // On the axis: any direction across it.
        let helper = if axis.x.abs() < 0.9 {
            Vector3::x()
        } else {
            Vector3::y()
        };
        axis.cross(&helper).normalize()
    };
    let e2 = axis.cross(&e1);
    let phi_s = b_flat.dot(&e2).atan2(b_flat.dot(&e1));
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
    let frame = Frame {
        axis: *axis,
        e1,
        e2,
        radius,
        direction,
    };
    // A tangent from an end point outside the surface: its angle from the
    // point's own bearing and its unrolled length.
    let tangent = |distance: f64| {
        if distance > radius {
            (
                (radius / distance).acos(),
                (distance * distance - radius * radius).sqrt(),
            )
        } else {
            (0.0, 0.0)
        }
    };
    let ((alpha_p, lead_p), (alpha_s, lead_s)) = (tangent(dp), tangent(ds));
    let exit = travel - alpha_s;
    // How each end point reaches the surface: a rim where it lies beyond an
    // end and the unbounded cylinder's contact would too (or it lies inside
    // the cylinder's continuation), otherwise a tangent.
    let free = (dp > radius && ds > radius).then(|| {
        let arc = travel - alpha_p - alpha_s;
        let flat = lead_p + radius * arc + lead_s;
        (
            zp + (zs - zp) * lead_p / flat,
            zp + (zs - zp) * (lead_p + radius * arc) / flat,
        )
    });
    let reach = |height: f64, distance: f64, contact: Option<f64>| match beyond(height, ends) {
        Some(end) if distance <= radius || contact.is_none_or(|z| beyond(z, ends).is_some()) => {
            Reach::Rim(end)
        }
        _ => Reach::Tangent,
    };
    let mut first = reach(zp, dp, free.map(|f| f.0));
    let mut second = reach(zs, ds, free.map(|f| f.1));
    for _ in 0..3 {
        let found = match (first, second) {
            (Reach::Tangent, Reach::Tangent) => {
                // Not reached: one end point lies beyond an end here.
                return None;
            }
            (Reach::Rim(top), Reach::Tangent) => {
                let value = |angle: f64| {
                    let (to, rate_to) = to_rim(&frame, &a, angle, top);
                    if angle <= exit {
                        let flat = radius * (exit - angle) + lead_s;
                        let length = flat.hypot(zs - top);
                        (to + length, rate_to - radius * flat / length)
                    } else {
                        let (from, rate_from) = to_rim(&frame, &b, angle, top);
                        (to + from, rate_to + rate_from)
                    }
                };
                let angle = least(
                    value,
                    0.0_f64.min(travel + alpha_s),
                    0.0_f64.max(travel + alpha_s),
                );
                if angle < exit {
                    let on = radius * (exit - angle);
                    let height = top + (zs - top) * on / (on + lead_s);
                    if beyond(height, ends).is_some() {
                        second = reach(zs, 0.0, None);
                        continue;
                    }
                    ((angle, top), (exit, height))
                } else {
                    ((angle, top), (angle, top))
                }
            }
            (Reach::Tangent, Reach::Rim(bottom)) => {
                let value = |angle: f64| {
                    let (from, rate_from) = to_rim(&frame, &b, angle, bottom);
                    if angle >= alpha_p {
                        let flat = lead_p + radius * (angle - alpha_p);
                        let length = flat.hypot(bottom - zp);
                        (from + length, rate_from + radius * flat / length)
                    } else {
                        let (to, rate_to) = to_rim(&frame, &a, angle, bottom);
                        (to + from, rate_to + rate_from)
                    }
                };
                let angle = least(value, (-alpha_p).min(travel), (-alpha_p).max(travel));
                if angle > alpha_p {
                    let on = radius * (angle - alpha_p);
                    let height = zp + (bottom - zp) * lead_p / (lead_p + on);
                    if beyond(height, ends).is_some() {
                        first = reach(zp, 0.0, None);
                        continue;
                    }
                    ((alpha_p, height), (angle, bottom))
                } else {
                    ((angle, bottom), (angle, bottom))
                }
            }
            (Reach::Rim(top), Reach::Rim(bottom)) => {
                // Each rim point in turn where the length is least given the
                // other, until neither moves.
                let (low, high) = (0.0_f64.min(travel), 0.0_f64.max(travel));
                let between = |from: f64, to: f64| {
                    let flat = radius * (to - from);
                    let length = flat.hypot(bottom - top);
                    (
                        length,
                        if length > 0.0 {
                            radius * flat / length
                        } else {
                            0.0
                        },
                    )
                };
                let (mut one, mut two) = (low, high);
                for _ in 0..200 {
                    let next_one = least(
                        |angle| {
                            let (to, rate_to) = to_rim(&frame, &a, angle, top);
                            let (on, rate_on) = between(angle, two);
                            (to + on, rate_to - rate_on)
                        },
                        low,
                        high,
                    );
                    let next_two = least(
                        |angle| {
                            let (from, rate_from) = to_rim(&frame, &b, angle, bottom);
                            let (on, rate_on) = between(next_one, angle);
                            (from + on, rate_from + rate_on)
                        },
                        low,
                        high,
                    );
                    let settled = (next_one - one).abs().max((next_two - two).abs()) <= 1e-15;
                    (one, two) = (next_one, next_two);
                    if settled {
                        break;
                    }
                }
                ((one, top), (two, bottom))
            }
        };
        let ((angle_in, height_in), (angle_out, height_out)) = found;
        let at = |fraction: f64| {
            point
                + frame.at(
                    angle_in + (angle_out - angle_in) * fraction,
                    height_in + (height_out - height_in) * fraction,
                )
        };
        let turn = angle_out - angle_in;
        let count = samples(turn.abs());
        return Some(Wrapped {
            first: at(0.0),
            second: at(1.0),
            arc_length: (radius * turn).hypot(height_out - height_in),
            arc: (0..=count).map(|i| at(i as f64 / count as f64)).collect(),
        });
    }
    None
}
