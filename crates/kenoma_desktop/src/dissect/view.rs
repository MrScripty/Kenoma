//! The dissection view's interface: the list of structures, the tools, the
//! 3D view and what is known of the structure chosen.
//!
//! The view owns its [`Viewport`] and the meshes it puts there. Everything
//! done to the arm goes through [`History`], so it can all be undone.

// Structures, meshes and their arrangement are parallel lists numbered by
// the catalogue, all built here from it.
#![allow(clippy::indexing_slicing)]

use biomech_arm::definition::Provenance;
use egui::{Align, Layout, RichText};
use glam::{Mat4, Vec2, Vec3};

use super::arrangement::{outward, spread_offset, Arrangement, History, Presence};
use super::catalogue::{Catalogue, CatalogueError, Region, Structure, System, Unit, LEAST_LEVER};
use super::motion::{Motion, Pose, UnitPose};
use super::peel::Step;
use crate::lab_scene::SceneLabel;
use crate::replay::geometry::{nearest_hit, pointer_ray, CutPlane};
use crate::replay::player::{
    paint_readout, Cut, CutAxis, CREDIT_DISCLAIMER, CREDIT_LICENCE_URL, CREDIT_SOURCE_URL,
};
use crate::replay::section::{cap, clip, Cap, Clipped};
use crate::scene3d::{Framing, MeshData, MeshError, MeshId, Rgba, Scene};
use crate::theme::Palette;
use crate::viewport::{Viewport, ViewportError};
use crate::workbench::Graphics;

const TURN_HINT: &str = "Click a structure to choose it · drag to rotate · scroll to zoom · \
     right-drag or Shift-drag to move the view · Delete removes, Ctrl+Z undoes";
const MOVE_HINT: &str = "Drag a structure to pull it out · drag beside the arm to rotate · \
     scroll to zoom · right-drag to move the view · Ctrl+Z undoes";
/// How opaque a see-through structure is.
const SEE_THROUGH: f32 = 0.16;
/// How dark a cut face is beside the surface it cuts.
const CUT_FACE_SHADE: f32 = 0.72;
/// How far apart the cut faces of two kinds of tissue are drawn, metres.
/// Where shapes of the atlas run into each other their cut faces lie in one
/// plane; drawn a tenth of a millimetre apart, the firmer tissue shows
/// instead of a speckle of both.
const FACE_STEP: f32 = 1e-4;
/// How far one press of "Pull out" moves a structure, metres.
const PULL_STEP: f32 = 0.02;
/// Margin round what the camera is asked to frame.
const FRAMING_MARGIN: f32 = 1.12;

const CREDIT_CHANGES: &str = "Modified: placed in the model's frame; the ulna reshaped and the \
     wrist's bones moved to measured proportions; the vessels repaired and some resized, and \
     three veins generated beside their arteries.";

/// What a drag with the main button does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tool {
    #[default]
    Turn,
    Move,
}

/// What the drag under way is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Grab {
    #[default]
    None,
    View,
    Structure(usize),
}

/// One structure as the cut leaves it.
enum Section {
    /// The plane misses it.
    Whole,
    /// It lies wholly on the side removed.
    Gone,
    Cut {
        surface: MeshId,
        clipped: Clipped,
        face: Option<(MeshId, Cap)>,
    },
}

/// What a command line asks the view to show.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Setup {
    /// How many structures to peel off.
    pub peel: Option<usize>,
    /// How far to spread the structures, percent.
    pub spread: Option<u32>,
    pub cut: Option<(CutAxis, u32)>,
    /// Structures to remove, by name.
    pub remove: Vec<String>,
    /// The structure to choose, by name.
    pub select: Option<String>,
    /// Whether to fade everything but the structure chosen.
    pub fade_rest: bool,
    /// Whether to show only the structure chosen, the nerves that drive it
    /// or the muscles it drives, and the bones.
    pub with_partners: bool,
    /// Joints to move, by the model's names, and to how many degrees.
    pub pose: Vec<(String, i32)>,
}

/// The structures and the order they peel off in: all that takes time to
/// prepare, and needs no GPU, so that it can be read on another thread.
pub struct Anatomy {
    catalogue: Catalogue,
    peel: Vec<Step>,
    motion: Motion,
}

impl Anatomy {
    pub fn read() -> Result<Self, CatalogueError> {
        let catalogue = Catalogue::load()?;
        let peel = catalogue.peel_order()?;
        let motion = Motion::of(&catalogue.structures, &catalogue.axis)?;
        Ok(Self {
            catalogue,
            peel,
            motion,
        })
    }
}

pub struct Dissection {
    catalogue: Catalogue,
    peel: Vec<Step>,
    /// The peel order as structure numbers.
    order: Vec<usize>,
    motion: Motion,
    /// The joints' angles the surfaces were last asked for in, and what
    /// follows from them; `None` in the atlas's pose.
    posed: Option<(Vec<f32>, Pose)>,
    /// Structures whose surface is still that of an earlier pose. One that
    /// is not shown is left so until it is.
    stale: Vec<bool>,
    /// The line through the limb in the atlas's pose.
    drawn_axis: Vec<Vec3>,
    /// Why the joints could not be moved, when they could not.
    unposed: Option<DissectionError>,
    history: History,
    viewport: Viewport,
    /// One per structure.
    meshes: Vec<MeshId>,
    /// The cut the sections were made for, and one section per structure.
    sections: Option<(Cut, Vec<Section>)>,
    /// The box round the arm, without the trunk.
    bounds: (Vec3, Vec3),
    selected: Option<usize>,
    pointed: Option<usize>,
    pub tool: Tool,
    grab: Grab,
    search: String,
    region: Option<Region>,
}

fn mix(from: Rgba, to: Rgba, share: f32) -> Rgba {
    let blend = |a: f32, b: f32| a + (b - a) * share;
    Rgba {
        r: blend(from.r, to.r),
        g: blend(from.g, to.g),
        b: blend(from.b, to.b),
        a: from.a,
    }
}

fn system_hex(palette: &Palette, system: System) -> u32 {
    match system {
        System::Skin => palette.skin,
        System::Fat => palette.fat,
        System::Fascia => palette.fascia,
        System::Bone => palette.bone,
        System::Muscle => palette.muscle,
        System::Ligament => palette.ligament,
        System::Sheath => palette.sheath,
        System::Cartilage => palette.cartilage,
        System::Nerve => palette.nerve,
        System::Artery => palette.artery,
        System::Vein => palette.vein,
    }
}

/// Whether the ray meets the box from `low` to `high`.
fn meets_box(origin: Vec3, direction: Vec3, low: Vec3, high: Vec3) -> bool {
    let inverse = direction.recip();
    let (a, b) = ((low - origin) * inverse, (high - origin) * inverse);
    a.min(b).max_element() <= a.max(b).min_element()
}

