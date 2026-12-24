//! Rendering the application to a PNG with no window.
//!
//! A screenshot is produced by the same code the window runs. The 3D scene is
//! rendered by wgpu on a device that has no surface, and egui — run without a
//! window — lays out and paints either just the viewport with its labels or
//! the whole interface around it. So a screenshot shows what the application
//! shows.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use biomech_labs::view::{Item, Role};
use biomech_labs::LabError;
use egui::mutex::RwLock;
use glam::{Vec2, Vec3};

use crate::dissect::catalogue::Structure;
use crate::dissect::view::Setup;
use crate::dissect::Dissection;
use crate::gpu::{Gpu, GpuError};
use crate::lab_scene;
use crate::replay::player::{Cut, CutAxis};
use crate::replay::{ReplayPlayer, ReplayRun};
use crate::scene3d::{read_texture_rgba8, Framing, OrbitCamera, ReadbackError, COLOR_FORMAT};
use crate::session::{Session, SettingError};
use crate::theme::{Palette, Theme};
use crate::viewport::{self, Viewport, ViewportError};
use crate::workbench::{Graphics, Workbench};

/// How many times the whole interface is laid out before it is captured.
/// egui sizes panels and fits plot axes over its first frames; by the third
/// the layout has settled.
const WINDOW_PASSES: u32 = 3;
/// Simulated time between those layouts, in seconds.
const PASS_INTERVAL: f64 = 1.0 / 60.0;

/// Which part of the application a screenshot shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Subject {
    /// The 3D viewport with its labels, filling the image.
    #[default]
    Viewport,
    /// The whole application window: lab list, viewport, controls, readouts and plots.
    Window,
}

/// What to capture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScreenshotRequest {
    /// Name of the lab, as listed by `--list-labs`.
    pub lab: String,
    /// Image width and height in pixels.
    pub size: [u32; 2],
    /// How many times to press Step before capturing.
    pub steps: u32,
    pub theme: Theme,
    pub subject: Subject,
    /// Controls to change before stepping, in order: a control's name and
    /// the value to give it, as text. A slider takes a number; a choice takes
    /// the text of one of its options or the option's number, counted from 0.
    pub settings: Vec<(String, String)>,
    /// Azimuth and elevation to look from, in whole degrees, in place of the
    /// direction the lab asks for.
    pub direction: Option<[i32; 2]>,
    /// How large to show the view, as a percentage of the size the lab asks
    /// for: 200 is twice as close.
    pub zoom_percent: Option<u32>,
    /// The point to look at, in whole millimetres of the scene, in place of
    /// the one the lab asks for.
    pub centre_mm: Option<[i32; 3]>,
    /// Whether to draw the bones pale and see-through, in the colour of
    /// reference geometry, so that what passes inside them shows. Only the
    /// 3D view is drawn so.
    pub see_through: bool,
    /// Whether to fit the view to what the lab draws in its accent colour,
    /// such as the chosen muscle of an arm, in place of the view it asks for.
    pub fit_accent: bool,
}

/// A captured image and what it shows.
#[derive(Clone, Debug)]
pub struct Screenshot {
    pub width: u32,
    pub height: u32,
    /// Tightly packed RGBA bytes, top row first, sRGB-encoded.
    pub rgba: Vec<u8>,
    /// The lab's simulated time when captured, in seconds.
    pub time: f64,
    /// Labels drawn in the 3D viewport, out of those the scene has.
    pub labels_visible: usize,
    pub labels_total: usize,
    /// The GPU adapter that rendered it.
    pub adapter: String,
}

