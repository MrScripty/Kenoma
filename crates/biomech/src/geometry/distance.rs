//! Closest points on segments and triangles.
//!
//! Both follow Ericson, *Real-Time Collision Detection* (2005): section 5.1.2
//! for the segment and section 5.1.5 for the triangle. All inputs must be
//! finite.

use nalgebra::Vector3;

/// A triangle whose height is below this fraction of its longest side is
/// also measured against its outline. Section 5.1.5 places a point above the
/// interior by dividing by the squared area, which loses accuracy as the
/// square of this ratio: about 1e-10 of the longest side at this ratio, and
/// a hundred times more for every tenfold thinner.
const THIN_HEIGHT_RATIO: f64 = 1e-3;

/// The closest point of a segment to a query point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentPoint {
    pub point: Vector3<f64>,
    /// Weights of the two ends: `point = barycentric[0] * a + barycentric[1] * b`.
    pub barycentric: [f64; 2],
}

/// The closest point of a triangle to a query point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrianglePoint {
    pub point: Vector3<f64>,
    /// Weights of the three corners, in the order `a`, `b`, `c`. They sum to
    /// one, up to rounding, and none is negative.
    pub barycentric: [f64; 3],
}

/// The point of segment `a`–`b` closest to `point`. A segment of no length is
/// treated as the single point `a`.
pub fn closest_point_on_segment(
    point: &Vector3<f64>,
    a: &Vector3<f64>,
    b: &Vector3<f64>,
) -> SegmentPoint {
    let ab = b - a;
    let length_squared = ab.norm_squared();
    let t = if length_squared > 0.0 {
        ((point - a).dot(&ab) / length_squared).clamp(0.0, 1.0)
    } else {
        0.0
    };
    SegmentPoint {
        // Written as a weighted sum so that the ends are returned exactly.
        point: a * (1.0 - t) + b * t,
        barycentric: [1.0 - t, t],
    }
}

/// Whether the triangle's height over its longest side is at most `ratio`
/// times that side. True for any ratio when corners coincide or lie in line.
pub(super) fn is_thinner_than(
    a: &Vector3<f64>,
    b: &Vector3<f64>,
    c: &Vector3<f64>,
    ratio: f64,
) -> bool {
    let longest_squared = (b - a)
        .norm_squared()
        .max((c - a).norm_squared())
        .max((c - b).norm_squared());
    // The cross product's length is twice the area: longest side times height.
    let doubled_area_squared = (b - a).cross(&(c - a)).norm_squared();
    doubled_area_squared <= ratio * ratio * longest_squared * longest_squared
}

/// The point of triangle `a`, `b`, `c` closest to `point`.
///
/// The space around the triangle is divided into the regions nearest each
/// corner, each side and the interior, and the query point is classified with
/// dot products only (Ericson, section 5.1.5).
///
/// That method loses accuracy on needle-thin triangles, which real meshes
/// contain, and fails on triangles of no area. For a triangle thinner than a
/// thousandth of its longest side the closest point on its outline is
/// therefore found as well, and the nearer of the two answers is returned.
/// Both are points of the triangle, so the nearer is the better one, and the
/// outline is never further from the true answer than half the triangle's
/// height. The result is always a finite point of the triangle: exact to
/// rounding for ordinary triangles, and within about 1e-5 of the longest side
/// of the true closest point in the worst case of a needle.
pub fn closest_point_on_triangle(
    point: &Vector3<f64>,
    a: &Vector3<f64>,
    b: &Vector3<f64>,
    c: &Vector3<f64>,
) -> TrianglePoint {
    let by_regions = closest_by_regions(point, a, b, c);
    if let Some(found) = by_regions {
        if !is_thinner_than(a, b, c, THIN_HEIGHT_RATIO) {
            return found;
        }
    }
    let on_outline = closest_point_on_outline(point, a, b, c);
    let outline_distance = (on_outline.point - point).norm_squared();
    match by_regions {
        Some(found) if (found.point - point).norm_squared() < outline_distance => found,
        _ => on_outline,
    }
}

