//! The GPU side of the viewport: pipelines, buffers, the offscreen target and
//! the persistent mesh store.

use std::ops::Range;

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use wgpu::util::DeviceExt as _;

use super::geometry::UnitShapes;
use super::mesh::{bounds_center, compute_vertex_normals, MeshData, MeshError, MeshId, MeshInfo};
use super::{Rgba, Scene, Shape, View};

/// Format of the colour target. It holds sRGB-encoded values in a plain
/// (non-sRGB) format, which is what egui expects of a texture it displays and
/// what a PNG stores, so the same bytes serve the window and a screenshot.
pub const COLOR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// Starting sizes of the per-frame buffers, in bytes. They grow when needed
/// and never shrink.
const INITIAL_INSTANCE_BYTES: u64 = 64 * 1024;
const INITIAL_LINE_BYTES: u64 = 64 * 1024;

/// Choices fixed when a renderer is created.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RendererOptions {
    /// Samples per pixel for anti-aliasing: 1 (off) or 4.
    pub sample_count: u32,
}

impl Default for RendererOptions {
    fn default() -> Self {
        Self { sample_count: 4 }
    }
}

/// Background and lighting for one frame.
///
/// The three light colours are in "light reflected per unit of surface
/// colour": a white surface facing straight up and at the sun shows
/// `sky + sun`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Environment {
    pub background: Rgba,
    /// Direction from the scene towards the sun. Need not be unit length.
    pub sun_direction: Vec3,
    pub sun: Rgba,
    /// Light on a surface facing straight up.
    pub sky: Rgba,
    /// Light on a surface facing straight down.
    pub ground: Rgba,
}

impl Environment {
    /// The browser viewer's lighting — a white sky of strength 1.6 over a
    /// blue-grey ground, plus a white sun of strength 1.4 from the upper front
    /// right — over the given background. A Lambert surface reflects
    /// `strength / π` of each.
    pub fn studio(background: Rgba) -> Self {
        let hemisphere = 1.6 / std::f32::consts::PI;
        Self {
            background,
            sun_direction: Vec3::new(0.4, 1.0, 0.8),
            sun: Rgba::WHITE.scaled(1.4 / std::f32::consts::PI),
            sky: Rgba::WHITE.scaled(hemisphere),
            ground: Rgba::from_srgb_hex(0x8892a0).scaled(hemisphere),
        }
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self::studio(Rgba::WHITE)
    }
}

/// Why a frame could not be drawn.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RenderError {
    #[error("the render target must be at least one pixel wide and tall")]
    EmptyTarget,
    #[error(
        "a {width}×{height} render target exceeds this GPU's limit of {limit} pixels per side"
    )]
    TargetTooLarge { width: u32, height: u32, limit: u32 },
    #[error("the scene draws a mesh that has been removed or belongs to another renderer")]
    UnknownMesh,
}

/// Why pixels could not be read back from the GPU.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ReadbackError {
    #[error("only {COLOR_FORMAT:?} textures can be read back; this one is {0:?}")]
    UnsupportedFormat(wgpu::TextureFormat),
    #[error("the GPU did not finish the copy: {0}")]
    Poll(String),
    #[error("the copied pixels could not be mapped for reading: {0}")]
    Map(String),
    #[error("nothing has been rendered yet")]
    NothingRendered,
}

/// What the last frame drew.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RenderStats {
    pub draw_calls: u32,
    pub solids: u32,
    pub segments: u32,
    pub meshes: u32,
    /// Triangles submitted, including those of the unit shapes.
    pub triangles: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    view_proj: [[f32; 4]; 4],
    eye: [f32; 4],
    viewport: [f32; 4],
    sun_direction: [f32; 4],
    sun: [f32; 4],
    sky: [f32; 4],
    ground: [f32; 4],
}

/// Per-instance data of the lit pipeline: where to put the geometry and what
/// colour to make it. Meshes use it too, one instance per draw.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Instance {
    model: [[f32; 4]; 4],
    color: [f32; 4],
}

