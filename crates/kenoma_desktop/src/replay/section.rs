//! Cutting a closed surface exactly at the cut plane, and filling the cut
//! face.
//!
//! [`clip`] keeps the part of each triangle on the kept side of the plane:
//! a triangle that crosses it is split at the two edges it crosses, with
//! new vertices placed (and any per-vertex value blended) linearly along
//! those edges, so the cut edge lies on the plane instead of following the
//! triangles. Each crossing edge gets one new vertex, shared by the two
//! triangles beside it, so the pieces where the surface meets the plane
//! join into closed outlines. [`cap`] fills those outlines: an outline
//! inside another is a hole in it (even–odd), and each outer outline with
//! its holes is triangulated by ear clipping (`earcut`, the Mapbox
//! algorithm).
//!
//! The recordings hold the muscles' outer surfaces only, and the stress
//! files the stress at their vertices only, so the cut face is filled with
//! one colour: it shows the section's shape, not the stress inside it.

use std::collections::HashMap;

use earcut::Earcut;
use glam::{Vec2, Vec3};

use super::geometry::CutPlane;

/// A surface cut at a plane.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Clipped {
    /// The surface's vertices, followed by one new vertex on each edge the
    /// plane crosses. Vertices on the removed side stay in the list (so the
    /// original indices keep their meaning) but no triangle uses them.
    pub positions: Vec<[f32; 3]>,
    /// Per-vertex values carried along with the positions, blended at the
    /// new vertices as the renderer blends colours along an edge.
    pub values: Option<Vec<f32>>,
    pub triangles: Vec<[u32; 3]>,
    /// The closed outlines where the surface meets the plane, as indices
    /// into [`Self::positions`]; the last vertex joins the first.
    pub outlines: Vec<Vec<u32>>,
    /// Pieces of outline that did not close (an open or non-manifold
    /// surface); they are not filled.
    pub open_pieces: usize,
}

/// The filled cut face.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cap {
    pub positions: Vec<[f32; 3]>,
    /// Wound so that their normal points to the side removed, towards the
    /// one looking into the cut.
    pub triangles: Vec<[u32; 3]>,
}

fn point(positions: &[[f32; 3]], index: u32) -> Option<Vec3> {
    positions.get(index as usize).map(|p| Vec3::from_array(*p))
}