#[derive(Debug, thiserror::Error)]
pub enum HeadlessError {
    #[error(transparent)]
    Gpu(#[from] GpuError),
    #[error(transparent)]
    Lab(#[from] LabError),
    #[error("the lab stopped while stepping: {0}")]
    Step(String),
    #[error(transparent)]
    Setting(#[from] SettingError),
    #[error(transparent)]
    Viewport(#[from] ViewportError),
    #[error("the interface could not be drawn: {0}")]
    Interface(String),
    #[error(transparent)]
    Readback(#[from] ReadbackError),
    #[error("the recorded run could not be shown: {0}")]
    Replay(String),
    #[error("could not write {path}: {reason}")]
    Write { path: PathBuf, reason: String },
}

/// Opens the lab, steps it, and renders the requested part of the application.
pub fn capture(request: &ScreenshotRequest) -> Result<Screenshot, HeadlessError> {
    let gpu = Gpu::headless()?;
    capture_with(&gpu, request)
}

/// [`capture`] on a device the caller already holds, so several captures can
/// share one.
pub fn capture_with(gpu: &Gpu, request: &ScreenshotRequest) -> Result<Screenshot, HeadlessError> {
    let painter = Painter::new(gpu, request.theme);
    match request.subject {
        Subject::Viewport => capture_viewport(gpu, &painter, request),
        Subject::Window => capture_window(gpu, &painter, request),
    }
}

/// Applies the request's settings in order, then presses Step as often as
/// it asks, stopping at the first error.
fn prepare(session: &mut Session, request: &ScreenshotRequest) -> Result<(), HeadlessError> {
    for (name, value) in &request.settings {
        session.set_named(name, value)?;
    }
    step(session, request.steps)
}

/// The framing a session's lab asks for, looked at from the request's
/// direction if it gives one.
fn framing(session: &Session, request: &ScreenshotRequest) -> Framing {
    let mut framing = lab_scene::framing(session.view());
    if let Some([azimuth, elevation]) = request.direction {
        framing.azimuth = (azimuth as f32).to_radians();
        framing.elevation = (elevation as f32).to_radians();
    }
    if request.fit_accent {
        if let Some((target, size)) = accent_bounds(&session.frame().scene) {
            framing.target = target;
            framing.extent = Vec2::splat(size);
        }
    }
    if let Some(percent) = request.zoom_percent {
        framing.extent /= percent as f32 / 100.0;
    }
    if let Some(centre) = request.centre_mm {
        framing.target = Vec3::from_array(centre.map(|millimetres| millimetres as f32 / 1000.0));
    }
    framing
}

/// The middle of what `scene` draws in the accent colour and the size of a
/// view that holds it with a margin, seen from any side: the diameter of the
/// ball round it, and never less than 8 cm. `None` when nothing is accented.
fn accent_bounds(scene: &[Item]) -> Option<(Vec3, f32)> {
    let mut points = Vec::new();
    for item in scene {
        match item {
            Item::Capsule {
                from,
                to,
                role: Role::Accent,
                ..
            } => points.extend([from, to]),
            Item::Sphere {
                center,
                role: Role::Accent,
                ..
            } => points.push(center),
            Item::Line {
                points: line,
                role: Role::Accent,
            } => points.extend(line),
            _ => {}
        }
    }
    let points: Vec<Vec3> = points
        .into_iter()
        .map(|point| Vec3::from_array(point.map(|value| value as f32)))
        .collect();
    let low = points.iter().copied().reduce(Vec3::min)?;
    let high = points.iter().copied().reduce(Vec3::max)?;
    let middle = (low + high) / 2.0;
    let radius = points
        .iter()
        .map(|point| point.distance(middle))
        .fold(0.0, f32::max);
    Some((middle, (2.6 * radius).max(0.08)))
}

/// Presses Step `steps` times, stopping at the first error.
fn step(session: &mut Session, steps: u32) -> Result<(), HeadlessError> {
    for _ in 0..steps {
        session.step();
        if let Some(error) = session.error() {
            return Err(HeadlessError::Step(error.to_owned()));
        }
    }
    Ok(())
}

fn capture_viewport(
    gpu: &Gpu,
    painter: &Painter,
    request: &ScreenshotRequest,
) -> Result<Screenshot, HeadlessError> {
    let mut session = Session::open(&request.lab)?;
    let [width, height] = request.size;
    session.set_view_width(f64::from(width));
    prepare(&mut session, request)?;

    let palette = Palette::of(request.theme);
    let mut viewport = Viewport::new(&gpu.device, &gpu.queue);
    viewport.camera_mut().set_home(framing(&session, request));
    viewport.set_assets(session.assets())?;
    let mut scene = session.frame().scene.clone();
    if request.see_through {
        for item in &mut scene {
            if let Item::Asset { role, .. } = item {
                if *role == Role::Bone {
                    *role = Role::Reference;
                }
            }
        }
    }
    // Rulers face the direction the lab asks for, not one `--view` names, as
    // they do when the view is turned in the window.
    let lab_azimuth = lab_scene::framing(session.view()).azimuth;
    let frame = viewport.draw_lab(&scene, palette, request.size, 1.0, lab_azimuth)?;
    let texture = viewport.texture_id(&gpu.device, &mut painter.renderer.write());

    let screen =
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width as f32, height as f32));
    let mut labels_visible = 0;
    let rgba = painter.paint(gpu, request.size, 1, None, |ui| {
        if let Some(texture) = texture {
            labels_visible = viewport::paint(ui.painter(), screen, texture, &frame, palette);
        }
    })?;
    Ok(Screenshot {
        width,
        height,
        rgba,
        time: session.frame().time,
        labels_visible,
        labels_total: frame.label_count(),
        adapter: gpu.describe(),
    })
}

fn capture_window(
    gpu: &Gpu,
    painter: &Painter,
    request: &ScreenshotRequest,
) -> Result<Screenshot, HeadlessError> {
    // Checked before any GPU work so an empty image is reported as such
    // rather than as a failure deep inside the interface.
    let [width, height] = request.size;
    if width == 0 || height == 0 {
        return Err(ViewportError::Render(crate::scene3d::RenderError::EmptyTarget).into());
    }

    let mut workbench = Workbench::new(Graphics {
        device: gpu.device.clone(),
        queue: gpu.queue.clone(),
        egui_renderer: Arc::clone(&painter.renderer),
    });
    if !workbench.select_named(&request.lab) {
        return Err(LabError::UnknownLab(request.lab.clone()).into());
    }
    if let Some(session) = workbench.session_mut() {
        prepare(session, request)?;
    }
    // The window opened on the lab's first view; go straight to the one it
    // asks for now, from the direction the request names.
    let wanted = workbench.session().map(|session| framing(session, request));
    if let Some(wanted) = wanted {
        workbench.look_from(wanted);
    }

    let rgba = painter.paint(gpu, request.size, WINDOW_PASSES, None, |ui| {
        workbench.ui(ui)
    })?;
    if let Some(problem) = workbench.take_problems().into_iter().next() {
        return Err(HeadlessError::Interface(problem));
    }
    let (labels_visible, labels_total) = workbench.viewport().labels_shown().unwrap_or((0, 0));
    Ok(Screenshot {
        width,
        height,
        rgba,
        time: workbench.session().map_or(0.0, |s| s.frame().time),
        labels_visible,
        labels_total,
        adapter: gpu.describe(),
    })
}

/// A windowless egui: lays an interface out and paints it into an image.
struct Painter {
    context: egui::Context,
    /// Shared with the viewport, which registers its texture here.
    renderer: Arc<RwLock<egui_wgpu::Renderer>>,
}

impl Painter {
    fn new(gpu: &Gpu, theme: Theme) -> Self {
        let context = egui::Context::default();
        crate::fonts::install(&context);
        context.set_theme(match theme {
            Theme::Light => egui::Theme::Light,
            Theme::Dark => egui::Theme::Dark,
        });
        let renderer = egui_wgpu::Renderer::new(
            &gpu.device,
            COLOR_FORMAT,
            egui_wgpu::RendererOptions::PREDICTABLE,
        );
        Self {
            context,
            renderer: Arc::new(RwLock::new(renderer)),
        }
    }

    /// Runs `ui` for `passes` consecutive frames of `size` pixels and returns
    /// the last one as RGBA bytes.
    ///
    /// `ui` may lock [`Self::renderer`] while it runs; this method holds the
    /// lock only between frames. With `pointer`, the mouse rests at that
    /// point of the image in every pass, so what it hovers shows.
    fn paint(
        &self,
        gpu: &Gpu,
        size: [u32; 2],
        passes: u32,
        pointer: Option<egui::Pos2>,
        mut ui: impl FnMut(&mut egui::Ui),
    ) -> Result<Vec<u8>, ReadbackError> {
        let [width, height] = size;
        let screen =
            egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width as f32, height as f32));
        let mut last = None;
        for pass in 0..passes.max(1) {
            let input = egui::RawInput {
                screen_rect: Some(screen),
                time: Some(f64::from(pass) * PASS_INTERVAL),
                events: pointer
                    .map(|at| vec![egui::Event::PointerMoved(at)])
                    .unwrap_or_default(),
                ..egui::RawInput::default()
            };
            let output = self.context.run_ui(input, &mut ui);
            // New and changed textures (the font atlas, on the first frame)
            // must reach the GPU even when a later frame is the one painted.
            let mut renderer = self.renderer.write();
            for (id, delta) in &output.textures_delta.set {
                renderer.update_texture(&gpu.device, &gpu.queue, *id, delta);
            }
            last = Some(output);
        }
        let Some(output) = last else {
            return Err(ReadbackError::NothingRendered);
        };

        let primitives = self
            .context
            .tessellate(output.shapes, output.pixels_per_point);
        let descriptor = egui_wgpu::ScreenDescriptor {
            size_in_pixels: size,
            pixels_per_point: output.pixels_per_point,
        };
        let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("kenoma screenshot"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: COLOR_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let target_view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("kenoma screenshot"),
            });
        let mut renderer = self.renderer.write();
        let mut commands = renderer.update_buffers(
            &gpu.device,
            &gpu.queue,
            &mut encoder,
            &primitives,
            &descriptor,
        );
        {
            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("kenoma screenshot"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &target_view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                })
                .forget_lifetime();
            renderer.render(&mut pass, &primitives, &descriptor);
        }
        drop(renderer);
        commands.push(encoder.finish());
        gpu.queue.submit(commands);
        read_texture_rgba8(&gpu.device, &gpu.queue, &target)
    }
}

