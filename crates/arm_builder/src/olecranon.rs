//! Elbow round E4: the surface the triceps tendon wraps over the olecranon,
//! fixed to the ulna and read off the model's own ulna.
//!
//! Measured triceps levers fall with flexion (`murray2002` Fig. 5, ten arms;
//! `sugisaki2010`; `murray1995`), and Murray et al. relate the peak to the
//! olecranon's front-to-back size. A cylinder centred on the flexion axis
//! keeps the lever constant by construction. Here the tendon wraps instead
//! a cylinder parallel to the flexion axis but fixed to the ulna behind the
//! olecranon, so that as the elbow flexes the olecranon turns forward about
//! the axis and the lever falls.
//!
//! The rule takes the surface from the bone and two measured sizes, and
//! nothing from a lever curve:
//!
//! 1. the ulna's surface within half the tendon's measured width of the
//!    insertion's level along the axis, seen along the axis (a silhouette),
//!    and its convex outline, since the tendon bridges any hollow;
//! 2. the stretch of that outline the tendon can lie on: from the point
//!    nearest the olecranon's tip, the short way round, to the insertion;
//! 3. how far that stretch reaches behind the axis in the direction square
//!    to the humerus (the way a tendon running down the back of the humerus
//!    presses on it) as the ulna turns through the elbow's range of
//!    flexion, its *support*, or the back of the humerus's trochlea with its
//!    cartilage where that lies further (a circle about the flexion axis,
//!    which the ulna's turning does not move: in deep flexion the tendon
//!    lies on it); a tendon lying on the bone has that reach plus half its
//!    measured thickness as its lever;
//! 4. the circle through the insertion whose own reach matches the bone's
//!    plus half the tendon's thickness best over that range (least
//!    squares): the tendon's line of action lies on the circle and meets the
//!    bone at its insertion. The cylinder's radius is set 0.1 mm inside the
//!    insertion so that the path's end lies outside it.
//!
//! A circle fitted to the outline's points directly would rest on the few
//! facets of a coarse mesh (the atlas ulna has 500 vertices); the reach is
//! the property of the bone a wrapped tendon feels, and it is well defined
//! on any mesh.

use nalgebra::{Vector2, Vector3};

/// How far inside the insertion the cylinder's surface is set (m), so that
/// the path's end lies outside it (constructed).
pub const INSIDE_INSERTION: f64 = 1e-4;

/// The fitted surface: a cylinder along the flexion axis.
#[derive(Clone, Debug)]
pub struct Fitted {
    /// A point on the cylinder's axis, at the insertion's level along the
    /// flexion axis (atlas pose, world frame, m).
    pub centre: Vector3<f64>,
    /// The cylinder's radius (m).
    pub radius: f64,
    /// The largest difference between the circle's reach and the bone's
    /// plus half the tendon over the range (m), and the angle it is at
    /// (degrees of flexion).
    pub misfit: f64,
    pub misfit_at_deg: f64,
    /// The bone's reach plus half the tendon at the ends and middle of the
    /// range (m), as (flexion in degrees, reach).
    pub reach: Vec<(f64, f64)>,
    /// How many outline vertices the stretch has.
    pub vertices: usize,
    /// The outline's point nearest the tip, and how far it lies from the tip (m).
    pub tip_on_outline: f64,
    /// The cylinder's axis from the flexion axis (m).
    pub from_axis: f64,
}

/// What the fit needs, in the atlas pose (world frame, m).
pub struct Inputs<'a> {
    /// The ulna's surface, as points spread over it.
    pub samples: &'a [Vector3<f64>],
    /// A point on the flexion axis and its unit direction (flexion turns
    /// the ulna positively about it).
    pub elbow: Vector3<f64>,
    pub axis: Vector3<f64>,
    /// Up the humerus, from the elbow towards the shoulder.
    pub along: Vector3<f64>,
    /// The olecranon's tip and the muscle's insertion.
    pub tip: Vector3<f64>,
    pub insertion: Vector3<f64>,
    /// The elbow's flexion in the atlas pose and its range (radians).
    pub flexion_in_atlas: f64,
    pub range: (f64, f64),
    /// Measured: the tendon's width and its thickness at the insertion (m).
    pub tendon_width: f64,
    pub tendon_thickness: f64,
    /// How far behind the axis the back of the humerus's trochlea lies,
    /// with its cartilage (m). It is a circle about the flexion axis, so as
    /// the ulna turns it stays where it is as the ulna sees it: in deep
    /// flexion the tendon lies on it instead of on the olecranon.
    pub trochlea: f64,
}

