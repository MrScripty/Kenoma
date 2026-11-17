//! A muscle as a stack of cross-sections along a straight axis, and the
//! swept shape fitted to them.
//!
//! **Slicing.** The surface is cut into slabs of equal thickness along the
//! x axis, covering its whole length, and each slab is represented by the
//! section through its middle ([`slice_along_x`]). Of each section the
//! largest outline is kept. From the centre of that outline (the centroid
//! of the area it encloses) `rays` equally spaced rays are cast; each
//! ray's radius is the distance to the farthest point where it crosses the
//! outline. A section is star-shaped about its centre when every ray
//! crosses the outline exactly once; where a ray crosses it three times, or
//! not at all (a crescent whose centre lies outside it), a radius does not
//! describe the section, and the section is flagged.
//!
//! **Cavalieri's rule.** The volume of a body is the integral of its
//! cross-sectional area along any line, `V = ∫ A(s) ds`, the sections taken
//! square to that line (proved in `proofs/Kenoma/Shape.lean`,
//! `cavalieri_volume`). On slabs of thickness `Δs` represented by their
//! middle sections it becomes `V ≈ Σ A(sᵢ) Δs`, the midpoint rule.
//!
//! **The swept shape** ([`SweptShape::fit`]). Each section's radii are
//! fitted with `K` harmonics ([`super::fourier`]); each of the `2K + 1`
//! coefficients, and the two coordinates of the centre, is then fitted
//! along the length with a clamped cubic B-spline of `n` control values
//! ([`super::spline`]). The shape is fixed by `(2K + 3) n` numbers.

use nalgebra::Vector3;

use super::fourier::{ray_angle, FourierSection};
use super::spline::ClampedCubic;
use super::ShapeError;
use crate::geometry::mesh::TriangleMesh;
use crate::geometry::section::plane_section;

/// One section of a sliced surface.
#[derive(Clone, Debug, PartialEq)]
pub struct Section {
    /// Position along the axis, in metres.
    pub at: f64,
    /// Centre of the largest outline's area, `(y, z)`, in metres.
    pub centre: [f64; 2],
    /// The farthest crossing of each ray from the centre, in metres.
    pub radii: Vec<f64>,
    /// Whether every ray crossed the outline exactly once.
    pub star_shaped: bool,
    /// Area enclosed by the largest outline, in square metres.
    pub outline_area: f64,
    /// Area of the whole cut, every outline counted, in square metres.
    pub cut_area: f64,
    /// The largest outline, `(y, z)` points in order.
    pub outline: Vec<[f64; 2]>,
}

/// A surface cut into slabs of equal thickness along x.
#[derive(Clone, Debug, PartialEq)]
pub struct Slices {
    /// Smallest x of the surface, in metres.
    pub start: f64,
    /// Extent of the surface along x, in metres.
    pub length: f64,
    /// Thickness of each slab, in metres.
    pub thickness: f64,
    /// Number of rays per section.
    pub rays: usize,
    /// The middle section of each slab, in order along x.
    pub sections: Vec<Section>,
}

impl Slices {
    /// Cavalieri's midpoint sum of the whole cuts: `Σ A(sᵢ) Δs`.
    pub fn midpoint_volume(&self) -> f64 {
        self.sections.iter().map(|s| s.cut_area).sum::<f64>() * self.thickness
    }

    /// The number of sections that are not star-shaped about their centre.
    pub fn not_star_shaped(&self) -> usize {
        self.sections.iter().filter(|s| !s.star_shaped).count()
    }

    /// Where along the axis the largest whole cut lies, as a fraction of
    /// the length from the start.
    pub fn place_of_largest(&self) -> f64 {
        self.sections
            .iter()
            .fold(None::<&Section>, |best, s| match best {
                Some(b) if b.cut_area >= s.cut_area => Some(b),
                _ => Some(s),
            })
            .map_or(0.0, |s| (s.at - self.start) / self.length)
    }
}

/// Signed area and centroid of a closed polygon in the plane.
fn polygon_area_centroid(points: &[[f64; 2]]) -> (f64, [f64; 2]) {
    let Some(first) = points.first() else {
        return (0.0, [0.0, 0.0]);
    };
    let (mut twice, mut cy, mut cz) = (0.0, 0.0, 0.0);
    for (i, p) in points.iter().enumerate() {
        let q = points.get(i + 1).unwrap_or(first);
        let (py, pz) = (p[0] - first[0], p[1] - first[1]);
        let (qy, qz) = (q[0] - first[0], q[1] - first[1]);
        let cross = py * qz - qy * pz;
        twice += cross;
        cy += (py + qy) * cross;
        cz += (pz + qz) * cross;
    }
    if twice.abs() < f64::MIN_POSITIVE {
        return (0.0, *first);
    }
    (
        0.5 * twice,
        [first[0] + cy / (3.0 * twice), first[1] + cz / (3.0 * twice)],
    )
}

