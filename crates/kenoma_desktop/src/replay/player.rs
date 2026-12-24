//! The replay player's interface: transport, readouts, the 3D view of the
//! run's bones and muscles, colouring by stress, the cut plane, pointing at
//! a surface to read its value, plots of the run, and the credits.
//!
//! The player owns its own [`Viewport`] (camera, renderer, texture) and the
//! GPU meshes it puts into that viewport's renderer; [`ReplayPlayer::close`]
//! frees them. It changes nothing in the run: every number shown is read
//! from the files.

use biomech_labs::view::ColourMap;
use egui::{Align, Layout, RichText};
use egui_plot::{Legend, Line, Plot, PlotPoints, VLine};
use glam::{Mat4, Vec2, Vec3};

use super::geometry::{nearest_hit, pointer_ray, CutPlane, Hit};
use super::inside::{self, Inside};
use super::playback::{Playback, SPEEDS};
use super::run::{LoadInfo, ReplayRun};
use super::section::{self, Cap, Clipped};
use super::stress::{ColourScale, RangeMode};
use crate::lab_scene::SceneLegend;
use crate::scene3d::{linear_from_srgb, Framing, MeshData, MeshError, MeshId, Rgba, Scene};
use crate::theme::{color32, Palette};
use crate::viewport::{Viewport, ViewportError};
use crate::workbench::Graphics;

const VIEW_HINT: &str = "Drag to rotate · scroll to zoom · right-drag or Shift-drag to move · \
     point at a surface to read its value";
/// Radius of the held weight as drawn, metres (the web viewer's).
const WEIGHT_RADIUS: f32 = 0.03;
/// How many colours a legend's bar is drawn with.
const LEGEND_SAMPLES: usize = 17;
/// Pascals per kilopascal: stresses are stored in pascals and shown in kPa.
const PASCALS_PER_KPA: f64 = 1000.0;
/// Margin round the run's box in the view the player opens with.
const FRAMING_MARGIN: f32 = 1.1;
/// Height of the plot row, logical pixels.
const PLOT_HEIGHT: f32 = 170.0;

/// The credit for the surfaces, as BodyParts3D's licence asks: the
/// licensor's notice, the licence and a link to it, the source, what was
/// changed, and that there is no warranty and no endorsement.
pub const CREDIT_NOTICE: &str =
    "BodyParts3D, © The Database Center for Life Science licensed under CC Attribution 4.0 \
     International";
pub const CREDIT_LICENCE_URL: &str = "https://creativecommons.org/licenses/by/4.0/";
pub const CREDIT_SOURCE_URL: &str =
    "https://dbarchive.biosciencedbc.jp/en/bodyparts3d/download.html";
pub const CREDIT_CHANGES: &str = "Modified: the muscle surfaces were made free of overlap and are \
     deformed by the simulation; some bone surfaces were reduced to fewer triangles.";
pub const CREDIT_DISCLAIMER: &str =
    "Provided without warranty; no endorsement by the licensor is implied.";

/// What the muscles are coloured by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Colouring {
    /// The muscle colour of the theme.
    Plain,
    /// Each muscle's recorded activation, 0 to 1.
    Activation,
    /// A channel of the stress file.
    Stress(usize),
}

/// Which way the cut plane faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CutAxis {
    /// Square to x, the body's forward direction.
    FrontBack,
    /// Square to y, up.
    UpDown,
    /// Square to z, the body's right.
    Side,
}

impl CutAxis {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::Side, "Side to side (removes the outer side)"),
        (Self::FrontBack, "Front to back (removes the front)"),
        (Self::UpDown, "Up and down (removes the top)"),
    ];

    /// Points to the side a cut removes.
    pub fn normal(self) -> Vec3 {
        match self {
            Self::FrontBack => Vec3::X,
            Self::UpDown => Vec3::Y,
            Self::Side => Vec3::Z,
        }
    }
}

/// A cut through the run: which way, where (0 to 1 across the run's box),
/// and whether the other side is removed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cut {
    pub axis: CutAxis,
    pub at: f32,
    pub flip: bool,
}

/// What the reader has chosen to see.
#[derive(Clone, Debug, PartialEq)]
pub struct DisplaySettings {
    pub colouring: Colouring,
    pub range: RangeMode,
    /// One per muscle.
    pub muscle_visible: Vec<bool>,
    pub bones_visible: bool,
    pub weight_visible: bool,
    pub muscle_opacity: f32,
    pub bone_opacity: f32,
    pub cut: Option<Cut>,
    /// What a muscle's cut face shows when the stress file holds the
    /// stress inside (version 3): the recovered or the raw stress.
    pub inside: Inside,
}

/// What lies under the pointer.
#[derive(Clone, Debug, PartialEq)]
pub struct Pointed {
    pub what: String,
    /// The value shown there and its unit, when the view is coloured.
    pub value: Option<(f64, String)>,
}

/// Everything drawn for one frame, compared with the last to know what to
/// upload again.
#[derive(Clone, Debug, PartialEq)]
struct DrawKey {
    frame: usize,
    cut: Option<CutPlane>,
    colouring: Colouring,
    scale: Option<ColourScale>,
    inside: Inside,
}

/// One surface as it is drawn now.
#[derive(Debug, Default)]
struct DrawnSurface {
    /// The vertices drawn, when they are not the recorded ones: after a
    /// cut, the surface's vertices and the new ones on the cut edge.
    positions: Option<Vec<[f32; 3]>>,
    /// The triangles drawn (after any cut).
    triangles: Vec<[u32; 3]>,
    /// After a cut, the value shown at each vertex of `positions`.
    values: Option<Vec<f32>>,
    /// The filled cut face: its mesh (made the first time a cut meets the
    /// surface) and what it holds now (empty when the plane misses).
    cap: Option<MeshId>,
    cap_positions: Vec<[f32; 3]>,
    cap_triangles: Vec<[u32; 3]>,
    /// Whether the cut face is coloured by the stress inside (its vertex
    /// colours set), rather than drawn in one shade.
    cap_coloured: bool,
}

/// The meshes the player keeps in its viewport's renderer.
#[derive(Debug, Default)]
struct Uploaded {
    muscles: Vec<MeshId>,
    bones: Vec<MeshId>,
    muscle_drawn: Vec<DrawnSurface>,
    bone_drawn: Vec<DrawnSurface>,
    drawn: Option<DrawKey>,
}

/// How much darker than its surface a cut face is drawn.
const CUT_FACE_SHADE: f32 = 0.72;

/// Longest edge of a cut face's triangles when it is coloured by the stress
/// inside, in metres: a quarter of the 8 mm bricks, so that each brick a
/// face crosses holds several of its points.
const CUT_FACE_EDGE: f32 = 0.002;

/// Most times a cut face's triangles are split in four.
const CUT_FACE_LEVELS: usize = 6;