/// The box round the arm, without the trunk, without the coverings, which go
/// on over it, and without the structures whose shapes are `stale`: those are left as they were before the joints moved.
/// `None` when nothing remains.
fn bounds(catalogue: &Catalogue, stale: &[bool]) -> Option<(Vec3, Vec3)> {
    let arm = catalogue.structures.iter().zip(stale);
    let covers = |s: &Structure| matches!(s.system, System::Skin | System::Fat | System::Fascia);
    arm.filter(|(s, stale)| s.region != Region::Trunk && !covers(s) && !**stale)
        .map(|(s, _)| (s.low, s.high))
        .reduce(|(low, high), (l, h)| (low.min(l), high.max(h)))
}

impl Dissection {
    /// Reads the anatomy and shows it.
    pub fn new(graphics: &Graphics) -> Result<Self, DissectionError> {
        Self::showing(Anatomy::read()?, graphics)
    }

    /// Puts every surface of `anatomy` on the GPU.
    pub fn showing(anatomy: Anatomy, graphics: &Graphics) -> Result<Self, DissectionError> {
        let Anatomy {
            catalogue,
            peel,
            motion,
        } = anatomy;
        let mut viewport = Viewport::new(&graphics.device, &graphics.queue);
        let renderer = viewport.renderer_mut();
        let meshes = catalogue
            .structures
            .iter()
            .map(|structure| {
                renderer.create_mesh(&MeshData {
                    positions: &structure.positions,
                    normals: None,
                    triangles: &structure.triangles,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let stale = vec![false; catalogue.structures.len()];
        let mut dissection = Self {
            order: peel.iter().map(|step| step.piece).collect(),
            history: History::new(Arrangement::whole(catalogue.structures.len())),
            bounds: bounds(&catalogue, &stale).unwrap_or_default(),
            stale,
            drawn_axis: catalogue.axis.clone(),
            catalogue,
            peel,
            motion,
            posed: None,
            unposed: None,
            viewport,
            meshes,
            sections: None,
            selected: None,
            pointed: None,
            tool: Tool::Turn,
            grab: Grab::None,
            search: String::new(),
            region: None,
        };
        dissection.look_home();
        Ok(dissection)
    }

    /// Frees the texture that showed the view; its meshes go with it.
    pub fn close(mut self, egui_renderer: &mut egui_wgpu::Renderer) {
        self.viewport.release_texture(egui_renderer);
    }

    pub fn catalogue(&self) -> &Catalogue {
        &self.catalogue
    }

    pub fn arrangement(&self) -> &Arrangement {
        self.history.now()
    }

    pub fn viewport(&self) -> &Viewport {
        &self.viewport
    }

    pub fn viewport_mut(&mut self) -> &mut Viewport {
        &mut self.viewport
    }

    /// The structure chosen.
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// The structure under the pointer when the view was last drawn.
    pub fn pointed(&self) -> Option<&Structure> {
        self.pointed.map(|index| &self.catalogue.structures[index])
    }

    /// Looks at the whole arm from in front and a little to its outer side.
    fn look_home(&mut self) {
        let (low, high) = self.bounds;
        let size = high - low;
        self.viewport.camera_mut().set_home(Framing {
            target: (low + high) * 0.5,
            extent: Vec2::new(size.x.max(size.z), size.y) * FRAMING_MARGIN,
            azimuth: 60f32.to_radians(),
            elevation: 5f32.to_radians(),
        });
    }

    /// Looks at structure `index` from the direction the camera has now.
    fn look_at(&mut self, index: usize) {
        let structure = &self.catalogue.structures[index];
        let across = (structure.high - structure.low).length().max(0.02);
        let target = (structure.low + structure.high) * 0.5 + self.offset(index);
        let camera = self.viewport.camera_mut();
        camera.set_home(Framing {
            target,
            extent: Vec2::splat(across * FRAMING_MARGIN),
            azimuth: camera.azimuth(),
            elevation: camera.elevation(),
        });
    }

    /// The number of the structure called `name`: its whole name or id, or
    /// a part of the name that only it has.
    pub fn find(&self, name: &str) -> Result<usize, String> {
        let wanted = name.to_lowercase();
        let structures = &self.catalogue.structures;
        let exact = structures
            .iter()
            .position(|s| s.name.to_lowercase() == wanted || s.id.to_lowercase() == wanted);
        if let Some(index) = exact {
            return Ok(index);
        }
        let like: Vec<usize> = (0..structures.len())
            .filter(|k| structures[*k].name.to_lowercase().contains(&wanted))
            .collect();
        match like.as_slice() {
            [only] => Ok(*only),
            [] => Err(format!("no structure is called `{name}`")),
            several => Err(format!(
                "`{name}` could be any of: {}",
                several
                    .iter()
                    .map(|k| structures[*k].name.as_str())
                    .collect::<Vec<_>>()
                    .join("; ")
            )),
        }
    }

    /// Arranges the arm as a command line asks.
    pub fn configure(&mut self, setup: &Setup) -> Result<(), String> {
        let removed = setup
            .remove
            .iter()
            .map(|name| self.find(name))
            .collect::<Result<Vec<_>, _>>()?;
        self.selected = setup
            .select
            .as_deref()
            .map(|name| self.find(name))
            .transpose()?;
        let pose = self.angles(&setup.pose)?;
        let company = self
            .selected
            .filter(|_| setup.with_partners)
            .map(|index| self.company(index));
        let (order, selected) = (&self.order, self.selected);
        self.history.change(|arrangement| {
            if let Some(count) = setup.peel {
                arrangement.peel_to(order, count);
            }
            for index in removed {
                arrangement.presence[index] = Presence::Removed;
            }
            if let (true, Some(kept)) = (setup.fade_rest, selected) {
                arrangement.fade_rest(kept);
            }
            if let Some((kept, bones)) = company {
                arrangement.single_out(&kept, &bones);
            }
            if let Some(percent) = setup.spread {
                arrangement.spread = percent as f32 / 100.0;
            }
            arrangement.cut = setup.cut.map(|(axis, percent)| Cut {
                axis,
                at: percent as f32 / 100.0,
                flip: false,
            });
            arrangement.pose = pose;
        });
        self.settle_pose().map_err(|error| error.to_string())?;
        if self.posed.is_some() {
            self.look_home();
        }
        Ok(())
    }

    /// A structure with the nerves that drive it or the muscles it drives,
    /// and the bones to see them by.
    fn company(&self, index: usize) -> (Vec<usize>, Vec<usize>) {
        let mut kept = self.catalogue.partners(index);
        let mut nerves = vec![index];
        while let Some(nerve) = nerves.pop() {
            kept.push(nerve);
            nerves.extend(self.catalogue.branches_of(nerve));
        }
        let structures = self.catalogue.structures.iter().enumerate();
        let bones = structures
            .filter(|(_, structure)| structure.system == System::Bone)
            .map(|(bone, _)| bone)
            .collect();
        (kept, bones)
    }

    /// The angles of the resting arm with the joints `moved` changed, or
    /// `None` when there are none.
    fn angles(&self, moved: &[(String, i32)]) -> Result<Option<Vec<f32>>, String> {
        if moved.is_empty() {
            return Ok(None);
        }
        let joints = self.motion.joints();
        let mut angles = self.motion.resting();
        for (name, degrees) in moved {
            let index = joints.iter().position(|joint| joint.id == *name);
            let index = index.ok_or_else(|| {
                let known: Vec<&str> = joints.iter().map(|joint| joint.id.as_str()).collect();
                format!(
                    "no joint is called `{name}`; there are {}",
                    known.join(", ")
                )
            })?;
            let [least, most] = joints[index].range;
            let degrees = *degrees as f32;
            if degrees < least || degrees > most {
                return Err(format!(
                    "`{name}` goes from {least:.0} to {most:.0} degrees"
                ));
            }
            angles[index] = degrees;
        }
        Ok(Some(angles))
    }

    /// Moves the joints to where the arrangement has them, and with them
    /// every structure that is shown.
    fn settle_pose(&mut self) -> Result<(), DissectionError> {
        let wanted = self.history.now().pose.as_ref();
        if self.posed.as_ref().map(|(angles, _)| angles) != wanted {
            self.posed = match wanted {
                Some(angles) => Some((angles.clone(), self.motion.pose(angles)?)),
                None => None,
            };
            self.catalogue.axis = match &self.posed {
                Some((_, pose)) => pose.axis.clone(),
                None => self.drawn_axis.clone(),
            };
            self.stale.fill(true);
        }
        // A cut goes through everything, shown or not.
        let now = self.history.now();
        let due: Vec<usize> = (0..self.stale.len())
            .filter(|k| {
                self.stale[*k] && (now.cut.is_some() || now.presence[*k] != Presence::Removed)
            })
            .collect();
        if due.is_empty() {
            return Ok(());
        }
        let pose = self.posed.as_ref().map(|(_, pose)| pose);
        for (index, positions) in due.iter().zip(self.motion.surfaces(&due, pose)) {
            self.viewport.renderer_mut().update_mesh_vertices(
                self.meshes[*index],
                &positions,
                None,
            )?;
            self.catalogue.structures[*index].reshape(positions);
            self.stale[*index] = false;
        }
        // With the whole arm taken away, the view stays where it was.
        if let Some(found) = bounds(&self.catalogue, &self.stale) {
            self.bounds = found;
        }
        self.drop_sections();
        Ok(())
    }

    /// How far structure `index` stands from its place.
    fn offset(&self, index: usize) -> Vec3 {
        let now = self.history.now();
        let structure = &self.catalogue.structures[index];
        // The trunk is what the arm hangs from, and stays where it is.
        let spread = if structure.region == Region::Trunk {
            Vec3::ZERO
        } else {
            spread_offset(&self.catalogue.axis, structure.centre, now.spread)
        };
        spread + now.pulled[index]
    }

    /// The plane of `cut`, in the arm as its joints stand: pieces are cut
    /// where they lie in the body, then carried to where they have been put.
    fn plane(&self, cut: &Cut) -> CutPlane {
        let (low, high) = self.bounds;
        let normal = cut.axis.normal();
        CutPlane {
            point: low + (high - low) * cut.at.clamp(0.0, 1.0),
            normal: if cut.flip { -normal } else { normal },
        }
    }

    fn drop_sections(&mut self) {
        let renderer = self.viewport.renderer_mut();
        for section in self.sections.take().into_iter().flat_map(|(_, all)| all) {
            if let Section::Cut { surface, face, .. } = section {
                renderer.remove_mesh(surface);
                if let Some((face, _)) = face {
                    renderer.remove_mesh(face);
                }
            }
        }
    }

    /// Cuts every surface at the arrangement's plane, if that has changed.
    fn section(&mut self) -> Result<(), MeshError> {
        let wanted = self.history.now().cut;
        if self.sections.as_ref().map(|(cut, _)| *cut) == wanted {
            return Ok(());
        }
        self.drop_sections();
        let Some(cut) = wanted else {
            return Ok(());
        };
        let plane = self.plane(&cut);
        let renderer = self.viewport.renderer_mut();
        let mut sections = Vec::with_capacity(self.meshes.len());
        for structure in &self.catalogue.structures {
            let middle = plane.distance((structure.low + structure.high) * 0.5);
            let reach = (structure.high - structure.low).dot(plane.normal.abs()) * 0.5;
            if middle > reach || middle < -reach {
                sections.push(if middle > 0.0 {
                    Section::Gone
                } else {
                    Section::Whole
                });
                continue;
            }
            let clipped = clip(&structure.positions, &structure.triangles, None, &plane);
            if clipped.triangles.is_empty() {
                sections.push(Section::Gone);
                continue;
            }
            let face = cap(&clipped, &plane);
            sections.push(Section::Cut {
                surface: renderer.create_mesh(&MeshData {
                    positions: &clipped.positions,
                    normals: None,
                    triangles: &clipped.triangles,
                })?,
                face: if face.triangles.is_empty() {
                    None
                } else {
                    let id = renderer.create_mesh(&MeshData {
                        positions: &face.positions,
                        normals: None,
                        triangles: &face.triangles,
                    })?;
                    Some((id, face))
                },
                clipped,
            });
        }
        self.sections = Some((cut, sections));
        Ok(())
    }

    fn colour(&self, index: usize, palette: &Palette) -> Rgba {
        let structure = &self.catalogue.structures[index];
        let base = Rgba::from_srgb_hex(system_hex(palette, structure.system));
        // Neighbouring muscles differ a little in lightness, so that their
        // borders show. The steps mean nothing.
        let base = if structure.system == System::Muscle {
            base.scaled(0.55 + 0.8 * (index as f32 * 0.618_034).fract())
        } else if structure.system == System::Skin && structure.region != Region::Along {
            // A nail, paler than the skin it lies in.
            mix(base.scaled(1.3), Rgba::WHITE, 0.15)
        } else {
            base
        };
        let base = if self.selected == Some(index) {
            mix(base, Rgba::from_srgb_hex(palette.accent), 0.7)
        } else if self.pointed == Some(index) {
            mix(base, Rgba::WHITE, 0.25)
        } else {
            base
        };
        match self.history.now().presence[index] {
            Presence::SeeThrough => base.with_opacity(SEE_THROUGH),
            Presence::Whole | Presence::Removed => base,
        }
    }

    fn scene(&mut self, palette: &Palette) -> Result<Scene, MeshError> {
        self.section()?;
        let mut scene = Scene::new();
        let cut_normal = self
            .history
            .now()
            .cut
            .map_or(Vec3::ZERO, |cut| self.plane(&cut).normal);
        for index in 0..self.meshes.len() {
            if self.history.now().presence[index] == Presence::Removed {
                continue;
            }
            let place = Mat4::from_translation(self.offset(index));
            let colour = self.colour(index, palette);
            match self.sections.as_ref().map(|(_, all)| &all[index]) {
                None | Some(Section::Whole) => scene.mesh(self.meshes[index], place, colour),
                Some(Section::Gone) => {}
                Some(Section::Cut { surface, face, .. }) => {
                    scene.mesh(*surface, place, colour);
                    if let Some((face, _)) = face {
                        // The systems are listed softest first.
                        let rank = self.catalogue.structures[index].system as u8;
                        let lift = cut_normal * f32::from(rank) * FACE_STEP;
                        scene.mesh(
                            *face,
                            Mat4::from_translation(lift) * place,
                            colour.scaled(CUT_FACE_SHADE),
                        );
                    }
                }
            }
        }
        Ok(scene)
    }

    /// The nearest solid structure along a ray; see-through ones are
    /// pointed through.
    fn pick(&self, origin: Vec3, direction: Vec3) -> Option<usize> {
        let mut best: Option<(f32, usize)> = None;
        for (index, structure) in self.catalogue.structures.iter().enumerate() {
            if self.history.now().presence[index] != Presence::Whole {
                continue;
            }
            // Moving the ray back is the same as moving the structure.
            let origin = origin - self.offset(index);
            if !meets_box(origin, direction, structure.low, structure.high) {
                continue;
            }
            let hit = |positions: &[[f32; 3]], triangles: &[[u32; 3]]| {
                nearest_hit(origin, direction, positions, triangles, &Mat4::IDENTITY)
                    .map(|hit| hit.distance)
            };
            let distance = match self.sections.as_ref().map(|(_, all)| &all[index]) {
                None | Some(Section::Whole) => hit(&structure.positions, &structure.triangles),
                Some(Section::Gone) => None,
                Some(Section::Cut { clipped, face, .. }) => {
                    let surface = hit(&clipped.positions, &clipped.triangles);
                    let face = face
                        .as_ref()
                        .and_then(|(_, cap)| hit(&cap.positions, &cap.triangles));
                    match (surface, face) {
                        (Some(a), Some(b)) => Some(a.min(b)),
                        (a, b) => a.or(b),
                    }
                }
            };
            if let Some(distance) = distance {
                if best.is_none_or(|(nearest, _)| distance < nearest) {
                    best = Some((distance, index));
                }
            }
        }
        best.map(|(_, index)| index)
    }

    /// Lays out the view in the space `ui` has. Returns what went wrong.
    pub fn ui(&mut self, ui: &mut egui::Ui, graphics: &Graphics, palette: &Palette) -> Vec<String> {
        egui::Panel::left("dissect-structures")
            .resizable(true)
            .default_size(290.0)
            .size_range(200.0..=480.0)
            .show(ui, |ui| self.structure_list(ui, palette));
        egui::Panel::right("dissect-inspector")
            .resizable(true)
            .default_size(340.0)
            .size_range(240.0..=640.0)
            .show(ui, |ui| self.inspector(ui));
        egui::Panel::bottom("dissect-credits")
            .resizable(false)
            .show(ui, credits);
        let mut problems = Vec::new();
        egui::CentralPanel::default().show(ui, |ui| {
            self.toolbar(ui);
            ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                let hint = match self.tool {
                    Tool::Turn => TURN_HINT,
                    Tool::Move => MOVE_HINT,
                };
                ui.label(RichText::new(hint).size(11.0).weak());
                self.show_view(ui, graphics, palette);
            });
        });
        if let Some(error) = &self.unposed {
            problems.push(format!("the joints could not be moved: {error}"));
        }
        if let Some(error) = self.viewport.last_error() {
            problems.push(format!("the dissection's 3D view could not draw: {error}"));
        }
        problems
    }

    /// The 3D view alone, filling the space `ui` has, with its input.
    pub fn show_view(&mut self, ui: &mut egui::Ui, graphics: &Graphics, palette: &Palette) {
        let turns = match self.grab {
            Grab::None => self.tool == Tool::Turn || self.pointed.is_none(),
            Grab::View => true,
            Grab::Structure(_) => false,
        };
        self.viewport.orbit_on_drag = turns;
        self.unposed = self.settle_pose().err();
        let built = self.scene(palette);
        let label = self.selected.filter(|k| self.in_view(*k)).map(|index| {
            let structure = &self.catalogue.structures[index];
            SceneLabel {
                at: structure.centre + self.offset(index),
                text: structure.name.clone(),
                role: None,
                lift: 0.0,
                head: None,
                beside: None,
            }
        });
        let response = self.viewport.show_with(
            ui,
            &graphics.device,
            &graphics.egui_renderer,
            palette,
            |viewport, pixels, scale| {
                let scene = built.map_err(ViewportError::from)?;
                let mut frame = viewport.draw_scene(&scene, Vec::new(), palette, pixels, scale)?;
                frame.labels.extend(label);
                Ok(frame)
            },
        );

        self.drag(ui, &response, turns);
        if self.grab == Grab::None {
            self.pointed = response.hover_pos().and_then(|pointer| {
                let rect = response.rect;
                let (origin, direction) = pointer_ray(
                    &self.viewport.camera().view().view_projection,
                    Vec2::new(pointer.x - rect.min.x, pointer.y - rect.min.y),
                    Vec2::new(rect.width(), rect.height()),
                )?;
                self.pick(origin, direction)
            });
            if response.clicked() {
                self.selected = self.pointed;
            }
        }
        if let (Some(pointer), Some(pointed)) = (response.hover_pos(), self.pointed()) {
            paint_readout(ui, &response, pointer, pointed.name.clone(), palette);
        }
        if response.has_focus() {
            self.keys(ui);
        }
    }

    /// Whether structure `index` is drawn at all.
    fn in_view(&self, index: usize) -> bool {
        self.history.now().presence[index] != Presence::Removed
            && !matches!(
                self.sections.as_ref().map(|(_, all)| &all[index]),
                Some(Section::Gone)
            )
    }

    /// Begins, continues or ends a drag; `turned` says whether the viewport
    /// took it to rotate the view.
    fn drag(&mut self, ui: &egui::Ui, response: &egui::Response, turned: bool) {
        let main = egui::PointerButton::Primary;
        if response.drag_started_by(main) {
            let sliding = ui.input(|input| input.modifiers.shift);
            self.grab = match self.pointed {
                Some(index) if !turned && !sliding => {
                    self.selected = Some(index);
                    Grab::Structure(index)
                }
                _ => Grab::View,
            };
        }
        if let (Grab::Structure(index), true) = (self.grab, response.dragged_by(main)) {
            let at = self.catalogue.structures[index].centre + self.offset(index);
            let camera = self.viewport.camera();
            let scale = camera
                .view()
                .pixels_per_metre(at, response.rect.height())
                .filter(|scale| *scale > 0.0);
            if let Some(scale) = scale {
                let axes = camera.view_matrix();
                let (right, up) = (axes.row(0).truncate(), axes.row(1).truncate());
                let delta = response.drag_delta();
                let moved = (right * delta.x - up * delta.y) / scale;
                self.history
                    .slide("pull", |arrangement| arrangement.pulled[index] += moved);
            }
        }
        if response.drag_stopped_by(main) {
            if let Grab::Structure(_) = self.grab {
                self.history.settle();
            }
            self.grab = Grab::None;
        }
    }

    fn keys(&mut self, ui: &egui::Ui) {
        use egui::{Key, Modifiers};
        let pressed = |modifiers, key| ui.input_mut(|input| input.consume_key(modifiers, key));
        // The longer shortcut first: the shorter one would take it too.
        if pressed(Modifiers::COMMAND | Modifiers::SHIFT, Key::Z)
            || pressed(Modifiers::COMMAND, Key::Y)
        {
            self.history.redo();
        }
        if pressed(Modifiers::COMMAND, Key::Z) {
            self.history.undo();
        }
        if pressed(Modifiers::NONE, Key::Escape) {
            self.selected = None;
        }
        if pressed(Modifiers::NONE, Key::Delete) || pressed(Modifiers::NONE, Key::Backspace) {
            if let Some(index) = self.selected {
                self.history
                    .change(|a| a.presence[index] = Presence::Removed);
            }
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.selectable_value(&mut self.tool, Tool::Turn, "Turn the view");
            ui.selectable_value(&mut self.tool, Tool::Move, "Pull structures out");
            ui.separator();
            if ui
                .add_enabled(self.history.can_undo(), egui::Button::new("Undo"))
                .clicked()
            {
                self.history.undo();
            }
            if ui
                .add_enabled(self.history.can_redo(), egui::Button::new("Redo"))
                .clicked()
            {
                self.history.redo();
            }
            if ui.button("Put everything back").clicked() {
                let whole = Arrangement::whole(self.meshes.len());
                self.history.change(|a| *a = whole);
            }
            if ui.button("Reset view").clicked() {
                self.look_home();
            }
        });

        let now = self.history.now().clone();
        ui.horizontal_wrapped(|ui| {
            let mut peeled = now.peeled;
            let slider = ui
                .add(egui::Slider::new(&mut peeled, 0..=self.order.len()).text("Peel"))
                .on_hover_text(
                    "Lifts structures off from the outside inwards, down to the bones. The \
                     order is worked out from the shapes: at each step, the structure with \
                     the largest share of its outline uncovered, seen from all round.",
                );
            if ui
                .add_enabled(
                    peeled < self.order.len(),
                    egui::Button::new("Peel the next"),
                )
                .clicked()
            {
                peeled += 1;
            }
            let order = &self.order;
            if peeled != now.peeled {
                self.history.slide("peel", |a| a.peel_to(order, peeled));
            }
            if slider.drag_stopped() {
                self.history.settle();
            }
            if let Some(step) = peeled.checked_sub(1).and_then(|last| self.peel.get(last)) {
                ui.weak(format!(
                    "last off: {} ({:.0} % uncovered)",
                    self.catalogue.structures[step.piece].name,
                    step.exposure * 100.0
                ));
            }
        });
        ui.horizontal_wrapped(|ui| {
            let mut percent = now.spread * 100.0;
            let slider = ui
                .add(
                    egui::Slider::new(&mut percent, 0.0..=100.0)
                        .fixed_decimals(0)
                        .suffix(" %")
                        .text("Spread apart"),
                )
                .on_hover_text(
                    "Moves every structure straight away from the line through the limb, the \
                     outer ones further, and opens the joints.",
                );
            if slider.changed() {
                self.history.slide("spread", |a| a.spread = percent / 100.0);
            }
            if slider.drag_stopped() {
                self.history.settle();
            }
            ui.separator();
            self.cut_controls(ui, now.cut);
        });
        self.pose_controls(ui, now.pose);
        ui.add_space(4.0);
    }

    fn pose_controls(&mut self, ui: &mut egui::Ui, now: Option<Vec<f32>>) {
        /// Room for one joint's name and slider, points.
        const COLUMN: f32 = 340.0;
        let resting = self.motion.resting();
        ui.horizontal(|ui| {
            let mut on = now.is_some();
            let switch = ui.checkbox(&mut on, "Move the joints").on_hover_text(
                "Bones and muscles go where the model puts them; skin, fat, vessels and \
                 nerves are carried by what lies under them. Nothing is pressed aside, so \
                 neighbours may run into each other in a bent joint. The atlas was drawn with \
                 the shoulder raised; the model holds it where living people do at rest, so \
                 the arm comes down a little.",
            );
            if switch.changed() {
                let pose = on.then(|| resting.clone());
                self.history.change(|a| a.pose = pose);
            }
            let moved = now.as_ref().is_some_and(|angles| *angles != resting);
            if ui
                .add_enabled(moved && on, egui::Button::new("Back to rest"))
                .clicked()
            {
                self.history.change(|a| a.pose = Some(resting));
            }
        });
        let Some(mut angles) = self.history.now().pose.clone() else {
            return;
        };
        let columns = ((ui.available_width() / COLUMN) as usize).max(1);
        let mut settled = false;
        let mut moved = false;
        egui::Grid::new("dissect-joints").show(ui, |ui| {
            for (k, (joint, angle)) in self.motion.joints().iter().zip(&mut angles).enumerate() {
                let [least, most] = joint.range;
                ui.label(joint.label);
                let slider = ui.add(
                    egui::Slider::new(angle, least..=most)
                        // Adding nothing makes minus nought nought.
                        .custom_formatter(|angle, _| format!("{:.0}°", angle.round() + 0.0)),
                );
                slider.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Slider, true, joint.label)
                });
                moved |= slider.changed();
                settled |= slider.drag_stopped();
                if (k + 1) % columns == 0 {
                    ui.end_row();
                }
            }
        });
        if moved {
            self.history.slide("pose", |a| a.pose = Some(angles));
        }
        if settled {
            self.history.settle();
        }
    }

    fn cut_controls(&mut self, ui: &mut egui::Ui, now: Option<Cut>) {
        let mut on = now.is_some();
        ui.checkbox(&mut on, "Cut open");
        let mut cut = now.unwrap_or(Cut {
            axis: CutAxis::UpDown,
            at: 0.5,
            flip: false,
        });
        if on && now.is_some() {
            egui::ComboBox::from_id_salt("dissect-cut-axis")
                .selected_text(axis_label(cut.axis))
                .show_ui(ui, |ui| {
                    for (axis, _) in CutAxis::ALL {
                        ui.selectable_value(&mut cut.axis, axis, axis_label(axis));
                    }
                });
            ui.add(
                egui::Slider::new(&mut cut.at, 0.0..=1.0)
                    .fixed_decimals(3)
                    .text("where"),
            );
            ui.checkbox(&mut cut.flip, "keep the other side");
        }
        let wanted = on.then_some(cut);
        if wanted != now {
            if wanted.is_some() == now.is_some() {
                self.history.slide("cut", |a| a.cut = wanted);
            } else {
                self.history.change(|a| a.cut = wanted);
            }
        }
    }

    fn structure_list(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        ui.add_space(4.0);
        ui.strong("Structures");
        ui.horizontal(|ui| {
            let label = ui.label("Find");
            ui.text_edit_singleline(&mut self.search)
                .labelled_by(label.id);
        });
        ui.horizontal(|ui| {
            let label = ui.label("Where");
            egui::ComboBox::from_id_salt("dissect-region")
                .selected_text(self.region.map_or("everywhere", Region::label))
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.region, None, "everywhere");
                    for region in Region::ALL {
                        ui.selectable_value(&mut self.region, Some(region), region.label());
                    }
                })
                .response
                .labelled_by(label.id);
        });
        ui.separator();

        let wanted = self.search.trim().to_lowercase();
        let filtered = !wanted.is_empty() || self.region.is_some();
        let mut changes: Vec<(Vec<usize>, Presence)> = Vec::new();
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                for system in System::ALL {
                    let mut listed: Vec<usize> = (0..self.meshes.len())
                        .filter(|k| {
                            let structure = &self.catalogue.structures[*k];
                            structure.system == system
                                && self.region.is_none_or(|r| r == structure.region)
                                && structure.name.to_lowercase().contains(&wanted)
                        })
                        .collect();
                    if listed.is_empty() {
                        continue;
                    }
                    listed.sort_by_key(|k| {
                        let structure = &self.catalogue.structures[*k];
                        (structure.region, structure.name.clone())
                    });
                    let title =
                        RichText::new(format!("{} ({})", system.label(), listed.len())).strong();
                    ui.horizontal(|ui| {
                        // A chip of the colour the view draws them in.
                        let (chip, _) =
                            ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                        let colour = crate::theme::color32(system_hex(palette, system));
                        ui.painter().rect_filled(chip, 2.0, colour);
                        ui.label(title);
                    });
                    ui.horizontal(|ui| {
                        for (text, presence) in [
                            ("show", Presence::Whole),
                            ("fade", Presence::SeeThrough),
                            ("hide", Presence::Removed),
                        ] {
                            let button = ui.small_button(text);
                            let name = format!("{text} these {}", system.label().to_lowercase());
                            button.widget_info(|| {
                                egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &name)
                            });
                            if button.on_hover_text(&name).clicked() {
                                changes.push((listed.clone(), presence));
                            }
                        }
                    });
                    egui::CollapsingHeader::new("one by one")
                        .id_salt(system.label())
                        .open(filtered.then_some(true))
                        .show(ui, |ui| {
                            for index in listed {
                                self.structure_row(ui, index, &mut changes);
                            }
                        });
                    ui.add_space(6.0);
                }
            });
        for (listed, presence) in changes {
            self.history.change(|arrangement| {
                for index in listed {
                    arrangement.presence[index] = presence;
                }
            });
        }
    }

    fn structure_row(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        changes: &mut Vec<(Vec<usize>, Presence)>,
    ) {
        let structure = &self.catalogue.structures[index];
        ui.horizontal(|ui| {
            let presence = self.history.now().presence[index];
            let mut shown = presence != Presence::Removed;
            let tick = ui.checkbox(&mut shown, "");
            tick.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::Checkbox,
                    true,
                    shown,
                    format!("Show {}", structure.name),
                )
            });
            if tick.changed() {
                let wanted = if shown {
                    Presence::Whole
                } else {
                    Presence::Removed
                };
                changes.push((vec![index], wanted));
            }
            let name = RichText::new(structure.name.as_str());
            let name = if presence == Presence::Whole {
                name
            } else {
                name.weak()
            };
            if ui
                .selectable_label(self.selected == Some(index), name)
                .on_hover_text(structure.region.label())
                .clicked()
            {
                self.selected = Some(index);
            }
        });
    }

    fn inspector(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.add_space(4.0);
                match self.selected {
                    Some(index) => {
                        self.actions(ui, index);
                        ui.separator();
                        if let Some(chosen) = self.describe(ui, index) {
                            self.selected = Some(chosen);
                        }
                    }
                    None => self.introduction(ui),
                }
            });
    }

    fn introduction(&self, ui: &mut egui::Ui) {
        ui.heading("The arm");
        ui.label(format!(
            "{} structures of a right arm, in the pose the atlas was drawn in until you move its \
             joints. Choose one in the view or the list to read what it is, what it does and \
             where that is known from.",
            self.catalogue.structures.len()
        ));
        ui.add_space(8.0);
        ui.strong("Not here yet");
        ui.label(
            "The wall of the belly and its skin; the bursae between the \
             shoulder blade and the chest; the nerves' branches inside the muscles; the lymph \
             vessels.",
        );
        if !self.catalogue.unseen_muscles.is_empty() {
            ui.label(format!(
                "Simulated by the model, but with no surface in the atlas to show: {}.",
                self.catalogue.unseen_muscles.join(", ")
            ));
        }
        ui.label(
            "Muscles are drawn together with their tendons, in one colour: the atlas does not \
             mark where one ends and the other begins.",
        );
    }

    /// What can be done with the structure chosen. Every one of these can
    /// be reached from the keyboard, so nothing needs a drag.
    fn actions(&mut self, ui: &mut egui::Ui, index: usize) {
        let structure = &self.catalogue.structures[index];
        let away = outward(&self.catalogue.axis, structure.centre);
        ui.heading(structure.name.as_str());
        let presence = self.history.now().presence[index];
        let pulled = self.history.now().pulled[index] != Vec3::ZERO;
        ui.horizontal_wrapped(|ui| {
            for (text, wanted) in [
                ("Solid", Presence::Whole),
                ("See-through", Presence::SeeThrough),
                ("Removed", Presence::Removed),
            ] {
                if ui.selectable_label(presence == wanted, text).clicked() {
                    self.history.change(|a| a.presence[index] = wanted);
                }
            }
        });
        ui.horizontal_wrapped(|ui| {
            if ui.button("Pull out 2 cm").clicked() {
                self.history.change(|a| a.pulled[index] += away * PULL_STEP);
            }
            if ui
                .add_enabled(pulled, egui::Button::new("Put back in place"))
                .clicked()
            {
                self.history.change(|a| a.pulled[index] = Vec3::ZERO);
            }
            if ui.button("Fade the rest").clicked() {
                self.history.change(|a| a.fade_rest(index));
            }
            let (kept, bones) = self.company(index);
            if kept.len() > 1 {
                let text = if self.catalogue.structures[index].system == System::Nerve {
                    "Show only it and its muscles"
                } else {
                    "Show only it and its nerve"
                };
                if ui
                    .button(text)
                    .on_hover_text("With the bones, see-through.")
                    .clicked()
                {
                    self.history.change(|a| a.single_out(&kept, &bones));
                }
            }
            if ui.button("Remove the rest").clicked() {
                self.history.change(|a| {
                    a.presence.fill(Presence::Removed);
                    a.presence[index] = Presence::Whole;
                });
            }
            if ui.button("Look closer").clicked() {
                self.look_at(index);
            }
        });
    }

    /// Everything known about a structure. Returns another one the reader
    /// asked to see from it.
    fn describe(&self, ui: &mut egui::Ui, index: usize) -> Option<usize> {
        let structure = &self.catalogue.structures[index];
        ui.label(format!(
            "{} · {}",
            structure.system.label(),
            structure.region.label()
        ));
        let as_drawn = self.posed.is_none();
        if let Some(volume) = structure.volume().filter(|_| as_drawn) {
            ui.label(format!("Volume as drawn: {:.1} cm³", volume * 1e6));
        }
        for unit in &structure.units {
            ui.add_space(8.0);
            let posed = self.posed.as_ref();
            let pose = posed.and_then(|(_, pose)| pose.unit(&unit.muscle));
            describe_unit(ui, unit, structure.units.len() > 1, pose);
        }
        if structure.system == System::Muscle && structure.units.is_empty() {
            ui.label("The simulation does not include this muscle yet.");
        }
        let chosen = match structure.system {
            System::Muscle => self.driven_by(ui, structure),
            System::Nerve => self.nerve(ui, index),
            _ => None,
        };

        ui.add_space(8.0);
        ui.strong("Where this comes from");
        ui.label(structure.evidence.as_str());
        if let Some(concept) = &structure.concept {
            ui.weak(format!("Foundational Model of Anatomy: {concept}"));
        }
        for unit in &structure.units {
            self.sources(ui, &unit.name, &unit.provenance);
        }
        if !structure.provenance.is_empty() {
            self.sources(ui, &structure.name, &structure.provenance);
        }
        chosen
    }

    /// The nerves that drive a muscle, each a link to it where it is drawn,
    /// with the passage that says so.
    fn driven_by(&self, ui: &mut egui::Ui, muscle: &Structure) -> Option<usize> {
        let supply = muscle.supply.as_ref()?;
        let mut chosen = None;
        ui.add_space(8.0);
        ui.strong("What drives it");
        for nerve in &supply.nerves {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                match self.catalogue.drawn(nerve) {
                    Some(drawn) => {
                        if ui.link(nerve.name.as_str()).clicked() {
                            chosen = Some(drawn);
                        }
                    }
                    None => {
                        ui.label(nerve.name.as_str())
                            .on_hover_text("This nerve is not drawn yet.");
                    }
                }
                if !nerve.roots.is_empty() {
                    ui.weak(format!("({})", nerve.roots.join(", ")))
                        .on_hover_text(
                            "The spinal nerves its fibres come from, as this source gives them: \
                             C for neck, T for chest, numbered downwards.",
                        );
                }
                if let Some(note) = &nerve.note {
                    ui.weak(note.as_str());
                }
            });
        }
        let branches = self.catalogue.enter(&muscle.id);
        if !branches.is_empty() {
            ui.weak("Their branches into it:");
        }
        for branch in branches {
            let name = self.catalogue.structures[branch].name.as_str();
            if ui.link(name).clicked() {
                chosen = Some(branch);
            }
        }
        egui::CollapsingHeader::new("Source: its nerve supply")
            .id_salt(("dissect-supply", &muscle.id))
            .show(ui, |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                self.cite(ui, &supply.source);
                ui.label(RichText::new(format!("Page {}: “{}”", supply.page, supply.text)).small());
                for nerve in &supply.nerves {
                    if let Some(called) = &nerve.called {
                        let text = format!("{}: “{called}” in the source.", nerve.name);
                        ui.label(RichText::new(text).small());
                    }
                }
            });
        chosen
    }

    /// Where a nerve comes from, what it branches into, feels and drives.
    fn nerve(&self, ui: &mut egui::Ui, nerve: usize) -> Option<usize> {
        let mut chosen = None;
        let link = |ui: &mut egui::Ui, index: usize| {
            ui.link(self.catalogue.structures[index].name.as_str())
                .clicked()
                .then_some(index)
        };
        if let Some(trunk) = self.catalogue.trunk(nerve) {
            ui.horizontal_wrapped(|ui| {
                ui.label("A branch of:");
                chosen = link(ui, trunk).or(chosen);
            });
        }
        if let Some(leaving) = &self.catalogue.structures[nerve].leaves {
            ui.label(format!("Comes from {}.", leaving.from));
        }
        if let Some(line) = self.catalogue.leaves(nerve) {
            ui.horizontal_wrapped(|ui| {
                ui.label("Drawn from the line of:");
                chosen = link(ui, line).or(chosen);
            });
        }
        if let Some(feels) = &self.catalogue.structures[nerve].feels {
            ui.add_space(8.0);
            ui.strong("What it feels");
            ui.label(feels.as_str());
        }
        let branches = self.catalogue.branches_of(nerve);
        if !branches.is_empty() {
            ui.add_space(8.0);
            ui.strong("Its branches");
            for branch in branches {
                chosen = link(ui, branch).or(chosen);
            }
        }
        ui.add_space(8.0);
        ui.strong("What it drives");
        let muscles = self.catalogue.partners(nerve);
        if muscles.is_empty() {
            ui.label("None of the muscles shown.");
        } else {
            ui.weak("Choose one to see its roots and the source.");
        }
        for index in muscles {
            chosen = link(ui, index).or(chosen);
        }
        chosen
    }

    /// Each value's origin, with the registered citation of its source.
    fn sources(&self, ui: &mut egui::Ui, of: &str, provenance: &[Provenance]) {
        egui::CollapsingHeader::new(format!("Sources: {of}"))
            .id_salt(("dissect-sources", of))
            .show(ui, |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                for entry in provenance {
                    ui.add_space(4.0);
                    ui.strong(format!("{} ({})", entry.of.replace('_', " "), entry.kind));
                    if !entry.source.is_empty() {
                        self.cite(ui, &entry.source);
                    }
                    ui.label(RichText::new(entry.note.as_str()).small());
                }
            });
    }

    fn cite(&self, ui: &mut egui::Ui, id: &str) {
        let Some(source) = self.catalogue.sources.get(id) else {
            // A few entries name a file of this project instead of a paper.
            ui.monospace(id);
            return;
        };
        ui.label(source.citation.as_deref().unwrap_or(id));
        ui.horizontal_wrapped(|ui| {
            if let Some(doi) = &source.doi {
                ui.hyperlink_to(format!("doi:{doi}"), format!("https://doi.org/{doi}"));
            }
            match source.read.as_deref() {
                Some("full") => ui.weak("read in full"),
                Some(depth) => ui.weak(format!("read: {depth}")),
                None => ui.weak("reading not recorded"),
            };
        });
    }
}

