//! A long bone's sections: where planes at right angles to its long axis cut
//! its surface, and how stiff each hollow section is.
//!
//! The method is R18f's (`tools/research/r18f/bone_geometry.py` and
//! `r18f_bones.py`), so that the numbers can be checked against that
//! report:
//!
//! - the long axis is the axis of least rotational inertia of the closed
//!   surface filled at uniform density;
//! - a section's area and perimeter are summed over every closed curve of
//!   the cut with more than three corners; its centre and second moments are
//!   those of the largest curve;
//! - the frame of a section is `e1`, the world's forward direction (x) made
//!   square to the axis, and `e2 = axis × e1`;
//! - the cortex is a wall of thickness `t` inside the outline: its area is
//!   `A_c = P t − π t²` (at most the whole area), and with
//!   `s = √(1 − A_c / A)` the hollow section's second moments are the solid
//!   outline's times `1 − s⁴` (exact for a circular tube);
//! - the wall is `t_shaft` over the diaphysis, 20–80 % of the bone's length
//!   (`drew2019`'s range), tapers linearly over the next 10 % of length to
//!   `t_end`, and is `t_end` beyond (R18f, judgement);
//! - Bredt's torsion constant of a thin closed tube is `4 A_m² t / P_m`, with
//!   the mid-wall outline the outer one scaled by `(1 + s) / 2`.

use nalgebra::{Matrix2, Matrix3, Vector2, Vector3};

use super::BoneError;
use crate::geometry::mesh::TriangleMesh;
use crate::geometry::section::plane_section;
use crate::inertia::{combine, principal, MassProperties};

/// Volume, centroid and rotational inertia per unit density of a closed,
/// outward-oriented surface filled solid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    pub volume: f64,
    pub centroid: Vector3<f64>,
    /// About the centroid, per unit density (m⁵ for a mesh in metres).
    pub inertia: Matrix3<f64>,
}

/// The solid enclosed by `mesh`, by signed tetrahedra from one of its
/// vertices (exact for a closed, consistently oriented polyhedron).
pub fn solid(mesh: &TriangleMesh) -> Result<Solid, BoneError> {
    if !mesh.topology().is_closed_and_oriented() {
        return Err(BoneError::OpenSurface);
    }
    let reference = mesh
        .vertices()
        .first()
        .copied()
        .unwrap_or_else(Vector3::zeros);
    let mut volume = 0.0;
    let mut first = Vector3::zeros();
    let mut second = Matrix3::zeros();
    for index in 0..mesh.triangles().len() {
        let [a, b, d] = mesh.triangle(index).map(|corner| corner - reference);
        let dv = a.dot(&b.cross(&d)) / 6.0;
        volume += dv;
        let sum = a + b + d;
        first += sum * (dv / 4.0);
        second +=
            (a * a.transpose() + b * b.transpose() + d * d.transpose() + sum * sum.transpose())
                * (dv / 20.0);
    }
    if !(volume.is_finite() && volume > 0.0) {
        return Err(BoneError::NoVolume);
    }
    let centre = first / volume;
    let spread = second - centre * centre.transpose() * volume;
    let inertia = Matrix3::identity() * spread.trace() - spread;
    Ok(Solid {
        volume,
        centroid: reference + centre,
        inertia,
    })
}

/// The cortical wall of a long bone (R18f section 1.3; bone round 2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wall {
    /// Mean wall thickness over the diaphysis, metres.
    pub shaft: f64,
    /// Thickness of the shell round the trabecular ends, metres.
    pub end: f64,
    /// How the wall varies along the diaphysis: points `(fraction of the
    /// bone's length from its proximal end, thickness over the diaphysis's
    /// mean)`, in increasing order of fraction. The thickness between points
    /// is linear, and flat beyond the first and last. `None` is a uniform
    /// wall, as R18f had.
    pub profile: Option<&'static [(f64, f64)]>,
}