/// Whether a cut left a surface of `vertices` vertices and `triangles`
/// triangles as it was (the plane missed it, or it lies wholly on the kept
/// side).
fn untouched(clipped: &Clipped, vertices: usize, triangles: usize) -> bool {
    clipped.positions.len() == vertices && clipped.triangles.len() == triangles
}

/// Puts `cap` into `slot`'s cut-face mesh, making the mesh if need be.
fn upload_cap(
    renderer: &mut crate::scene3d::Renderer,
    slot: &mut DrawnSurface,
    cap: Cap,
) -> Result<(), MeshError> {
    if !cap.triangles.is_empty() {
        let data = MeshData {
            positions: &cap.positions,
            normals: None,
            triangles: &cap.triangles,
        };
        match slot.cap {
            Some(id) => renderer.replace_mesh(id, &data)?,
            None => slot.cap = Some(renderer.create_mesh(&data)?),
        }
    }
    slot.cap_positions = cap.positions;
    slot.cap_triangles = cap.triangles;
    Ok(())
}

pub struct ReplayPlayer {
    run: ReplayRun,
    playback: Playback,
    viewport: Viewport,
    uploaded: Option<Uploaded>,
    pub settings: DisplaySettings,
    /// What lay under the pointer in the last frame drawn.
    pointed: Option<Pointed>,
}

fn muscle_label(name: &str) -> String {
    name.replace('_', " ")
}

impl ReplayPlayer {
    pub fn new(run: ReplayRun, graphics: &Graphics) -> Self {
        let mut viewport = Viewport::new(&graphics.device, &graphics.queue);
        viewport.camera_mut().set_home(home_framing(&run));
        let colouring = run
            .stress
            .as_ref()
            .map_or(Colouring::Plain, |s| Colouring::Stress(s.default_channel()));
        let settings = DisplaySettings {
            colouring,
            range: RangeMode::RunPercentiles,
            muscle_visible: vec![true; run.muscles.len()],
            bones_visible: true,
            weight_visible: true,
            muscle_opacity: 1.0,
            bone_opacity: 1.0,
            cut: None,
            inside: Inside::default(),
        };
        Self {
            playback: Playback::new(run.frames.len(), run.frame_interval),
            run,
            viewport,
            uploaded: None,
            settings,
            pointed: None,
        }
    }

    pub fn run(&self) -> &ReplayRun {
        &self.run
    }

    pub fn playback(&self) -> &Playback {
        &self.playback
    }

    pub fn playback_mut(&mut self) -> &mut Playback {
        &mut self.playback
    }

    pub fn viewport(&self) -> &Viewport {
        &self.viewport
    }

    pub fn viewport_mut(&mut self) -> &mut Viewport {
        &mut self.viewport
    }

    /// What lay under the pointer when the view was last drawn.
    pub fn pointed(&self) -> Option<&Pointed> {
        self.pointed.as_ref()
    }

    /// A short name for the run, for lists and titles.
    pub fn title(&self) -> String {
        self.run
            .run_path
            .as_ref()
            .and_then(|path| path.file_name())
            .map_or_else(
                || "recorded run".to_owned(),
                |name| name.to_string_lossy().into_owned(),
            )
    }

    /// Lets real time pass. Returns whether frames must keep being drawn.
    pub fn tick(&mut self, elapsed_seconds: f64) -> bool {
        self.playback.tick(elapsed_seconds);
        self.playback.playing()
    }

    /// Frees the player's GPU meshes and its texture.
    pub fn close(mut self, egui_renderer: &mut egui_wgpu::Renderer) {
        if let Some(uploaded) = self.uploaded.take() {
            let renderer = self.viewport.renderer_mut();
            let caps = uploaded
                .muscle_drawn
                .iter()
                .chain(&uploaded.bone_drawn)
                .filter_map(|drawn| drawn.cap);
            let caps: Vec<MeshId> = caps.collect();
            for id in uploaded
                .muscles
                .into_iter()
                .chain(uploaded.bones)
                .chain(caps)
            {
                renderer.remove_mesh(id);
            }
        }
        self.viewport.release_texture(egui_renderer);
    }

    /// Chooses what the muscles are coloured by from its name: `plain`,
    /// `activation` or a stress channel's key.
    pub fn colour_by(&mut self, key: &str) -> Result<(), String> {
        self.settings.colouring = match key {
            "plain" => Colouring::Plain,
            "activation" => Colouring::Activation,
            key => Colouring::Stress(
                self.run
                    .stress
                    .as_ref()
                    .ok_or("no stress file is open")?
                    .channel_index(key)
                    .ok_or_else(|| format!("the stress file has no quantity `{key}`"))?,
            ),
        };
        Ok(())
    }

    /// The colour scale in use, its title and unit, or `None` when the
    /// muscles are drawn in one colour.
    pub fn scale(&self) -> Option<(ColourScale, String, String)> {
        match self.settings.colouring {
            Colouring::Plain => None,
            Colouring::Activation => Some((
                ColourScale {
                    low: 0.0,
                    high: 1.0,
                    map: ColourMap::Viridis,
                },
                "Activation (as recorded)".to_owned(),
                String::new(),
            )),
            Colouring::Stress(channel) => {
                let stress = self.run.stress.as_ref()?;
                let info = stress.channels.get(channel)?;
                let frame = self.playback.frame();
                // The file's unit to the unit shown.
                let shown = 1.0 / unit_factor(&info.unit);
                let scale = match self.settings.range {
                    RangeMode::Fixed(top) => ColourScale::fixed(top, info.signed),
                    mode => {
                        let (low, high) = match mode {
                            RangeMode::FramePercentiles => {
                                stress.extent(channel, Some(frame), true)
                            }
                            RangeMode::RunExtremes => stress.extent(channel, None, false),
                            _ => stress.extent(channel, None, true),
                        };
                        let scale = ColourScale::for_extent(low, high, info.signed);
                        ColourScale {
                            low: scale.low * shown,
                            high: scale.high * shown,
                            ..scale
                        }
                    }
                };
                Some((scale, info.label.clone(), unit_shown(&info.unit).to_owned()))
            }
        }
    }

    /// The value shown at each vertex of muscle `body` in the frame shown,
    /// in the unit of [`Self::scale`].
    fn shown_values(&self, body: usize) -> Option<Vec<f32>> {
        let frame = self.playback.frame();
        match self.settings.colouring {
            Colouring::Plain => None,
            Colouring::Activation => {
                let activation = *self.run.frames.get(frame)?.activations.get(body)?;
                let count = self.run.muscles.get(body)?.positions.get(frame)?.len();
                Some(vec![activation as f32; count])
            }
            Colouring::Stress(channel) => {
                let stress = self.run.stress.as_ref()?;
                let factor = (1.0 / unit_factor(&stress.channels.get(channel)?.unit)) as f32;
                Some(
                    stress
                        .values(frame, body, channel)?
                        .iter()
                        .map(|v| v * factor)
                        .collect(),
                )
            }
        }
    }

