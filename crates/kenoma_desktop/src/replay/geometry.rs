//! The geometry the player does on the processor: cutting surfaces open
//! with a plane, and finding the surface point under the pointer.
//!
//! A recording holds only the muscles' outer surfaces, so a cut shows the
//! inside of each surface (and what lies behind it), not a filled section.

// Triangle corners index the vertex list they come with; every access goes
// through `corner`, which checks.

use glam::{Mat4, Vec2, Vec3};

/// A plane that removes what lies on its positive side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CutPlane {
    pub point: Vec3,
    /// Unit normal, pointing to the side that is removed.
    pub normal: Vec3,
}

impl CutPlane {
    /// Signed distance of `point` from the plane, positive on the side
    /// removed.
    pub fn distance(&self, point: Vec3) -> f32 {
        (point - self.point).dot(self.normal)
    }

    /// The same plane in the frame that `to_world` carries into the world.
    pub fn in_frame(&self, to_world: &Mat4) -> Self {
        let back = to_world.inverse();
        Self {
            point: back.transform_point3(self.point),
            normal: to_world
                .transpose()
                .transform_vector3(self.normal)
                .normalize_or_zero(),
        }
    }
}

fn corner(positions: &[[f32; 3]], index: u32) -> Option<Vec3> {
    positions.get(index as usize).map(|p| Vec3::from_array(*p))
}

/// The triangles of a surface that are kept by `plane`: those whose centre
/// lies on the kept side. Triangles with a corner outside the vertex list
/// are dropped.
pub fn kept_triangles(
    positions: &[[f32; 3]],
    triangles: &[[u32; 3]],
    plane: &CutPlane,
) -> Vec<[u32; 3]> {
    triangles
        .iter()
        .filter(|triangle| {
            let corners = triangle.map(|i| corner(positions, i));
            match corners {
                [Some(a), Some(b), Some(c)] => plane.distance((a + b + c) / 3.0) <= 0.0,
                _ => false,
            }
        })
        .copied()
        .collect()
}

/// Where a ray meets a surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    /// Distance along the ray, in units of its direction's length.
    pub distance: f32,
    pub triangle: [u32; 3],
    /// Weights of the triangle's three corners at the point met.
    pub weights: [f32; 3],
}

impl Hit {
    /// A per-vertex quantity at the point met, blended between the
    /// triangle's corners as the renderer blends their colours.
    pub fn blend(&self, values: &[f32]) -> Option<f32> {
        let mut sum = 0.0;
        for (index, weight) in self.triangle.iter().zip(self.weights) {
            sum += values.get(*index as usize)? * weight;
        }
        Some(sum)
    }
}

/// The nearest point where the ray from `origin` along `direction` meets
/// a triangle of the surface (Möller–Trumbore), from either side.
pub fn nearest_hit(
    origin: Vec3,
    direction: Vec3,
    positions: &[[f32; 3]],
    triangles: &[[u32; 3]],
    transform: &Mat4,
) -> Option<Hit> {
    let mut best: Option<Hit> = None;
    for triangle in triangles {
        let [Some(a), Some(b), Some(c)] = triangle.map(|i| corner(positions, i)) else {
            continue;
        };
        let (a, b, c) = (
            transform.transform_point3(a),
            transform.transform_point3(b),
            transform.transform_point3(c),
        );
        let (ab, ac) = (b - a, c - a);
        let p = direction.cross(ac);
        let det = ab.dot(p);
        if det.abs() < f32::EPSILON * ab.length() * ac.length() * direction.length() {
            continue;
        }
        let inverse = 1.0 / det;
        let s = origin - a;
        let u = s.dot(p) * inverse;
        if !(0.0..=1.0).contains(&u) {
            continue;
        }
        let q = s.cross(ab);
        let v = direction.dot(q) * inverse;
        if v < 0.0 || u + v > 1.0 {
            continue;
        }
        let distance = ac.dot(q) * inverse;
        if distance > 0.0 && best.is_none_or(|hit| distance < hit.distance) {
            best = Some(Hit {
                distance,
                triangle: *triangle,
                weights: [1.0 - u - v, u, v],
            });
        }
    }
    best
}

