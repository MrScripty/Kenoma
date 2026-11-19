//! Shoulder round 3: the scapulothoracic gliding surface.
//!
//! The scapula slides over the back of the rib cage on serratus anterior and
//! subscapularis, through two bursae (R18c section 4.3). Shoulder models
//! represent the plane as an ellipsoid fixed to the thorax (`seth2016`:
//! fitted to each subject's ribs, axes along the thorax's). Here it is
//! fitted to the outer surface of the atlas's right ribs:
//!
//! - **The outer surface.** The rib vertices are binned by height (10 mm)
//!   and by bearing about the thorax's long axis through the cage's middle
//!   (5°); in each bin the vertex furthest from that axis is kept.
//! - **The part that glides.** Only bearings from 45° to 170° from forward
//!   (chosen): the lateral and posterolateral wall that serratus anterior
//!   covers and the scapula lies over (the serratus lines run from 69° to
//!   136°). An ellipsoid cannot follow the flat front of the cage and the
//!   gutter beside the spine as well; over the whole half cage its RMS
//!   residual is a quarter larger.
//! - **The fit.** The ellipsoid with axes along the thorax's forward, up and
//!   right axes and its centre on the midline, by linear least squares on
//!   `A f² + B u² + C r² + D f + E u = 1` (thorax coordinates from the
//!   incisura jugularis). Only the right ribs are drawn in the arm's
//!   selection, so the centre is held to the midline.
//! - **The envelope.** A path wrapped on the least-squares surface would
//!   pass inside the ribs wherever they stand out of it, so the surface is
//!   then enlarged about its centre until 95 per cent of the outer points
//!   lie within it (chosen; the residual spread is mostly the ribs and the
//!   gaps between them).
//! - **What uses it.** Serratus anterior passes round the elliptic cylinder
//!   that is the surface's horizontal section at the muscle's level
//!   (`girdle_muscles.rs`), in place of round 2's circle fitted to the rib
//!   vertices, which lay inside the ribs where the cage is flatter. The
//!   scapula's inferior angle and the root of its spine (AI, TS) are
//!   checked against it over the rhythm (`atlas_shoulder.rs`).

use nalgebra::{Matrix3, Matrix5, Vector3, Vector5};

/// The fitted ellipsoid.
#[derive(Clone, Debug)]
pub struct Gliding {
    pub centre: Vector3<f64>,
    /// Columns: the thorax's forward, up and right axes.
    pub axes: Matrix3<f64>,
    /// Semi-axes along those.
    pub radii: Vector3<f64>,
    /// How many outer-surface points it was fitted to, and their RMS and
    /// largest radial distance from the least-squares surface.
    pub points: usize,
    /// The factor the least-squares surface was enlarged by (the envelope).
    pub enlarged: f64,
    pub rms: f64,
    pub largest: f64,
}

impl Gliding {
    /// How far `point` lies outside the surface along the line from the
    /// centre (negative inside).
    pub fn radial_distance(&self, point: &Vector3<f64>) -> f64 {
        let r = point - self.centre;
        let rho = (0..3)
            .map(|k| (r.dot(&self.axes.column(k)) / self.radii[k]).powi(2))
            .sum::<f64>()
            .sqrt();
        r.norm() * (1.0 - 1.0 / rho)
    }

    /// The horizontal section at the height of `level`: the centre of the
    /// ellipse (on the surface's vertical axis at that height) and its
    /// semi-axes along the forward and right axes; `None` above or below
    /// the surface.
    pub fn section(&self, level: &Vector3<f64>) -> Option<(Vector3<f64>, f64, f64)> {
        let up = self.axes.column(1).into_owned();
        let height = (level - self.centre).dot(&up);
        let k = 1.0 - (height / self.radii[1]).powi(2);
        (k > 0.0).then(|| {
            let k = k.sqrt();
            (
                self.centre + up * height,
                self.radii[0] * k,
                self.radii[2] * k,
            )
        })
    }
}

/// The bearings from forward, about the cage's long axis, of the part of
/// the cage the surface is fitted to (degrees; chosen, see above).
pub const BEARINGS: (f64, f64) = (45.0, 170.0);