/// Cuts the surface `positions`/`triangles` at `plane`, keeping what lies
/// on its negative side (a point on the plane is kept). `values`, when
/// given, has one value per vertex. Triangles with a corner outside the
/// vertex list are dropped.
pub fn clip(
    positions: &[[f32; 3]],
    triangles: &[[u32; 3]],
    values: Option<&[f32]>,
    plane: &CutPlane,
) -> Clipped {
    let distance: Vec<f32> = positions
        .iter()
        .map(|p| plane.distance(Vec3::from_array(*p)))
        .collect();
    let kept = |i: u32| distance.get(i as usize).is_some_and(|d| *d <= 0.0);
    let mut out = Clipped {
        positions: positions.to_vec(),
        values: values.map(<[f32]>::to_vec),
        ..Clipped::default()
    };
    let mut on_edge: HashMap<(u32, u32), u32> = HashMap::new();
    // Where each piece of outline starts, and where it ends.
    let mut next: HashMap<u32, u32> = HashMap::new();

    for triangle in triangles {
        if triangle.iter().any(|&i| point(positions, i).is_none()) {
            continue;
        }
        let inside = triangle.map(kept);
        let count = inside.iter().filter(|k| **k).count();
        if count == 3 {
            out.triangles.push(*triangle);
            continue;
        }
        if count == 0 {
            continue;
        }
        // Turn the corners so that the odd one out comes first (one kept)
        // or last (one removed), keeping the winding.
        let turn = (0..3)
            .find(|&r| {
                let first = inside.get(r).copied().unwrap_or(false);
                let others =
                    [(r + 1) % 3, (r + 2) % 3].map(|i| inside.get(i).copied().unwrap_or(false));
                if count == 1 {
                    first
                } else {
                    // The removed corner is the third after the turn.
                    others == [true, false] && first
                }
            })
            .unwrap_or(0);
        let corner = |i: usize| triangle.get((turn + i) % 3).copied().unwrap_or(0);
        let (x, y, z) = (corner(0), corner(1), corner(2));
        let mut cross = |a: u32, b: u32| -> u32 {
            let key = (a.min(b), a.max(b));
            if let Some(&index) = on_edge.get(&key) {
                return index;
            }
            // Measured from the lower index, so both triangles beside the
            // edge place the vertex at the same point.
            let (from, to) = key;
            let (Some(p), Some(q)) = (point(positions, from), point(positions, to)) else {
                return from;
            };
            let (df, dt) = (
                distance.get(from as usize).copied().unwrap_or(0.0),
                distance.get(to as usize).copied().unwrap_or(0.0),
            );
            let t = if df == dt { 0.5 } else { df / (df - dt) }.clamp(0.0, 1.0);
            let index = out.positions.len() as u32;
            out.positions.push((p + (q - p) * t).to_array());
            if let Some(values) = out.values.as_mut() {
                let at = |i: u32| values.get(i as usize).copied().unwrap_or(0.0);
                let value = at(from) + (at(to) - at(from)) * t;
                values.push(value);
            }
            on_edge.insert(key, index);
            index
        };
        if count == 1 {
            // x kept: x, xy, zx; the outline runs xy → zx.
            let (xy, zx) = (cross(x, y), cross(z, x));
            out.triangles.push([x, xy, zx]);
            next.insert(xy, zx);
        } else {
            // z removed: x, y, yz, zx; the outline runs yz → zx.
            let (yz, zx) = (cross(y, z), cross(z, x));
            out.triangles.push([x, y, yz]);
            out.triangles.push([x, yz, zx]);
            next.insert(yz, zx);
        }
    }

    // Join the pieces into outlines.
    let mut starts: Vec<u32> = next.keys().copied().collect();
    starts.sort_unstable();
    let mut used: HashMap<u32, bool> = HashMap::new();
    for start in starts {
        if used.contains_key(&start) {
            continue;
        }
        let mut outline = vec![start];
        used.insert(start, true);
        let mut at = start;
        let closed = loop {
            match next.get(&at) {
                Some(&following) if following == start => break true,
                Some(&following) if !used.contains_key(&following) => {
                    used.insert(following, true);
                    outline.push(following);
                    at = following;
                }
                _ => break false,
            }
        };
        if closed && outline.len() >= 3 {
            out.outlines.push(outline);
        } else {
            out.open_pieces += 1;
        }
    }
    out
}

/// Whether `p` lies inside the polygon `ring` (crossing number).
fn inside(p: Vec2, ring: &[Vec2]) -> bool {
    let mut result = false;
    let mut j = ring.len().wrapping_sub(1);
    for (i, a) in ring.iter().enumerate() {
        if let Some(b) = ring.get(j) {
            if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
                result = !result;
            }
        }
        j = i;
    }
    result
}

fn area(ring: &[Vec2]) -> f32 {
    let mut sum = 0.0;
    for (i, a) in ring.iter().enumerate() {
        if let Some(b) = ring.get((i + 1) % ring.len()) {
            sum += a.perp_dot(*b);
        }
    }
    0.5 * sum
}