    /// The cut plane in the world, if there is one.
    pub fn cut_plane(&self) -> Option<CutPlane> {
        let cut = self.settings.cut?;
        let (low, high) = self.run.muscle_bounds;
        let normal = cut.axis.normal();
        let point = low + (high - low) * cut.at.clamp(0.0, 1.0);
        Some(CutPlane {
            point,
            normal: if cut.flip { -normal } else { normal },
        })
    }

    /// Puts the frame's surfaces on the GPU, uploading only what changed
    /// since the last frame drawn, and returns the scene and its legend.
    fn prepare(&mut self, palette: &Palette) -> Result<(Scene, Vec<SceneLegend>), MeshError> {
        let frame = self.playback.frame();
        let scale = self.scale();
        let key = DrawKey {
            frame,
            cut: self.cut_plane(),
            colouring: self.settings.colouring,
            scale: scale.as_ref().map(|(scale, _, _)| *scale),
            inside: self.settings.inside,
        };
        if self.uploaded.is_none() {
            self.uploaded = Some(self.upload_all()?);
        }
        let stale = self
            .uploaded
            .as_ref()
            .is_none_or(|uploaded| uploaded.drawn.as_ref() != Some(&key));
        if stale {
            self.refresh(&key)?;
        }

        let mut scene = Scene::new();
        let Some(uploaded) = self.uploaded.as_ref() else {
            return Ok((scene, Vec::new()));
        };
        let muscle_colour = match scale {
            Some(_) => Rgba::WHITE,
            None => Rgba::from_srgb_hex(palette.muscle),
        }
        .with_opacity(self.settings.muscle_opacity);
        // The cut face is one colour (the stress inside is not recorded),
        // a shade darker than the plain surface.
        let muscle_face = Rgba::from_srgb_hex(palette.muscle)
            .scaled(CUT_FACE_SHADE)
            .with_opacity(self.settings.muscle_opacity);
        for (index, (id, drawn)) in uploaded
            .muscles
            .iter()
            .zip(&uploaded.muscle_drawn)
            .enumerate()
        {
            if !self
                .settings
                .muscle_visible
                .get(index)
                .copied()
                .unwrap_or(true)
            {
                continue;
            }
            if !drawn.triangles.is_empty() {
                scene.mesh(*id, Mat4::IDENTITY, muscle_colour);
            }
            if let (Some(cap), false) = (drawn.cap, drawn.cap_triangles.is_empty()) {
                let face = if drawn.cap_coloured {
                    muscle_colour
                } else {
                    muscle_face
                };
                scene.mesh(cap, Mat4::IDENTITY, face);
            }
        }
        if self.settings.bones_visible {
            let colour = Rgba::from_srgb_hex(palette.bone).with_opacity(self.settings.bone_opacity);
            let face = Rgba::from_srgb_hex(palette.bone)
                .scaled(CUT_FACE_SHADE)
                .with_opacity(self.settings.bone_opacity);
            for ((id, bone), drawn) in uploaded
                .bones
                .iter()
                .zip(&self.run.bones)
                .zip(&uploaded.bone_drawn)
            {
                let Some(pose) = bone.poses.get(frame) else {
                    continue;
                };
                if !drawn.triangles.is_empty() {
                    scene.mesh(*id, *pose, colour);
                }
                if let (Some(cap), false) = (drawn.cap, drawn.cap_triangles.is_empty()) {
                    scene.mesh(cap, *pose, face);
                }
            }
        }
        if self.settings.weight_visible {
            if let Some(at) = self.run.grip.as_ref().and_then(|grip| grip.get(frame)) {
                scene.sphere(*at, WEIGHT_RADIUS, Rgba::from_srgb_hex(palette.load));
            }
        }
        let legends = scale
            .map(|(scale, title, unit)| {
                vec![SceneLegend {
                    title,
                    unit,
                    min: scale.low,
                    max: scale.high,
                    colours: scale
                        .map
                        .samples(LEGEND_SAMPLES)
                        .into_iter()
                        .map(|c| c.map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8))
                        .collect(),
                }]
            })
            .unwrap_or_default();
        Ok((scene, legends))
    }

    /// Creates one mesh per muscle and bone, as in the first frame.
    fn upload_all(&mut self) -> Result<Uploaded, MeshError> {
        let renderer = self.viewport.renderer_mut();
        let mut uploaded = Uploaded::default();
        for muscle in &self.run.muscles {
            let positions = muscle.positions.first().map_or(&[][..], Vec::as_slice);
            uploaded.muscles.push(renderer.create_mesh(&MeshData {
                positions,
                normals: None,
                triangles: &muscle.triangles,
            })?);
            uploaded.muscle_drawn.push(DrawnSurface {
                triangles: muscle.triangles.clone(),
                ..DrawnSurface::default()
            });
        }
        for bone in &self.run.bones {
            uploaded.bones.push(renderer.create_mesh(&MeshData {
                positions: &bone.vertices,
                normals: None,
                triangles: &bone.triangles,
            })?);
            uploaded.bone_drawn.push(DrawnSurface {
                triangles: bone.triangles.clone(),
                ..DrawnSurface::default()
            });
        }
        Ok(uploaded)
    }

    /// Uploads the shapes, triangles and colours that `key` needs.
    ///
    /// Without a cut, a muscle's vertices are moved in place (its triangles
    /// never change). With one, each surface is cut exactly at the plane
    /// ([`section::clip`]), which adds vertices on the cut edge, so the mesh
    /// is replaced, and its cut face is filled ([`section::cap`]).
    fn refresh(&mut self, key: &DrawKey) -> Result<(), MeshError> {
        let scale = self.scale().map(|(scale, _, _)| scale);
        let values: Vec<Option<Vec<f32>>> = (0..self.run.muscles.len())
            .map(|body| scale.and(self.shown_values(body)))
            .collect();
        let colour_of = |values: &[f32]| -> Option<Vec<[f32; 4]>> {
            let scale = scale?;
            Some(
                values
                    .iter()
                    .map(|v| {
                        let [r, g, b] = scale.colour(f64::from(*v));
                        let linear = |c: f64| linear_from_srgb(c.clamp(0.0, 1.0) as f32);
                        [linear(r), linear(g), linear(b), 1.0]
                    })
                    .collect(),
            )
        };
        let previous_cut = self
            .uploaded
            .as_ref()
            .and_then(|u| u.drawn.as_ref())
            .map(|d| d.cut);
        // The stress inside, for the cut faces: its channel, the factor to
        // the unit shown, and the track (version 3 files only).
        let inside_track = match (self.settings.colouring, self.run.stress.as_ref(), scale) {
            (Colouring::Stress(channel), Some(stress), Some(_)) => {
                stress.channels.get(channel).and_then(|info| {
                    let volume = stress.volume.as_ref()?;
                    let index = volume.channel_of(&info.key)?;
                    Some((volume, index, (1.0 / unit_factor(&info.unit)) as f32))
                })
            }
            _ => None,
        };
        let Some(uploaded) = self.uploaded.as_mut() else {
            return Ok(());
        };
        let renderer = self.viewport.renderer_mut();
        let frame = key.frame;
        for (index, muscle) in self.run.muscles.iter().enumerate() {
            let (Some(id), Some(positions), Some(drawn)) = (
                uploaded.muscles.get(index).copied(),
                muscle.positions.get(frame),
                uploaded.muscle_drawn.get_mut(index),
            ) else {
                continue;
            };
            let shown = values.get(index).cloned().flatten();
            // A cut that leaves the surface whole is no cut for it.
            let cut = key.cut.as_ref().map(|plane| {
                let clipped = section::clip(positions, &muscle.triangles, shown.as_deref(), plane);
                (clipped, plane)
            });
            let cut = cut.filter(|(clipped, _)| {
                !untouched(clipped, positions.len(), muscle.triangles.len())
            });
            match cut {
                None => {
                    let whole = drawn.positions.is_none() && drawn.triangles == muscle.triangles;
                    if whole {
                        renderer.update_mesh_vertices(id, positions, None)?;
                    } else {
                        renderer.replace_mesh(
                            id,
                            &MeshData {
                                positions,
                                normals: None,
                                triangles: &muscle.triangles,
                            },
                        )?;
                    }
                    let colours = shown.as_deref().and_then(colour_of);
                    let white = || vec![[1.0; 4]; positions.len()];
                    renderer.set_mesh_colors(id, &colours.unwrap_or_else(white))?;
                    *drawn = DrawnSurface {
                        triangles: muscle.triangles.clone(),
                        cap: drawn.cap,
                        ..DrawnSurface::default()
                    };
                }
                Some((clipped, plane)) => {
                    let mut cap = section::cap(&clipped, plane);
                    // The cut face coloured by the stress inside, when the
                    // file holds it: split finely, each point valued where
                    // it lies among the frame's bricks.
                    let face_colours = inside_track.and_then(|(volume, channel, factor)| {
                        let locator = volume.locator(frame, index)?;
                        let (positions, triangles) = inside::subdivide(
                            &cap.positions,
                            &cap.triangles,
                            CUT_FACE_EDGE,
                            CUT_FACE_LEVELS,
                        );
                        let values: Vec<f32> = positions
                            .iter()
                            .map(|p| {
                                locator
                                    .find(*p)
                                    .and_then(|place| locator.value(place, channel, key.inside))
                                    .map_or(f32::NAN, |v| v * factor)
                            })
                            .collect();
                        cap = Cap {
                            positions,
                            triangles,
                        };
                        // A point no brick holds (none should) is grey.
                        colour_of(&values).map(|mut colours| {
                            for (colour, value) in colours.iter_mut().zip(&values) {
                                if !value.is_finite() {
                                    *colour = [0.5, 0.5, 0.5, 1.0];
                                }
                            }
                            colours
                        })
                    });
                    if !clipped.triangles.is_empty() {
                        renderer.replace_mesh(
                            id,
                            &MeshData {
                                positions: &clipped.positions,
                                normals: None,
                                triangles: &clipped.triangles,
                            },
                        )?;
                        let colours = clipped.values.as_deref().and_then(colour_of);
                        let white = || vec![[1.0; 4]; clipped.positions.len()];
                        renderer.set_mesh_colors(id, &colours.unwrap_or_else(white))?;
                    }
                    upload_cap(renderer, drawn, cap)?;
                    drawn.cap_coloured = false;
                    if let (Some(id), false) = (drawn.cap, drawn.cap_triangles.is_empty()) {
                        let white = || vec![[1.0; 4]; drawn.cap_positions.len()];
                        drawn.cap_coloured = face_colours.is_some();
                        renderer.set_mesh_colors(id, &face_colours.unwrap_or_else(white))?;
                    }
                    drawn.triangles = clipped.triangles;
                    drawn.values = clipped.values;
                    drawn.positions = Some(clipped.positions);
                }
            }
        }
        // Bones move rigidly; their triangles change only with a cut, which
        // is made in each bone's own frame.
        if key.cut.is_some() || previous_cut.flatten().is_some() {
            for (index, bone) in self.run.bones.iter().enumerate() {
                let (Some(id), Some(pose), Some(drawn)) = (
                    uploaded.bones.get(index).copied(),
                    bone.poses.get(frame),
                    uploaded.bone_drawn.get_mut(index),
                ) else {
                    continue;
                };
                let cut = key.cut.as_ref().map(|plane| {
                    let local = plane.in_frame(pose);
                    (
                        section::clip(&bone.vertices, &bone.triangles, None, &local),
                        local,
                    )
                });
                let cut = cut.filter(|(clipped, _)| {
                    !untouched(clipped, bone.vertices.len(), bone.triangles.len())
                });
                match cut {
                    None => {
                        if drawn.positions.is_some() {
                            renderer.replace_mesh(
                                id,
                                &MeshData {
                                    positions: &bone.vertices,
                                    normals: None,
                                    triangles: &bone.triangles,
                                },
                            )?;
                        }
                        *drawn = DrawnSurface {
                            triangles: bone.triangles.clone(),
                            cap: drawn.cap,
                            ..DrawnSurface::default()
                        };
                    }
                    Some((clipped, local)) => {
                        let cap = section::cap(&clipped, &local);
                        if !clipped.triangles.is_empty() {
                            renderer.replace_mesh(
                                id,
                                &MeshData {
                                    positions: &clipped.positions,
                                    normals: None,
                                    triangles: &clipped.triangles,
                                },
                            )?;
                        }
                        upload_cap(renderer, drawn, cap)?;
                        drawn.triangles = clipped.triangles;
                        drawn.positions = Some(clipped.positions);
                    }
                }
            }
        }
        uploaded.drawn = Some(key.clone());
        Ok(())
    }

    /// What the ray from `origin` along `direction` meets first among the
    /// surfaces drawn.
    fn pick(&self, origin: Vec3, direction: Vec3) -> Option<Pointed> {
        let uploaded = self.uploaded.as_ref()?;
        let frame = self.playback.frame();
        // (hit, a muscle or a bone, its index, whether on its cut face)
        let mut best: Option<(Hit, Option<usize>, usize, bool)> = None;
        let mut consider = |hit: Option<Hit>, muscle: Option<usize>, index: usize, face: bool| {
            if let Some(hit) = hit {
                if best
                    .as_ref()
                    .is_none_or(|(b, _, _, _)| hit.distance < b.distance)
                {
                    best = Some((hit, muscle, index, face));
                }
            }
        };
        for (index, muscle) in self.run.muscles.iter().enumerate() {
            if !self
                .settings
                .muscle_visible
                .get(index)
                .copied()
                .unwrap_or(true)
            {
                continue;
            }
            let (Some(recorded), Some(drawn)) = (
                muscle.positions.get(frame),
                uploaded.muscle_drawn.get(index),
            ) else {
                continue;
            };
            let positions = drawn.positions.as_deref().unwrap_or(recorded);
            let at = Mat4::IDENTITY;
            let hit = nearest_hit(origin, direction, positions, &drawn.triangles, &at);
            consider(hit, Some(index), index, false);
            let face = nearest_hit(
                origin,
                direction,
                &drawn.cap_positions,
                &drawn.cap_triangles,
                &at,
            );
            consider(face, Some(index), index, true);
        }
        if self.settings.bones_visible {
            for (index, bone) in self.run.bones.iter().enumerate() {
                let (Some(pose), Some(drawn)) =
                    (bone.poses.get(frame), uploaded.bone_drawn.get(index))
                else {
                    continue;
                };
                let positions = drawn.positions.as_deref().unwrap_or(&bone.vertices);
                consider(
                    nearest_hit(origin, direction, positions, &drawn.triangles, pose),
                    None,
                    index,
                    false,
                );
                let face = nearest_hit(
                    origin,
                    direction,
                    &drawn.cap_positions,
                    &drawn.cap_triangles,
                    pose,
                );
                consider(face, None, index, true);
            }
        }
        let (hit, muscle, index, face) = best?;
        let cut = if face { " (cut face)" } else { "" };
        match muscle {
            None => Some(Pointed {
                what: self.run.bones.get(index).map_or_else(
                    || format!("bone{cut}"),
                    |b| format!("bone: {}{cut}", b.label),
                ),
                value: None,
            }),
            Some(body) => {
                let name = muscle_label(self.run.muscles.get(body).map_or("", |m| m.name.as_str()));
                if face {
                    let point = origin + direction * hit.distance;
                    return Some(self.inside_at(body, &name, point.to_array()));
                }
                let value = self.scale().and_then(|(_, _, unit)| {
                    let drawn = uploaded.muscle_drawn.get(body)?;
                    let values = match &drawn.values {
                        Some(values) => values.clone(),
                        None => self.shown_values(body)?,
                    };
                    Some((f64::from(hit.blend(&values)?), unit))
                });
                Some(Pointed { what: name, value })
            }
        }
    }

    /// Lays out the player in the space `ui` has: inspector on the right,
    /// plots along the bottom, transport, readouts and the view in the
    /// middle.
    pub fn ui(&mut self, ui: &mut egui::Ui, graphics: &Graphics, palette: &Palette) -> Vec<String> {
        egui::Panel::right("replay-inspector")
            .resizable(true)
            .default_size(340.0)
            .size_range(240.0..=640.0)
            .show(ui, |ui| self.inspector(ui));
        // The credit line keeps the foot of the player; opened, it grows
        // upwards over the plots.
        egui::Panel::bottom("replay-credits")
            .resizable(false)
            .show(ui, credits);
        egui::Panel::bottom("replay-plots")
            .resizable(true)
            .default_size(PLOT_HEIGHT + 40.0)
            .size_range(120.0..=600.0)
            .show(ui, |ui| self.plots(ui, palette));
        let mut problems = Vec::new();
        egui::CentralPanel::default().show(ui, |ui| {
            if let Some(problem) = self.stage(ui, graphics, palette) {
                problems.push(problem);
            }
        });
        problems
    }

    /// Transport, readouts and the 3D view. Returns why the view could not
    /// be drawn, if it could not.
    fn stage(
        &mut self,
        ui: &mut egui::Ui,
        graphics: &Graphics,
        palette: &Palette,
    ) -> Option<String> {
        ui.heading(format!("Recorded run: {}", self.title()));
        ui.label(self.run.description.as_str());
        ui.add_space(4.0);
        self.transport(ui);
        self.readouts(ui);

        let mut failure = None;
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.label(RichText::new(VIEW_HINT).size(11.0).weak());
            self.show_view(ui, graphics, palette);
            if let Some(error) = self.viewport.last_error() {
                failure = Some(format!("the replay's 3D view could not draw: {error}"));
            }
        });
        failure
    }

    /// The 3D view alone, filling the space `ui` has; also works out what
    /// lies under the pointer.
    pub fn show_view(
        &mut self,
        ui: &mut egui::Ui,
        graphics: &Graphics,
        palette: &Palette,
    ) -> egui::Response {
        let built = self.prepare(palette);
        let response = self.viewport.show_with(
            ui,
            &graphics.device,
            &graphics.egui_renderer,
            palette,
            |viewport, pixels, scale| {
                let (scene, legends) = built.map_err(ViewportError::from)?;
                viewport.draw_scene(&scene, legends, palette, pixels, scale)
            },
        );
        self.pointed = response.hover_pos().and_then(|pointer| {
            let rect = response.rect;
            let view = self.viewport.camera().view();
            let (origin, direction) = pointer_ray(
                &view.view_projection,
                Vec2::new(pointer.x - rect.min.x, pointer.y - rect.min.y),
                Vec2::new(rect.width(), rect.height()),
            )?;
            self.pick(origin, direction)
        });
        if let (Some(pointer), Some(pointed)) = (response.hover_pos(), &self.pointed) {
            paint_readout(ui, &response, pointer, pointed.text(), palette);
        }
        response
    }

    /// Sets the view up as a command line asks: the frame (held to the
    /// run), what the muscles are coloured by, a cut, and whether the bones
    /// show.
    pub fn configure(
        &mut self,
        frame: Option<usize>,
        colour: Option<&str>,
        cut: Option<Cut>,
        hide_bones: bool,
    ) -> Result<(), String> {
        if let Some(frame) = frame {
            if frame > self.playback.last() {
                return Err(format!(
                    "the run has frames 0 to {}; there is no frame {frame}",
                    self.playback.last()
                ));
            }
            self.playback.seek(frame);
        }
        if let Some(key) = colour {
            self.colour_by(key)?;
        }
        self.settings.cut = cut;
        self.settings.bones_visible = !hide_bones;
        Ok(())
    }

    fn transport(&mut self, ui: &mut egui::Ui) {
        let last = self.playback.last();
        ui.horizontal(|ui| {
            if ui.button("⏮").on_hover_text("First frame").clicked() {
                self.playback.step(-(last as isize) - 1);
            }
            if ui.button("◀").on_hover_text("Previous frame").clicked() {
                self.playback.step(-1);
            }
            let play = if self.playback.playing() {
                "Pause"
            } else {
                "Play"
            };
            if ui
                .add(egui::Button::new(play).min_size(egui::vec2(64.0, 0.0)))
                .clicked()
            {
                let playing = !self.playback.playing();
                self.playback.set_playing(playing);
            }
            if ui.button("▶").on_hover_text("Next frame").clicked() {
                self.playback.step(1);
            }
            if ui.button("⏭").on_hover_text("Last frame").clicked() {
                self.playback.step(last as isize + 1);
            }
            let mut speed = self.playback.speed();
            egui::ComboBox::from_label("speed")
                .selected_text(format!("{speed}×"))
                .show_ui(ui, |ui| {
                    for choice in SPEEDS {
                        ui.selectable_value(&mut speed, choice, format!("{choice}× real time"));
                    }
                });
            self.playback.set_speed(speed);
            ui.checkbox(&mut self.playback.looping, "Loop");
            if ui.button("Reset view").clicked() {
                self.viewport.camera_mut().reset();
            }
        });
        let mut frame = self.playback.frame();
        let time = self.run.frames.get(frame).map_or(0.0, |f| f.time);
        ui.horizontal(|ui| {
            let slider = egui::Slider::new(&mut frame, 0..=last)
                .text(format!("frame (of {}) · t = {time:.3} s", last + 1))
                .clamping(egui::SliderClamping::Always);
            if ui.add(slider).changed() {
                self.playback.seek(frame);
            }
        });
    }

    fn readouts(&self, ui: &mut egui::Ui) {
        let Some(frame) = self.run.frames.get(self.playback.frame()) else {
            return;
        };
        ui.horizontal_wrapped(|ui| {
            for (index, name) in self.run.coordinates.iter().enumerate() {
                let label = name.replace('_', " ");
                if let Some(q) = frame.q.get(index) {
                    ui.monospace(format!("{label}: {:.1}°", q.to_degrees()));
                }
                if let Some(target) = frame.target.get(index) {
                    ui.monospace(format!("target {:.1}°", target.to_degrees()));
                }
                if let Some(force) = frame.joint_forces.get(index) {
                    ui.monospace(format!("tissue moment {force:.2} N·m"));
                }
                ui.separator();
            }
            ui.monospace(format!("t = {:.3} s", frame.time))
                .on_hover_text("Seconds since the run began");
            ui.separator();
            let (text, hover) = load_text(&self.run.load);
            ui.monospace(text).on_hover_text(hover);
        });
        for warning in &self.run.warnings {
            ui.colored_label(ui.visuals().warn_fg_color, warning.as_str());
        }
    }

    fn inspector(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                ui.strong("Files");
                for (what, path) in [
                    ("Run", &self.run.run_path),
                    ("Stress", &self.run.stress_path),
                ] {
                    let name = path
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .map_or_else(|| "none".to_owned(), |n| n.to_string_lossy().into_owned());
                    let full = path
                        .as_ref()
                        .map_or_else(|| "no file".to_owned(), |p| p.display().to_string());
                    ui.label(format!("{what}: {name}")).on_hover_text(full);
                }
                ui.label(format!(
                    "{} frames every {:.0} ms · lattice cubes {:.0} mm · arm “{}”",
                    self.run.frames.len(),
                    self.run.frame_interval * 1000.0,
                    self.run.lattice_spacing * 1000.0,
                    self.run.arm
                ));
                ui.separator();
                self.colouring_controls(ui);
                ui.separator();
                ui.scope(|ui| self.muscle_table(ui));
                ui.separator();
                ui.strong("Display");
                ui.add(
                    egui::Slider::new(&mut self.settings.muscle_opacity, 0.1..=1.0)
                        .text("muscle opacity"),
                );
                ui.checkbox(&mut self.settings.bones_visible, "Bones");
                ui.add_enabled(
                    self.settings.bones_visible,
                    egui::Slider::new(&mut self.settings.bone_opacity, 0.1..=1.0)
                        .text("bone opacity"),
                );
                if self.run.grip.is_some() {
                    let label = match &self.run.load {
                        LoadInfo::Held(load) => format!(
                            "Held weight ({} kg at the {})",
                            load.mass,
                            load.landmark.replace('_', " ")
                        ),
                        LoadInfo::NotRecorded | LoadInfo::None => {
                            "Held weight (at the grip)".to_owned()
                        }
                    };
                    ui.checkbox(&mut self.settings.weight_visible, label);
                }
                ui.separator();
                self.cut_controls(ui);
            });
    }

    fn colouring_controls(&mut self, ui: &mut egui::Ui) {
        ui.strong("Colour");
        let mut colouring = self.settings.colouring;
        let name = |colouring: Colouring| match colouring {
            Colouring::Plain => "Muscle colour".to_owned(),
            Colouring::Activation => "Activation (as recorded)".to_owned(),
            Colouring::Stress(channel) => self
                .run
                .stress
                .as_ref()
                .and_then(|s| s.channels.get(channel))
                .map_or_else(String::new, |c| c.label.clone()),
        };
        egui::ComboBox::from_id_salt("replay-colouring")
            .selected_text(name(colouring))
            .width(260.0)
            .show_ui(ui, |ui| {
                if let Some(stress) = &self.run.stress {
                    for (index, channel) in stress.channels.iter().enumerate() {
                        ui.selectable_value(
                            &mut colouring,
                            Colouring::Stress(index),
                            channel.label.as_str(),
                        );
                    }
                }
                ui.selectable_value(
                    &mut colouring,
                    Colouring::Activation,
                    name(Colouring::Activation),
                );
                ui.selectable_value(&mut colouring, Colouring::Plain, name(Colouring::Plain));
            });
        self.settings.colouring = colouring;

        match (self.settings.colouring, &self.run.stress) {
            (Colouring::Stress(channel), Some(stress)) => {
                let mut range = self.settings.range;
                egui::ComboBox::from_id_salt("replay-range")
                    .selected_text(range.label())
                    .width(260.0)
                    .show_ui(ui, |ui| {
                        for (label, mode) in RangeMode::CHOICES {
                            let chosen =
                                std::mem::discriminant(&range) == std::mem::discriminant(&mode);
                            if ui.selectable_label(chosen, label).clicked() && !chosen {
                                range = mode;
                            }
                        }
                    });
                if let RangeMode::Fixed(top) = &mut range {
                    ui.add(
                        egui::DragValue::new(top)
                            .range(0.1..=1.0e6)
                            .speed(1.0)
                            .suffix(" kPa"),
                    )
                    .on_hover_text("The largest value of the bar (the smallest is zero, or minus this for a signed quantity)");
                }
                self.settings.range = range;
                if let Some(info) = stress.channels.get(channel) {
                    // In the font that draws λ̄ and w̄′ (`crate::fonts`).
                    ui.label(
                        RichText::new(format!(
                            "{} ({}): {}.",
                            info.label, info.unit, info.definition
                        ))
                        .small()
                        .family(crate::fonts::symbols()),
                    );
                }
                ui.label(
                    RichText::new(format!(
                        "Recovered values, as the run recorded them; the raw per-brick values are not \
                         in the file. Each value is kept to 1/255 of its muscle's range in its frame. \
                         Recovery: {}",
                        stress.recovery
                    ))
                    .small()
                    .weak(),
                );
            }
            (Colouring::Stress(_), None) | (Colouring::Plain, _) | (Colouring::Activation, _) => {}
        }
        if self.run.stress.is_none() {
            ui.label(
                RichText::new(
                    "No stress file is open. A run writes one beside its recording when \
                     TISSUE_STRESS_OUT names it.",
                )
                .small()
                .weak(),
            );
        }
    }

    fn muscle_table(&mut self, ui: &mut egui::Ui) {
        ui.strong("Muscles");
        let frame = self.run.frames.get(self.playback.frame());
        ui.horizontal(|ui| {
            if ui.small_button("Show all").clicked() {
                self.settings
                    .muscle_visible
                    .iter_mut()
                    .for_each(|v| *v = true);
            }
            if ui.small_button("Hide all").clicked() {
                self.settings
                    .muscle_visible
                    .iter_mut()
                    .for_each(|v| *v = false);
            }
        });
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        egui::Grid::new("replay-muscles")
            .striped(true)
            .num_columns(3)
            .show(ui, |ui| {
                ui.weak("shown");
                ui.weak("activation");
                ui.weak("pull (N)");
                ui.end_row();
                for (index, muscle) in self.run.muscles.iter().enumerate() {
                    if let Some(visible) = self.settings.muscle_visible.get_mut(index) {
                        ui.checkbox(visible, muscle_label(&muscle.name));
                    }
                    let activation = frame.and_then(|f| f.activations.get(index));
                    let pull = frame.and_then(|f| f.pulls.get(index));
                    ui.monospace(activation.map_or_else(String::new, |a| format!("{a:.3}")));
                    ui.monospace(pull.map_or_else(String::new, |p| format!("{p:.1}")));
                    ui.end_row();
                }
            });
    }

    /// What the cut face of muscle `body` (named `name`) holds at `point`:
    /// the recovered and the raw stress there, when the stress file holds
    /// the stress inside; the value shown is the one the face shows.
    fn inside_at(&self, body: usize, name: &str, point: [f32; 3]) -> Pointed {
        let frame = self.playback.frame();
        let found = match (self.settings.colouring, self.run.stress.as_ref()) {
            (Colouring::Stress(channel), Some(stress)) => {
                stress.channels.get(channel).and_then(|info| {
                    let volume = stress.volume.as_ref()?;
                    let index = volume.channel_of(&info.key)?;
                    let locator = volume.locator(frame, body)?;
                    let place = locator.find(point)?;
                    let factor = 1.0 / unit_factor(&info.unit);
                    let unit = unit_shown(&info.unit).to_owned();
                    let of = |inside| {
                        locator
                            .value(place, index, inside)
                            .map(|v| f64::from(v) * factor)
                    };
                    Some((of(Inside::Recovered)?, of(Inside::Raw)?, place.brick, unit))
                })
            }
            _ => None,
        };
        match found {
            Some((recovered, raw, brick, unit)) => Pointed {
                what: format!(
                    "{name}: cut face, brick {brick}: recovered {recovered:.3} {unit}, raw \
                     {raw:.3} {unit}"
                ),
                value: Some((
                    match self.settings.inside {
                        Inside::Recovered => recovered,
                        Inside::Raw => raw,
                    },
                    unit,
                )),
            },
            None => Pointed {
                what: match self.run.stress.as_ref().and_then(|s| s.volume.as_ref()) {
                    Some(_) => format!("{name}: cut face (this quantity is not recorded inside)"),
                    None => format!("{name}: cut face (the stress inside is not recorded)"),
                },
                value: None,
            },
        }
    }

    fn cut_controls(&mut self, ui: &mut egui::Ui) {
        ui.strong("Cut");
        let mut on = self.settings.cut.is_some();
        ui.checkbox(&mut on, "Cut the arm open with a plane");
        match (on, self.settings.cut.as_mut()) {
            (false, _) => self.settings.cut = None,
            (true, None) => {
                self.settings.cut = Some(Cut {
                    axis: CutAxis::Side,
                    at: 0.5,
                    flip: false,
                });
            }
            (true, Some(cut)) => {
                for (axis, label) in CutAxis::ALL {
                    ui.radio_value(&mut cut.axis, axis, label);
                }
                ui.add(egui::Slider::new(&mut cut.at, 0.0..=1.0).text("position across the arm"));
                ui.checkbox(&mut cut.flip, "Remove the other side");
                let volume = self.run.stress.as_ref().and_then(|s| s.volume.as_ref());
                match volume {
                    Some(volume) => {
                        ui.label("The muscles' cut faces show the stress inside:");
                        for (inside, label) in Inside::ALL {
                            ui.radio_value(&mut self.settings.inside, inside, label);
                        }
                        let how = match self.settings.inside {
                            Inside::Recovered => &volume.nodal,
                            Inside::Raw => &volume.raw,
                        };
                        ui.label(
                            RichText::new(format!(
                                "Each surface is cut at the plane and its cut face filled. With a \
                                 stress quantity chosen, a muscle's face is coloured by {how}. \
                                 Pointing at a face reads both values there. The contact \
                                 pressures are not recorded inside; their faces stay a shade \
                                 darker than the surface, as do the bones'."
                            ))
                            .small()
                            .weak(),
                        );
                    }
                    None => {
                        ui.label(
                            RichText::new(
                                "Each surface is cut at the plane and its cut face filled, a \
                                 shade darker than the surface. The face shows the section's \
                                 shape only: this stress file holds the stress at the surfaces' \
                                 vertices, not inside them (a version 3 file, written by runs \
                                 since round P17, does).",
                            )
                            .small()
                            .weak(),
                        );
                    }
                }
            }
        }
    }

    fn plots(&self, ui: &mut egui::Ui, palette: &Palette) {
        let now = self
            .run
            .frames
            .get(self.playback.frame())
            .map_or(0.0, |f| f.time);
        let times: Vec<f64> = self.run.frames.iter().map(|f| f.time).collect();
        let series =
            |values: &dyn Fn(&super::run::RunFrame) -> Option<f64>| -> PlotPoints<'static> {
                PlotPoints::from(
                    self.run
                        .frames
                        .iter()
                        .zip(&times)
                        .filter_map(|(f, t)| values(f).map(|v| [*t, v]))
                        .collect::<Vec<_>>(),
                )
            };
        // Unnamed, so it has no legend entry.
        let cursor = || VLine::new("", now).color(color32(palette.text)).width(1.0);
        // A resizable panel takes the size of its contents, so the contents
        // claim exactly its height (as the lab plots do).
        ui.take_available_space();
        let title_height =
            ui.text_style_height(&egui::TextStyle::Body) + ui.spacing().item_spacing.y;
        let height = (ui.available_height() - title_height).floor().max(60.0);
        ui.columns(3, |columns| {
            let [angle, moment, pulls] = columns else {
                return;
            };
            {
                let ui = angle;
                ui.strong("Joint angle (°)");
                Plot::new("replay-angle")
                    .height(height)
                    .legend(
                        Legend::default()
                            .position(egui_plot::Corner::LeftTop)
                            .text_style(egui::TextStyle::Small),
                    )
                    .allow_scroll(false)
                    .show(ui, |plot| {
                        for (index, name) in self.run.coordinates.iter().enumerate() {
                            let label = name.replace('_', " ");
                            plot.line(
                                Line::new(
                                    label.clone(),
                                    series(&|f| f.q.get(index).map(|q| q.to_degrees())),
                                )
                                .color(color32(palette.load)),
                            );
                            plot.line(
                                Line::new(
                                    format!("{label}, target"),
                                    series(&|f| f.target.get(index).map(|q| q.to_degrees())),
                                )
                                .color(color32(palette.axis))
                                .style(egui_plot::LineStyle::Dashed { length: 6.0 }),
                            );
                        }
                        plot.vline(cursor());
                    });
            }
            {
                let ui = moment;
                ui.strong("Tissue joint moment (N·m)");
                Plot::new("replay-moment")
                    .height(height)
                    .allow_scroll(false)
                    .show(ui, |plot| {
                        for (index, name) in self.run.coordinates.iter().enumerate() {
                            plot.line(
                                Line::new(
                                    name.replace('_', " "),
                                    series(&|f| f.joint_forces.get(index).copied()),
                                )
                                .color(color32(palette.force)),
                            );
                        }
                        plot.vline(cursor());
                    });
            }
            {
                let ui = pulls;
                ui.strong("Muscle pulls (N)");
                Plot::new("replay-pulls")
                    .height(height)
                    .legend(
                        Legend::default()
                            .text_style(egui::TextStyle::Small)
                            .background_alpha(0.6),
                    )
                    .allow_scroll(false)
                    .show(ui, |plot| {
                        for (index, muscle) in self.run.muscles.iter().enumerate() {
                            plot.line(Line::new(
                                muscle_label(&muscle.name),
                                series(&|f| f.pulls.get(index).copied()),
                            ));
                        }
                        plot.vline(cursor());
                    });
            }
        });
    }
}