/// Writes RGBA pixels as an 8-bit PNG, creating the parent directory if needed.
pub fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> Result<(), HeadlessError> {
    let failed = |reason: String| HeadlessError::Write {
        path: path.to_owned(),
        reason,
    };
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|error| failed(error.to_string()))?;
    }
    let file = std::fs::File::create(path).map_err(|error| failed(error.to_string()))?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|error| failed(error.to_string()))?;
    writer
        .write_image_data(rgba)
        .map_err(|error| failed(error.to_string()))?;
    writer.finish().map_err(|error| failed(error.to_string()))
}

/// A recorded run to open: in the window, or rendered to an image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReplayRequest {
    /// The recording (`.kenrun`).
    pub run: PathBuf,
    /// Its stress file; when `None`, the `.kenstress` of the same name
    /// beside the recording, if there is one.
    pub stress: Option<PathBuf>,
    /// The frame to show, from 0; the first when `None`.
    pub frame: Option<usize>,
    /// What to colour the muscles by: a stress quantity's key,
    /// `activation` or `plain`. The player's default when `None`.
    pub colour: Option<String>,
    /// A cut square to an axis, at a percentage across the run's box.
    pub cut: Option<(CutAxis, u32)>,
    pub hide_bones: bool,
    /// For an image: the pixel the mouse rests on.
    pub pointer: Option<[u32; 2]>,
    pub size: [u32; 2],
    pub theme: Theme,
    pub subject: Subject,
    /// Azimuth and elevation to look from, whole degrees.
    pub direction: Option<[i32; 2]>,
    pub zoom_percent: Option<u32>,
}

