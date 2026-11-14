//! Plane sections: where a plane cuts a closed surface, and the area of the cut.
//!
//! A plane that passes through a closed surface meets it in closed curves.
//! Every triangle with corners on both sides of the plane contributes one
//! straight piece of those curves, and each piece is given a direction: with
//! the plane's normal pointing at the viewer, the inside of the body is on
//! the left of the direction of travel. The pieces then run counter-clockwise
//! round the body and clockwise round a hole in it, and the area they enclose
//! follows from the shoelace formula (Green's theorem in the plane):
//!
//! ```text
//! area = ½ Σ n · (p − c) × (q − c)
//! ```
//!
//! summed over the pieces from `p` to `q`, with `n` the unit normal and `c`
//! any point of the plane. A hole counts negative, so the sum is the area of
//! the part of the plane that is inside the body, however many separate
//! curves the cut has.
//!
//! A corner that lies exactly on the plane is treated as lying on the side
//! the normal points to. The rule is the same for every triangle round that
//! corner, so the pieces still join end to end, and a cut through a row of
//! vertices is no special case. Two triangles that share an edge compute the
//! crossing point of that edge from the same two corners in the same order,
//! so they agree on it to the last bit. That holds for a file that repeats
//! its vertices along seams as well, which is why the curves are assembled
//! by position and not by vertex number.

use std::collections::HashMap;

use nalgebra::Vector3;

use super::mesh::TriangleMesh;

/// Why a plane section could not be taken.
#[derive(Clone, Copy, Debug, thiserror::Error, PartialEq, Eq)]
pub enum SectionError {
    #[error("the plane's normal must be a finite vector with a length")]
    NoDirection,
    #[error("the plane's point has a coordinate that is not finite")]
    NonFinitePoint,
    #[error(
        "the surface is open where the plane cuts it: {loose_ends} ends of the cut's outline join nothing"
    )]
    OpenOutline { loose_ends: usize },
}

/// The cut a plane makes through a closed surface.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaneSection {
    /// The outline of the cut as closed curves. Each is a list of points in
    /// order; the last joins back to the first, which is not repeated. Seen
    /// with the plane's normal pointing at the viewer, a curve round the
    /// body of an outward-oriented mesh runs counter-clockwise and a curve
    /// round a hole runs clockwise.
    pub outlines: Vec<Vec<Vector3<f64>>>,
    /// Area of the part of the plane inside the surface, in the square of
    /// the mesh's unit of length. Like [`TriangleMesh::signed_volume`] it is
    /// positive for an outward-oriented mesh and negative for one whose
    /// triangles face inwards.
    pub signed_area: f64,
    /// Centre of the cut area, or `None` when the plane misses the surface
    /// or the cut has no area to speak of.
    pub centroid: Option<Vector3<f64>>,
}

/// One straight piece of the cut's outline, in its direction of travel.
struct Piece {
    from: Vector3<f64>,
    to: Vector3<f64>,
}

/// A position as the bit patterns of its coordinates, so that equal points
/// are one key. Adding zero turns -0.0 into +0.0.
type Key = [u64; 3];

fn key(point: &Vector3<f64>) -> Key {
    [point.x, point.y, point.z].map(|value| (value + 0.0).to_bits())
}