/// Fits the olecranon's surface; `Err` says why it cannot.
pub fn fit(inputs: &Inputs) -> Result<Fitted, String> {
    let axis = inputs.axis.normalize();
    let flat = |v: Vector3<f64>| v - axis * v.dot(&axis);
    let to_tip = flat(inputs.tip - inputs.elbow);
    if to_tip.norm() < 1e-4 {
        return Err("the olecranon's tip lies on the flexion axis".into());
    }
    // The plane across the axis: `u` towards the tip, `v` a quarter turn on
    // (anticlockwise in (u, v) is a positive turn about the axis).
    let u = to_tip.normalize();
    let v = axis.cross(&u);
    let plane = |p: &Vector3<f64>| {
        let r = p - inputs.elbow;
        Vector2::new(r.dot(&u), r.dot(&v))
    };
    let level = (inputs.insertion - inputs.elbow).dot(&axis);
    let half_width = 0.5 * inputs.tendon_width;
    let silhouette: Vec<Vector2<f64>> = inputs
        .samples
        .iter()
        .filter(|p| ((*p - inputs.elbow).dot(&axis) - level).abs() <= half_width)
        .map(plane)
        .collect();
    if silhouette.len() < 3 {
        return Err("no ulna surface within the tendon's width of the insertion".into());
    }
    let outline = convex_hull(silhouette);
    let n = outline.len();
    let tip = plane(&inputs.tip);
    let insertion = plane(&inputs.insertion);
    let nearest = |p: Vector2<f64>| -> (usize, f64, f64) {
        let (mut best, mut at_edge, mut at_t) = (f64::INFINITY, 0, 0.0);
        for i in 0..n {
            let (a, b) = (outline[i], outline[(i + 1) % n]);
            let t = ((p - a).dot(&(b - a)) / (b - a).norm_squared()).clamp(0.0, 1.0);
            let d = (a + (b - a) * t - p).norm();
            if d < best {
                (best, at_edge, at_t) = (d, i, t);
            }
        }
        (at_edge, at_t, best)
    };
    let (tip_edge, tip_t, tip_off) = nearest(tip);
    let (end_edge, _, _) = nearest(insertion);
    let start = outline[tip_edge] + (outline[(tip_edge + 1) % n] - outline[tip_edge]) * tip_t;
    // The outline's vertices from the tip's edge to the insertion's, either
    // way round; the shorter is the olecranon's back (the other runs round
    // the front of the bone).
    let forward: Vec<Vector2<f64>> = (1..=((end_edge + n - tip_edge) % n))
        .map(|k| outline[(tip_edge + k) % n])
        .collect();
    let backward: Vec<Vector2<f64>> = (0..((tip_edge + n - end_edge) % n))
        .map(|k| outline[(tip_edge + n - k) % n])
        .collect();
    let length = |points: &[Vector2<f64>]| {
        let mut all = vec![start];
        all.extend_from_slice(points);
        all.push(insertion);
        all.windows(2).map(|w| (w[1] - w[0]).norm()).sum::<f64>()
    };
    let middle = if length(&forward) <= length(&backward) {
        forward
    } else {
        backward
    };
    let mut stretch = vec![start];
    stretch.extend_from_slice(&middle);
    stretch.push(insertion);
    // The direction square to the humerus, behind the axis, in the plane.
    let posterior = axis.cross(&inputs.along);
    let behind = Vector2::new(posterior.dot(&u), posterior.dot(&v));
    if behind.norm() < 1e-6 {
        return Err("the humerus runs along the flexion axis".into());
    }
    let behind = behind.normalize();
    // As the ulna turns by `turn` from the atlas pose, a direction fixed to
    // the humerus turns by `-turn` as the ulna sees it.
    let half = 0.5 * inputs.tendon_thickness;
    let degrees = |r: f64| r.to_degrees();
    let (low, high) = (
        degrees(inputs.range.0).ceil() as i32,
        degrees(inputs.range.1).floor() as i32,
    );
    let rows: Vec<(f64, Vector2<f64>, f64)> = (low..=high)
        .map(|deg| {
            let turn = f64::from(deg).to_radians() - inputs.flexion_in_atlas;
            let (s, c) = (-turn).sin_cos();
            let d = Vector2::new(c * behind.x - s * behind.y, s * behind.x + c * behind.y);
            let reach = stretch
                .iter()
                .map(|p| p.dot(&d))
                .fold(inputs.trochlea, f64::max);
            (f64::from(deg), d, reach + half)
        })
        .collect();
    if rows.len() < 10 {
        return Err("the elbow's range is too short to read the olecranon over".into());
    }
    // Start: the circle (centre, radius) whose reach fits, by linear least
    // squares; then the circle through the insertion (Gauss–Newton).
    let mut c = {
        let (mut ata, mut atb) = (nalgebra::Matrix3::zeros(), Vector3::zeros());
        for (_, d, h) in &rows {
            let a = Vector3::new(d.x, d.y, 1.0);
            ata += a * a.transpose();
            atb += a * *h;
        }
        let x = ata
            .lu()
            .solve(&atb)
            .ok_or("the reach does not fix a circle")?;
        Vector2::new(x.x, x.y)
    };
    for _ in 0..50 {
        let (mut jtj, mut jtr) = (nalgebra::Matrix2::zeros(), Vector2::zeros());
        for (_, d, h) in &rows {
            let to = insertion - c;
            let r = to.norm();
            let residual = c.dot(d) + r - h;
            let j = d - to / r;
            jtj += j * j.transpose();
            jtr += j * residual;
        }
        let step = jtj
            .lu()
            .solve(&(-jtr))
            .ok_or("the fit through the insertion is singular")?;
        c += step;
        if step.norm() < 1e-10 {
            break;
        }
    }
    let through = (insertion - c).norm();
    let (mut misfit, mut misfit_at) = (0.0_f64, 0.0);
    for (deg, d, h) in &rows {
        let off = (c.dot(d) + through - h).abs();
        if off > misfit {
            (misfit, misfit_at) = (off, *deg);
        }
    }
    let pick = |deg: f64| {
        rows.iter()
            .min_by(|a, b| (a.0 - deg).abs().total_cmp(&(b.0 - deg).abs()))
            .map(|row| (row.0, row.2))
    };
    let reach = [0.0, 30.0, 60.0, 90.0, 120.0]
        .into_iter()
        .filter_map(pick)
        .collect();
    Ok(Fitted {
        centre: inputs.elbow + axis * level + u * c.x + v * c.y,
        radius: through - INSIDE_INSERTION,
        misfit,
        misfit_at_deg: misfit_at,
        reach,
        vertices: middle.len(),
        tip_on_outline: tip_off,
        from_axis: c.norm(),
    })
}