/// Distances along the ray from `centre` in direction `(dy, dz)` at which
/// it crosses the closed polygon `points`.
fn crossings(points: &[[f64; 2]], centre: [f64; 2], direction: [f64; 2]) -> Vec<f64> {
    let mut found = Vec::new();
    let Some(first) = points.first() else {
        return found;
    };
    for (i, p) in points.iter().enumerate() {
        let q = points.get(i + 1).unwrap_or(first);
        let edge = [q[0] - p[0], q[1] - p[1]];
        let denominator = direction[0] * edge[1] - direction[1] * edge[0];
        if denominator.abs() < 1e-300 {
            continue;
        }
        let w = [p[0] - centre[0], p[1] - centre[1]];
        let t = (w[0] * edge[1] - w[1] * edge[0]) / denominator;
        let along = (w[0] * direction[1] - w[1] * direction[0]) / denominator;
        // A ray through a corner of the outline meets both edges there;
        // the edges are taken slightly long so that rounding cannot miss
        // both, and the double crossing is merged below.
        if t > 0.0 && (-SLACK..=1.0 + SLACK).contains(&along) {
            found.push(t);
        }
    }
    found.sort_by(f64::total_cmp);
    found.dedup_by(|a, b| (*a - *b).abs() <= SAME_POINT);
    found
}

/// How far past its ends an edge of an outline is taken when a ray is
/// crossed with it, as a fraction of its length.
const SLACK: f64 = 1e-9;
/// Crossings of one ray closer than this, in metres, are one crossing.
const SAME_POINT: f64 = 1e-9;

/// Cuts `mesh` into `round(length / slab)` slabs of equal thickness along
/// x and measures the middle section of each with `rays` rays; see the
/// module description.
pub fn slice_along_x(mesh: &TriangleMesh, slab: f64, rays: usize) -> Result<Slices, ShapeError> {
    if !(slab.is_finite() && slab > 0.0) {
        return Err(ShapeError::NotFinite("the slab thickness"));
    }
    if rays < 3 {
        return Err(ShapeError::TooFewRays { rays, harmonics: 1 });
    }
    let bounds = mesh.bounds().ok_or(ShapeError::NoLength)?;
    let (start, length) = (bounds.min.x, bounds.max.x - bounds.min.x);
    if length.is_nan() || length <= 0.0 {
        return Err(ShapeError::NoLength);
    }
    let count = ((length / slab).round() as usize).max(1);
    let thickness = length / count as f64;
    let mut sections = Vec::with_capacity(count);
    for i in 0..count {
        let at = start + (i as f64 + 0.5) * thickness;
        let cut = plane_section(mesh, &Vector3::new(at, 0.0, 0.0), &Vector3::x())
            .map_err(|e| ShapeError::Geometry(e.to_string()))?;
        let mut best: Option<(f64, Vec<[f64; 2]>)> = None;
        for outline in &cut.outlines {
            let points: Vec<[f64; 2]> = outline.iter().map(|p| [p.y, p.z]).collect();
            let (area, _) = polygon_area_centroid(&points);
            if best.as_ref().is_none_or(|(a, _)| area.abs() > *a) {
                best = Some((area.abs(), points));
            }
        }
        let (outline_area, outline) = best.ok_or(ShapeError::EmptySection { at })?;
        let (_, centre) = polygon_area_centroid(&outline);
        let mut star_shaped = true;
        let radii = (0..rays)
            .map(|j| {
                let theta = ray_angle(j, rays);
                let hits = crossings(&outline, centre, [theta.cos(), theta.sin()]);
                if hits.len() != 1 {
                    star_shaped = false;
                }
                hits.into_iter().fold(0.0, f64::max)
            })
            .collect();
        sections.push(Section {
            at,
            centre,
            radii,
            star_shaped,
            outline_area,
            cut_area: cut.signed_area.abs(),
            outline,
        });
    }
    Ok(Slices {
        start,
        length,
        thickness,
        rays,
        sections,
    })
}