impl Wall {
    /// The diaphysis as fractions of the bone's length.
    pub const DIAPHYSIS: [f64; 2] = [0.2, 0.8];
    /// Length over which the wall tapers from shaft to end, as a fraction.
    pub const TAPER: f64 = 0.1;

    /// A wall of the same thickness all along the diaphysis.
    pub const fn uniform(shaft: f64, end: f64) -> Self {
        Self {
            shaft,
            end,
            profile: None,
        }
    }

    /// The profile's factor at `fraction`, 1 without a profile.
    fn shape(&self, fraction: f64) -> f64 {
        let Some(points) = self.profile else {
            return 1.0;
        };
        let (Some(first), Some(last)) = (points.first(), points.last()) else {
            return 1.0;
        };
        if fraction <= first.0 {
            return first.1;
        }
        if fraction >= last.0 {
            return last.1;
        }
        points
            .windows(2)
            .find_map(|pair| {
                let [(x0, y0), (x1, y1)] = [pair[0], pair[1]];
                (x0 <= fraction && fraction <= x1 && x1 > x0)
                    .then(|| y0 + (y1 - y0) * (fraction - x0) / (x1 - x0))
            })
            .unwrap_or(1.0)
    }

    /// Thickness at `fraction` of the bone's length from its proximal end.
    pub fn thickness(&self, fraction: f64) -> f64 {
        let [low, high] = Self::DIAPHYSIS;
        let shaft = |at: f64| self.shaft * self.shape(at);
        if (low..=high).contains(&fraction) {
            shaft(fraction)
        } else if low - Self::TAPER < fraction && fraction < low {
            self.end + (shaft(low) - self.end) * (fraction - (low - Self::TAPER)) / Self::TAPER
        } else if high < fraction && fraction < high + Self::TAPER {
            self.end + (shaft(high) - self.end) * ((high + Self::TAPER) - fraction) / Self::TAPER
        } else {
            self.end
        }
    }
}

/// One closed curve of a cut, in the section's own plane coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Curve {
    area: f64,
    perimeter: f64,
    centroid: Vector2<f64>,
    /// `[[∫x², ∫xy], [∫xy, ∫y²]]` about the centroid.
    moment: Matrix2<f64>,
}

/// Area, perimeter, centroid and second moments of a closed polygon, either
/// way round.
fn curve(points: &[Vector2<f64>]) -> Option<Curve> {
    let count = points.len();
    if count < 3 {
        return None;
    }
    let (mut area, mut perimeter) = (0.0, 0.0);
    let mut centroid = Vector2::zeros();
    let (mut xx, mut yy, mut xy) = (0.0, 0.0, 0.0);
    for index in 0..count {
        let p = points[index];
        let q = points[(index + 1) % count];
        let cross = p.x * q.y - q.x * p.y;
        area += cross;
        centroid += (p + q) * cross;
        xx += (p.x * p.x + p.x * q.x + q.x * q.x) * cross;
        yy += (p.y * p.y + p.y * q.y + q.y * q.y) * cross;
        xy += (p.x * q.y + 2.0 * p.x * p.y + 2.0 * q.x * q.y + q.x * p.y) * cross;
        perimeter += (q - p).norm();
    }
    area *= 0.5;
    if area.abs() <= f64::MIN_POSITIVE {
        return None;
    }
    centroid /= 6.0 * area;
    let sign = area.signum();
    let xx = sign * (xx / 12.0 - area * centroid.x * centroid.x);
    let yy = sign * (yy / 12.0 - area * centroid.y * centroid.y);
    let xy = sign * (xy / 24.0 - area * centroid.x * centroid.y);
    Some(Curve {
        area: area.abs(),
        perimeter,
        centroid,
        moment: Matrix2::new(xx, xy, xy, yy),
    })
}

/// How the shaft is twisted: which torsion constant is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Torsion {
    /// Bredt's thin-walled closed tube, `4 A_m² t / P_m`: the softer value.
    Bredt,
    /// The hollow section's polar moment, `(I_1 + I_2)(1 − s⁴)`: the stiffer.
    Polar,
}