#[derive(Debug, thiserror::Error)]
pub enum DissectionError {
    #[error(transparent)]
    Catalogue(#[from] CatalogueError),
    #[error("a surface could not be put on the GPU: {0}")]
    Mesh(#[from] MeshError),
}

fn axis_label(axis: CutAxis) -> &'static str {
    match axis {
        CutAxis::UpDown => "across the limb",
        CutAxis::FrontBack => "front from back",
        CutAxis::Side => "outer from inner",
    }
}

fn describe_unit(ui: &mut egui::Ui, unit: &Unit, several: bool, pose: Option<&UnitPose>) {
    if several {
        ui.strong(format!("Part: {}", unit.name));
    } else {
        ui.strong("What it does");
    }
    let [from, to] = &unit.ends;
    ui.label(format!("Runs from the {from} to the {to}."));
    if let Some(pose) = pose {
        describe_pose(ui, pose);
    }
    let levers = pose.map_or(unit.levers.as_ref(), |pose| Some(&pose.levers));
    match levers {
        Some(levers) if levers.is_empty() => {
            ui.label(format!(
                "In this pose it has no lever longer than {:.0} mm at the shoulder, elbow, \
                 forearm or wrist.",
                LEAST_LEVER * 1e3
            ));
        }
        Some(levers) => {
            ui.label("When it pulls, in this pose, the model has it:")
                .on_hover_text(
                    "Worked out from the path the model gives the muscle, not measured. A lever \
                     (moment arm) is how far the pull passes from the joint's axis: the longer, \
                     the more turn for the same pull.",
                );
            for lever in levers {
                ui.label(format!(
                    "  • {} (lever {:.0} mm)",
                    lever.action,
                    lever.length * 1e3
                ));
            }
        }
        None => {
            ui.label("It moves the shoulder blade; the model does not compute its levers here.");
        }
    }
    if levers.is_some() && to == "hand" {
        ui.weak("What it does at the fingers and thumb is not worked out here.");
    }
    egui::Grid::new(("dissect-unit", &unit.name))
        .num_columns(2)
        .spacing([12.0, 3.0])
        .show(ui, |ui| {
            let mut row = |label: &str, meaning: &str, value: String| {
                ui.label(label).on_hover_text(meaning);
                ui.monospace(value);
                ui.end_row();
            };
            row(
                "Strongest pull",
                "Peak isometric force: the pull of the fully active muscle held still at its \
                 best length.",
                format!("{:.0} N", unit.peak_force),
            );
            row(
                "Fibre length",
                "Optimal fibre length: the length at which the fibres pull hardest.",
                format!("{:.1} cm", unit.fibre_length * 100.0),
            );
            row(
                "Tendon length",
                "Tendon slack length: the length at which the tendon just begins to carry load.",
                format!("{:.1} cm", unit.tendon_length * 100.0),
            );
            row(
                "Fibre angle",
                "Pennation: the angle between the fibres and the line the muscle pulls along.",
                format!("{:.0}°", unit.pennation.to_degrees()),
            );
        });
}

/// How long a muscle is in the pose the joints are in, and what that does
/// to its fibres.
fn describe_pose(ui: &mut egui::Ui, pose: &UnitPose) {
    let change = (pose.length - pose.rest_length) * 1e3;
    ui.label(if change.abs() < 0.5 {
        "As long as with the arm hanging at rest.".to_owned()
    } else {
        format!(
            "{:.0} mm {} than with the arm hanging at rest.",
            change.abs(),
            if change < 0.0 { "shorter" } else { "longer" }
        )
    })
    .on_hover_text("The length of its line of pull, from the bone it starts on to its last.");
    ui.label(format!(
        "Its fibres are at {:.0} % of their best length.",
        pose.fibres * 100.0
    ))
    .on_hover_text(
        "Relaxed, with the tendon just taut. Fibres pull hardest at 100 %, and less both \
         shorter and longer.",
    );
}

/// The credit line for the shapes, with the full notice behind it.
fn credits(ui: &mut egui::Ui) {
    egui::CollapsingHeader::new(
        RichText::new(
            "Shapes: BodyParts3D (CC BY 4.0) · nerve lines: AnatomicMaps (Apache-2.0) · credits",
        )
        .small(),
    )
    .id_salt("dissect-credits")
    .show(ui, |ui| {
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Bones, muscles, membranes and vessels:").small());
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
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Nerve landmarks:").small());
            ui.hyperlink_to(
                RichText::new("AnatomicMaps human-nerves").small(),
                "https://github.com/AnatomicMaps/human-nerves",
            );
            ui.label(
                RichText::new("(University of Auckland, SPARC MAP-Core), Apache-2.0; modified.")
                    .small(),
            );
        });
        ui.label(RichText::new(crate::fonts::CREDIT).small())
            .on_hover_text(crate::fonts::LICENCE);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ray_meets_the_box_it_points_at_and_not_the_one_beside_it() {
        let (low, high) = (Vec3::splat(-1.0), Vec3::splat(1.0));
        let from = Vec3::new(0.5, 0.5, 5.0);
        assert!(meets_box(from, Vec3::NEG_Z, low, high));
        assert!(!meets_box(from + Vec3::X, Vec3::NEG_Z, low, high));
    }
}