/// The ray through the point `pointer` of a view `size` pixels across
/// (x right, y down from the top left), for the camera whose combined
/// projection and view matrix is `view_projection`: its origin on the near
/// plane and its direction towards the far plane.
pub fn pointer_ray(view_projection: &Mat4, pointer: Vec2, size: Vec2) -> Option<(Vec3, Vec3)> {
    if size.x <= 0.0 || size.y <= 0.0 {
        return None;
    }
    let x = pointer.x / size.x * 2.0 - 1.0;
    let y = 1.0 - pointer.y / size.y * 2.0;
    let inverse = view_projection.inverse();
    let near = inverse.project_point3(Vec3::new(x, y, 0.0));
    let far = inverse.project_point3(Vec3::new(x, y, 1.0));
    let direction = far - near;
    (near.is_finite() && direction.length_squared() > 0.0).then_some((near, direction))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A unit square in the plane z = 0, as two triangles.
    fn square() -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
        (
            vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            vec![[0, 1, 2], [0, 2, 3]],
        )
    }

    #[test]
    fn a_cut_keeps_the_triangles_whose_centres_lie_behind_it() {
        let (positions, triangles) = square();
        // Removes x > 0.5: triangle 0 (centre x = 2/3) goes, 1 (x = 1/3) stays.
        let plane = CutPlane {
            point: Vec3::new(0.5, 0.0, 0.0),
            normal: Vec3::X,
        };
        assert_eq!(kept_triangles(&positions, &triangles, &plane), [[0, 2, 3]]);
        let flipped = CutPlane {
            normal: -Vec3::X,
            ..plane
        };
        assert_eq!(
            kept_triangles(&positions, &triangles, &flipped),
            [[0, 1, 2]]
        );
        // A corner outside the list drops its triangle rather than panicking.
        assert!(kept_triangles(&positions, &[[0, 1, 9]], &flipped).is_empty());
    }

    #[test]
    fn a_plane_carried_into_a_body_frame_cuts_the_same_points() {
        let to_world =
            Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0)) * Mat4::from_rotation_z(0.7);
        let plane = CutPlane {
            point: Vec3::new(0.2, 2.1, 3.0),
            normal: Vec3::new(1.0, 1.0, 0.0).normalize(),
        };
        let local = plane.in_frame(&to_world);
        for point in [
            Vec3::ZERO,
            Vec3::new(0.3, -0.4, 0.1),
            Vec3::new(-1.0, 2.0, 0.5),
        ] {
            let world = to_world.transform_point3(point);
            assert!((local.distance(point) - plane.distance(world)).abs() < 1e-5);
        }
    }

    #[test]
    fn the_pointer_finds_the_nearest_surface_and_blends_its_values() {
        let (positions, triangles) = square();
        let lifted = Mat4::from_translation(Vec3::new(0.0, 0.0, 0.5));
        // Looking down -z at (0.25, 0.75): the lifted copy is met first.
        let origin = Vec3::new(0.25, 0.75, 2.0);
        let down = Vec3::new(0.0, 0.0, -1.0);
        let near = nearest_hit(origin, down, &positions, &triangles, &lifted);
        let far = nearest_hit(origin, down, &positions, &triangles, &Mat4::IDENTITY);
        let (Some(near), Some(far)) = (near, far) else {
            panic!("both surfaces lie under the pointer");
        };
        assert!((near.distance - 1.5).abs() < 1e-6 && (far.distance - 2.0).abs() < 1e-6);
        // Values 0, 10, 30, 20 at the corners (0, 0), (1, 0), (1, 1), (0, 1)
        // are 10x + 20y, so 17.5 at (0.25, 0.75).
        let values = [0.0, 10.0, 30.0, 20.0];
        assert_eq!(near.triangle, [0, 2, 3]);
        assert!((near.blend(&values).unwrap_or(f32::NAN) - 17.5).abs() < 1e-5);
        // Missing the square misses.
        let outside = Vec3::new(2.0, 2.0, 2.0);
        assert!(nearest_hit(outside, down, &positions, &triangles, &Mat4::IDENTITY).is_none());
    }

    #[test]
    fn the_ray_through_the_middle_of_the_view_runs_along_the_line_of_sight() {
        let view = Mat4::look_at_rh(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y);
        let projection = Mat4::perspective_rh(0.6, 1.5, 0.01, 50.0);
        let ray = pointer_ray(
            &(projection * view),
            Vec2::new(300.0, 200.0),
            Vec2::new(600.0, 400.0),
        );
        let Some((origin, direction)) = ray else {
            panic!("a view of positive size has a ray");
        };
        assert!(origin.x.abs() < 1e-4 && origin.y.abs() < 1e-4);
        assert!(direction.normalize().dot(-Vec3::Z) > 0.9999);
        assert!(pointer_ray(&(projection * view), Vec2::ZERO, Vec2::ZERO).is_none());
    }
}