impl ReplayRequest {
    /// The stress file to open with the run, if any.
    pub fn stress_path(&self) -> Option<PathBuf> {
        self.stress
            .clone()
            .or_else(|| crate::replay::open::companion_stress(&self.run))
    }

    /// Sets a player up as the request asks.
    pub fn configure(&self, player: &mut ReplayPlayer) -> Result<(), String> {
        let cut = self.cut.map(|(axis, percent)| Cut {
            axis,
            at: percent as f32 / 100.0,
            flip: false,
        });
        player.configure(self.frame, self.colour.as_deref(), cut, self.hide_bones)?;
        let camera = player.viewport_mut().camera_mut();
        aim(camera, self.direction, self.zoom_percent);
        Ok(())
    }
}

/// The dissection view to open: in the window, or rendered to an image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DissectRequest {
    pub setup: Setup,
    /// For an image: the pixel the mouse rests on.
    pub pointer: Option<[u32; 2]>,
    pub size: [u32; 2],
    pub theme: Theme,
    pub subject: Subject,
    /// Azimuth and elevation to look from, whole degrees.
    pub direction: Option<[i32; 2]>,
    pub zoom_percent: Option<u32>,
    /// The point to look at, in whole millimetres of the model's frame.
    pub centre_mm: Option<[i32; 3]>,
}

