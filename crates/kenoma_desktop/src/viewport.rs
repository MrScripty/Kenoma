//! The 3D viewport as seen by the rest of the application.
//!
//! [`Viewport`] joins three things that are otherwise independent: the lab
//! scene conversion ([`crate::lab_scene`]), the wgpu renderer
//! ([`crate::scene3d`]) and egui, which displays the rendered texture and
//! draws the text labels over it. The window and the headless screenshot both
//! go through it, so they show the same picture.

use biomech_labs::view::{lay_out_callouts, CalloutBox, Item, MeshAsset, Role};
use egui::{Color32, CornerRadius, FontId, Rect, Stroke, StrokeKind};
use glam::Vec2;

use crate::lab_scene::{self, SceneCallouts, SceneLabel, SceneLegend, THIN_PER_DISTANCE};
use crate::scene3d::{
    self, pixels_from_ndc, place_label, Environment, Framing, MeshData, MeshError, MeshId,
    OrbitCamera, ReadbackError, RenderError, RenderStats, Rgba, View,
};
use crate::theme::{color32, rgb_bytes, Palette, LABEL_BACKING_OPACITY};

/// Radians of orbit per pixel dragged, and per arrow-key press.
const ORBIT_PER_PIXEL: f32 = 0.008;
const ORBIT_PER_KEY: f32 = 0.1;
/// Zoom factors for the plus and minus keys.
const ZOOM_IN_KEY: f32 = 0.85;
const ZOOM_OUT_KEY: f32 = 1.18;
/// Zoom per logical pixel of scroll: the distance is multiplied by
/// `exp(-scroll × this)`.
const ZOOM_PER_SCROLL_PIXEL: f32 = 0.002;

/// Text size and padding of viewport labels, in logical pixels.
const LABEL_FONT_SIZE: f32 = 13.0;
const LABEL_PADDING: egui::Vec2 = egui::vec2(4.0, 2.0);
const LABEL_CORNER_RADIUS: u8 = 3;
/// Space kept between a label and the arrow head it is moved clear of.
const LABEL_GAP: f32 = 2.0;
/// An arrow counts as pointing down the screen, and gets its label below its
/// tip, when the downward part of its unit direction exceeds this (about 15°
/// below level). Below that it is treated as level, so nearly level arrows do
/// not flip their labels as the view turns.
const DOWNWARD: f32 = 0.25;

/// What accessibility tools are told the viewport is.
pub const VIEWPORT_DESCRIPTION: &str = "3D view of the model. Drag or use the arrow keys to \
     rotate, scroll or press plus and minus to zoom, drag with the right button or with Shift \
     to move, Home to reset.";