/// A swept shape: a straight axis along x, a centre `(y, z)` and a Fourier
/// section at each place along it, every number carried by a clamped cubic
/// B-spline over the length.
#[derive(Clone, Debug, PartialEq)]
pub struct SweptShape {
    /// Smallest x of the shape, in metres.
    pub start: f64,
    /// Length along x, in metres.
    pub length: f64,
    spline: ClampedCubic,
    harmonics: usize,
    /// Control values of the centre's y and z.
    centre: [Vec<f64>; 2],
    /// Control values of each Fourier coefficient, in the order of
    /// [`FourierSection::coefficients`].
    coefficients: Vec<Vec<f64>>,
}

impl SweptShape {
    /// Fits `harmonics` harmonics to each section of `slices` and `controls`
    /// spline control values along the length; see the module description.
    pub fn fit(slices: &Slices, harmonics: usize, controls: usize) -> Result<Self, ShapeError> {
        let spline = ClampedCubic::new(controls)?;
        let at: Vec<f64> = slices
            .sections
            .iter()
            .map(|s| (s.at - slices.start) / slices.length)
            .collect();
        let fitted = slices
            .sections
            .iter()
            .map(|s| FourierSection::fit(&s.radii, harmonics))
            .collect::<Result<Vec<_>, _>>()?;
        let columns = 2 * harmonics + 1;
        let mut coefficients = Vec::with_capacity(columns);
        for column in 0..columns {
            let values: Vec<f64> = fitted
                .iter()
                .map(|f| f.coefficients().get(column).copied().unwrap_or(0.0))
                .collect();
            coefficients.push(spline.fit(&at, &values)?);
        }
        let centre_y: Vec<f64> = slices.sections.iter().map(|s| s.centre[0]).collect();
        let centre_z: Vec<f64> = slices.sections.iter().map(|s| s.centre[1]).collect();
        Ok(Self {
            start: slices.start,
            length: slices.length,
            harmonics,
            centre: [spline.fit(&at, &centre_y)?, spline.fit(&at, &centre_z)?],
            coefficients,
            spline,
        })
    }

    /// The number of harmonics of each section.
    pub fn harmonics(&self) -> usize {
        self.harmonics
    }

    /// The spline control values along the length.
    pub fn controls(&self) -> usize {
        self.spline.controls()
    }

    /// How many numbers fix the shape: `(2K + 1)` coefficients and two
    /// centre coordinates, each with `n` control values.
    pub fn numbers(&self) -> usize {
        (2 * self.harmonics + 3) * self.spline.controls()
    }

    /// The centre and section at `x`.
    pub fn section_at(&self, x: f64) -> ([f64; 2], FourierSection) {
        let t = (x - self.start) / self.length;
        let basis = self.spline.basis(t);
        let value =
            |control: &[f64]| -> f64 { basis.iter().zip(control).map(|(w, c)| w * c).sum() };
        let coefficients: Vec<f64> = self.coefficients.iter().map(|c| value(c)).collect();
        (
            [value(&self.centre[0]), value(&self.centre[1])],
            FourierSection::from_coefficients(&coefficients),
        )
    }

    /// Cavalieri's midpoint sum of the fitted sections' areas at the
    /// stations of `slices`.
    pub fn midpoint_volume(&self, slices: &Slices) -> f64 {
        slices
            .sections
            .iter()
            .map(|s| self.section_at(s.at).1.area())
            .sum::<f64>()
            * slices.thickness
    }

    /// For each section and ray, the distance between the measured point
    /// (the section's centre plus its radius along the ray) and the fitted
    /// one (the fitted centre plus the fitted radius along the same
    /// direction), in metres.
    pub fn errors(&self, slices: &Slices) -> Vec<Vec<f64>> {
        slices
            .sections
            .iter()
            .map(|s| {
                let (centre, section) = self.section_at(s.at);
                s.radii
                    .iter()
                    .enumerate()
                    .map(|(j, r)| {
                        let theta = ray_angle(j, slices.rays);
                        let (c, d) = (theta.cos(), theta.sin());
                        let fitted = section.radius(theta);
                        let dy = s.centre[0] + r * c - centre[0] - fitted * c;
                        let dz = s.centre[1] + r * d - centre[1] - fitted * d;
                        dy.hypot(dz)
                    })
                    .collect()
            })
            .collect()
    }

    /// The fitted surface: a ring of `rays` points at each section of
    /// `slices`, closed at each end by a fan to the centre at the shape's two
    /// ends ([`ring_surface`]).
    pub fn surface(&self, slices: &Slices) -> Result<TriangleMesh, ShapeError> {
        let stations: Vec<Station> = slices
            .sections
            .iter()
            .map(|s| {
                let (centre, section) = self.section_at(s.at);
                (s.at, centre, section)
            })
            .collect();
        let end_point = |x: f64| {
            let (centre, _) = self.section_at(x);
            Vector3::new(x, centre[0], centre[1])
        };
        ring_surface(
            &stations,
            slices.rays,
            [end_point(self.start), end_point(self.start + self.length)],
        )
    }
}