/// Fills the outlines of `clipped` (which lie on `plane`).
pub fn cap(clipped: &Clipped, plane: &CutPlane) -> Cap {
    let normal = plane.normal.normalize_or_zero();
    let across = normal.any_orthonormal_vector();
    let up = normal.cross(across);
    let flat = |p: Vec3| Vec2::new((p - plane.point).dot(across), (p - plane.point).dot(up));
    let rings: Vec<Vec<Vec2>> = clipped
        .outlines
        .iter()
        .map(|outline| {
            outline
                .iter()
                .filter_map(|&i| point(&clipped.positions, i))
                .map(flat)
                .collect()
        })
        .collect();
    let sizes: Vec<f32> = rings.iter().map(|ring| area(ring).abs()).collect();
    // Which outlines each lies inside; its depth is how many.
    let within: Vec<Vec<usize>> = rings
        .iter()
        .enumerate()
        .map(|(i, ring)| {
            let Some(&probe) = ring.first() else {
                return Vec::new();
            };
            rings
                .iter()
                .enumerate()
                .filter(|(j, other)| *j != i && inside(probe, other))
                .map(|(j, _)| j)
                .collect()
        })
        .collect();

    let mut result = Cap::default();
    let mut earcut = Earcut::new();
    let mut local: Vec<u32> = Vec::new();
    for (outer, containing) in within.iter().enumerate() {
        if containing.len() % 2 == 1 {
            continue; // a hole; filled with its outer outline
        }
        // Holes: outlines one deeper whose smallest enclosing outline is this.
        let holes: Vec<usize> = within
            .iter()
            .enumerate()
            .filter(|(_, theirs)| theirs.len() == containing.len() + 1)
            .filter(|(_, theirs)| {
                theirs
                    .iter()
                    .copied()
                    .min_by(|a, b| {
                        let size = |k: &usize| sizes.get(*k).copied().unwrap_or(0.0);
                        size(a).total_cmp(&size(b))
                    })
                    .is_some_and(|nearest| nearest == outer)
            })
            .map(|(hole, _)| hole)
            .collect();
        let mut points: Vec<[f32; 2]> = Vec::new();
        let mut corners: Vec<u32> = Vec::new();
        let mut hole_starts: Vec<u32> = Vec::new();
        for (n, ring) in std::iter::once(outer).chain(holes).enumerate() {
            if n > 0 {
                hole_starts.push(points.len() as u32);
            }
            let (Some(flat_ring), Some(outline)) = (rings.get(ring), clipped.outlines.get(ring))
            else {
                continue;
            };
            points.extend(flat_ring.iter().map(|p| p.to_array()));
            corners.extend(outline.iter().copied());
        }
        earcut.earcut(points.iter().copied(), &hole_starts, &mut local);
        let base = result.positions.len() as u32;
        result.positions.extend(
            corners
                .iter()
                .filter_map(|&i| clipped.positions.get(i as usize).copied()),
        );
        for triangle in local.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|k| triangle.get(k).copied().unwrap_or(0) + base);
            let corner = |i: u32| point(&result.positions, i).unwrap_or(Vec3::ZERO);
            let facing = (corner(b) - corner(a))
                .cross(corner(c) - corner(a))
                .dot(normal);
            result
                .triangles
                .push(if facing >= 0.0 { [a, b, c] } else { [a, c, b] });
        }
    }
    result
}

#[cfg(test)]
#[allow(
    clippy::indexing_slicing,
    reason = "fixtures of known size; an index out of range fails the test either way"
)]
mod tests {
    use super::*;