/// Why the viewport could not draw a frame.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ViewportError {
    #[error(transparent)]
    Render(#[from] RenderError),
    #[error("a mesh in the scene could not be drawn: {0}")]
    Mesh(#[from] MeshError),
    #[error("the scene places a surface named `{0}`, which the lab did not list among its assets")]
    UnknownAsset(String),
    #[error("the lab lists two assets named `{0}`")]
    DuplicateAsset(String),
}

/// A lab mesh that is already on the GPU, remembered so the next frame can
/// move its vertices instead of uploading it again.
struct CachedMesh {
    id: MeshId,
    vertex_count: usize,
    triangles: Vec<[u32; 3]>,
    /// Whether its vertices have colours of their own.
    colored: bool,
}

/// One rendered frame: where things ended up, for the label overlay.
#[derive(Clone, Debug)]
pub struct DrawnFrame {
    pub view: View,
    pub labels: Vec<SceneLabel>,
    /// Labels laid out on screen beside what they name, with leaders.
    pub callouts: Vec<SceneCallouts>,
    /// Keys to the colours of fields drawn on surfaces.
    pub legends: Vec<SceneLegend>,
    pub stats: RenderStats,
}

impl DrawnFrame {
    /// How many labels the frame has, callouts included.
    pub fn label_count(&self) -> usize {
        self.labels.len()
            + self
                .callouts
                .iter()
                .map(|group| group.labels.len())
                .sum::<usize>()
    }
}

pub struct Viewport {
    renderer: scene3d::Renderer,
    camera: OrbitCamera,
    meshes: Vec<CachedMesh>,
    /// The current lab's named surfaces, each uploaded once by
    /// [`Self::set_assets`] and drawn wherever a frame places it.
    assets: Vec<(String, MeshId)>,
    /// The egui handle for the renderer's colour target and the target
    /// generation it was registered for.
    texture: Option<(egui::TextureId, u64)>,
    /// Whether dragging with the main button turns the view. A caller that
    /// takes such drags for itself clears it; dragging with the main button
    /// and Shift still slides the view.
    pub orbit_on_drag: bool,
    frames_rendered: u64,
    /// Why the most recent frame shown as a widget could not be drawn, if it could not.
    last_error: Option<ViewportError>,
    /// For the most recent frame shown as a widget: labels painted, and
    /// labels the scene has.
    labels_shown: Option<(usize, usize)>,
}

impl Viewport {
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        Self {
            renderer: scene3d::Renderer::new(device, queue, scene3d::RendererOptions::default()),
            camera: OrbitCamera::new(Framing::default()),
            meshes: Vec::new(),
            assets: Vec::new(),
            texture: None,
            orbit_on_drag: true,
            frames_rendered: 0,
            last_error: None,
            labels_shown: None,
        }
    }

    pub fn camera(&self) -> &OrbitCamera {
        &self.camera
    }

    pub fn camera_mut(&mut self) -> &mut OrbitCamera {
        &mut self.camera
    }

    /// Number of frames drawn since the viewport was created.
    pub fn frames_rendered(&self) -> u64 {
        self.frames_rendered
    }

    /// The renderer behind the viewport, for reading its statistics and mesh facts.
    pub fn renderer(&self) -> &scene3d::Renderer {
        &self.renderer
    }

    /// Handles of the lab meshes currently on the GPU, in scene order.
    pub fn lab_meshes(&self) -> Vec<MeshId> {
        self.meshes.iter().map(|mesh| mesh.id).collect()
    }

    /// Handles of the lab's named surfaces on the GPU, in the order the lab
    /// listed them.
    pub fn asset_meshes(&self) -> Vec<MeshId> {
        self.assets.iter().map(|(_, id)| *id).collect()
    }

    /// Replaces the named surfaces the viewport can place with those of a
    /// lab, uploading each to the GPU once. Call it when a lab is opened;
    /// frames drawn afterwards only say where each surface is.
    ///
    /// If any surface is rejected the viewport is left with none, so a later
    /// frame that places one reports [`ViewportError::UnknownAsset`] instead
    /// of drawing a surface from the previous lab.
    pub fn set_assets(&mut self, assets: &[MeshAsset]) -> Result<(), ViewportError> {
        for (_, id) in self.assets.drain(..) {
            self.renderer.remove_mesh(id);
        }
        let mut uploaded: Vec<(String, MeshId)> = Vec::with_capacity(assets.len());
        let mut failure = None;
        for asset in assets {
            if uploaded.iter().any(|(name, _)| *name == asset.name) {
                failure = Some(ViewportError::DuplicateAsset(asset.name.clone()));
                break;
            }
            let positions: Vec<[f32; 3]> = asset
                .vertices
                .iter()
                .map(|vertex| vertex.map(|value| value as f32))
                .collect();
            match self.renderer.create_mesh(&MeshData {
                positions: &positions,
                normals: None,
                triangles: &asset.triangles,
            }) {
                Ok(id) => uploaded.push((asset.name.clone(), id)),
                Err(error) => {
                    failure = Some(error.into());
                    break;
                }
            }
        }
        match failure {
            Some(error) => {
                for (_, id) in uploaded {
                    self.renderer.remove_mesh(id);
                }
                Err(error)
            }
            None => {
                self.assets = uploaded;
                Ok(())
            }
        }
    }

    /// Why the last call to [`Self::show`] painted an error message instead
    /// of the scene, or `None` if it drew normally.
    pub fn last_error(&self) -> Option<&ViewportError> {
        self.last_error.as_ref()
    }

    /// For the last frame [`Self::show`] painted: how many labels were in
    /// view, and how many the scene has.
    pub fn labels_shown(&self) -> Option<(usize, usize)> {
        self.labels_shown
    }

    /// Renders a lab's scene into the colour target.
    ///
    /// `size` is in physical pixels; `pixels_per_point` is the number of
    /// physical pixels per logical pixel. `lab_azimuth` is the azimuth, in
    /// radians, from which the lab itself asks to be seen, whatever way the
    /// camera has been turned: rulers set their ticks by it.
    pub fn draw_lab(
        &mut self,
        items: &[Item],
        palette: &Palette,
        size: [u32; 2],
        pixels_per_point: f32,
        lab_azimuth: f32,
    ) -> Result<DrawnFrame, ViewportError> {
        let [width, height] = size;
        self.camera.set_aspect(width as f32, height as f32);
        let thin = self.camera.distance() * THIN_PER_DISTANCE;
        let sight = lab_scene::line_of_sight(lab_azimuth);
        let mut built = lab_scene::build(items, palette, thin, sight);
        self.sync_meshes(&mut built)?;
        // Named surfaces are already on the GPU; a frame only moves them.
        for placed in &built.placed {
            let id = self
                .assets
                .iter()
                .find(|(name, _)| *name == placed.name)
                .map(|(_, id)| *id)
                .ok_or_else(|| ViewportError::UnknownAsset(placed.name.clone()))?;
            built.scene.mesh(id, placed.transform, placed.color);
        }

        let view = self.camera.view();
        let environment = Environment::studio(Rgba::from_srgb_hex(palette.background));
        let stats =
            self.renderer
                .render(size, pixels_per_point, &view, &built.scene, &environment)?;
        self.frames_rendered += 1;
        Ok(DrawnFrame {
            view,
            labels: built.labels,
            callouts: built.callouts,
            legends: built.legends,
            stats,
        })
    }

    /// Renders a scene its caller built, with meshes it put on the GPU
    /// through [`Self::renderer_mut`], into the colour target, with
    /// `legends` to be painted over it. Draws no labels.
    pub fn draw_scene(
        &mut self,
        scene: &scene3d::Scene,
        legends: Vec<SceneLegend>,
        palette: &Palette,
        size: [u32; 2],
        pixels_per_point: f32,
    ) -> Result<DrawnFrame, ViewportError> {
        let [width, height] = size;
        self.camera.set_aspect(width as f32, height as f32);
        let view = self.camera.view();
        let environment = Environment::studio(Rgba::from_srgb_hex(palette.background));
        let stats = self
            .renderer
            .render(size, pixels_per_point, &view, scene, &environment)?;
        self.frames_rendered += 1;
        Ok(DrawnFrame {
            view,
            labels: Vec::new(),
            callouts: Vec::new(),
            legends,
            stats,
        })
    }

    /// The renderer behind the viewport, for a caller that keeps meshes of
    /// its own on the GPU and draws them with [`Self::draw_scene`]. Such a
    /// caller owns those meshes and removes them when it is done.
    pub fn renderer_mut(&mut self) -> &mut scene3d::Renderer {
        &mut self.renderer
    }

    /// Frees the egui texture that shows this viewport, for a viewport that
    /// is being closed while the interface that showed it lives on.
    pub fn release_texture(&mut self, egui_renderer: &mut egui_wgpu::Renderer) {
        if let Some((id, _)) = self.texture.take() {
            egui_renderer.free_texture(&id);
        }
    }

    /// Puts the lab's meshes on the GPU and adds them to the scene.
    ///
    /// Meshes are matched to last frame's by position in the list. One whose
    /// triangles are unchanged only has its vertices moved; anything else is
    /// uploaded afresh.
    fn sync_meshes(&mut self, built: &mut lab_scene::LabScene) -> Result<(), MeshError> {
        for stale in self
            .meshes
            .drain(built.meshes.len().min(self.meshes.len())..)
        {
            self.renderer.remove_mesh(stale.id);
        }
        for (index, mesh) in built.meshes.iter().enumerate() {
            let data = MeshData {
                positions: &mesh.positions,
                normals: None,
                triangles: &mesh.triangles,
            };
            let id = match self.meshes.get_mut(index) {
                Some(cached)
                    if cached.vertex_count == mesh.positions.len()
                        && cached.triangles == mesh.triangles =>
                {
                    self.renderer
                        .update_mesh_vertices(cached.id, &mesh.positions, None)?;
                    cached.id
                }
                Some(cached) => {
                    self.renderer.replace_mesh(cached.id, &data)?;
                    cached.vertex_count = mesh.positions.len();
                    cached.triangles.clone_from(&mesh.triangles);
                    cached.id
                }
                None => {
                    let id = self.renderer.create_mesh(&data)?;
                    self.meshes.push(CachedMesh {
                        id,
                        vertex_count: mesh.positions.len(),
                        triangles: mesh.triangles.clone(),
                        colored: false,
                    });
                    id
                }
            };
            match &mesh.vertex_colors {
                Some(colors) => self.renderer.set_mesh_colors(id, colors)?,
                // A mesh that had colours last frame is put back to white.
                None if self.meshes.get(index).is_some_and(|cached| cached.colored) => {
                    self.renderer
                        .set_mesh_colors(id, &vec![[1.0; 4]; mesh.positions.len()])?;
                }
                None => {}
            }
            if let Some(cached) = self.meshes.get_mut(index) {
                cached.colored = mesh.vertex_colors.is_some();
            }
            built.scene.mesh(id, glam::Mat4::IDENTITY, mesh.color);
        }
        Ok(())
    }

    /// The egui texture showing the last rendered frame, registering it with
    /// `egui_renderer` (again) whenever the colour target has been recreated.
    pub fn texture_id(
        &mut self,
        device: &wgpu::Device,
        egui_renderer: &mut egui_wgpu::Renderer,
    ) -> Option<egui::TextureId> {
        let view = self.renderer.color_view()?;
        let generation = self.renderer.target_generation();
        let id = match self.texture {
            Some((id, registered)) if registered == generation => id,
            Some((id, _)) => {
                egui_renderer.update_egui_texture_from_wgpu_texture(
                    device,
                    view,
                    wgpu::FilterMode::Linear,
                    id,
                );
                id
            }
            None => egui_renderer.register_native_texture(device, view, wgpu::FilterMode::Linear),
        };
        self.texture = Some((id, generation));
        Some(id)
    }

    /// The last rendered frame as RGBA bytes, without labels.
    pub fn read_pixels(&self) -> Result<Vec<u8>, ReadbackError> {
        self.renderer.read_pixels()
    }

    /// Shows the viewport as a widget: takes all the space `ui` has left,
    /// applies pointer and keyboard input to the camera, renders the lab's
    /// scene and paints it with its labels.
    ///
    /// `egui_renderer` is the renderer that will paint `ui`; it is locked
    /// only for the moment it takes to register the viewport's texture.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        device: &wgpu::Device,
        egui_renderer: &egui::mutex::RwLock<egui_wgpu::Renderer>,
        items: &[Item],
        palette: &Palette,
        lab_azimuth: f32,
    ) -> egui::Response {
        self.show_with(
            ui,
            device,
            egui_renderer,
            palette,
            |viewport, pixels, scale| viewport.draw_lab(items, palette, pixels, scale, lab_azimuth),
        )
    }

    /// [`Self::show`] for a picture drawn by `draw` instead of a lab's
    /// scene: the same input, texture, legends, labels and error handling.
    /// `draw` receives the viewport, the size in physical pixels and the
    /// physical pixels per logical pixel, and renders one frame, for
    /// example with [`Self::draw_scene`].
    pub fn show_with(
        &mut self,
        ui: &mut egui::Ui,
        device: &wgpu::Device,
        egui_renderer: &egui::mutex::RwLock<egui_wgpu::Renderer>,
        palette: &Palette,
        draw: impl FnOnce(&mut Self, [u32; 2], f32) -> Result<DrawnFrame, ViewportError>,
    ) -> egui::Response {
        let size = ui.available_size().max(egui::vec2(32.0, 32.0));
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Image, true, VIEWPORT_DESCRIPTION)
        });
        self.apply_input(ui, rect, &response);

        let pixels_per_point = ui.pixels_per_point();
        let pixels = [
            ((rect.width() * pixels_per_point).round() as u32).max(1),
            ((rect.height() * pixels_per_point).round() as u32).max(1),
        ];
        let painter = ui.painter().with_clip_rect(rect);
        match draw(self, pixels, pixels_per_point) {
            Ok(frame) => {
                let texture = self.texture_id(device, &mut egui_renderer.write());
                if let Some(texture) = texture {
                    let visible = paint(&painter, rect, texture, &frame, palette);
                    self.labels_shown = Some((visible, frame.label_count()));
                }
                self.last_error = None;
            }
            Err(error) => {
                painter.rect_filled(rect, CornerRadius::ZERO, color32(palette.background));
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("The 3D view could not be drawn: {error}"),
                    FontId::proportional(14.0),
                    color32(palette.text),
                );
                self.last_error = Some(error);
            }
        }
        // A thin edge marks where the view ends; a bold one shows that it has
        // keyboard focus.
        let edge = if response.has_focus() {
            Stroke::new(2.0, ui.visuals().selection.stroke.color)
        } else {
            ui.visuals().widgets.noninteractive.bg_stroke
        };
        painter.rect_stroke(rect, CornerRadius::ZERO, edge, StrokeKind::Inside);
        response
    }

    fn apply_input(&mut self, ui: &egui::Ui, rect: Rect, response: &egui::Response) {
        if response.clicked() || response.drag_started() {
            response.request_focus();
        }

        if response.dragged() {
            let delta = response.drag_delta();
            let shift = ui.input(|input| input.modifiers.shift);
            let panning = response.dragged_by(egui::PointerButton::Secondary)
                || response.dragged_by(egui::PointerButton::Middle)
                || (shift && response.dragged_by(egui::PointerButton::Primary));
            if panning {
                self.camera.pan(Vec2::new(delta.x, delta.y), rect.height());
            } else if self.orbit_on_drag && response.dragged_by(egui::PointerButton::Primary) {
                self.camera
                    .orbit(-delta.x * ORBIT_PER_PIXEL, delta.y * ORBIT_PER_PIXEL);
            }
        }

        if response.contains_pointer() {
            let (scroll, pinch) =
                ui.input(|input| (input.smooth_scroll_delta.y, input.zoom_delta()));
            if scroll != 0.0 {
                self.camera.zoom_by((-scroll * ZOOM_PER_SCROLL_PIXEL).exp());
            }
            if pinch != 1.0 && pinch > 0.0 {
                self.camera.zoom_by(1.0 / pinch);
            }
        }

        if response.has_focus() {
            // Keep the arrow keys for the camera instead of moving focus to
            // the next widget. Tab still leaves the viewport.
            ui.memory_mut(|memory| {
                memory.set_focus_lock_filter(
                    response.id,
                    egui::EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        ..egui::EventFilter::default()
                    },
                );
            });
            let presses = |key: egui::Key| ui.input(|input| input.num_presses(key)) as f32;
            let turn = presses(egui::Key::ArrowRight) - presses(egui::Key::ArrowLeft);
            let tilt = presses(egui::Key::ArrowUp) - presses(egui::Key::ArrowDown);
            if turn != 0.0 || tilt != 0.0 {
                self.camera
                    .orbit(turn * ORBIT_PER_KEY, tilt * ORBIT_PER_KEY);
            }
            let zoom_in = presses(egui::Key::Plus) + presses(egui::Key::Equals);
            let zoom_out = presses(egui::Key::Minus);
            if zoom_in != 0.0 || zoom_out != 0.0 {
                self.camera
                    .zoom_by(ZOOM_IN_KEY.powf(zoom_in) * ZOOM_OUT_KEY.powf(zoom_out));
            }
            if presses(egui::Key::Home) > 0.0 {
                self.camera.reset();
            }
        }
    }
}