/// One bone's hollow section at a station.
#[derive(Clone, Debug, PartialEq)]
pub struct BoneSection {
    /// Where along the bone's own length the cut is, 0 at its proximal end.
    pub fraction: f64,
    /// Area inside the outline (cortex and marrow), m².
    pub area: f64,
    /// Length of the outline, m.
    pub perimeter: f64,
    /// Centre of the largest curve of the cut, in the mesh's frame.
    pub centre: Vector3<f64>,
    /// Second moments of the solid outline about `centre`, in the section
    /// frame `(e1, e2)`: `[[∫e1², ∫e1 e2], [∫e1 e2, ∫e2²]]`, m⁴.
    pub solid_moment: Matrix2<f64>,
    /// The largest curve, relative to `centre`, in `(e1, e2)`.
    pub outline: Vec<Vector2<f64>>,
    /// Wall thickness used, m.
    pub thickness: f64,
    /// Area of the cortex, m².
    pub cortical_area: f64,
}

impl BoneSection {
    /// `s = √(1 − A_c / A)`: the ratio of the hollow's size to the outline's.
    pub fn hollow_ratio(&self) -> f64 {
        (1.0 - self.cortical_area / self.area).max(0.0).sqrt()
    }

    /// `1 − s⁴`: the share of the solid outline's stiffness the hollow keeps.
    pub fn hollow_factor(&self) -> f64 {
        1.0 - self.hollow_ratio().powi(4)
    }

    /// Second moments of the hollow section, m⁴.
    pub fn moment(&self) -> Matrix2<f64> {
        self.solid_moment * self.hollow_factor()
    }

    /// Least and greatest principal second moment of the hollow section.
    pub fn principal_moments(&self) -> [f64; 2] {
        let m = self.moment();
        let mean = 0.5 * (m[(0, 0)] + m[(1, 1)]);
        let radius = (0.25 * (m[(0, 0)] - m[(1, 1)]).powi(2) + m[(0, 1)].powi(2)).sqrt();
        [mean - radius, mean + radius]
    }

    /// The torsion constant, m⁴.
    pub fn torsion_constant(&self, torsion: Torsion) -> f64 {
        match torsion {
            Torsion::Polar => self.moment().trace(),
            Torsion::Bredt => {
                let s = self.hollow_ratio();
                let mid_area = self.area * ((1.0 + s) / 2.0).powi(2);
                let mid_perimeter = self.perimeter * (1.0 + s) / 2.0;
                4.0 * mid_area * mid_area * self.thickness / mid_perimeter
            }
        }
    }

    /// Area enclosed by the mid-wall outline, m²: Bredt's `A_m`.
    pub fn mid_wall_area(&self) -> f64 {
        self.area * ((1.0 + self.hollow_ratio()) / 2.0).powi(2)
    }

    /// Farthest point of the outline from the centre, m.
    pub fn reach(&self) -> f64 {
        self.outline.iter().map(|p| p.norm()).fold(0.0, f64::max)
    }

    /// Farthest point of the outline along `e1` from the centre, m: the
    /// outer fibre for bending in the `e1` direction.
    pub fn reach_along_e1(&self) -> f64 {
        self.outline.iter().map(|p| p.x.abs()).fold(0.0, f64::max)
    }
}

/// One bone of a segment.
#[derive(Clone, Debug)]
pub struct Member {
    /// The bone's closed surface, in the frame the segment is described in.
    pub mesh: TriangleMesh,
    pub wall: Wall,
}

/// A row of cuts through one or more bones by the same planes.
#[derive(Clone, Debug, PartialEq)]
pub struct Station {
    /// Distance from the segment's origin along its axis, m.
    pub position: f64,
    /// `position` over the segment's length.
    pub fraction: f64,
    /// The point of the axis the plane passes through.
    pub point: Vector3<f64>,
    /// Each member's section; `None` where the plane misses that bone.
    pub sections: Vec<Option<BoneSection>>,
}

