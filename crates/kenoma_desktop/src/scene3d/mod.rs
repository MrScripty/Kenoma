//! A 3D viewport that renders with wgpu into an offscreen texture.
//!
//! This module knows nothing about laboratories or about egui. A caller
//! describes one frame as a [`Scene`] — solid shapes, line segments and
//! references to persistent triangle meshes — and hands it to a [`Renderer`]
//! with a camera [`View`]. The renderer owns the GPU resources and the
//! offscreen colour target; the caller shows that target however it likes.
//!
//! Three kinds of drawable cover both the teaching labs and the later arm
//! workspace:
//!
//! - **Solids**: spheres, cylinders, cones and boxes, drawn as instances of
//!   four unit meshes. Thousands cost one draw call per shape.
//! - **Lines**: segments expanded to screen-facing quads in the vertex
//!   shader, so their thickness is a number of pixels at any distance.
//! - **Meshes**: triangle surfaces that live on the GPU between frames. A
//!   deforming surface re-uploads only its vertex positions (and normals)
//!   each frame; see [`Renderer::update_mesh_vertices`].
//!
//! Colours carry opacity. Anything not fully opaque is drawn after the opaque
//! geometry, farthest first, without writing depth.

mod camera;
mod geometry;
mod mesh;
mod renderer;

pub use camera::{
    pixels_from_ndc, place_label, Framing, OrbitCamera, View, FAR, FOV_Y_DEGREES, MAX_ELEVATION,
    MAX_ZOOM, MIN_ZOOM, NEAR,
};
pub use mesh::{compute_vertex_normals, MeshData, MeshError, MeshId, MeshInfo};
pub use renderer::{
    read_texture_rgba8, Environment, ReadbackError, RenderError, RenderStats, Renderer,
    RendererOptions, COLOR_FORMAT,
};

use glam::{Mat3, Mat4, Quat, Vec3};

/// A colour in linear light with straight (not premultiplied) opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    /// Opacity from 0 (invisible) to 1 (opaque).
    pub a: f32,
}

impl Rgba {
    pub const WHITE: Self = Self::linear(1.0, 1.0, 1.0);

    /// An opaque colour from linear-light components.
    pub const fn linear(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// An opaque colour from a `0xRRGGBB` sRGB value, as written in CSS.
    pub fn from_srgb_hex(hex: u32) -> Self {
        let channel = |shift: u32| linear_from_srgb(((hex >> shift) & 0xff) as f32 / 255.0);
        Self::linear(channel(16), channel(8), channel(0))
    }

    /// The same colour with a different opacity.
    pub fn with_opacity(self, opacity: f32) -> Self {
        Self {
            a: opacity.clamp(0.0, 1.0),
            ..self
        }
    }

    pub fn is_opaque(self) -> bool {
        self.a >= 1.0
    }

    /// Scales the light this colour carries, leaving opacity alone.
    pub fn scaled(self, factor: f32) -> Self {
        Self {
            r: self.r * factor,
            g: self.g * factor,
            b: self.b * factor,
            a: self.a,
        }
    }

    /// The sRGB-encoded components, each from 0 to 1, with opacity unchanged.
    pub fn to_srgb(self) -> [f32; 4] {
        [
            srgb_from_linear(self.r),
            srgb_from_linear(self.g),
            srgb_from_linear(self.b),
            self.a,
        ]
    }

    pub(crate) fn to_array(self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

/// Decodes one sRGB channel (0 to 1) to linear light.
pub fn linear_from_srgb(encoded: f32) -> f32 {
    if encoded <= 0.040_45 {
        encoded / 12.92
    } else {
        ((encoded + 0.055) / 1.055).powf(2.4)
    }
}

/// Encodes one linear-light channel (0 to 1) as sRGB.
pub fn srgb_from_linear(linear: f32) -> f32 {
    let linear = linear.clamp(0.0, 1.0);
    if linear <= 0.003_130_8 {
        linear * 12.92
    } else {
        1.055 * linear.powf(1.0 / 2.4) - 0.055
    }
}

/// The unit meshes that solids are instances of.
///
/// Each is centred on the origin. The cylinder and cone have radius 1 and
/// height 1 along +y; the cone's tip is at +y. The sphere has radius 1 and the
/// cuboid spans -1 to 1 on every axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Sphere,
    Cylinder,
    Cone,
    Cuboid,
}

impl Shape {
    pub(crate) const ALL: [Self; 4] = [Self::Sphere, Self::Cylinder, Self::Cone, Self::Cuboid];

    pub(crate) fn slot(self) -> usize {
        match self {
            Self::Sphere => 0,
            Self::Cylinder => 1,
            Self::Cone => 2,
            Self::Cuboid => 3,
        }
    }
}

/// One instance of a unit [`Shape`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    pub shape: Shape,
    /// Places the unit shape in the world.
    pub transform: Mat4,
    pub color: Rgba,
}

/// A straight line between two world points, `width` logical pixels thick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    pub from: Vec3,
    pub to: Vec3,
    pub width: f32,
    pub color: Rgba,
}