/// Paints a rendered frame into `rect`: the 3D image, then its labels.
/// Returns how many labels were visible.
pub fn paint(
    painter: &egui::Painter,
    rect: Rect,
    texture: egui::TextureId,
    frame: &DrawnFrame,
    palette: &Palette,
) -> usize {
    let whole_texture = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    painter.image(texture, rect, whole_texture, Color32::WHITE);
    paint_legends(painter, rect, &frame.legends, palette);
    paint_labels(painter, rect, &frame.view, &frame.labels, palette)
        + paint_callouts(painter, rect, &frame.view, &frame.callouts, palette)
}

/// Height and width of a legend's colour bar, in logical pixels.
const LEGEND_BAR: [f32; 2] = [180.0, 14.0];
/// Space between a legend and the edge of the view, in logical pixels.
const LEGEND_MARGIN: f32 = 12.0;

/// A number for a legend: about four significant figures.
fn legend_number(value: f64) -> String {
    let magnitude = value.abs();
    let decimals = if magnitude >= 100.0 || magnitude == 0.0 {
        0
    } else if magnitude >= 10.0 {
        1
    } else if magnitude >= 1.0 {
        2
    } else {
        3
    };
    format!("{value:.decimals$}")
}

/// Paints each legend at the right-hand edge of the view, the first at the
/// top: its title, a bar of its colours from `min` at the foot to `max` at
/// the head, and the two ends and the middle numbered in its unit.
pub fn paint_legends(
    painter: &egui::Painter,
    rect: Rect,
    legends: &[SceneLegend],
    palette: &Palette,
) {
    let backing = label_backing(palette);
    let text = color32(palette.text);
    let font = FontId::proportional(LABEL_FONT_SIZE);
    let mut top = rect.min.y + LEGEND_MARGIN;
    for legend in legends {
        if legend.colours.len() < 2 {
            continue;
        }
        let numbers: Vec<(f32, String)> = [
            (0.0, legend.max),
            (0.5, 0.5 * (legend.min + legend.max)),
            (1.0, legend.min),
        ]
        .iter()
        .map(|(at, value)| (*at, format!("{} {}", legend_number(*value), legend.unit)))
        .collect();
        let title = painter.layout(
            legend.title.clone(),
            font.clone(),
            text,
            (rect.width() * 0.35).max(120.0),
        );
        let widest = numbers
            .iter()
            .map(|(_, number)| {
                painter
                    .layout_no_wrap(number.clone(), font.clone(), text)
                    .size()
                    .x
            })
            .fold(0.0_f32, f32::max);
        let width = (LEGEND_BAR[1] + 6.0 + widest).max(title.size().x) + 2.0 * LABEL_PADDING.x;
        let height = title.size().y + 10.0 + LEGEND_BAR[0] + 2.0 * LABEL_PADDING.y + 8.0;
        let min = egui::pos2(rect.max.x - LEGEND_MARGIN - width, top).round();
        painter.rect_filled(
            Rect::from_min_size(min, egui::vec2(width, height)),
            CornerRadius::same(LABEL_CORNER_RADIUS),
            backing,
        );
        let inner = min + LABEL_PADDING;
        let bar_top = inner.y + title.size().y + 10.0;
        painter.galley(inner, title, text);
        // The bar, as bands blended from one sample to the next.
        let bands = legend.colours.len() - 1;
        let band = LEGEND_BAR[0] / bands as f32;
        let colour = |c: [u8; 3]| Color32::from_rgb(c[0], c[1], c[2]);
        let mut mesh = egui::Mesh::default();
        for (index, pair) in legend.colours.windows(2).enumerate() {
            let (Some(&low), Some(&high)) = (pair.first(), pair.get(1)) else {
                continue;
            };
            let y0 = bar_top + LEGEND_BAR[0] - (index as f32 + 1.0) * band;
            let y1 = y0 + band;
            let (x0, x1) = (inner.x, inner.x + LEGEND_BAR[1]);
            let base = mesh.vertices.len() as u32;
            for (x, y, c) in [(x0, y0, high), (x1, y0, high), (x1, y1, low), (x0, y1, low)] {
                mesh.colored_vertex(egui::pos2(x, y), colour(c));
            }
            mesh.add_triangle(base, base + 1, base + 2);
            mesh.add_triangle(base, base + 2, base + 3);
        }
        painter.add(egui::Shape::mesh(mesh));
        painter.rect_stroke(
            Rect::from_min_size(
                egui::pos2(inner.x, bar_top),
                egui::vec2(LEGEND_BAR[1], LEGEND_BAR[0]),
            ),
            CornerRadius::ZERO,
            Stroke::new(1.0, text),
            StrokeKind::Outside,
        );
        for (at, number) in numbers {
            painter.text(
                egui::pos2(inner.x + LEGEND_BAR[1] + 6.0, bar_top + at * LEGEND_BAR[0]),
                egui::Align2::LEFT_CENTER,
                number,
                font.clone(),
                text,
            );
        }
        top += height + LEGEND_MARGIN;
    }
}