/// Fits the gliding surface to the rib vertices `ribs` (world), with the
/// thorax's axes `thorax` (columns forward, up, right) and the incisura
/// jugularis `ij` on the midline.
pub fn fit(ribs: &[Vector3<f64>], thorax: &Matrix3<f64>, ij: &Vector3<f64>) -> Option<Gliding> {
    let local = |v: &Vector3<f64>| thorax.transpose() * (v - ij);
    let points: Vec<Vector3<f64>> = ribs.iter().map(local).collect();
    // The cage's middle, front to back, on the midline.
    let forward_middle = points.iter().map(|p| p.x).sum::<f64>() / points.len() as f64;
    let mut outer: std::collections::BTreeMap<(i64, i64), Vector3<f64>> = Default::default();
    for p in &points {
        let (f, r) = (p.x - forward_middle, p.z);
        let bearing = r.atan2(f).to_degrees();
        if !(BEARINGS.0..=BEARINGS.1).contains(&bearing) {
            continue;
        }
        let bin = ((p.y / 0.010).floor() as i64, (bearing / 5.0).floor() as i64);
        let out = f.hypot(r);
        let keep = outer
            .get(&bin)
            .is_none_or(|q| (q.x - forward_middle).hypot(q.z) < out);
        if keep {
            outer.insert(bin, *p);
        }
    }
    // Fitted about a point inside the cage (the outer points' middle,
    // brought to the midline), so that the equation's constant is positive.
    let kept: Vec<Vector3<f64>> = outer.into_values().collect();
    let inside = kept.iter().sum::<Vector3<f64>>() / kept.len() as f64;
    let inside = Vector3::new(inside.x, inside.y, 0.0);
    let sample: Vec<Vector3<f64>> = kept.iter().map(|p| p - inside).collect();
    let mut m = Matrix5::<f64>::zeros();
    let mut rhs = Vector5::<f64>::zeros();
    for p in &sample {
        let row = Vector5::new(p.x * p.x, p.y * p.y, p.z * p.z, p.x, p.y);
        m += row * row.transpose();
        rhs += row;
    }
    let c = m.lu().solve(&rhs)?;
    let (a, b, cc, d, e) = (c[0], c[1], c[2], c[3], c[4]);
    if a <= 0.0 || b <= 0.0 || cc <= 0.0 {
        return None;
    }
    let (f0, u0) = (-d / (2.0 * a), -e / (2.0 * b));
    let scale = 1.0 + d * d / (4.0 * a) + e * e / (4.0 * b);
    let radii = Vector3::new((scale / a).sqrt(), (scale / b).sqrt(), (scale / cc).sqrt());
    let centre = ij + thorax * (inside + Vector3::new(f0, u0, 0.0));
    let mut gliding = Gliding {
        centre,
        axes: *thorax,
        radii,
        points: sample.len(),
        enlarged: 1.0,
        rms: 0.0,
        largest: 0.0,
    };
    let world: Vec<Vector3<f64>> = sample.iter().map(|p| ij + thorax * (inside + p)).collect();
    let distances: Vec<f64> = world.iter().map(|p| gliding.radial_distance(p)).collect();
    gliding.rms = (distances.iter().map(|d| d * d).sum::<f64>() / distances.len() as f64).sqrt();
    gliding.largest = distances.iter().map(|d| d.abs()).fold(0.0, f64::max);
    // The envelope: 95 per cent of the outer points within it.
    let mut rho: Vec<f64> = world
        .iter()
        .map(|p| {
            let r = p - gliding.centre;
            (0..3)
                .map(|k| (r.dot(&gliding.axes.column(k)) / gliding.radii[k]).powi(2))
                .sum::<f64>()
                .sqrt()
        })
        .collect();
    rho.sort_by(f64::total_cmp);
    let at = ((rho.len() as f64 * 0.95).ceil() as usize).clamp(1, rho.len()) - 1;
    gliding.enlarged = rho[at].max(1.0);
    gliding.radii *= gliding.enlarged;
    Some(gliding)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fit_recovers_an_ellipsoid_on_the_midline() {
        // Points on the right half of a known ellipsoid, as a rib cage's
        // outer surface would give them.
        let thorax = Matrix3::identity();
        let ij = Vector3::new(0.0, 0.0, 0.0);
        let (centre, radii) = (
            Vector3::new(-0.08, -0.12, 0.0),
            Vector3::new(0.09, 0.16, 0.12),
        );
        let mut points = Vec::new();
        for i in 1..30 {
            for j in 0..36 {
                let polar = std::f64::consts::PI * f64::from(i) / 30.0;
                let bearing = std::f64::consts::PI * f64::from(j) / 35.0;
                points.push(
                    centre
                        + Vector3::new(
                            radii.x * polar.sin() * bearing.cos(),
                            radii.y * polar.cos(),
                            radii.z * polar.sin() * bearing.sin(),
                        ),
                );
            }
        }
        let Some(found) = fit(&points, &thorax, &ij) else {
            panic!("points on an ellipsoid fit one");
        };
        assert!((found.centre - centre).norm() < 1e-9, "{}", found.centre);
        assert!((found.radii - radii).norm() < 1e-9, "{}", found.radii);
        assert!(found.rms < 1e-9);
    }
}