/// Ericson's method. `None` when one of its divisions has no usable
/// denominator, which takes a triangle of no area or a query point so far
/// away that rounding swamps the triangle's size. Any point returned is a
/// point of the triangle, even where rounding has made it a poor answer.
fn closest_by_regions(
    point: &Vector3<f64>,
    a: &Vector3<f64>,
    b: &Vector3<f64>,
    c: &Vector3<f64>,
) -> Option<TrianglePoint> {
    let at = |point: Vector3<f64>, barycentric: [f64; 3]| TrianglePoint { point, barycentric };
    let ab = b - a;
    let ac = c - a;

    // Region of corner a.
    let ap = point - a;
    let d1 = ab.dot(&ap);
    let d2 = ac.dot(&ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return Some(at(*a, [1.0, 0.0, 0.0]));
    }

    // Region of corner b.
    let bp = point - b;
    let d3 = ab.dot(&bp);
    let d4 = ac.dot(&bp);
    if d3 >= 0.0 && d4 <= d3 {
        return Some(at(*b, [0.0, 1.0, 0.0]));
    }

    // Region of side ab. The conditions put the fraction between 0 and 1
    // whenever it is a number at all.
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return v
            .is_finite()
            .then(|| at(a * (1.0 - v) + b * v, [1.0 - v, v, 0.0]));
    }

    // Region of corner c.
    let cp = point - c;
    let d5 = ab.dot(&cp);
    let d6 = ac.dot(&cp);
    if d6 >= 0.0 && d5 <= d6 {
        return Some(at(*c, [0.0, 0.0, 1.0]));
    }

    // Region of side ac.
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return w
            .is_finite()
            .then(|| at(a * (1.0 - w) + c * w, [1.0 - w, 0.0, w]));
    }

    // Region of side bc.
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return w
            .is_finite()
            .then(|| at(b * (1.0 - w) + c * w, [0.0, 1.0 - w, w]));
    }

    // Above or below the interior: the foot of the perpendicular, from the
    // three sub-areas. Their sum is the squared doubled area, and is positive
    // unless rounding has overwhelmed it.
    let sum = va + vb + vc;
    let usable = sum.is_finite() && sum > 0.0 && vb.is_finite() && vc.is_finite();
    if !usable {
        return None;
    }
    // Rounding can leave a sub-area slightly negative; keep the point on the
    // triangle.
    let v = (vb / sum).clamp(0.0, 1.0);
    let w = (vc / sum).clamp(0.0, 1.0 - v);
    Some(at(a + ab * v + ac * w, [1.0 - v - w, v, w]))
}

/// The closest point on the three sides of the triangle.
fn closest_point_on_outline(
    point: &Vector3<f64>,
    a: &Vector3<f64>,
    b: &Vector3<f64>,
    c: &Vector3<f64>,
) -> TrianglePoint {
    let on_ab = closest_point_on_segment(point, a, b);
    let on_bc = closest_point_on_segment(point, b, c);
    let on_ca = closest_point_on_segment(point, c, a);
    let candidates = [
        TrianglePoint {
            point: on_ab.point,
            barycentric: [on_ab.barycentric[0], on_ab.barycentric[1], 0.0],
        },
        TrianglePoint {
            point: on_bc.point,
            barycentric: [0.0, on_bc.barycentric[0], on_bc.barycentric[1]],
        },
        TrianglePoint {
            point: on_ca.point,
            barycentric: [on_ca.barycentric[1], 0.0, on_ca.barycentric[0]],
        },
    ];
    let mut best = candidates[0];
    for candidate in &candidates[1..] {
        if (candidate.point - point).norm_squared() < (best.point - point).norm_squared() {
            best = *candidate;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thinness_compares_height_with_the_longest_side() {
        let a = Vector3::new(0.0, 0.0, 0.0);
        let b = Vector3::new(1.0, 0.0, 0.0);
        // No area at all is thinner than anything.
        assert!(is_thinner_than(&a, &a, &b, 0.0));
        assert!(is_thinner_than(&a, &a, &a, 0.0));
        assert!(is_thinner_than(&a, &b, &Vector3::new(0.5, 0.0, 0.0), 0.0));
        // Heights of 0.9e-8 and 1.1e-8 over a side of 1.
        assert!(is_thinner_than(
            &a,
            &b,
            &Vector3::new(0.5, 0.9e-8, 0.0),
            1e-8
        ));
        assert!(!is_thinner_than(
            &a,
            &b,
            &Vector3::new(0.5, 1.1e-8, 0.0),
            1e-8
        ));
        // A right triangle with legs of 1: the height over its longest side
        // is half that side.
        let c = Vector3::new(0.0, 1.0, 0.0);
        assert!(is_thinner_than(&a, &b, &c, 0.51));
        assert!(!is_thinner_than(&a, &b, &c, 0.49));
    }

    #[test]
    fn a_triangle_of_no_area_is_answered_from_its_outline() {
        // Corners in line along x from 0 to 2, with b in the middle. The
        // closest point to (1.5, 1, 0) is straight below it, at (1.5, 0, 0).
        let a = Vector3::new(0.0, 0.0, 0.0);
        let b = Vector3::new(1.0, 0.0, 0.0);
        let c = Vector3::new(2.0, 0.0, 0.0);
        let found = closest_point_on_triangle(&Vector3::new(1.5, 1.0, 0.0), &a, &b, &c);
        assert!((found.point - Vector3::new(1.5, 0.0, 0.0)).norm() < 1e-15);
        let rebuilt =
            a * found.barycentric[0] + b * found.barycentric[1] + c * found.barycentric[2];
        assert!((rebuilt - found.point).norm() < 1e-15);

        // All three corners at one place.
        let found = closest_point_on_triangle(&Vector3::new(3.0, 4.0, 0.0), &a, &a, &a);
        assert_eq!(found.point, a);
        assert!(found.barycentric.iter().all(|weight| weight.is_finite()));
    }
}