/// A request to draw a persistent mesh this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshDraw {
    pub mesh: MeshId,
    /// Places the mesh in the world; the identity for meshes already in world coordinates.
    pub transform: Mat4,
    pub color: Rgba,
}

/// Everything to draw in one frame. Cheap to clear and refill.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    solids: Vec<Solid>,
    segments: Vec<Segment>,
    meshes: Vec<MeshDraw>,
}

impl Scene {
    pub fn new() -> Self {
        Self::default()
    }

    /// Removes every drawable but keeps the allocations for the next frame.
    pub fn clear(&mut self) {
        self.solids.clear();
        self.segments.clear();
        self.meshes.clear();
    }

    pub fn solids(&self) -> &[Solid] {
        &self.solids
    }

    pub fn segments(&self) -> &[Segment] {
        &self.segments
    }

    pub fn meshes(&self) -> &[MeshDraw] {
        &self.meshes
    }

    pub fn is_empty(&self) -> bool {
        self.solids.is_empty() && self.segments.is_empty() && self.meshes.is_empty()
    }

    /// Adds a solid with an explicit transform.
    pub fn solid(&mut self, shape: Shape, transform: Mat4, color: Rgba) {
        self.solids.push(Solid {
            shape,
            transform,
            color,
        });
    }

    pub fn sphere(&mut self, center: Vec3, radius: f32, color: Rgba) {
        self.solid(
            Shape::Sphere,
            Mat4::from_scale_rotation_translation(Vec3::splat(radius), Quat::IDENTITY, center),
            color,
        );
    }

    /// A flat-ended round bar from `from` to `to`.
    pub fn cylinder(&mut self, from: Vec3, to: Vec3, radius: f32, color: Rgba) {
        self.solid(Shape::Cylinder, bar_transform(from, to, radius), color);
    }

    /// A round bar with hemispherical ends: one cylinder and a sphere at each end.
    pub fn capsule(&mut self, from: Vec3, to: Vec3, radius: f32, color: Rgba) {
        self.cylinder(from, to, radius, color);
        self.sphere(from, radius, color);
        self.sphere(to, radius, color);
    }

    /// A cone whose base of `radius` is centred on `base` and whose point is at `tip`.
    pub fn cone(&mut self, base: Vec3, tip: Vec3, radius: f32, color: Rgba) {
        self.solid(Shape::Cone, bar_transform(base, tip, radius), color);
    }

    /// A rectangular block. `axes[i]` is the world direction of the block's
    /// local axis `i`; `half_extents[i]` is its half-length along that axis.
    pub fn cuboid(&mut self, center: Vec3, half_extents: Vec3, axes: [Vec3; 3], color: Rgba) {
        let [x, y, z] = axes;
        let basis = Mat3::from_cols(
            x.normalize_or_zero() * half_extents.x,
            y.normalize_or_zero() * half_extents.y,
            z.normalize_or_zero() * half_extents.z,
        );
        self.solid(
            Shape::Cuboid,
            Mat4::from_translation(center) * Mat4::from_mat3(basis),
            color,
        );
    }

    pub fn segment(&mut self, from: Vec3, to: Vec3, width: f32, color: Rgba) {
        self.segments.push(Segment {
            from,
            to,
            width,
            color,
        });
    }

    /// Connects consecutive points with segments.
    pub fn polyline(&mut self, points: &[Vec3], width: f32, color: Rgba) {
        for pair in points.windows(2) {
            if let [from, to] = *pair {
                self.segment(from, to, width, color);
            }
        }
    }