/// The convex hull of points in a plane, anticlockwise (Andrew's monotone chain).
fn convex_hull(mut points: Vec<Vector2<f64>>) -> Vec<Vector2<f64>> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    points.dedup();
    if points.len() < 3 {
        return points;
    }
    let cross = |o: &Vector2<f64>, a: &Vector2<f64>, b: &Vector2<f64>| {
        (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
    };
    let mut hull: Vec<Vector2<f64>> = Vec::with_capacity(2 * points.len());
    for pass in 0..2 {
        let start = hull.len();
        let ordered: Box<dyn Iterator<Item = &Vector2<f64>>> = if pass == 0 {
            Box::new(points.iter())
        } else {
            Box::new(points.iter().rev())
        };
        for p in ordered {
            while hull.len() >= start + 2
                && cross(&hull[hull.len() - 2], &hull[hull.len() - 1], p) <= 0.0
            {
                hull.pop();
            }
            hull.push(*p);
        }
        hull.pop();
    }
    hull
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hull_of_a_square_with_a_point_inside_is_its_corners() {
        let points = vec![
            Vector2::new(0.0, 0.0),
            Vector2::new(1.0, 0.0),
            Vector2::new(1.0, 1.0),
            Vector2::new(0.0, 1.0),
            Vector2::new(0.5, 0.5),
        ];
        assert_eq!(convex_hull(points).len(), 4);
    }

    /// A bone whose back is a circle about a point off the axis, the
    /// insertion on it: the surface found passes through the insertion, its
    /// centre lies within a tendon's thickness of the bone's, and its reach
    /// is the bone's plus half the tendon within one and a half halves.
    #[test]
    fn a_round_olecranon_gives_a_circle_near_its_own_through_the_insertion() -> Result<(), String> {
        let (centre, r, half) = (Vector2::new(-0.012, 0.004), 0.010, 0.0034);
        let mut samples = Vec::new();
        for z in [-0.010, -0.005, 0.0, 0.005, 0.010] {
            for k in 0..360 {
                let a = f64::from(k).to_radians();
                samples.push(Vector3::new(
                    centre.x + r * a.cos(),
                    centre.y + r * a.sin(),
                    z,
                ));
            }
        }
        // the tip up the arm (+y), the insertion on the bone behind and below (200°)
        let tip = Vector3::new(centre.x, centre.y + r, 0.0);
        let at = 200.0_f64.to_radians();
        let insertion = Vector3::new(centre.x + r * at.cos(), centre.y + r * at.sin(), 0.0);
        let fitted = fit(&Inputs {
            samples: &samples,
            elbow: Vector3::zeros(),
            axis: Vector3::z(),
            along: Vector3::y(),
            tip,
            insertion,
            flexion_in_atlas: 0.0,
            range: (0.0, 2.3),
            tendon_width: 0.02,
            tendon_thickness: 2.0 * half,
            trochlea: 0.0,
        })?;
        let found = Vector2::new(fitted.centre.x, fitted.centre.y);
        let through = (Vector2::new(insertion.x, insertion.y) - found).norm();
        assert!((fitted.radius + INSIDE_INSERTION - through).abs() < 1e-12);
        assert!((found - centre).norm() < 2.0 * half, "{found:?}");
        assert!(fitted.misfit <= 1.5 * half, "{}", fitted.misfit);
        Ok(())
    }
}