    /// A closed box from `low` to `high`: 8 corners, 12 triangles wound
    /// outwards.
    fn cube(low: Vec3, high: Vec3) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
        let positions = (0..8)
            .map(|i| {
                [
                    if i & 1 == 0 { low.x } else { high.x },
                    if i & 2 == 0 { low.y } else { high.y },
                    if i & 4 == 0 { low.z } else { high.z },
                ]
            })
            .collect();
        let faces = [
            [0, 2, 3, 1], // z low
            [4, 5, 7, 6], // z high
            [0, 1, 5, 4], // y low
            [2, 6, 7, 3], // y high
            [0, 4, 6, 2], // x low
            [1, 3, 7, 5], // x high
        ];
        let triangles = faces
            .iter()
            .flat_map(|[a, b, c, d]| [[*a, *b, *c], [*a, *c, *d]])
            .collect();
        (positions, triangles)
    }

    fn cap_area(cap: &Cap) -> f32 {
        cap.triangles
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| point(&cap.positions, i).unwrap_or(Vec3::ZERO));
                0.5 * (b - a).cross(c - a).length()
            })
            .sum()
    }

    #[test]
    fn a_box_cut_across_keeps_its_near_half_and_its_face_is_filled() {
        let (positions, triangles) = cube(Vec3::ZERO, Vec3::new(2.0, 1.0, 1.0));
        let plane = CutPlane {
            point: Vec3::new(0.5, 0.0, 0.0),
            normal: Vec3::X,
        };
        // Values equal to x, so a new vertex on the cut must carry 0.5.
        let values: Vec<f32> = positions.iter().map(|p| p[0]).collect();
        let clipped = clip(&positions, &triangles, Some(&values), &plane);
        // Every corner of every kept triangle is on the kept side.
        for triangle in &clipped.triangles {
            for &i in triangle {
                let p = point(&clipped.positions, i).unwrap_or(Vec3::splat(f32::NAN));
                assert!(plane.distance(p) <= 1e-6, "{p}");
            }
        }
        // One closed outline: the four edges along x that the plane crosses
        // and the four diagonals of the side faces' triangles.
        assert_eq!((clipped.outlines.len(), clipped.open_pieces), (1, 0));
        let new_values = clipped.values.as_deref().unwrap_or_default();
        for &i in &clipped.outlines[0] {
            let p = point(&clipped.positions, i).unwrap_or(Vec3::ZERO);
            assert!((p.x - 0.5).abs() < 1e-6);
            assert!((new_values[i as usize] - 0.5).abs() < 1e-6);
        }
        // The face fills the 1 × 1 section and faces the removed side.
        let face = cap(&clipped, &plane);
        assert!((cap_area(&face) - 1.0).abs() < 1e-5, "{}", cap_area(&face));
        for t in &face.triangles {
            let [a, b, c] = t.map(|i| point(&face.positions, i).unwrap_or(Vec3::ZERO));
            assert!((b - a).cross(c - a).dot(Vec3::X) > 0.0);
        }
        // Removing the other side keeps the far part, with the same face.
        let other = CutPlane {
            normal: -Vec3::X,
            ..plane
        };
        let far = clip(&positions, &triangles, None, &other);
        assert!((cap_area(&cap(&far, &other)) - 1.0).abs() < 1e-5);
        // A plane that misses the surface keeps it whole, or removes it.
        let beyond = CutPlane {
            point: Vec3::new(5.0, 0.0, 0.0),
            normal: Vec3::X,
        };
        let whole = clip(&positions, &triangles, None, &beyond);
        assert_eq!(whole.triangles, triangles);
        assert!(whole.outlines.is_empty() && cap(&whole, &beyond).triangles.is_empty());
        let before = CutPlane {
            point: Vec3::new(-5.0, 0.0, 0.0),
            normal: Vec3::X,
        };
        assert!(clip(&positions, &triangles, None, &before)
            .triangles
            .is_empty());
    }

    #[test]
    fn a_hollow_section_is_filled_around_its_hole() {
        // A box with a smaller box inside it, wound inwards (the inner
        // wall of a hollow solid): the section is a 4 × 4 square with a
        // 2 × 2 hole.
        let (mut positions, mut triangles) = cube(Vec3::ZERO, Vec3::splat(4.0));
        let (inner, inner_triangles) = cube(Vec3::splat(1.0), Vec3::splat(3.0));
        let offset = positions.len() as u32;
        positions.extend(inner);
        triangles.extend(
            inner_triangles
                .iter()
                .map(|[a, b, c]| [a + offset, c + offset, b + offset]),
        );
        let plane = CutPlane {
            point: Vec3::splat(2.0),
            normal: Vec3::Z,
        };
        let clipped = clip(&positions, &triangles, None, &plane);
        assert_eq!((clipped.outlines.len(), clipped.open_pieces), (2, 0));
        let face = cap(&clipped, &plane);
        assert!((cap_area(&face) - 12.0).abs() < 1e-4, "{}", cap_area(&face));
    }

    #[test]
    fn an_open_surface_leaves_its_outline_unfilled() {
        // One triangle crossing the plane: its piece of outline does not
        // close, so nothing is filled; the triangle is still cut.
        let positions = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]];
        let plane = CutPlane {
            point: Vec3::new(1.0, 0.0, 0.0),
            normal: Vec3::X,
        };
        let clipped = clip(&positions, &[[0, 1, 2]], None, &plane);
        assert_eq!((clipped.outlines.len(), clipped.open_pieces), (0, 1));
        assert_eq!(clipped.triangles.len(), 2);
        assert!(cap(&clipped, &plane).triangles.is_empty());
    }
}