impl Pointed {
    /// The readout as one line of text.
    pub fn text(&self) -> String {
        match &self.value {
            Some((value, unit)) if unit.is_empty() => format!("{}: {value:.3}", self.what),
            Some((value, unit)) => format!("{}: {value:.1} {unit}", self.what),
            None => self.what.clone(),
        }
    }
}

/// Paints what lies under the pointer beside it, on a backing, inside the
/// view.
pub(crate) fn paint_readout(
    ui: &egui::Ui,
    response: &egui::Response,
    pointer: egui::Pos2,
    text: String,
    palette: &Palette,
) {
    let painter = ui.painter().with_clip_rect(response.rect);
    let galley = painter.layout_no_wrap(
        text,
        egui::FontId::proportional(13.0),
        color32(palette.text),
    );
    let padding = egui::vec2(5.0, 3.0);
    let size = galley.size() + 2.0 * padding;
    // Below and to the right of the pointer, or on the other side where
    // the view ends.
    let mut corner = pointer + egui::vec2(14.0, 14.0);
    if corner.x + size.x > response.rect.max.x {
        corner.x = pointer.x - 14.0 - size.x;
    }
    if corner.y + size.y > response.rect.max.y {
        corner.y = pointer.y - 14.0 - size.y;
    }
    let backing = egui::Rect::from_min_size(corner, size);
    painter.rect_filled(
        backing,
        egui::CornerRadius::same(3),
        color32(palette.background).gamma_multiply(0.9),
    );
    painter.rect_stroke(
        backing,
        egui::CornerRadius::same(3),
        egui::Stroke::new(1.0, color32(palette.axis)),
        egui::StrokeKind::Inside,
    );
    painter.circle_stroke(pointer, 3.0, egui::Stroke::new(1.5, color32(palette.text)));
    painter.galley(corner + padding, galley, color32(palette.text));
}