/// An arrow head as it appears on screen, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
struct HeadOnScreen {
    /// Unit vector along the arrow towards its tip; y points down the screen.
    direction: Vec2,
    /// Distance from the base of the head to its tip.
    length: f32,
    /// Radius of the base of the head.
    radius: f32,
}

/// Where the head at a label's anchor appears on screen, if the label has
/// one and it is in front of the camera.
fn head_on_screen(view: &View, viewport: Vec2, label: &SceneLabel) -> Option<HeadOnScreen> {
    let head = label.head?;
    let scale = view.pixels_per_metre(label.at, viewport.y)?;
    let tip = pixels_from_ndc(view.project(label.at)?, viewport);
    let base_center = label.at - head.direction * head.length;
    let base = pixels_from_ndc(view.project(base_center)?, viewport);
    let along = tip - base;
    Some(HeadOnScreen {
        // An arrow pointing straight at the camera has no direction on
        // screen; it is treated as level.
        direction: along.try_normalize().unwrap_or(Vec2::X),
        length: along.length(),
        radius: head.radius * scale,
    })
}

/// How far, in logical pixels, to move the centre of a ruler's number of
/// `label_width` to the right (negative: to the left), as
/// [`lab_scene::Beside`] describes. Zero for any other label, and for a
/// number less than a pixel from its ruler point on screen, as when the
/// ticks point at the camera.
fn beside_shift(view: &View, viewport: Vec2, label: &SceneLabel, label_width: f32) -> f32 {
    let Some(beside) = label.beside else {
        return 0.0;
    };
    let (Some(anchor), Some(ruler)) = (view.project(label.at), view.project(beside.ruler)) else {
        return 0.0;
    };
    let away = pixels_from_ndc(anchor, viewport) - pixels_from_ndc(ruler, viewport);
    let distance = away.length();
    if distance < 1.0 {
        return 0.0;
    }
    beside.share * away.x / distance * label_width / 2.0
}

