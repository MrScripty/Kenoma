//! A long bone's diaphysis as `bottlang2000` read it (joint round J27): a
//! line through the geometric centres of the shaft's sections.
//!
//! `bottlang2000` (read in full, p. 197) took "the longitudinal axis of the
//! humerus and ulna by fitting a line to the geometric center of the
//! diaphyseal shaft" on anteroposterior radiographs of arms "amputated at the
//! mid-humeral shaft". The rule here is the one
//! `tools/research/j27/axis_shaft.py` applies to the nine MULTIS donors and
//! the atlas: 2 mm sections square to the bone's principal axis between two
//! fractions of its length above its distal end, the centre of the outline
//! where each section's middle plane cuts the surface (the script averages
//! the surface points in the section; the atlas's long shaft triangles make
//! the outline the steadier reading here), and the principal line of those
//! centres, fitted twice (the second time square to the first fit). For
//! reports and tests; the model does not use it.

use biomech::geometry::mesh::TriangleMesh;
use nalgebra::{Matrix3, SymmetricEigen, Vector3};

/// The humerus's diaphysis: 30-50 % of its length above its distal end
/// (judged: in every bone of the MULTIS donors and the atlas the sections'
/// side-to-side width comes within about 10 % of the mid-shaft's by 28-32 %
/// of the length, so 30 % lies above the supracondylar flare; 50 % is where
/// Bottlang's arms were cut).
pub(super) const HUMERUS_WINDOW: [f64; 2] = [0.30, 0.50];

/// The ulna's diaphysis: 25-75 % of its length (judged: the shaft between
/// the coronoid's flare and the head's).
pub(super) const ULNA_WINDOW: [f64; 2] = [0.25, 0.75];

/// Section thickness, m.
const SECTION: f64 = 2e-3;

/// A section needs this many cut triangles to give a centre.
const LEAST_SEGMENTS: usize = 8;

/// The principal direction of weighted points (the largest eigenvector of
/// their weighted scatter) and their weighted mean.
fn principal(points: &[(Vector3<f64>, f64)]) -> Option<(Vector3<f64>, Vector3<f64>)> {
    let total: f64 = points.iter().map(|(_, w)| w).sum();
    if total <= 0.0 {
        return None;
    }
    let mean = points.iter().map(|(p, w)| p * *w).sum::<Vector3<f64>>() / total;
    let scatter = points.iter().fold(Matrix3::zeros(), |s, (p, w)| {
        let d = p - mean;
        s + d * d.transpose() * *w
    });
    let eigen = SymmetricEigen::new(scatter);
    let largest = eigen.eigenvalues.imax();
    Some((mean, eigen.eigenvectors.column(largest).into_owned()))
}

/// The centre of the section of `mesh` by the plane square to `axis` at
/// `level` along it: the length-weighted mean of the outline's segments.
/// `None` if the plane cuts fewer than [`LEAST_SEGMENTS`] triangles.
fn outline_centre(mesh: &TriangleMesh, axis: &Vector3<f64>, level: f64) -> Option<Vector3<f64>> {
    let (mut sum, mut total, mut segments) = (Vector3::zeros(), 0.0, 0);
    for i in 0..mesh.triangles().len() {
        let corners = mesh.triangle(i);
        let height = corners.map(|p| p.dot(axis) - level);
        let mut ends = Vec::with_capacity(2);
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            let (ha, hb) = (height[a], height[b]);
            if (ha < 0.0) != (hb < 0.0) {
                let t = ha / (ha - hb);
                ends.push(corners[a] + (corners[b] - corners[a]) * t);
            }
        }
        if let [p, q] = ends.as_slice() {
            let length = (q - p).norm();
            sum += (p + q) * (0.5 * length);
            total += length;
            segments += 1;
        }
    }
    (segments >= LEAST_SEGMENTS && total > 0.0).then(|| sum / total)
}

/// The diaphysis's line of `mesh`: a point on it (its centroids' mean) and
/// its unit direction pointing towards `distal`, between `window` fractions
/// of the bone's length above its distal end. `None` if too few sections
/// hold enough of the surface.
pub(super) fn line(
    mesh: &TriangleMesh,
    window: [f64; 2],
    distal: &Vector3<f64>,
) -> Option<(Vector3<f64>, Vector3<f64>)> {
    let pieces: Vec<(Vector3<f64>, f64)> = (0..mesh.triangles().len())
        .map(|i| {
            let [a, b, c] = mesh.triangle(i);
            ((a + b + c) / 3.0, 0.5 * (b - a).cross(&(c - a)).norm())
        })
        .collect();
    let (_, mut axis) = principal(&pieces)?;
    let toward = |a: Vector3<f64>| if a.dot(distal) < 0.0 { -a } else { a };
    axis = toward(axis);
    let mut fitted = None;
    for _ in 0..2 {
        let along: Vec<f64> = pieces.iter().map(|(p, _)| p.dot(&axis)).collect();
        let end = along.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let start = along.iter().copied().fold(f64::INFINITY, f64::min);
        let length = end - start;
        let (from, to) = (end - window[1] * length, end - window[0] * length);
        let count = ((to - from) / SECTION).floor() as usize;
        let mut centroids = Vec::new();
        for k in 0..count {
            let level = from + (k as f64 + 0.5) * SECTION;
            if let Some(centre) = outline_centre(mesh, &axis, level) {
                centroids.push((centre, 1.0));
            }
        }
        if centroids.len() < 3 {
            return None;
        }
        let (mean, direction) = principal(&centroids)?;
        axis = toward(direction);
        fitted = Some((mean, axis));
    }
    fitted
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A straight tube along a tilted direction, with a wide end: its
    /// diaphysis's line is the tube's axis, whatever the flare.
    #[test]
    fn a_tilted_tube_with_a_flared_end_gives_its_own_axis() -> Result<(), String> {
        let axis = Vector3::new(0.1, -1.0, 0.05).normalize();
        let across = axis.cross(&Vector3::x()).normalize();
        let other = axis.cross(&across);
        let (rings, around) = (300, 24);
        let mut vertices = Vec::new();
        for i in 0..rings {
            let s = i as f64 * 1e-3;
            // the distal 40 mm flares to three times the radius
            let radius = 10e-3
                * if s > 0.26 {
                    1.0 + 2.0 * (s - 0.26) / 0.04
                } else {
                    1.0
                };
            for j in 0..around {
                let t = std::f64::consts::TAU * j as f64 / around as f64;
                vertices.push(axis * s + (across * t.cos() + other * t.sin()) * radius);
            }
        }
        let mut triangles = Vec::new();
        for i in 0..rings - 1 {
            for j in 0..around {
                let a = (i * around + j) as u32;
                let b = (i * around + (j + 1) % around) as u32;
                let c = ((i + 1) * around + j) as u32;
                let d = ((i + 1) * around + (j + 1) % around) as u32;
                triangles.extend([[a, b, c], [b, d, c]]);
            }
        }
        let mesh = TriangleMesh::new(vertices, triangles).map_err(|e| e.to_string())?;
        let (point, found) = line(&mesh, HUMERUS_WINDOW, &axis).ok_or("no line")?;
        assert!(found.angle(&axis).to_degrees() < 0.1, "{found}");
        let off = point - axis * point.dot(&axis);
        assert!(off.norm() < 1e-4, "{off}");
        Ok(())
    }
}