impl DissectRequest {
    /// Sets the view up as the request asks.
    pub fn configure(&self, dissection: &mut Dissection) -> Result<(), String> {
        dissection.configure(&self.setup)?;
        let camera = dissection.viewport_mut().camera_mut();
        if let Some(centre) = self.centre_mm {
            camera.look_at(Vec3::from_array(centre.map(|mm| mm as f32 * 1e-3)));
        }
        aim(camera, self.direction, self.zoom_percent);
        Ok(())
    }
}

/// A rendered dissection and the structure under the pointer.
#[derive(Clone, Debug)]
pub struct DissectShot {
    pub shot: Screenshot,
    pub pointed: Option<String>,
}

/// Renders the dissection view as `request` asks.
pub fn capture_dissection(
    gpu: &Gpu,
    request: &DissectRequest,
) -> Result<DissectShot, HeadlessError> {
    let painter = Painter::new(gpu, request.theme);
    let graphics = Graphics {
        device: gpu.device.clone(),
        queue: gpu.queue.clone(),
        egui_renderer: Arc::clone(&painter.renderer),
    };
    let pointer = request.pointer.map(|[x, y]| egui::pos2(x as f32, y as f32));
    let palette = Palette::of(request.theme);
    let interface = HeadlessError::Interface;
    let name = |structure: &Structure| structure.name.clone();
    let (rgba, pointed) = match request.subject {
        Subject::Window => {
            let mut workbench = Workbench::new(graphics);
            workbench.show_dissection();
            if let Some(dissection) = workbench.dissection_mut() {
                request.configure(dissection).map_err(interface)?;
            }
            let rgba = painter.paint(gpu, request.size, WINDOW_PASSES, pointer, |ui| {
                workbench.ui(ui)
            })?;
            if let Some(problem) = workbench.take_problems().into_iter().next() {
                return Err(interface(problem));
            }
            let pointed = workbench.dissection().and_then(|d| d.pointed().map(name));
            (rgba, pointed)
        }
        Subject::Viewport => {
            let mut dissection =
                Dissection::new(&graphics).map_err(|error| interface(error.to_string()))?;
            request.configure(&mut dissection).map_err(interface)?;
            let rgba = painter.paint(gpu, request.size, WINDOW_PASSES, pointer, |ui| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| dissection.show_view(ui, &graphics, palette));
            })?;
            if let Some(error) = dissection.viewport().last_error() {
                return Err(interface(error.to_string()));
            }
            (rgba, dissection.pointed().map(name))
        }
    };
    let [width, height] = request.size;
    Ok(DissectShot {
        shot: Screenshot {
            width,
            height,
            rgba,
            time: 0.0,
            labels_visible: 0,
            labels_total: 0,
            adapter: gpu.describe(),
        },
        pointed,
    })
}

/// [`capture_dissection`] on a device of its own, written to `path`.
pub fn dissect_screenshot(
    request: &DissectRequest,
    path: &Path,
) -> Result<DissectShot, HeadlessError> {
    let shot = capture_dissection(&Gpu::headless()?, request)?;
    write_png(path, shot.shot.width, shot.shot.height, &shot.shot.rgba)?;
    Ok(shot)
}

/// Turns the camera to `direction` (azimuth and elevation, whole degrees)
/// and zooms it to a percentage of its size.
fn aim(camera: &mut OrbitCamera, direction: Option<[i32; 2]>, zoom_percent: Option<u32>) {
    if let Some([azimuth, elevation]) = direction {
        let [now_azimuth, now_elevation] = [camera.azimuth(), camera.elevation()];
        camera.orbit(
            (azimuth as f32).to_radians() - now_azimuth,
            (elevation as f32).to_radians() - now_elevation,
        );
    }
    if let Some(percent) = zoom_percent {
        camera.zoom_by(100.0 / percent as f32);
    }
}

/// A rendered replay and what the pointer read.
#[derive(Clone, Debug)]
pub struct ReplayShot {
    pub shot: Screenshot,
    /// What lay under the pointer, as the readout shows it.
    pub pointed: Option<String>,
}