impl Instance {
    fn new(transform: Mat4, color: Rgba) -> Self {
        Self {
            model: transform.to_cols_array_2d(),
            color: color.to_array(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct LineInstance {
    /// xyz: start; w: width in logical pixels.
    start: [f32; 4],
    end: [f32; 4],
    color: [f32; 4],
}

/// A GPU buffer that is reallocated only when the data outgrows it.
struct GrowBuffer {
    buffer: wgpu::Buffer,
    capacity: u64,
    usage: wgpu::BufferUsages,
    label: &'static str,
}

impl GrowBuffer {
    fn new(
        device: &wgpu::Device,
        label: &'static str,
        usage: wgpu::BufferUsages,
        capacity: u64,
    ) -> Self {
        let usage = usage | wgpu::BufferUsages::COPY_DST;
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(label),
            size: capacity,
            usage,
            mapped_at_creation: false,
        });
        Self {
            buffer,
            capacity,
            usage,
            label,
        }
    }

    fn upload(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, bytes: &[u8]) {
        let needed = bytes.len() as u64;
        if needed > self.capacity {
            *self = Self::new(device, self.label, self.usage, needed.next_power_of_two());
        }
        if !bytes.is_empty() {
            queue.write_buffer(&self.buffer, 0, bytes);
        }
    }
}

/// A mesh's GPU buffers and the facts needed to update and sort it.
struct GpuMesh {
    positions: wgpu::Buffer,
    normals: wgpu::Buffer,
    /// One linear-light colour per vertex, multiplied with the draw's
    /// colour: white unless [`Renderer::set_mesh_colors`] has set it.
    colors: wgpu::Buffer,
    indices: wgpu::Buffer,
    /// Kept on the CPU to recompute normals when positions change.
    triangles: Vec<[u32; 3]>,
    vertex_count: usize,
    buffer_allocations: u32,
    bounds_center: Vec3,
}

struct MeshSlot {
    generation: u32,
    mesh: Option<GpuMesh>,
}

struct Targets {
    width: u32,
    height: u32,
    /// The single-sample colour texture that callers display or read back.
    color: wgpu::Texture,
    color_view: wgpu::TextureView,
    /// The multisampled colour buffer that resolves into `color`, when anti-aliasing is on.
    multisampled_view: Option<wgpu::TextureView>,
    depth_view: wgpu::TextureView,
}

/// What a blended (not fully opaque) draw refers to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Geometry {
    Unit(Shape),
    Mesh(u32),
}

struct Blended {
    distance_squared: f32,
    geometry: Geometry,
    instance: Instance,
}

/// Renders [`Scene`]s into an offscreen colour texture.
///
/// One renderer owns one colour target and one set of meshes. It is created
/// from a device and queue it does not otherwise configure, so the same code
/// serves a window (the device egui presents with) and headless use (a device
/// with no surface).
pub struct Renderer {
    device: wgpu::Device,
    queue: wgpu::Queue,
    sample_count: u32,
    max_target_side: u32,
    max_buffer_bytes: u64,

    lit_opaque: wgpu::RenderPipeline,
    lit_blended: wgpu::RenderPipeline,
    line: wgpu::RenderPipeline,
    globals: wgpu::Buffer,
    globals_bind_group: wgpu::BindGroup,

    shapes: UnitShapes,
    shape_positions: wgpu::Buffer,
    shape_normals: wgpu::Buffer,
    /// White for every vertex of the unit shapes: they take their colour
    /// from the instance alone.
    shape_colors: wgpu::Buffer,
    shape_indices: wgpu::Buffer,

    instances: GrowBuffer,
    lines: GrowBuffer,
    meshes: Vec<MeshSlot>,
    free_slots: Vec<u32>,

    targets: Option<Targets>,
    target_generation: u64,
    stats: RenderStats,