/// A place along the axis, the centre `(y, z)` of the section there, and
/// the section.
pub type Station = (f64, [f64; 2], FourierSection);

/// The closed surface through a ring of `rays` points at each station
/// (negative radii held at zero), closed at each end by a fan to the point
/// `ends[0]` before the first ring and `ends[1]` after the last, facing
/// outwards. Vertex `i·rays + j` is ray `j` of station `i`; the last two
/// vertices are the end points.
pub fn ring_surface(
    stations: &[Station],
    rays: usize,
    ends: [Vector3<f64>; 2],
) -> Result<TriangleMesh, ShapeError> {
    if rays < 3 || stations.is_empty() {
        return Err(ShapeError::TooFewRays { rays, harmonics: 1 });
    }
    let mut vertices = Vec::with_capacity(stations.len() * rays + 2);
    for (at, centre, section) in stations {
        for j in 0..rays {
            let theta = ray_angle(j, rays);
            let r = section.radius(theta).max(0.0);
            vertices.push(Vector3::new(
                *at,
                centre[0] + r * theta.cos(),
                centre[1] + r * theta.sin(),
            ));
        }
    }
    let (first, last) = (vertices.len() as u32, vertices.len() as u32 + 1);
    vertices.extend(ends);
    let ring = |i: usize, j: usize| (i * rays + j % rays) as u32;
    let rings = stations.len();
    let mut triangles = Vec::new();
    for i in 0..rings - 1 {
        for j in 0..rays {
            triangles.push([ring(i, j), ring(i + 1, j), ring(i + 1, j + 1)]);
            triangles.push([ring(i, j), ring(i + 1, j + 1), ring(i, j + 1)]);
        }
    }
    for j in 0..rays {
        triangles.push([first, ring(0, j), ring(0, j + 1)]);
        triangles.push([last, ring(rings - 1, j + 1), ring(rings - 1, j)]);
    }
    let mesh =
        TriangleMesh::new(vertices, triangles).map_err(|e| ShapeError::Geometry(e.to_string()))?;
    Ok(if mesh.signed_volume() < 0.0 {
        mesh.flipped()
    } else {
        mesh
    })
}

/// The root mean square of every number in `errors`.
pub fn root_mean_square(errors: &[Vec<f64>]) -> f64 {
    let (sum, count) = errors
        .iter()
        .flatten()
        .fold((0.0, 0usize), |(s, n), e| (s + e * e, n + 1));
    if count == 0 {
        0.0
    } else {
        (sum / count as f64).sqrt()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An elliptic cylinder 0.1 m long along x, semi-axes `a` (y) and `b` (z),
    /// as a prism through 96 points of its outline.
    fn elliptic_cylinder(a: f64, b: f64) -> Result<TriangleMesh, ShapeError> {
        let around = 96;
        let radii: Vec<f64> = (0..around)
            .map(|j| {
                let t = ray_angle(j, around);
                a * b / ((b * t.cos()).powi(2) + (a * t.sin()).powi(2)).sqrt()
            })
            .collect();
        let section = FourierSection::fit(&radii, 47)?;
        let stations = [
            (0.0, [0.0, 0.0], section.clone()),
            (0.1, [0.0, 0.0], section),
        ];
        ring_surface(
            &stations,
            around,
            [Vector3::zeros(), Vector3::new(0.1, 0.0, 0.0)],
        )
    }

    #[test]
    fn a_cylinder_is_sliced_and_fitted() -> Result<(), ShapeError> {
        let mesh = elliptic_cylinder(0.012, 0.008)?;
        let slices = slice_along_x(&mesh, 0.005, 72)?;
        assert_eq!(slices.sections.len(), 20);
        assert_eq!(slices.not_star_shaped(), 0);
        // Cavalieri's sum equals the enclosed volume of a prism exactly.
        let volume = mesh.signed_volume();
        assert!((slices.midpoint_volume() / volume - 1.0).abs() < 1e-9);
        let shape = SweptShape::fit(&slices, 6, 4)?;
        assert_eq!(shape.numbers(), 15 * 4);
        let rms = root_mean_square(&shape.errors(&slices));
        assert!(rms < 2e-4, "{rms}");
        Ok(())
    }
}