/// Cuts a closed surface with the plane through `point` at right angles to
/// `normal`.
///
/// The result does not depend on which point of the plane is given, nor on
/// the length of `normal`; turning the normal round reverses the outlines
/// and leaves the area unchanged. A plane that misses the surface gives no
/// outline and an area of zero. A triangle lying in the plane itself is not
/// cut by it: the cut is then the outline of the body just on the side the
/// normal points away from.
///
/// The surface must be closed where the plane passes; otherwise the outline
/// has loose ends and the area would have no meaning, and
/// [`SectionError::OpenOutline`] is returned. Vertices repeated along seams
/// do not count as openings. Cost is one pass over the triangles.
pub fn plane_section(
    mesh: &TriangleMesh,
    point: &Vector3<f64>,
    normal: &Vector3<f64>,
) -> Result<PlaneSection, SectionError> {
    if !point.iter().all(|value| value.is_finite()) {
        return Err(SectionError::NonFinitePoint);
    }
    if !normal.iter().all(|value| value.is_finite()) {
        return Err(SectionError::NoDirection);
    }
    // A normal too long or too short to normalise has no usable direction.
    let unit = normal
        .try_normalize(0.0)
        .filter(|unit| (unit.norm() - 1.0).abs() < 1e-9)
        .ok_or(SectionError::NoDirection)?;

    let pieces = pieces(mesh, point, &unit);
    let Some(first) = pieces.first() else {
        return Ok(PlaneSection {
            outlines: Vec::new(),
            signed_area: 0.0,
            centroid: None,
        });
    };

    // Shoelace sum about a point of the outline itself, which keeps the
    // terms small however far the mesh is from the coordinate origin.
    let reference = first.from;
    let mut twice_area = 0.0;
    let mut moment = Vector3::zeros();
    for piece in &pieces {
        let (p, q) = (piece.from - reference, piece.to - reference);
        let twice_triangle = unit.dot(&p.cross(&q));
        twice_area += twice_triangle;
        // The centre of a triangle is the mean of its corners, and the
        // third corner here is the reference point at the local origin.
        moment += (p + q) * twice_triangle;
    }
    let reach = pieces
        .iter()
        .map(|piece| (piece.to - reference).norm())
        .fold(0.0, f64::max);
    // Rounding alone gives a cut of no area a value of this order.
    let centroid =
        (twice_area.abs() > 1e-12 * reach * reach).then(|| reference + moment / (3.0 * twice_area));

    Ok(PlaneSection {
        outlines: outlines(&pieces)?,
        signed_area: 0.5 * twice_area,
        centroid,
    })
}

/// The directed pieces in which the triangles of `mesh` meet the plane.
fn pieces(mesh: &TriangleMesh, point: &Vector3<f64>, unit: &Vector3<f64>) -> Vec<Piece> {
    let mut pieces = Vec::new();
    for index in 0..mesh.triangles().len() {
        let corners = mesh.triangle(index);
        let heights = corners.map(|corner| unit.dot(&(corner - point)));
        let above = heights.map(|height| height >= 0.0);
        if above[0] == above[1] && above[1] == above[2] {
            continue;
        }
        // Going round the triangle, exactly one side leaves the normal's
        // side of the plane and exactly one side returns to it. The inside
        // of the body is on the left when travelling from the first crossing
        // to the second: the direction is that of normal × triangle normal.
        let mut leaving = None;
        let mut returning = None;
        for start in 0..3 {
            let end = (start + 1) % 3;
            if above[start] == above[end] {
                continue;
            }
            // Always measured from the corner on the normal's side, so the
            // neighbouring triangle finds the same point.
            let (high, low) = if above[start] {
                (start, end)
            } else {
                (end, start)
            };
            let share = heights[high] / (heights[high] - heights[low]);
            let crossing = corners[high] + (corners[low] - corners[high]) * share;
            if above[start] {
                leaving = Some(crossing);
            } else {
                returning = Some(crossing);
            }
        }
        if let (Some(from), Some(to)) = (leaving, returning) {
            // A triangle that only touches the plane with one corner gives a
            // piece of no length, which is not part of any curve.
            if key(&from) != key(&to) {
                pieces.push(Piece { from, to });
            }
        }
    }
    pieces
}