    // Scratch space kept between frames so a steady scene is drawn without
    // allocating on the CPU.
    instance_scratch: Vec<Instance>,
    line_scratch: Vec<LineInstance>,
    blended_scratch: Vec<Blended>,
    /// Mesh slots of this frame's opaque mesh draws, in instance order.
    opaque_mesh_scratch: Vec<u32>,
    normal_scratch: Vec<[f32; 3]>,
}

impl Renderer {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, options: RendererOptions) -> Self {
        let sample_count = if options.sample_count >= 4 { 4 } else { 1 };
        let limits = device.limits();
        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));

        let globals_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("scene3d globals"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let globals = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("scene3d globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let globals_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("scene3d globals"),
            layout: &globals_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: globals.as_entire_binding(),
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("scene3d"),
            bind_group_layouts: &[Some(&globals_layout)],
            immediate_size: 0,
        });

        let pipelines = Pipelines {
            device,
            shader: &shader,
            layout: &layout,
            sample_count,
        };
        let lit_opaque = pipelines.lit("scene3d lit opaque", None, true);
        let lit_blended = pipelines.lit(
            "scene3d lit blended",
            Some(wgpu::BlendState::ALPHA_BLENDING),
            false,
        );
        let line = pipelines.line();

        let shapes = UnitShapes::build();
        let static_buffer = |label: &str, contents: &[u8], usage: wgpu::BufferUsages| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            })
        };
        let shape_positions = static_buffer(
            "scene3d unit shape positions",
            bytemuck::cast_slice(&shapes.positions),
            wgpu::BufferUsages::VERTEX,
        );
        let shape_normals = static_buffer(
            "scene3d unit shape normals",
            bytemuck::cast_slice(&shapes.normals),
            wgpu::BufferUsages::VERTEX,
        );
        let shape_colors = static_buffer(
            "scene3d unit shape colours",
            bytemuck::cast_slice(&vec![[1.0_f32; 4]; shapes.positions.len()]),
            wgpu::BufferUsages::VERTEX,
        );
        let shape_indices = static_buffer(
            "scene3d unit shape indices",
            bytemuck::cast_slice(&shapes.indices),
            wgpu::BufferUsages::INDEX,
        );

        Self {
            device: device.clone(),
            queue: queue.clone(),
            sample_count,
            max_target_side: limits.max_texture_dimension_2d,
            max_buffer_bytes: limits.max_buffer_size,
            lit_opaque,
            lit_blended,
            line,
            globals,
            globals_bind_group,
            shapes,
            shape_positions,
            shape_normals,
            shape_colors,
            shape_indices,
            instances: GrowBuffer::new(
                device,
                "scene3d instances",
                wgpu::BufferUsages::VERTEX,
                INITIAL_INSTANCE_BYTES,
            ),
            lines: GrowBuffer::new(
                device,
                "scene3d lines",
                wgpu::BufferUsages::VERTEX,
                INITIAL_LINE_BYTES,
            ),
            meshes: Vec::new(),
            free_slots: Vec::new(),
            targets: None,
            target_generation: 0,
            stats: RenderStats::default(),
            instance_scratch: Vec::new(),
            line_scratch: Vec::new(),
            blended_scratch: Vec::new(),
            opaque_mesh_scratch: Vec::new(),
            normal_scratch: Vec::new(),
        }
    }

    // ------------------------------------------------------------- meshes

    /// Uploads a triangle mesh and returns a handle for drawing it with
    /// [`Scene::mesh`]. The mesh stays on the GPU until [`Self::remove_mesh`].
    pub fn create_mesh(&mut self, data: &MeshData<'_>) -> Result<MeshId, MeshError> {
        let mesh = self.build_mesh(data, 1)?;
        let slot = match self.free_slots.pop() {
            Some(slot) => slot,
            None => {
                self.meshes.push(MeshSlot {
                    generation: 0,
                    mesh: None,
                });
                (self.meshes.len() - 1) as u32
            }
        };
        let entry = self
            .meshes
            .get_mut(slot as usize)
            .ok_or(MeshError::UnknownMesh)?;
        entry.mesh = Some(mesh);
        Ok(MeshId {
            slot,
            generation: entry.generation,
        })
    }

    /// Replaces a mesh's vertices and triangles, allocating new GPU buffers.
    /// Use this when the vertex count or the triangles change; use
    /// [`Self::update_mesh_vertices`] when only positions move.
    pub fn replace_mesh(&mut self, id: MeshId, data: &MeshData<'_>) -> Result<(), MeshError> {
        let allocations = self.live_mesh(id)?.buffer_allocations;
        let mesh = self.build_mesh(data, allocations + 1)?;
        *find_mesh_mut(&mut self.meshes, id)? = mesh;
        Ok(())
    }

    /// Moves a mesh's vertices without touching its triangles or allocating.
    ///
    /// This is the per-frame path for deforming surfaces, and it is built to
    /// stay cheap for scenes of half a million triangles and more:
    ///
    /// - Positions and normals live in two separate, tightly packed
    ///   `[f32; 3]` vertex buffers rather than one interleaved buffer. A
    ///   solver's position array is therefore handed to the GPU as it is, in
    ///   one copy, with no per-vertex repacking on the CPU.
    /// - The existing buffers are overwritten in place with
    ///   `Queue::write_buffer`; nothing is created or destroyed, so
    ///   [`MeshInfo::buffer_allocations`] does not change. The cost is the
    ///   copy itself: 24 bytes per vertex, about 6 MB per frame for a
    ///   250,000-vertex (≈ 500,000-triangle) surface.
    /// - The index buffer is never re-sent; triangles are fixed between calls
    ///   to [`Self::replace_mesh`].
    /// - Colour, opacity and placement are not stored with the mesh. They
    ///   travel in the shared per-frame instance buffer, so drawing dozens of
    ///   meshes needs no per-mesh uniform buffers or bind groups — one draw
    ///   call each.
    /// - Pass `normals` when the solver already has them. With `None` they
    ///   are recomputed on the CPU from the stored triangles into a scratch
    ///   vector that is reused between calls (see
    ///   [`compute_vertex_normals`]).
    ///
    /// The number of positions must equal the mesh's vertex count.
    pub fn update_mesh_vertices(
        &mut self,
        id: MeshId,
        positions: &[[f32; 3]],
        normals: Option<&[[f32; 3]]>,
    ) -> Result<(), MeshError> {
        let expected = self.live_mesh(id)?.vertex_count;
        if positions.len() != expected {
            return Err(MeshError::VertexCountChanged {
                expected,
                received: positions.len(),
            });
        }
        if let Some(normals) = normals {
            if normals.len() != expected {
                return Err(MeshError::NormalCountMismatch {
                    normals: normals.len(),
                    vertex_count: expected,
                });
            }
        }

        let mesh = find_mesh_mut(&mut self.meshes, id)?;
        let normals = match normals {
            Some(normals) => normals,
            None => {
                compute_vertex_normals(positions, &mesh.triangles, &mut self.normal_scratch);
                &self.normal_scratch
            }
        };
        self.queue
            .write_buffer(&mesh.positions, 0, bytemuck::cast_slice(positions));
        self.queue
            .write_buffer(&mesh.normals, 0, bytemuck::cast_slice(normals));
        mesh.bounds_center = bounds_center(positions);
        Ok(())
    }

    /// Gives each vertex of a mesh its own colour, in linear light with
    /// opacity, multiplied with the colour of each draw of the mesh: a
    /// surface coloured by a field, such as a stress, drawn in white. The
    /// buffer is overwritten in place; nothing is allocated. A new mesh, and
    /// one replaced by [`Self::replace_mesh`], is white until this is called.
    pub fn set_mesh_colors(&mut self, id: MeshId, colors: &[[f32; 4]]) -> Result<(), MeshError> {
        let mesh = find_mesh_mut(&mut self.meshes, id)?;
        if colors.len() != mesh.vertex_count {
            return Err(MeshError::ColorCountMismatch {
                colors: colors.len(),
                vertex_count: mesh.vertex_count,
            });
        }
        self.queue
            .write_buffer(&mesh.colors, 0, bytemuck::cast_slice(colors));
        Ok(())
    }

    /// Frees a mesh's GPU buffers. Returns whether the handle was live.
    pub fn remove_mesh(&mut self, id: MeshId) -> bool {
        let Some(entry) = self.meshes.get_mut(id.slot as usize) else {
            return false;
        };
        if entry.generation != id.generation || entry.mesh.is_none() {
            return false;
        }
        entry.mesh = None;
        // Bumping the generation makes every outstanding copy of `id` stale.
        entry.generation = entry.generation.wrapping_add(1);
        self.free_slots.push(id.slot);
        true
    }

    pub fn mesh_info(&self, id: MeshId) -> Option<MeshInfo> {
        self.live_mesh(id).ok().map(|mesh| MeshInfo {
            vertex_count: mesh.vertex_count,
            triangle_count: mesh.triangles.len(),
            buffer_allocations: mesh.buffer_allocations,
            bounds_center: mesh.bounds_center,
        })
    }

    /// Number of meshes currently held.
    pub fn mesh_count(&self) -> usize {
        self.meshes
            .iter()
            .filter(|slot| slot.mesh.is_some())
            .count()
    }

    fn live_mesh(&self, id: MeshId) -> Result<&GpuMesh, MeshError> {
        self.meshes
            .get(id.slot as usize)
            .filter(|slot| slot.generation == id.generation)
            .and_then(|slot| slot.mesh.as_ref())
            .ok_or(MeshError::UnknownMesh)
    }

    fn build_mesh(
        &mut self,
        data: &MeshData<'_>,
        buffer_allocations: u32,
    ) -> Result<GpuMesh, MeshError> {
        data.validate()?;
        let vertex_count = data.positions.len();
        let bytes_per_vertex = std::mem::size_of::<[f32; 3]>() as u64;
        let limit = (self.max_buffer_bytes / bytes_per_vertex).min(u64::from(u32::MAX)) as usize;
        if vertex_count > limit {
            return Err(MeshError::TooLarge {
                vertex_count,
                limit,
            });
        }

        let normals = match data.normals {
            Some(normals) => normals,
            None => {
                compute_vertex_normals(data.positions, data.triangles, &mut self.normal_scratch);
                &self.normal_scratch
            }
        };
        let vertex_usage = wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST;
        let buffer = |label: &str, contents: &[u8], usage: wgpu::BufferUsages| {
            self.device
                .create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: Some(label),
                    contents,
                    usage,
                })
        };
        Ok(GpuMesh {
            positions: buffer(
                "scene3d mesh positions",
                bytemuck::cast_slice(data.positions),
                vertex_usage,
            ),
            normals: buffer(
                "scene3d mesh normals",
                bytemuck::cast_slice(normals),
                vertex_usage,
            ),
            colors: buffer(
                "scene3d mesh colours",
                bytemuck::cast_slice(&vec![[1.0_f32; 4]; vertex_count]),
                vertex_usage,
            ),
            indices: buffer(
                "scene3d mesh indices",
                bytemuck::cast_slice(data.triangles),
                wgpu::BufferUsages::INDEX,
            ),
            triangles: data.triangles.to_vec(),
            vertex_count,
            buffer_allocations,
            bounds_center: bounds_center(data.positions),
        })
    }

    // ------------------------------------------------------------- target

    /// The texture view holding the last rendered frame, once one exists.
    /// It is replaced whenever the target size changes; compare
    /// [`Self::target_generation`] to notice.
    pub fn color_view(&self) -> Option<&wgpu::TextureView> {
        self.targets.as_ref().map(|targets| &targets.color_view)
    }

    /// Size in pixels of the current colour target.
    pub fn target_size(&self) -> Option<[u32; 2]> {
        self.targets
            .as_ref()
            .map(|targets| [targets.width, targets.height])
    }

    /// Increases each time the colour target is recreated.
    pub fn target_generation(&self) -> u64 {
        self.target_generation
    }

    /// What the most recent [`Self::render`] drew.
    pub fn stats(&self) -> RenderStats {
        self.stats
    }

    /// Copies the last rendered frame to memory as tightly packed RGBA bytes,
    /// top row first, sRGB-encoded. This waits for the GPU; it is meant for
    /// screenshots and tests, not for every frame.
    pub fn read_pixels(&self) -> Result<Vec<u8>, ReadbackError> {
        let targets = self
            .targets
            .as_ref()
            .ok_or(ReadbackError::NothingRendered)?;
        read_texture_rgba8(&self.device, &self.queue, &targets.color)
    }

    fn ensure_targets(&mut self, [width, height]: [u32; 2]) -> Result<(), RenderError> {
        if width == 0 || height == 0 {
            return Err(RenderError::EmptyTarget);
        }
        if width > self.max_target_side || height > self.max_target_side {
            return Err(RenderError::TargetTooLarge {
                width,
                height,
                limit: self.max_target_side,
            });
        }
        if self
            .targets
            .as_ref()
            .is_some_and(|targets| targets.width == width && targets.height == height)
        {
            return Ok(());
        }

        let texture = |label: &str,
                       format: wgpu::TextureFormat,
                       sample_count: u32,
                       usage: wgpu::TextureUsages| {
            self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            })
        };
        let view =
            |texture: &wgpu::Texture| texture.create_view(&wgpu::TextureViewDescriptor::default());

        let color = texture(
            "scene3d colour",
            COLOR_FORMAT,
            1,
            wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
        );
        let multisampled_view = (self.sample_count > 1).then(|| {
            view(&texture(
                "scene3d multisampled colour",
                COLOR_FORMAT,
                self.sample_count,
                wgpu::TextureUsages::RENDER_ATTACHMENT,
            ))
        });
        let depth_view = view(&texture(
            "scene3d depth",
            DEPTH_FORMAT,
            self.sample_count,
            wgpu::TextureUsages::RENDER_ATTACHMENT,
        ));
        self.targets = Some(Targets {
            width,
            height,
            color_view: view(&color),
            color,
            multisampled_view,
            depth_view,
        });
        self.target_generation += 1;
        Ok(())
    }

    // ------------------------------------------------------------- render

    /// Draws `scene` as seen through `view` into a colour target of `size`
    /// physical pixels, (re)creating the target when the size changes.
    ///
    /// `pixels_per_point` is the number of physical pixels per logical pixel;
    /// line widths are given in logical pixels and scaled by it.
    ///
    /// Order within the frame: opaque solids and meshes (any order — the
    /// depth buffer sorts them), then lines, then everything not fully
    /// opaque, farthest first by the distance from the camera to each item's
    /// centre, tested against depth but not written to it.
    pub fn render(
        &mut self,
        size: [u32; 2],
        pixels_per_point: f32,
        view: &View,
        scene: &Scene,
        environment: &Environment,
    ) -> Result<RenderStats, RenderError> {
        self.ensure_targets(size)?;

        // Instance buffer layout: opaque solids grouped by shape, then one
        // instance per opaque mesh, then blended items in draw order.
        self.instance_scratch.clear();
        self.blended_scratch.clear();
        let mut opaque_shapes: [Range<u32>; 4] = [0..0, 0..0, 0..0, 0..0];
        for shape in Shape::ALL {
            let first = self.instance_scratch.len() as u32;
            for solid in scene.solids().iter().filter(|solid| solid.shape == shape) {
                let instance = Instance::new(solid.transform, solid.color);
                if solid.color.is_opaque() {
                    self.instance_scratch.push(instance);
                } else {
                    let center = solid.transform.transform_point3(Vec3::ZERO);
                    self.blended_scratch.push(Blended {
                        distance_squared: view.eye.distance_squared(center),
                        geometry: Geometry::Unit(shape),
                        instance,
                    });
                }
            }
            if let Some(range) = opaque_shapes.get_mut(shape.slot()) {
                *range = first..self.instance_scratch.len() as u32;
            }
        }

        let first_opaque_mesh = self.instance_scratch.len() as u32;
        self.opaque_mesh_scratch.clear();
        for draw in scene.meshes() {
            let bounds_center = self
                .live_mesh(draw.mesh)
                .map_err(|_| RenderError::UnknownMesh)?
                .bounds_center;
            let instance = Instance::new(draw.transform, draw.color);
            if draw.color.is_opaque() {
                self.opaque_mesh_scratch.push(draw.mesh.slot);
                self.instance_scratch.push(instance);
            } else {
                let center = draw.transform.transform_point3(bounds_center);
                self.blended_scratch.push(Blended {
                    distance_squared: view.eye.distance_squared(center),
                    geometry: Geometry::Mesh(draw.mesh.slot),
                    instance,
                });
            }
        }

        self.blended_scratch
            .sort_by(|a, b| b.distance_squared.total_cmp(&a.distance_squared));
        let first_blended = self.instance_scratch.len() as u32;
        self.instance_scratch
            .extend(self.blended_scratch.iter().map(|item| item.instance));

        self.line_scratch.clear();
        self.line_scratch
            .extend(scene.segments().iter().map(|segment| LineInstance {
                start: segment.from.extend(segment.width).to_array(),
                end: segment.to.extend(0.0).to_array(),
                color: segment.color.to_array(),
            }));

        self.instances.upload(
            &self.device,
            &self.queue,
            bytemuck::cast_slice(&self.instance_scratch),
        );
        self.lines.upload(
            &self.device,
            &self.queue,
            bytemuck::cast_slice(&self.line_scratch),
        );
        let [width, height] = size;
        let globals = Globals {
            view_proj: view.view_projection.to_cols_array_2d(),
            eye: view.eye.extend(1.0).to_array(),
            viewport: [width as f32, height as f32, pixels_per_point.max(0.1), 0.0],
            sun_direction: environment
                .sun_direction
                .try_normalize()
                .unwrap_or(Vec3::Y)
                .extend(0.0)
                .to_array(),
            sun: environment.sun.to_array(),
            sky: environment.sky.to_array(),
            ground: environment.ground.to_array(),
        };
        self.queue
            .write_buffer(&self.globals, 0, bytemuck::bytes_of(&globals));

        let mut stats = RenderStats {
            solids: scene.solids().len() as u32,
            segments: scene.segments().len() as u32,
            meshes: scene.meshes().len() as u32,
            ..RenderStats::default()
        };
        let Some(targets) = self.targets.as_ref() else {
            return Err(RenderError::EmptyTarget);
        };
        let [r, g, b, _] = environment.background.to_srgb();
        let clear = wgpu::Color {
            r: f64::from(r),
            g: f64::from(g),
            b: f64::from(b),
            a: 1.0,
        };
        let color_attachment = match &targets.multisampled_view {
            Some(multisampled) => wgpu::RenderPassColorAttachment {
                view: multisampled,
                depth_slice: None,
                resolve_target: Some(&targets.color_view),
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    // Only the resolved image is kept.
                    store: wgpu::StoreOp::Discard,
                },
            },
            None => wgpu::RenderPassColorAttachment {
                view: &targets.color_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(clear),
                    store: wgpu::StoreOp::Store,
                },
            },
        };

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("scene3d frame"),
            });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene3d frame"),
                color_attachments: &[Some(color_attachment)],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &targets.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_bind_group(0, &self.globals_bind_group, &[]);

            // Opaque solids: one instanced draw per shape.
            pass.set_pipeline(&self.lit_opaque);
            pass.set_vertex_buffer(2, self.instances.buffer.slice(..));
            self.bind_unit_shapes(&mut pass);
            for shape in Shape::ALL {
                let instances = opaque_shapes.get(shape.slot()).cloned().unwrap_or_default();
                self.draw_unit_shape(&mut pass, shape, instances, &mut stats);
            }
            // Opaque meshes: one draw each.
            for (offset, slot) in self.opaque_mesh_scratch.iter().enumerate() {
                let instance = first_opaque_mesh + offset as u32;
                self.draw_mesh(&mut pass, *slot, instance, &mut stats);
            }

            if !self.line_scratch.is_empty() {
                pass.set_pipeline(&self.line);
                pass.set_vertex_buffer(0, self.lines.buffer.slice(..));
                pass.draw(0..6, 0..self.line_scratch.len() as u32);
                stats.draw_calls += 1;
                stats.triangles += 2 * self.line_scratch.len() as u64;
            }

            // Blended items, farthest first. Neighbours in that order that
            // are the same unit shape share a draw call.
            if !self.blended_scratch.is_empty() {
                pass.set_pipeline(&self.lit_blended);
                pass.set_vertex_buffer(2, self.instances.buffer.slice(..));
                let mut bound_unit_shapes = false;
                let mut index = 0;
                while let Some(item) = self.blended_scratch.get(index) {
                    let run = self
                        .blended_scratch
                        .iter()
                        .skip(index)
                        .take_while(|next| {
                            next.geometry == item.geometry
                                && matches!(item.geometry, Geometry::Unit(_))
                        })
                        .count()
                        .max(1);
                    let first = first_blended + index as u32;
                    match item.geometry {
                        Geometry::Unit(shape) => {
                            if !bound_unit_shapes {
                                self.bind_unit_shapes(&mut pass);
                                bound_unit_shapes = true;
                            }
                            let instances = first..first + run as u32;
                            self.draw_unit_shape(&mut pass, shape, instances, &mut stats);
                        }
                        Geometry::Mesh(slot) => {
                            self.draw_mesh(&mut pass, slot, first, &mut stats);
                            bound_unit_shapes = false;
                        }
                    }
                    index += run;
                }
            }
        }
        self.queue.submit([encoder.finish()]);
        self.stats = stats;
        Ok(stats)
    }

    fn bind_unit_shapes(&self, pass: &mut wgpu::RenderPass<'_>) {
        pass.set_vertex_buffer(0, self.shape_positions.slice(..));
        pass.set_vertex_buffer(1, self.shape_normals.slice(..));
        pass.set_vertex_buffer(3, self.shape_colors.slice(..));
        pass.set_index_buffer(self.shape_indices.slice(..), wgpu::IndexFormat::Uint32);
    }

    fn draw_unit_shape(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        shape: Shape,
        instances: Range<u32>,
        stats: &mut RenderStats,
    ) {
        if instances.is_empty() {
            return;
        }
        let range = self.shapes.range(shape);
        let instance_count = u64::from(instances.end - instances.start);
        pass.draw_indexed(
            range.first_index..range.first_index + range.index_count,
            range.base_vertex,
            instances,
        );
        stats.draw_calls += 1;
        stats.triangles += u64::from(range.index_count / 3) * instance_count;
    }

    fn draw_mesh(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        slot: u32,
        instance: u32,
        stats: &mut RenderStats,
    ) {
        let Some(mesh) = self
            .meshes
            .get(slot as usize)
            .and_then(|slot| slot.mesh.as_ref())
        else {
            return;
        };
        pass.set_vertex_buffer(0, mesh.positions.slice(..));
        pass.set_vertex_buffer(1, mesh.normals.slice(..));
        pass.set_vertex_buffer(3, mesh.colors.slice(..));
        pass.set_index_buffer(mesh.indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(
            0..(mesh.triangles.len() * 3) as u32,
            0,
            instance..instance + 1,
        );
        stats.draw_calls += 1;
        stats.triangles += mesh.triangles.len() as u64;
    }
}