/// The sections of a segment: one bone (the humerus) or several bones side
/// by side (the ulna and radius), cut by planes at right angles to one axis.
#[derive(Clone, Debug, PartialEq)]
pub struct SegmentGeometry {
    /// Unit long axis, pointing from the proximal end to the distal end.
    pub axis: Vector3<f64>,
    /// Section frame: `e1` the world's x made square to the axis, `e2 = axis × e1`.
    pub e1: Vector3<f64>,
    pub e2: Vector3<f64>,
    /// Where the axis leaves the proximal end of the segment.
    pub origin: Vector3<f64>,
    /// From the most proximal to the most distal point along the axis, m.
    pub length: f64,
    /// Each member's span along the axis, from the origin, m.
    pub spans: Vec<[f64; 2]>,
    /// The solid of all members together.
    pub solid: Solid,
    pub stations: Vec<Station>,
}

/// The station positions R18f's profiles use: `count + 1` cuts from 2 % to
/// 98 % of the length.
pub fn station_fractions(count: usize) -> Vec<f64> {
    (0..=count)
        .map(|index| 0.02 + 0.96 * index as f64 / count.max(1) as f64)
        .collect()
}

impl SegmentGeometry {
    /// Cuts `members` at `fractions` of the segment's length. The axis is
    /// the least-inertia axis of all the members filled solid together,
    /// turned to point the way `toward_distal` does.
    pub fn new(
        members: &[Member],
        toward_distal: &Vector3<f64>,
        fractions: &[f64],
    ) -> Result<Self, BoneError> {
        if members.is_empty() || fractions.len() < 2 {
            return Err(BoneError::TooFew);
        }
        let solids = members
            .iter()
            .map(|member| solid(&member.mesh))
            .collect::<Result<Vec<_>, _>>()?;
        let together = combine(
            &solids
                .iter()
                .map(|s| MassProperties {
                    mass: s.volume,
                    com: s.centroid,
                    inertia_about_com: s.inertia,
                })
                .collect::<Vec<_>>(),
        );
        let solid = Solid {
            volume: together.mass,
            centroid: together.com,
            inertia: together.inertia_about_com,
        };
        let (_, axes) = principal(&solid.inertia);
        let mut axis: Vector3<f64> = axes.column(0).into_owned();
        if axis.dot(toward_distal) < 0.0 {
            axis = -axis;
        }
        let e1 = (Vector3::x() - axis * axis.x)
            .try_normalize(1e-9)
            .ok_or(BoneError::Singular)?;
        let e2 = axis.cross(&e1);
        let along = |v: &Vector3<f64>| (v - solid.centroid).dot(&axis);
        let mut spans = Vec::with_capacity(members.len());
        for member in members {
            let (low, high) = member
                .mesh
                .vertices()
                .iter()
                .map(along)
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
                    (lo.min(x), hi.max(x))
                });
            spans.push([low, high]);
        }
        let low = spans.iter().map(|s| s[0]).fold(f64::INFINITY, f64::min);
        let high = spans.iter().map(|s| s[1]).fold(f64::NEG_INFINITY, f64::max);
        let origin = solid.centroid + axis * low;
        let length = high - low;
        let spans: Vec<[f64; 2]> = spans.iter().map(|s| [s[0] - low, s[1] - low]).collect();
        let mut stations = Vec::with_capacity(fractions.len());
        for (index, &fraction) in fractions.iter().enumerate() {
            let position = fraction * length;
            let point = origin + axis * position;
            let mut sections = Vec::with_capacity(members.len());
            for (member, span) in members.iter().zip(&spans) {
                let own = (position - span[0]) / (span[1] - span[0]);
                sections.push(if (0.0..=1.0).contains(&own) {
                    cut(member, &point, &axis, &e1, &e2, own)?
                } else {
                    None
                });
            }
            if sections.iter().all(Option::is_none) {
                return Err(BoneError::EmptyStation { station: index });
            }
            stations.push(Station {
                position,
                fraction,
                point,
                sections,
            });
        }
        Ok(Self {
            axis,
            e1,
            e2,
            origin,
            length,
            spans,
            solid,
            stations,
        })
    }

    /// The point on the axis at `position` metres from the origin.
    pub fn point_at(&self, position: f64) -> Vector3<f64> {
        self.origin + self.axis * position
    }
}