/// Joins the pieces end to end into closed curves.
fn outlines(pieces: &[Piece]) -> Result<Vec<Vec<Vector3<f64>>>, SectionError> {
    // The pieces that start at each point, and how many more start there
    // than end there.
    let mut starting: HashMap<Key, Vec<usize>> = HashMap::new();
    let mut surplus: HashMap<Key, i64> = HashMap::new();
    for (index, piece) in pieces.iter().enumerate() {
        starting.entry(key(&piece.from)).or_default().push(index);
        *surplus.entry(key(&piece.from)).or_default() += 1;
        *surplus.entry(key(&piece.to)).or_default() -= 1;
    }
    let loose_ends: u64 = surplus.values().map(|count| count.unsigned_abs()).sum();
    if loose_ends > 0 {
        return Err(SectionError::OpenOutline {
            loose_ends: usize::try_from(loose_ends).unwrap_or(usize::MAX),
        });
    }

    // As many pieces arrive at every point as leave it, so a walk along
    // unused pieces can only come to a stop where it began.
    let mut used = vec![false; pieces.len()];
    let mut curves = Vec::new();
    for first in 0..pieces.len() {
        if used[first] {
            continue;
        }
        let home = key(&pieces[first].from);
        let mut curve = Vec::new();
        let mut current = first;
        loop {
            used[current] = true;
            curve.push(pieces[current].from);
            let arrived = key(&pieces[current].to);
            if arrived == home {
                break;
            }
            let onward = starting.get_mut(&arrived).and_then(|candidates| {
                while let Some(candidate) = candidates.pop() {
                    if !used[candidate] {
                        return Some(candidate);
                    }
                }
                None
            });
            match onward {
                Some(next) => current = next,
                None => return Err(SectionError::OpenOutline { loose_ends: 1 }),
            }
        }
        curves.push(curve);
    }
    Ok(curves)
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::f64::consts::PI;

    use super::*;
    use crate::geometry::mesh::MeshError;

    type TestResult = Result<(), Box<dyn Error>>;

    /// A surface of revolution about the z axis: `rings` rings of `sides`
    /// corners each, ring `i` at radius `profile(i).0` and height
    /// `profile(i).1`, closed at both ends by a fan to a point on the axis.
    /// The profile must run upwards for the triangles to face outwards.
    fn turned(
        sides: u32,
        rings: u32,
        profile: impl Fn(u32) -> (f64, f64),
    ) -> Result<TriangleMesh, MeshError> {
        let mut vertices = Vec::new();
        for ring in 0..rings {
            let (radius, height) = profile(ring);
            for side in 0..sides {
                let angle = 2.0 * PI * f64::from(side) / f64::from(sides);
                vertices.push(Vector3::new(
                    radius * angle.cos(),
                    radius * angle.sin(),
                    height,
                ));
            }
        }
        let bottom = rings * sides;
        let top = bottom + 1;
        vertices.push(Vector3::new(0.0, 0.0, profile(0).1));
        vertices.push(Vector3::new(0.0, 0.0, profile(rings - 1).1));
        let mut triangles = Vec::new();
        for side in 0..sides {
            let next = (side + 1) % sides;
            triangles.push([bottom, next, side]);
            let last = (rings - 1) * sides;
            triangles.push([top, last + side, last + next]);
            for ring in 0..rings - 1 {
                let (low, high) = (ring * sides, (ring + 1) * sides);
                triangles.push([low + side, low + next, high + next]);
                triangles.push([low + side, high + next, high + side]);
            }
        }
        TriangleMesh::new(vertices, triangles)
    }

    /// A prism on a regular polygon inscribed in a circle of `radius`,
    /// standing on the plane z = 0.
    fn cylinder(sides: u32, radius: f64, height: f64) -> Result<TriangleMesh, MeshError> {
        turned(sides, 2, |ring| (radius, height * f64::from(ring)))
    }

    /// A sphere as stacked rings between its two poles.
    fn sphere(sides: u32, rings: u32, radius: f64) -> Result<TriangleMesh, MeshError> {
        turned(sides, rings, |ring| {
            let latitude = PI * (f64::from(ring + 1) / f64::from(rings + 1) - 0.5);
            (radius * latitude.cos(), radius * latitude.sin())
        })
    }

    /// A ring-shaped body about the z axis: a tube of `sides` flat faces
    /// whose corners lie `tube` from a circle of radius `ring`, in
    /// `segments` straight segments.
    fn torus(segments: u32, sides: u32, ring: f64, tube: f64) -> Result<TriangleMesh, MeshError> {
        let mut vertices = Vec::new();
        for segment in 0..segments {
            let around = 2.0 * PI * f64::from(segment) / f64::from(segments);
            for side in 0..sides {
                // Half a step off, so that no corner lies on the plane z = 0.
                let across = 2.0 * PI * (f64::from(side) + 0.5) / f64::from(sides);
                let radius = ring + tube * across.cos();
                vertices.push(Vector3::new(
                    radius * around.cos(),
                    radius * around.sin(),
                    tube * across.sin(),
                ));
            }
        }
        let mut triangles = Vec::new();
        for segment in 0..segments {
            let (here, there) = (segment * sides, ((segment + 1) % segments) * sides);
            for side in 0..sides {
                let next = (side + 1) % sides;
                triangles.push([here + side, there + side, there + next]);
                triangles.push([here + side, there + next, here + next]);
            }
        }
        TriangleMesh::new(vertices, triangles)
    }

    /// Area of a regular polygon with `sides` corners on a circle of `radius`.
    fn polygon_area(sides: u32, radius: f64) -> f64 {
        0.5 * f64::from(sides) * radius * radius * (2.0 * PI / f64::from(sides)).sin()
    }

    /// Area enclosed by one outline, by the shoelace formula about its first point.
    fn outline_area(outline: &[Vector3<f64>], unit: &Vector3<f64>) -> f64 {
        let Some(first) = outline.first() else {
            return 0.0;
        };
        let mut twice = 0.0;
        for index in 0..outline.len() {
            let p = outline[index] - first;
            let q = outline[(index + 1) % outline.len()] - first;
            twice += unit.dot(&p.cross(&q));
        }
        0.5 * twice
    }

    #[test]
    fn the_test_shapes_are_closed_and_face_outwards() -> TestResult {
        // Each with its volume and how closely its flat faces can match it.
        for (mesh, volume, tolerance) in [
            (cylinder(12, 1.0, 3.0)?, polygon_area(12, 1.0) * 3.0, 1e-12),
            (sphere(96, 96, 2.0)?, 4.0 / 3.0 * PI * 8.0, 0.03),
            (torus(96, 48, 3.0, 1.0)?, 2.0 * PI * PI * 3.0, 0.03),
        ] {
            assert!(mesh.topology().is_closed_and_oriented());
            assert!((mesh.signed_volume() - volume).abs() <= tolerance * volume);
        }
        Ok(())
    }

    #[test]
    fn a_sphere_is_cut_in_a_circle_of_the_expected_area() -> TestResult {
        let radius = 2.0;
        let mesh = sphere(256, 255, radius)?;
        for height in [-1.7, -0.9, 0.0, 0.4, 1.2, 1.95] {
            let cut = plane_section(
                &mesh,
                &Vector3::new(5.0, -3.0, height),
                &Vector3::new(0.0, 0.0, 4.0),
            )?;
            let expected = PI * (radius * radius - height * height);
            assert!(
                (cut.signed_area - expected).abs() < 2e-3 * expected,
                "height {height}: {} against {expected}",
                cut.signed_area
            );
            assert_eq!(cut.outlines.len(), 1);
            let centre = cut.centroid.ok_or("a cut with area has a centre")?;
            assert!((centre - Vector3::new(0.0, 0.0, height)).norm() < 1e-9);
        }
        // A tilted plane through the centre cuts a great circle.
        let tilted = plane_section(&mesh, &Vector3::zeros(), &Vector3::new(1.0, -2.0, 0.5))?;
        let expected = PI * radius * radius;
        assert!((tilted.signed_area - expected).abs() < 2e-3 * expected);
        Ok(())
    }

    #[test]
    fn a_cylinder_cut_at_an_angle_gives_the_base_area_over_the_cosine() -> TestResult {
        // The cut of a prism by a plane tilted by θ from its base is the
        // base polygon stretched by 1 / cos θ in one direction. For a round
        // cylinder that is the ellipse of area π r² / cos θ.
        let (sides, radius, height) = (180, 0.7, 10.0);
        let mesh = cylinder(sides, radius, height)?;
        let base = polygon_area(sides, radius);
        assert!((base - PI * radius * radius).abs() < 1e-3 * base);
        for degrees in [0.0_f64, 20.0, 45.0, 70.0] {
            let tilt = degrees.to_radians();
            let normal = Vector3::new(tilt.sin(), 0.0, tilt.cos());
            let cut = plane_section(&mesh, &Vector3::new(0.0, 0.0, 5.0), &normal)?;
            let expected = base / tilt.cos();
            assert!(
                (cut.signed_area - expected).abs() < 1e-12 * expected,
                "{degrees}°: {} against {expected}",
                cut.signed_area
            );
            // Each wall is two triangles, and the plane crosses both.
            assert_eq!(cut.outlines.len(), 1);
            assert_eq!(cut.outlines[0].len(), 2 * sides as usize);
            assert!((outline_area(&cut.outlines[0], &normal) - expected).abs() < 1e-12 * expected);
            let centre = cut.centroid.ok_or("a cut with area has a centre")?;
            assert!((centre - Vector3::new(0.0, 0.0, 5.0)).norm() < 1e-12);
            // The other side of the same plane, and another point of it.
            let turned = plane_section(&mesh, &Vector3::new(0.0, 3.0, 5.0), &(-normal * 7.0))?;
            assert!((turned.signed_area - expected).abs() < 1e-12 * expected);
        }
        Ok(())
    }

    #[test]
    fn a_ring_cut_through_its_axis_gives_two_separate_outlines() -> TestResult {
        let (segments, sides, ring, tube) = (40, 24, 3.0, 1.0);
        let mesh = torus(segments, sides, ring, tube)?;
        // A plane holding the axis, half way between two rings of corners.
        // Each face of the tube is a flat trapezium, symmetric about that
        // plane, so the cut passes through the middles of its two parallel
        // edges: the tube's polygon, drawn in towards the axis by cos(Δ/2).
        let half_step = PI / f64::from(segments);
        let normal = Vector3::new(-half_step.sin(), half_step.cos(), 0.0);
        let cut = plane_section(&mesh, &Vector3::zeros(), &normal)?;
        let one = polygon_area(sides, tube) * half_step.cos();
        assert_eq!(cut.outlines.len(), 2);
        for outline in &cut.outlines {
            assert_eq!(outline.len(), 2 * sides as usize);
            assert!((outline_area(outline, &normal) - one).abs() < 1e-12);
        }
        assert!((cut.signed_area - 2.0 * one).abs() < 1e-12);
        // The two cuts are mirror images, so their common centre is on the axis.
        let centre = cut.centroid.ok_or("a cut with area has a centre")?;
        assert!(centre.norm() < 1e-12);
        Ok(())
    }

    #[test]
    fn a_ring_cut_across_its_axis_counts_the_hole_as_negative() -> TestResult {
        let (segments, sides, ring, tube) = (360, 96, 3.0, 1.0);
        let mesh = torus(segments, sides, ring, tube)?;
        let height = 0.35;
        let normal = Vector3::z();
        let cut = plane_section(&mesh, &Vector3::new(0.0, 0.0, height), &normal)?;
        // A flat ring between the radii ring ± √(tube² − height²).
        let half_width = (tube * tube - height * height).sqrt();
        let expected = PI * ((ring + half_width).powi(2) - (ring - half_width).powi(2));
        assert!((cut.signed_area - expected).abs() < 2e-3 * expected);
        assert_eq!(cut.outlines.len(), 2);
        let mut areas: Vec<f64> = cut
            .outlines
            .iter()
            .map(|outline| outline_area(outline, &normal))
            .collect();
        areas.sort_by(f64::total_cmp);
        // The inner outline runs clockwise round the hole.
        assert!(areas[0] < 0.0 && areas[1] > 0.0);
        assert!((areas[0] + areas[1] - cut.signed_area).abs() < 1e-9);
        Ok(())
    }

    #[test]
    fn a_plane_through_a_row_of_vertices_is_no_special_case() -> TestResult {
        // The body |x| + |y| + |z| ≤ 1, cut through its four middle corners.
        let vertices = vec![
            Vector3::new(1.0, 0.0, 0.0),
            Vector3::new(0.0, 1.0, 0.0),
            Vector3::new(-1.0, 0.0, 0.0),
            Vector3::new(0.0, -1.0, 0.0),
            Vector3::new(0.0, 0.0, 1.0),
            Vector3::new(0.0, 0.0, -1.0),
        ];
        let triangles = vec![
            [0, 1, 4],
            [1, 2, 4],
            [2, 3, 4],
            [3, 0, 4],
            [1, 0, 5],
            [2, 1, 5],
            [3, 2, 5],
            [0, 3, 5],
        ];
        let mesh = TriangleMesh::new(vertices, triangles)?;
        assert!((mesh.signed_volume() - 4.0 / 3.0).abs() < 1e-12);
        for normal in [Vector3::z(), -Vector3::z()] {
            let cut = plane_section(&mesh, &Vector3::zeros(), &normal)?;
            assert_eq!(cut.signed_area, 2.0);
            assert_eq!(cut.outlines.len(), 1);
            assert_eq!(cut.outlines[0].len(), 4);
        }
        // Touching the body at one corner, or missing it, cuts nothing.
        for height in [1.0, -1.0, 1.5] {
            let cut = plane_section(&mesh, &Vector3::new(0.0, 0.0, height), &Vector3::z())?;
            assert_eq!(cut.signed_area, 0.0);
            assert!(cut.outlines.is_empty());
            assert_eq!(cut.centroid, None);
        }
        // A surface facing inwards gives the same cut with the sign changed.
        let inside_out = plane_section(&mesh.flipped(), &Vector3::zeros(), &Vector3::z())?;
        assert_eq!(inside_out.signed_area, -2.0);
        Ok(())
    }

    #[test]
    fn repeated_vertices_along_seams_do_not_open_the_outline() -> TestResult {
        // A box whose every triangle has three vertices of its own.
        let whole = cylinder(4, 2.0_f64.sqrt(), 1.0)?;
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        for index in 0..whole.triangles().len() {
            let start = u32::try_from(vertices.len())?;
            vertices.extend(whole.triangle(index));
            triangles.push([start, start + 1, start + 2]);
        }
        let split = TriangleMesh::new(vertices, triangles)?;
        assert!(!split.topology().is_closed());
        let cut = plane_section(&split, &Vector3::new(0.0, 0.0, 0.25), &Vector3::z())?;
        assert!((cut.signed_area - 4.0).abs() < 1e-12);
        assert_eq!(cut.outlines.len(), 1);
        Ok(())
    }

    #[test]
    fn adding_up_thin_slices_gives_the_enclosed_volume() -> TestResult {
        // Cavalieri's principle, along a direction that is no axis of the body.
        let mesh = torus(48, 24, 3.0, 1.0)?;
        let direction = Vector3::new(0.3, -0.5, 0.8).normalize();
        let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
        for vertex in mesh.vertices() {
            low = low.min(direction.dot(vertex));
            high = high.max(direction.dot(vertex));
        }
        let slices = 4000;
        let thickness = (high - low) / f64::from(slices);
        let mut volume = 0.0;
        for slice in 0..slices {
            let at = direction * (low + thickness * (f64::from(slice) + 0.5));
            volume += plane_section(&mesh, &at, &direction)?.signed_area * thickness;
        }
        let enclosed = mesh.signed_volume();
        assert!(
            (volume - enclosed).abs() < 1e-4 * enclosed,
            "{volume} against {enclosed}"
        );
        Ok(())
    }

    #[test]
    fn bad_planes_and_open_surfaces_are_typed_errors() -> TestResult {
        let mesh = cylinder(8, 1.0, 2.0)?;
        let middle = Vector3::new(0.0, 0.0, 1.0);
        assert_eq!(
            plane_section(&mesh, &middle, &Vector3::zeros()),
            Err(SectionError::NoDirection)
        );
        assert_eq!(
            plane_section(&mesh, &middle, &Vector3::new(0.0, f64::NAN, 1.0)),
            Err(SectionError::NoDirection)
        );
        assert_eq!(
            plane_section(&mesh, &Vector3::new(f64::INFINITY, 0.0, 0.0), &Vector3::z()),
            Err(SectionError::NonFinitePoint)
        );
        // With one wall triangle removed the cut's outline has two loose ends.
        let wall = mesh
            .triangles()
            .iter()
            .position(|triangle| triangle.iter().all(|&index| index < 16))
            .ok_or("the prism has wall triangles")?;
        let mut triangles = mesh.triangles().to_vec();
        triangles.remove(wall);
        let open = TriangleMesh::new(mesh.vertices().to_vec(), triangles)?;
        assert_eq!(
            plane_section(&open, &middle, &Vector3::z()),
            Err(SectionError::OpenOutline { loose_ends: 2 })
        );
        Ok(())
    }
}