/// Looks a mesh up for writing. A free function rather than a method so the
/// caller can keep using the renderer's other fields while holding the mesh.
fn find_mesh_mut(meshes: &mut [MeshSlot], id: MeshId) -> Result<&mut GpuMesh, MeshError> {
    meshes
        .get_mut(id.slot as usize)
        .filter(|slot| slot.generation == id.generation)
        .and_then(|slot| slot.mesh.as_mut())
        .ok_or(MeshError::UnknownMesh)
}

/// Builds the render pipelines, which differ only in blending, depth writes
/// and vertex layout.
struct Pipelines<'a> {
    device: &'a wgpu::Device,
    shader: &'a wgpu::ShaderModule,
    layout: &'a wgpu::PipelineLayout,
    sample_count: u32,
}

impl Pipelines<'_> {
    fn build(
        &self,
        label: &str,
        (vertex_entry, fragment_entry): (&str, &str),
        buffers: &[wgpu::VertexBufferLayout<'_>],
        blend: Option<wgpu::BlendState>,
        depth_write: bool,
    ) -> wgpu::RenderPipeline {
        self.device
            .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(self.layout),
                vertex: wgpu::VertexState {
                    module: self.shader,
                    entry_point: Some(vertex_entry),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    buffers,
                },
                primitive: wgpu::PrimitiveState {
                    topology: wgpu::PrimitiveTopology::TriangleList,
                    // Surfaces are double-sided, so nothing is culled.
                    cull_mode: None,
                    ..wgpu::PrimitiveState::default()
                },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: Some(depth_write),
                    depth_compare: Some(wgpu::CompareFunction::LessEqual),
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                }),
                multisample: wgpu::MultisampleState {
                    count: self.sample_count,
                    mask: !0,
                    alpha_to_coverage_enabled: false,
                },
                fragment: Some(wgpu::FragmentState {
                    module: self.shader,
                    entry_point: Some(fragment_entry),
                    compilation_options: wgpu::PipelineCompilationOptions::default(),
                    targets: &[Some(wgpu::ColorTargetState {
                        format: COLOR_FORMAT,
                        blend,
                        write_mask: wgpu::ColorWrites::ALL,
                    })],
                }),
                multiview_mask: None,
                cache: None,
            })
    }

    fn lit(
        &self,
        label: &str,
        blend: Option<wgpu::BlendState>,
        depth_write: bool,
    ) -> wgpu::RenderPipeline {
        const POSITION: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![0 => Float32x3];
        const NORMAL: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![1 => Float32x3];
        const INSTANCE: [wgpu::VertexAttribute; 5] = wgpu::vertex_attr_array![
            2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4
        ];
        const TINT: [wgpu::VertexAttribute; 1] = wgpu::vertex_attr_array![7 => Float32x4];
        let per_vertex = std::mem::size_of::<[f32; 3]>() as u64;
        self.build(
            label,
            ("vs_lit", "fs_lit"),
            &[
                wgpu::VertexBufferLayout {
                    array_stride: per_vertex,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &POSITION,
                },
                wgpu::VertexBufferLayout {
                    array_stride: per_vertex,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &NORMAL,
                },
                wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<Instance>() as u64,
                    step_mode: wgpu::VertexStepMode::Instance,
                    attributes: &INSTANCE,
                },
                wgpu::VertexBufferLayout {
                    array_stride: std::mem::size_of::<[f32; 4]>() as u64,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &TINT,
                },
            ],
            blend,
            depth_write,
        )
    }

    fn line(&self) -> wgpu::RenderPipeline {
        const SEGMENT: [wgpu::VertexAttribute; 3] =
            wgpu::vertex_attr_array![0 => Float32x4, 1 => Float32x4, 2 => Float32x4];
        self.build(
            "scene3d line",
            ("vs_line", "fs_line"),
            &[wgpu::VertexBufferLayout {
                array_stride: std::mem::size_of::<LineInstance>() as u64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &SEGMENT,
            }],
            Some(wgpu::BlendState::ALPHA_BLENDING),
            true,
        )
    }
}