/// The load as one line, and the longer account behind it.
pub fn load_text(load: &LoadInfo) -> (String, String) {
    match load {
        LoadInfo::NotRecorded => (
            "load: not recorded (version 1 recording)".to_owned(),
            "A version 1 recording does not state its load: it is named only in the description \
             above, and the sphere marks where the grip is."
                .to_owned(),
        ),
        LoadInfo::None => (
            "load: none".to_owned(),
            "The recording states that the arm carried no load.".to_owned(),
        ),
        LoadInfo::Held(load) => {
            let force = match load.external_force {
                None => "no other external force".to_owned(),
                Some([x, y, z]) => format!("external force ({x:.2}, {y:.2}, {z:.2}) N"),
            };
            (
                format!(
                    "load: {} kg at the {} ({:.1} N), {force}",
                    load.mass,
                    load.landmark.replace('_', " "),
                    load.weight()
                ),
                format!(
                    "A point mass of {} kg fixed to the {} at the landmark `{}`, ({:.1}, {:.1}, \
                     {:.1}) mm in the reference pose, under gravity ({:.2}, {:.2}, {:.2}) m/s², \
                     as the run's header records it (format version 2).",
                    load.mass,
                    load.body.replace('_', " "),
                    load.landmark,
                    load.at[0] * 1000.0,
                    load.at[1] * 1000.0,
                    load.at[2] * 1000.0,
                    load.gravity[0],
                    load.gravity[1],
                    load.gravity[2]
                ),
            )
        }
    }
}