    /// Draws a mesh created with [`Renderer::create_mesh`].
    pub fn mesh(&mut self, mesh: MeshId, transform: Mat4, color: Rgba) {
        self.meshes.push(MeshDraw {
            mesh,
            transform,
            color,
        });
    }
}

/// The transform that carries a unit cylinder or cone (radius 1, height 1,
/// along +y, centred on the origin) onto the bar from `from` to `to`.
pub fn bar_transform(from: Vec3, to: Vec3, radius: f32) -> Mat4 {
    let axis = to - from;
    let length = axis.length();
    let rotation = if length > 1e-12 {
        Quat::from_rotation_arc(Vec3::Y, axis / length)
    } else {
        Quat::IDENTITY
    };
    Mat4::from_scale_rotation_translation(
        Vec3::new(radius, length.max(1e-9), radius),
        rotation,
        from + axis * 0.5,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgb_hex_decodes_to_linear_light_and_back() {
        let grey = Rgba::from_srgb_hex(0x808080);
        // sRGB 128/255 = 0.50196 decodes to 0.21586.
        assert!((grey.r - 0.215_86).abs() < 1e-4);
        assert_eq!(grey.r, grey.g);
        assert_eq!(grey.g, grey.b);
        assert!(grey.is_opaque());
        let encoded = grey.to_srgb();
        assert!((encoded[0] - 128.0 / 255.0).abs() < 1e-5);
        assert_eq!(Rgba::from_srgb_hex(0xff0000), Rgba::linear(1.0, 0.0, 0.0));
        assert!(!Rgba::WHITE.with_opacity(0.55).is_opaque());
    }

    #[test]
    fn bar_transform_maps_the_unit_cylinder_onto_the_segment() {
        let from = Vec3::new(1.0, 0.0, 0.0);
        let to = Vec3::new(1.0, 0.0, 4.0);
        let transform = bar_transform(from, to, 0.25);
        // The unit cylinder's end centres are at y = ±0.5.
        let bottom = transform.transform_point3(Vec3::new(0.0, -0.5, 0.0));
        let top = transform.transform_point3(Vec3::new(0.0, 0.5, 0.0));
        assert!((bottom - from).length() < 1e-5);
        assert!((top - to).length() < 1e-5);
        // A point on the unit rim ends up 0.25 from the axis.
        let rim = transform.transform_point3(Vec3::new(1.0, 0.0, 0.0));
        let centre = (from + to) / 2.0;
        assert!(((rim - centre).length() - 0.25).abs() < 1e-5);
        assert!((rim - centre).dot(to - from).abs() < 1e-5);
    }

    #[test]
    fn capsule_is_one_cylinder_and_two_end_spheres() {
        let mut scene = Scene::new();
        scene.capsule(Vec3::ZERO, Vec3::new(0.0, 2.0, 0.0), 0.1, Rgba::WHITE);
        let shapes: Vec<Shape> = scene.solids().iter().map(|s| s.shape).collect();
        assert_eq!(shapes, [Shape::Cylinder, Shape::Sphere, Shape::Sphere]);
    }

    #[test]
    fn polyline_makes_one_segment_per_gap() {
        let mut scene = Scene::new();
        scene.polyline(&[Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z], 1.5, Rgba::WHITE);
        assert_eq!(scene.segments().len(), 3);
        scene.polyline(&[Vec3::ZERO], 1.5, Rgba::WHITE);
        assert_eq!(scene.segments().len(), 3);
        scene.clear();
        assert!(scene.is_empty());
    }

    #[test]
    fn cuboid_corners_follow_its_axes_and_half_extents() {
        let mut scene = Scene::new();
        scene.cuboid(
            Vec3::new(1.0, 1.0, 1.0),
            Vec3::new(2.0, 3.0, 4.0),
            [Vec3::Y, Vec3::Z, Vec3::X],
            Rgba::WHITE,
        );
        let corner = scene
            .solids()
            .first()
            .map(|solid| solid.transform.transform_point3(Vec3::ONE));
        // Local +x (length 2) points along world y, +y (3) along z, +z (4) along x.
        assert_eq!(corner, Some(Vec3::new(5.0, 3.0, 4.0)));
    }
}