/// Copies an [`COLOR_FORMAT`] texture to memory as tightly packed RGBA bytes,
/// top row first. Blocks until the GPU has finished.
pub fn read_texture_rgba8(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    texture: &wgpu::Texture,
) -> Result<Vec<u8>, ReadbackError> {
    if texture.format() != COLOR_FORMAT {
        return Err(ReadbackError::UnsupportedFormat(texture.format()));
    }
    let (width, height) = (texture.width(), texture.height());
    let row_bytes = width * 4;
    // Rows in a GPU copy must start at multiples of this alignment.
    let padded_row_bytes =
        row_bytes.div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;

    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("scene3d readback"),
        size: u64::from(padded_row_bytes) * u64::from(height),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("scene3d readback"),
    });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(padded_row_bytes),
                rows_per_image: Some(height),
            },
        },
        wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
    );
    queue.submit([encoder.finish()]);

    let (sender, receiver) = std::sync::mpsc::channel();
    buffer.map_async(wgpu::MapMode::Read, .., move |result| {
        // The receiver is still waiting below; a failed send only means it gave up.
        let _ = sender.send(result);
    });
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .map_err(|error| ReadbackError::Poll(error.to_string()))?;
    receiver
        .recv()
        .map_err(|error| ReadbackError::Map(error.to_string()))?
        .map_err(|error| ReadbackError::Map(error.to_string()))?;

    let mapped = buffer.get_mapped_range(..);
    let mut pixels = Vec::with_capacity(row_bytes as usize * height as usize);
    for row in mapped.chunks(padded_row_bytes as usize) {
        pixels.extend(row.iter().take(row_bytes as usize));
    }
    drop(mapped);
    buffer.unmap();
    Ok(pixels)
}