/// One member's section by the plane through `point` square to `axis`.
fn cut(
    member: &Member,
    point: &Vector3<f64>,
    axis: &Vector3<f64>,
    e1: &Vector3<f64>,
    e2: &Vector3<f64>,
    fraction: f64,
) -> Result<Option<BoneSection>, BoneError> {
    let found = plane_section(&member.mesh, point, axis)?;
    let loops: Vec<Vec<Vector2<f64>>> = found
        .outlines
        .iter()
        .filter(|outline| outline.len() > 3)
        .map(|outline| {
            outline
                .iter()
                .map(|p| Vector2::new((p - point).dot(e1), (p - point).dot(e2)))
                .collect()
        })
        .collect();
    let curves: Vec<(usize, Curve)> = loops
        .iter()
        .enumerate()
        .filter_map(|(index, points)| curve(points).map(|c| (index, c)))
        .collect();
    let Some(&(largest, main)) = curves.iter().max_by(|a, b| a.1.area.total_cmp(&b.1.area)) else {
        return Ok(None);
    };
    let area: f64 = curves.iter().map(|(_, c)| c.area).sum();
    let perimeter: f64 = curves.iter().map(|(_, c)| c.perimeter).sum();
    let thickness = member.wall.thickness(fraction);
    let cortical_area =
        area.min(perimeter * thickness - std::f64::consts::PI * thickness * thickness);
    let outline = loops
        .get(largest)
        .map(|points| points.iter().map(|p| p - main.centroid).collect())
        .unwrap_or_default();
    Ok(Some(BoneSection {
        fraction,
        area,
        perimeter,
        centre: point + e1 * main.centroid.x + e2 * main.centroid.y,
        solid_moment: main.moment,
        outline,
        thickness,
        cortical_area,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A closed cylinder along z of radius `r`, from 0 to `length`, with
    /// `sides` faces round it.
    pub(crate) fn cylinder(r: f64, length: f64, sides: usize) -> TriangleMesh {
        let mut vertices = vec![Vector3::new(0.0, 0.0, 0.0), Vector3::new(0.0, 0.0, length)];
        for k in 0..sides {
            let angle = std::f64::consts::TAU * k as f64 / sides as f64;
            let (s, c) = angle.sin_cos();
            vertices.push(Vector3::new(r * c, r * s, 0.0));
            vertices.push(Vector3::new(r * c, r * s, length));
        }
        let mut triangles = Vec::new();
        let n = sides as u32;
        for k in 0..n {
            let (b0, t0) = (2 + 2 * k, 3 + 2 * k);
            let (b1, t1) = (2 + 2 * ((k + 1) % n), 3 + 2 * ((k + 1) % n));
            triangles.push([0, b1, b0]);
            triangles.push([1, t0, t1]);
            triangles.push([b0, b1, t1]);
            triangles.push([b0, t1, t0]);
        }
        TriangleMesh::new(vertices, triangles).unwrap_or_else(|_| unreachable!())
    }

    #[test]
    fn a_polygon_square_has_the_textbook_second_moments() {
        // A 2 × 1 rectangle: I about its centre is b h³ / 12.
        let square = [
            Vector2::new(0.0, 0.0),
            Vector2::new(2.0, 0.0),
            Vector2::new(2.0, 1.0),
            Vector2::new(0.0, 1.0),
        ];
        let c = curve(&square).unwrap_or_else(|| unreachable!());
        assert!((c.area - 2.0).abs() < 1e-14);
        assert!((c.perimeter - 6.0).abs() < 1e-14);
        assert!((c.moment[(0, 0)] - 1.0 * 8.0 / 12.0).abs() < 1e-14);
        assert!((c.moment[(1, 1)] - 2.0 / 12.0).abs() < 1e-14);
        assert!(c.moment[(0, 1)].abs() < 1e-14);
        // Clockwise gives the same.
        let mut reversed = square;
        reversed.reverse();
        assert_eq!(curve(&reversed).map(|c| c.area), Some(c.area));
    }

    #[test]
    fn a_cylinder_cut_square_gives_a_circular_tube() -> Result<(), BoneError> {
        let (r, length) = (0.01, 0.3);
        let mesh = cylinder(r, length, 720);
        let wall = Wall::uniform(0.002, 0.002);
        let geometry = SegmentGeometry::new(
            &[Member { mesh, wall }],
            &Vector3::z(),
            &station_fractions(4),
        )?;
        assert!((geometry.axis - Vector3::z()).norm() < 1e-9);
        assert!((geometry.length - length).abs() < 1e-12);
        let section = geometry.stations[2].sections[0]
            .as_ref()
            .ok_or(BoneError::TooFew)?;
        let pi = std::f64::consts::PI;
        // Polygon of 720 sides: area within 1e-4 of the circle's.
        assert!((section.area / (pi * r * r) - 1.0).abs() < 1e-4);
        // The hollow: the wall area P t − π t² is exactly the annulus's,
        // and I_tube = I (1 − s⁴) is exact for the circle.
        let inner = r - 0.002;
        let tube = pi / 4.0 * (r.powi(4) - inner.powi(4));
        assert!((section.moment()[(0, 0)] / tube - 1.0).abs() < 2e-4);
        assert!((section.torsion_constant(Torsion::Polar) / (2.0 * tube) - 1.0).abs() < 2e-4);
        // Bredt for a circular tube: 2π r_m³ t, close to the polar moment
        // for a thin wall.
        let rm = r - 0.001;
        let bredt = 2.0 * pi * rm.powi(3) * 0.002;
        assert!((section.torsion_constant(Torsion::Bredt) / bredt - 1.0).abs() < 2e-3);
        Ok(())
    }

    #[test]
    fn the_wall_tapers_from_shaft_to_end() {
        let wall = Wall::uniform(4.0, 1.0);
        assert_eq!(wall.thickness(0.5), 4.0);
        assert_eq!(wall.thickness(0.2), 4.0);
        assert!((wall.thickness(0.15) - 2.5).abs() < 1e-12);
        assert!((wall.thickness(0.85) - 2.5).abs() < 1e-12);
        assert_eq!(wall.thickness(0.05), 1.0);
        assert_eq!(wall.thickness(0.95), 1.0);
    }

    #[test]
    fn a_wall_profile_scales_the_shaft_and_its_tapers() {
        const PROFILE: [(f64, f64); 2] = [(0.25, 1.2), (0.75, 0.8)];
        let wall = Wall {
            shaft: 3.0,
            end: 1.0,
            profile: Some(&PROFILE),
        };
        // Flat before the first point and after the last, linear between.
        assert!((wall.thickness(0.2) - 3.6).abs() < 1e-12);
        assert!((wall.thickness(0.25) - 3.6).abs() < 1e-12);
        assert!((wall.thickness(0.5) - 3.0).abs() < 1e-12);
        assert!((wall.thickness(0.8) - 2.4).abs() < 1e-12);
        // The tapers start from the profile's value at the diaphysis's edge.
        assert!((wall.thickness(0.15) - 2.3).abs() < 1e-12);
        assert!((wall.thickness(0.85) - 1.7).abs() < 1e-12);
        assert_eq!(wall.thickness(0.05), 1.0);
        // No profile is a uniform wall.
        assert_eq!(Wall::uniform(3.0, 1.0).thickness(0.3), 3.0);
    }
}