/// How far, in logical pixels, to raise the centre of a label of
/// `label_height` above its anchor; a negative result lowers it.
///
/// A plain label keeps its own lift. A label at an arrow's tip is put on the
/// side of the tip that the arrow is not on — above for an arrow that is
/// level or points up the screen, below for one that points down — far enough
/// that it does not cover the head, however large the head is drawn in this
/// view, and never nearer than the label's own minimum.
fn label_lift(minimum: f32, head: Option<HeadOnScreen>, label_height: f32) -> f32 {
    let Some(head) = head else {
        return minimum;
    };
    // Half the label, a gap, and as much of the head's radius as sticks out
    // above or below the arrow's line.
    let beside = head.radius * head.direction.x.abs() + label_height / 2.0 + LABEL_GAP;
    if head.direction.y > DOWNWARD {
        -beside.max(minimum)
    } else {
        // An arrow that dips a little has its head's base higher than its
        // tip; rise above that too.
        (beside + head.length * head.direction.y.max(0.0)).max(minimum)
    }
}

/// Draws each label centred on its projected anchor, moved as little as
/// needed to stay inside `rect`, on a translucent backing so it stays legible
/// over the scene. Returns how many were visible.
pub fn paint_labels(
    painter: &egui::Painter,
    rect: Rect,
    view: &View,
    labels: &[SceneLabel],
    palette: &Palette,
) -> usize {
    let backing = label_backing(palette);
    let viewport = Vec2::new(rect.width(), rect.height());
    let mut visible = 0;
    for label in labels {
        let Some(mut ndc) = view.project(label.at) else {
            continue;
        };
        let color = color32(palette.label_hex(label.role));
        let galley = painter.layout_no_wrap(
            label.text.clone(),
            FontId::proportional(LABEL_FONT_SIZE),
            color,
        );
        let size = galley.size() + 2.0 * LABEL_PADDING;
        let lift = label_lift(label.lift, head_on_screen(view, viewport, label), size.y);
        // A ruler's number moves sideways, in view-sized units, clear of its ruler.
        ndc.x += 2.0 * beside_shift(view, viewport, label, size.x) / viewport.x;
        let Some(center) = place_label(ndc, viewport, Vec2::new(size.x, size.y), lift) else {
            continue;
        };
        // Whole-pixel placement keeps the text sharp.
        let min = (rect.min + egui::vec2(center.x, center.y) - size / 2.0).round();
        painter.rect_filled(
            Rect::from_min_size(min, size),
            CornerRadius::same(LABEL_CORNER_RADIUS),
            backing,
        );
        painter.galley(min + LABEL_PADDING, galley, color);
        visible += 1;
    }
    visible
}

