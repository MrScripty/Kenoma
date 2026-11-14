//! The four unit meshes that every solid is an instance of.

use std::f32::consts::{PI, TAU};

use super::Shape;

/// Segment counts, matching the browser viewer's shapes.
const SPHERE_SEGMENTS: u32 = 28;
const SPHERE_RINGS: u32 = 18;
const RADIAL_SEGMENTS: u32 = 20;

/// Where one shape's triangles sit in the shared buffers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ShapeRange {
    pub first_index: u32,
    pub index_count: u32,
    pub base_vertex: i32,
}

/// All unit shapes packed into one position, one normal and one index array.
pub(crate) struct UnitShapes {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    ranges: [ShapeRange; 4],
}

impl UnitShapes {
    pub(crate) fn build() -> Self {
        let mut shapes = Self {
            positions: Vec::new(),
            normals: Vec::new(),
            indices: Vec::new(),
            ranges: [ShapeRange::default(); 4],
        };
        for shape in Shape::ALL {
            let mut part = Part::default();
            match shape {
                Shape::Sphere => part.sphere(),
                Shape::Cylinder => part.cylinder(),
                Shape::Cone => part.cone(),
                Shape::Cuboid => part.cuboid(),
            }
            let range = ShapeRange {
                first_index: shapes.indices.len() as u32,
                index_count: part.indices.len() as u32,
                base_vertex: shapes.positions.len() as i32,
            };
            if let Some(slot) = shapes.ranges.get_mut(shape.slot()) {
                *slot = range;
            }
            shapes.positions.append(&mut part.positions);
            shapes.normals.append(&mut part.normals);
            shapes.indices.append(&mut part.indices);
        }
        shapes
    }

    pub(crate) fn range(&self, shape: Shape) -> ShapeRange {
        self.ranges.get(shape.slot()).copied().unwrap_or_default()
    }
}

/// One shape under construction, with indices local to the shape.
#[derive(Default)]
struct Part {
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    indices: Vec<u32>,
}

impl Part {
    fn vertex(&mut self, position: [f32; 3], normal: [f32; 3]) -> u32 {
        self.positions.push(position);
        self.normals.push(normal);
        (self.positions.len() - 1) as u32
    }