/// Opens a recorded run and renders it as `request` asks.
pub fn capture_replay(request: &ReplayRequest) -> Result<ReplayShot, HeadlessError> {
    let [width, height] = request.size;
    if width == 0 || height == 0 {
        return Err(ViewportError::Render(crate::scene3d::RenderError::EmptyTarget).into());
    }
    let run = ReplayRun::open(&request.run, request.stress_path().as_deref())
        .map_err(|error| HeadlessError::Replay(error.to_string()))?;
    let gpu = Gpu::headless()?;
    let painter = Painter::new(&gpu, request.theme);
    let graphics = Graphics {
        device: gpu.device.clone(),
        queue: gpu.queue.clone(),
        egui_renderer: Arc::clone(&painter.renderer),
    };
    let pointer = request.pointer.map(|[x, y]| egui::pos2(x as f32, y as f32));
    let palette = Palette::of(request.theme);
    let (rgba, time, pointed) = match request.subject {
        Subject::Window => {
            let mut workbench = Workbench::new(graphics);
            workbench.show_replay(run);
            let player = workbench
                .replay_mut()
                .ok_or_else(|| HeadlessError::Replay("the run did not open".into()))?;
            request.configure(player).map_err(HeadlessError::Replay)?;
            let rgba = painter.paint(&gpu, request.size, WINDOW_PASSES, pointer, |ui| {
                workbench.ui(ui)
            })?;
            if let Some(problem) = workbench.take_problems().into_iter().next() {
                return Err(HeadlessError::Interface(problem));
            }
            let player = workbench
                .replay()
                .ok_or_else(|| HeadlessError::Replay("the run closed".into()))?;
            (rgba, frame_time(player), player.pointed().map(|p| p.text()))
        }
        Subject::Viewport => {
            let mut player = ReplayPlayer::new(run, &graphics);
            request
                .configure(&mut player)
                .map_err(HeadlessError::Replay)?;
            let rgba = painter.paint(&gpu, request.size, WINDOW_PASSES, pointer, |ui| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(ui, |ui| player.show_view(ui, &graphics, palette));
            })?;
            if let Some(error) = player.viewport().last_error() {
                return Err(HeadlessError::Interface(error.to_string()));
            }
            (
                rgba,
                frame_time(&player),
                player.pointed().map(|p| p.text()),
            )
        }
    };
    Ok(ReplayShot {
        shot: Screenshot {
            width,
            height,
            rgba,
            time,
            labels_visible: 0,
            labels_total: 0,
            adapter: gpu.describe(),
        },
        pointed,
    })
}

fn frame_time(player: &ReplayPlayer) -> f64 {
    player
        .run()
        .frames
        .get(player.playback().frame())
        .map_or(0.0, |frame| frame.time)
}

/// Renders a recorded run and writes it to `path`.
pub fn replay_screenshot(
    request: &ReplayRequest,
    path: &Path,
) -> Result<ReplayShot, HeadlessError> {
    let shot = capture_replay(request)?;
    write_png(path, shot.shot.width, shot.shot.height, &shot.shot.rgba)?;
    Ok(shot)
}

/// Captures a lab and writes it to `path`.
pub fn screenshot(request: &ScreenshotRequest, path: &Path) -> Result<Screenshot, HeadlessError> {
    let shot = capture(request)?;
    write_png(path, shot.width, shot.height, &shot.rgba)?;
    Ok(shot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_view_fitted_to_the_accent_holds_only_what_is_accented() {
        let scene = [
            Item::Capsule {
                from: [0.0, 1.0, 0.0],
                to: [0.1, 1.0, 0.0],
                radius: 0.005,
                role: Role::Accent,
            },
            Item::Capsule {
                from: [5.0, 0.0, 0.0],
                to: [6.0, 0.0, 0.0],
                radius: 0.002,
                role: Role::Reference,
            },
        ];
        let Some((middle, size)) = accent_bounds(&scene) else {
            panic!("the accented bar was not found");
        };
        assert!(middle.distance(Vec3::new(0.05, 1.0, 0.0)) < 1e-6);
        // 2.6 times the 5 cm from the middle to either end.
        assert!((size - 0.13).abs() < 1e-6);
        // A short accent still gets a view of 8 cm; none gets no view.
        let speck = [Item::Sphere {
            center: [0.0; 3],
            radius: 0.001,
            role: Role::Accent,
        }];
        assert_eq!(accent_bounds(&speck).map(|(_, size)| size), Some(0.08));
        assert!(accent_bounds(&scene[1..]).is_none());
    }
}