/// The translucent backing drawn behind label text.
fn label_backing(palette: &Palette) -> Color32 {
    let [r, g, b] = rgb_bytes(palette.background);
    Color32::from_rgba_unmultiplied(r, g, b, (LABEL_BACKING_OPACITY * 255.0).round() as u8)
}

/// Where `world` appears in a viewport of `viewport` pixels, if it is in
/// front of the camera and nearer than the far plane.
fn on_screen(view: &View, viewport: Vec2, world: glam::Vec3) -> Option<[f64; 2]> {
    let ndc = view.project(world).filter(|ndc| ndc.z <= 1.0)?;
    let pixels = pixels_from_ndc(ndc, viewport);
    Some([f64::from(pixels.x), f64::from(pixels.y)])
}

/// Draws the labels of each [`SceneCallouts`] in a column beside the box
/// round what they must not cover, each with a leader to its point, where
/// [`lay_out_callouts`] places them. Returns how many were drawn: all but
/// those whose points are behind the camera.
pub fn paint_callouts(
    painter: &egui::Painter,
    rect: Rect,
    view: &View,
    callouts: &[SceneCallouts],
    palette: &Palette,
) -> usize {
    let backing = label_backing(palette);
    let color = color32(palette.label_hex(None));
    let leader = Stroke::new(1.0, color32(palette.role_hex(Role::Guide)));
    let viewport = Vec2::new(rect.width(), rect.height());
    let at = |[x, y]: [f64; 2]| rect.min + egui::vec2(x as f32, y as f32);
    let mut visible = 0;
    for group in callouts {
        let drawing: Vec<[f64; 2]> = group
            .clear_of
            .iter()
            .filter_map(|point| on_screen(view, viewport, *point))
            .collect();
        let mut shown = Vec::new();
        let mut boxes = Vec::new();
        for (point, text) in &group.labels {
            let Some(anchor) = on_screen(view, viewport, *point) else {
                continue;
            };
            let galley =
                painter.layout_no_wrap(text.clone(), FontId::proportional(LABEL_FONT_SIZE), color);
            let size = galley.size() + 2.0 * LABEL_PADDING;
            boxes.push(CalloutBox {
                anchor,
                size: [f64::from(size.x), f64::from(size.y)],
            });
            shown.push((galley, size));
        }
        let placed = lay_out_callouts(
            [f64::from(viewport.x), f64::from(viewport.y)],
            &drawing,
            &boxes,
        );
        for found in &placed {
            painter.line_segment([at(found.leader[0]), at(found.leader[1])], leader);
        }
        for ((galley, size), found) in shown.into_iter().zip(&placed) {
            // Whole-pixel placement keeps the text sharp.
            let min = (at(found.centre) - size / 2.0).round();
            painter.rect_filled(
                Rect::from_min_size(min, size),
                CornerRadius::same(LABEL_CORNER_RADIUS),
                backing,
            );
            painter.galley(min + LABEL_PADDING, galley, color);
            visible += 1;
        }
    }
    visible
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lab_scene::ArrowHead;
    use glam::Vec3;

    /// The least lift of an arrow label and the height of a typical label.
    const MINIMUM: f32 = 14.0;
    const LABEL_HEIGHT: f32 = 20.0;

    fn head(direction: Vec2, length: f32, radius: f32) -> Option<HeadOnScreen> {
        Some(HeadOnScreen {
            direction,
            length,
            radius,
        })
    }

    #[test]
    fn a_label_without_an_arrow_keeps_its_own_lift() {
        assert_eq!(label_lift(0.0, None, LABEL_HEIGHT), 0.0);
        assert_eq!(label_lift(MINIMUM, None, LABEL_HEIGHT), MINIMUM);
    }

    #[test]
    fn a_level_arrow_with_a_small_head_gets_the_minimum_lift() {
        // A 2 px head: 2 + 10 (half the label) + 2 (gap) = 14, the minimum.
        let lift = label_lift(MINIMUM, head(Vec2::X, 6.0, 2.0), LABEL_HEIGHT);
        assert_eq!(lift, MINIMUM);
    }

    #[test]
    fn a_level_arrow_with_a_large_head_pushes_the_label_above_the_head() {
        // An 18 px head: the label's centre goes 18 + 10 + 2 = 30 px above the tip.
        let lift = label_lift(MINIMUM, head(Vec2::X, 50.0, 18.0), LABEL_HEIGHT);
        assert_eq!(lift, 30.0);
        // The same pointing left.
        let lift = label_lift(MINIMUM, head(-Vec2::X, 50.0, 18.0), LABEL_HEIGHT);
        assert_eq!(lift, 30.0);
    }

    #[test]
    fn an_arrow_pointing_up_has_its_label_just_above_the_tip() {
        // Nothing of the head is above its tip: 0 + 10 + 2 = 12, raised to the minimum.
        let lift = label_lift(MINIMUM, head(-Vec2::Y, 50.0, 18.0), LABEL_HEIGHT);
        assert_eq!(lift, MINIMUM);
    }

    #[test]
    fn an_arrow_pointing_down_has_its_label_below_the_tip() {
        let lift = label_lift(MINIMUM, head(Vec2::Y, 50.0, 18.0), LABEL_HEIGHT);
        assert_eq!(lift, -MINIMUM);
        // Down and to the right (3-4-5): 18 × 0.6 + 10 + 2 = 22.8 px below.
        let lift = label_lift(MINIMUM, head(Vec2::new(0.6, 0.8), 50.0, 18.0), LABEL_HEIGHT);
        assert!((lift + 22.8).abs() < 1e-4);
    }

    #[test]
    fn a_slightly_dipping_arrow_keeps_its_label_above_and_clears_the_base() {
        // Dipping by a fifth: 18 × 0.98 + 10 + 2 = 29.64, plus the 50 px head
        // rising 50 × 0.2 = 10 px behind the tip.
        let direction = Vec2::new(0.98, 0.2).normalize();
        let lift = label_lift(MINIMUM, head(direction, 50.0, 18.0), LABEL_HEIGHT);
        let expected = 18.0 * direction.x + 12.0 + 50.0 * direction.y;
        assert!((lift - expected).abs() < 1e-4);
        assert!(lift > 39.0 && lift < 40.0);
    }

    #[test]
    fn a_head_is_measured_on_screen_through_the_camera() {
        // A 4 m square seen from the front in a 400 px square view: 100 px per metre.
        let mut camera = OrbitCamera::new(Framing {
            target: Vec3::ZERO,
            extent: Vec2::new(4.0, 4.0),
            azimuth: 0.0,
            elevation: 0.0,
        });
        camera.set_aspect(400.0, 400.0);
        let view = camera.view();
        let label = |direction: Vec3| SceneLabel {
            at: Vec3::ZERO,
            text: "v".into(),
            role: None,
            lift: MINIMUM,
            head: Some(ArrowHead {
                direction,
                length: 0.5,
                radius: 0.2,
            }),
            beside: None,
        };
        let viewport = Vec2::new(400.0, 400.0);

        // World +y is up the screen, which is -y in pixels.
        let up = head_on_screen(&view, viewport, &label(Vec3::Y));
        assert!(up.is_some_and(|head| {
            (head.direction - Vec2::new(0.0, -1.0)).length() < 1e-4
                && (head.length - 50.0).abs() < 0.01
                && (head.radius - 20.0).abs() < 0.01
        }));
        // Pointing at the camera, the head has no length on screen and counts as level.
        let towards = head_on_screen(&view, viewport, &label(Vec3::Z));
        assert!(towards.is_some_and(|head| head.direction == Vec2::X && head.length < 0.01));
        // A plain label has no head.
        let plain = SceneLabel {
            head: None,
            ..label(Vec3::Y)
        };
        assert_eq!(head_on_screen(&view, viewport, &plain), None);
    }

    #[test]
    fn a_number_beside_an_upright_ruler_ends_at_its_anchor() {
        // The same 100 px per metre view. A number 0.1 m left of its ruler
        // point, 60 px wide, moves its whole half width further left.
        let mut camera = OrbitCamera::new(Framing {
            target: Vec3::ZERO,
            extent: Vec2::new(4.0, 4.0),
            azimuth: 0.0,
            elevation: 0.0,
        });
        camera.set_aspect(400.0, 400.0);
        let view = camera.view();
        let viewport = Vec2::new(400.0, 400.0);
        let number = |at: Vec3, share: f32| SceneLabel {
            beside: Some(lab_scene::Beside {
                ruler: Vec3::ZERO,
                share,
            }),
            ..SceneLabel {
                at,
                text: "60 mm".into(),
                role: None,
                lift: 0.0,
                head: None,
                beside: None,
            }
        };
        let left = Vec3::new(-0.1, 0.0, 0.0);
        assert!((beside_shift(&view, viewport, &number(left, 1.0), 60.0) + 30.0).abs() < 1e-3);
        // Half the share, half the move; on the right, the other way.
        assert!((beside_shift(&view, viewport, &number(left, 0.5), 60.0) + 15.0).abs() < 1e-3);
        assert!((beside_shift(&view, viewport, &number(-left, 1.0), 60.0) - 30.0).abs() < 1e-3);
        // Below its ruler point, as under a level ruler, it does not move sideways.
        let below = number(Vec3::new(0.0, -0.1, 0.0), 1.0);
        assert!(beside_shift(&view, viewport, &below, 60.0).abs() < 1e-3);
        // Nor when the ticks point at the camera and the number sits on its ruler point.
        let towards = number(Vec3::new(0.0, 0.0, 0.1), 1.0);
        assert_eq!(beside_shift(&view, viewport, &towards, 60.0), 0.0);
    }
}