    fn triangle(&mut self, a: u32, b: u32, c: u32) {
        self.indices.extend([a, b, c]);
    }

    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.triangle(a, b, c);
        self.triangle(a, c, d);
    }

    /// Radius 1, centred on the origin, poles on the y axis.
    fn sphere(&mut self) {
        for ring in 0..=SPHERE_RINGS {
            let polar = PI * ring as f32 / SPHERE_RINGS as f32;
            for segment in 0..=SPHERE_SEGMENTS {
                let around = TAU * segment as f32 / SPHERE_SEGMENTS as f32;
                let point = [
                    polar.sin() * around.cos(),
                    polar.cos(),
                    polar.sin() * around.sin(),
                ];
                self.vertex(point, point);
            }
        }
        let stride = SPHERE_SEGMENTS + 1;
        for ring in 0..SPHERE_RINGS {
            for segment in 0..SPHERE_SEGMENTS {
                let a = ring * stride + segment;
                let b = a + stride;
                self.quad(a, b, b + 1, a + 1);
            }
        }
    }

    /// A disc of radius 1 at height `y` facing along `normal_y` (±1).
    fn cap(&mut self, y: f32, normal_y: f32) {
        let normal = [0.0, normal_y, 0.0];
        let centre = self.vertex([0.0, y, 0.0], normal);
        let first = centre + 1;
        for segment in 0..=RADIAL_SEGMENTS {
            let around = TAU * segment as f32 / RADIAL_SEGMENTS as f32;
            self.vertex([around.cos(), y, around.sin()], normal);
        }
        for segment in 0..RADIAL_SEGMENTS {
            self.triangle(centre, first + segment, first + segment + 1);
        }
    }

    /// Radius 1, from y = -0.5 to y = 0.5, with both ends closed.
    fn cylinder(&mut self) {
        let first = self.positions.len() as u32;
        for segment in 0..=RADIAL_SEGMENTS {
            let around = TAU * segment as f32 / RADIAL_SEGMENTS as f32;
            let (x, z) = (around.cos(), around.sin());
            self.vertex([x, -0.5, z], [x, 0.0, z]);
            self.vertex([x, 0.5, z], [x, 0.0, z]);
        }
        for segment in 0..RADIAL_SEGMENTS {
            let a = first + 2 * segment;
            self.quad(a, a + 1, a + 3, a + 2);
        }
        self.cap(0.5, 1.0);
        self.cap(-0.5, -1.0);
    }

    /// Base of radius 1 at y = -0.5, point at y = 0.5, base closed.
    fn cone(&mut self) {
        // The side leans in at 45°: its outward normal is (cos, 1, sin) / √2.
        let slope = std::f32::consts::FRAC_1_SQRT_2;
        let first = self.positions.len() as u32;
        for segment in 0..=RADIAL_SEGMENTS {
            let around = TAU * segment as f32 / RADIAL_SEGMENTS as f32;
            let (x, z) = (around.cos(), around.sin());
            self.vertex([x, -0.5, z], [x * slope, slope, z * slope]);
            // Each segment gets its own tip vertex so the shading stays smooth
            // around the cone instead of pinching to one averaged normal.
            let middle = around + PI / RADIAL_SEGMENTS as f32;
            self.vertex(
                [0.0, 0.5, 0.0],
                [middle.cos() * slope, slope, middle.sin() * slope],
            );
        }
        for segment in 0..RADIAL_SEGMENTS {
            let a = first + 2 * segment;
            self.triangle(a, a + 1, a + 2);
        }
        self.cap(-0.5, -1.0);
    }

    /// Spans -1 to 1 on every axis, with a flat normal per face.
    fn cuboid(&mut self) {
        // Each face: its outward normal and the two in-plane axes.
        const FACES: [([f32; 3], [f32; 3], [f32; 3]); 6] = [
            ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
            ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
            ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
            ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            ([0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
        ];
        for (normal, u, v) in FACES {
            let corner = |su: f32, sv: f32| {
                [
                    normal[0] + su * u[0] + sv * v[0],
                    normal[1] + su * u[1] + sv * v[1],
                    normal[2] + su * u[2] + sv * v[2],
                ]
            };
            let a = self.vertex(corner(-1.0, -1.0), normal);
            let b = self.vertex(corner(1.0, -1.0), normal);
            let c = self.vertex(corner(1.0, 1.0), normal);
            let d = self.vertex(corner(-1.0, 1.0), normal);
            self.quad(a, b, c, d);
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::indexing_slicing,
    reason = "the assertions index buffers through ranges the builder just reported"
)]
mod tests {
    use super::*;

    fn length(v: [f32; 3]) -> f32 {
        (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
    }

    #[test]
    fn every_shape_has_unit_normals_and_in_range_indices() {
        let shapes = UnitShapes::build();
        assert_eq!(shapes.positions.len(), shapes.normals.len());
        assert!(shapes
            .normals
            .iter()
            .all(|n| (length(*n) - 1.0).abs() < 1e-5));
        for shape in Shape::ALL {
            let range = shapes.range(shape);
            assert!(range.index_count > 0 && range.index_count.is_multiple_of(3));
            let next_base = Shape::ALL
                .iter()
                .map(|s| shapes.range(*s).base_vertex)
                .filter(|base| *base > range.base_vertex)
                .min()
                .unwrap_or(shapes.positions.len() as i32);
            let vertex_count = (next_base - range.base_vertex) as u32;
            let first = range.first_index as usize;
            let last = first + range.index_count as usize;
            assert!(shapes.indices[first..last]
                .iter()
                .all(|i| *i < vertex_count));
        }
    }

    #[test]
    fn shapes_have_their_documented_sizes() {
        let shapes = UnitShapes::build();
        let points = |shape: Shape| {
            let range = shapes.range(shape);
            let first = range.first_index as usize;
            shapes.indices[first..first + range.index_count as usize]
                .iter()
                .map(|i| shapes.positions[(range.base_vertex as u32 + i) as usize])
                .collect::<Vec<_>>()
        };
        assert!(points(Shape::Sphere)
            .iter()
            .all(|p| (length(*p) - 1.0).abs() < 1e-5));
        assert!(points(Shape::Cylinder)
            .iter()
            .all(|p| p[1].abs() <= 0.5 && length([p[0], 0.0, p[2]]) <= 1.0 + 1e-5));
        let cone = points(Shape::Cone);
        assert!(cone.contains(&[0.0, 0.5, 0.0]));
        assert!(cone.iter().all(|p| p[1] == 0.5 || p[1] == -0.5));
        assert!(points(Shape::Cuboid)
            .iter()
            .all(|p| p.iter().all(|c| c.abs() == 1.0)));
    }
}