/// How many of the file's units make one of the unit shown.
fn unit_factor(unit: &str) -> f64 {
    if unit == "Pa" {
        PASCALS_PER_KPA
    } else {
        1.0
    }
}

/// The unit a channel is shown in: stresses in kilopascals.
fn unit_shown(unit: &str) -> &str {
    if unit == "Pa" {
        "kPa"
    } else {
        unit
    }
}

/// A side view of the right arm (from its outer side, +z, so that the
/// screen shows x across and y up) fitted to the
/// run's box.
fn home_framing(run: &ReplayRun) -> Framing {
    let (low, high) = run.bounds;
    let size = (high - low).max(Vec3::splat(0.01));
    Framing {
        target: (low + high) * 0.5,
        extent: glam::Vec2::new(size.x, size.y) * FRAMING_MARGIN,
        azimuth: 0.0,
        elevation: 10f32.to_radians(),
    }
}

/// The credit line for the surfaces, with the full notice behind it.
pub fn credits(ui: &mut egui::Ui) {
    egui::CollapsingHeader::new(
        RichText::new("Shapes: BodyParts3D (CC BY 4.0) · symbols: DejaVu Sans · credits").small(),
    )
    .id_salt("replay-credits")
    .show(ui, |ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Bone and muscle shapes:").small());
            ui.hyperlink_to(RichText::new("BodyParts3D").small(), CREDIT_SOURCE_URL);
            ui.label(
                RichText::new(", © The Database Center for Life Science licensed under").small(),
            );
            ui.hyperlink_to(
                RichText::new("CC Attribution 4.0 International").small(),
                CREDIT_LICENCE_URL,
            );
            ui.label(RichText::new(format!(". {CREDIT_CHANGES} {CREDIT_DISCLAIMER}")).small());
        });
        ui.label(RichText::new(crate::fonts::CREDIT).small())
            .on_hover_text(crate::fonts::LICENCE);
    });
}
