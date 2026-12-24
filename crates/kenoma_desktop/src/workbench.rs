//! The application's interface: a list of laboratories on the left and, for
//! the selected one, its 3D viewport with transport buttons in the middle,
//! its controls, readouts and sources on the right, and its plots along the
//! bottom. A switch at the top changes to the dissection view
//! ([`crate::dissect`]), which takes the place of all of these.
//!
//! All state that matters lives in [`Session`] (the lab and its run) and
//! [`Viewport`] (the camera and GPU resources). This file lays out widgets
//! and passes the user's actions on. It does not depend on a window: the
//! same interface is drawn into the real window by [`crate::app`] and into an
//! image by [`crate::headless`].

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread::JoinHandle;

use biomech_labs::view::{Control, ControlKind};
use egui::mutex::RwLock;
use egui::{Align, Layout, RichText};

use crate::dissect::{Anatomy, CatalogueError, Dissection, DissectionError};
use crate::lab_scene;
use crate::plots;
#[cfg(not(target_arch = "wasm32"))]
use crate::replay::native_dialog::{NativeDialog, NativeOutcome};
use crate::replay::{DialogOutcome, OpenDialog, ReplayError, ReplayPlayer, ReplayRun};
use crate::scene3d::Framing;
use crate::session::Session;
use crate::theme::{Palette, Theme};
use crate::viewport::Viewport;

const VIEW_HINT: &str = "Drag to rotate · scroll to zoom · right-drag or Shift-drag to move · \
     click the view, then arrow keys, + and −, Home";
/// Text size of the hint under the viewport, in logical pixels.
const HINT_FONT_SIZE: f32 = 11.0;
/// Time constant with which the camera closes on the view a lab asks for,
/// in seconds.
const VIEW_GLIDE_SECONDS: f64 = 0.15;

/// Most threads that read the labs' titles at start-up.
const MOST_READERS: usize = 8;

/// The GPU handles the interface needs to draw and show the 3D viewport.
#[derive(Clone)]
pub struct Graphics {
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    /// The renderer that paints the interface; the viewport's texture is
    /// registered with it.
    pub egui_renderer: Arc<RwLock<egui_wgpu::Renderer>>,
}

/// A lab in the list on the left.
struct LabEntry {
    name: &'static str,
    title: String,
}

/// Every lab with its title. A lab tells its title only once it is made, and
/// making them all one after another takes seconds, so the titles are read
/// once per process and on several threads.
fn lab_entries() -> &'static [LabEntry] {
    static ENTRIES: OnceLock<Vec<LabEntry>> = OnceLock::new();
    ENTRIES.get_or_init(|| {
        let names = biomech_labs::names();
        let next = AtomicUsize::new(0);
        let read = || {
            let mut titles = Vec::new();
            while let Some(name) = names.get(next.fetch_add(1, Ordering::Relaxed)) {
                titles.extend(
                    biomech_labs::create(name)
                        .ok()
                        .map(|lab| (*name, lab.describe().title)),
                );
            }
            titles
        };
        let threads = std::thread::available_parallelism().map_or(1, usize::from);
        let titles: HashMap<&str, String> = std::thread::scope(|scope| {
            let readers: Vec<_> = (0..threads.min(MOST_READERS))
                .map(|_| scope.spawn(read))
                .collect();
            readers
                .into_iter()
                .flat_map(|reader| match reader.join() {
                    Ok(titles) => titles,
                    // A panic on that thread is a panic here.
                    Err(panic) => std::panic::resume_unwind(panic),
                })
                .collect()
        });
        names
            .iter()
            .map(|name| LabEntry {
                name,
                // A lab that cannot be created is still listed, under its
                // name; selecting it shows the reason.
                title: titles.get(name).map_or(*name, String::as_str).to_owned(),
            })
            .collect()
    })
}

pub struct Workbench {
    labs: &'static [LabEntry],
    selected: Option<usize>,
    session: Option<Session>,
    /// Shown in place of the lab when it could not be opened.
    open_error: Option<String>,
    viewport: Viewport,
    graphics: Graphics,
    /// Things that went wrong since the last [`Self::take_problems`].
    problems: Vec<String>,
    /// A recorded run being replayed; shown in place of the lab while open.
    replay: Option<ReplayPlayer>,
    /// The dissection view, made when it is first shown and then kept, so
    /// that going to a lab and back leaves the arm as it was.
    dissection: Option<Dissection>,
    /// The anatomy being read on another thread for the dissection view.
    reading: Option<JoinHandle<Result<Anatomy, CatalogueError>>>,
    /// Whether the dissection view is shown in place of labs and runs.
    dissecting: bool,
    /// Why the dissection view could not be made.
    dissection_error: Option<String>,
    /// The dialog choosing a run to replay, while it is open.
    open_dialog: Option<OpenDialog>,
    /// The desktop's own file dialog, while it is open.
    #[cfg(not(target_arch = "wasm32"))]
    native_dialog: Option<NativeDialog>,
    /// Why the last run chosen could not be opened.
    replay_error: Option<String>,
}

impl Workbench {
    /// Lists every lab and opens the first.
    pub fn new(graphics: Graphics) -> Self {
        let mut workbench = Self {
            labs: lab_entries(),
            selected: None,
            session: None,
            open_error: None,
            viewport: Viewport::new(&graphics.device, &graphics.queue),
            graphics,
            problems: Vec::new(),
            replay: None,
            dissection: None,
            reading: None,
            dissecting: false,
            dissection_error: None,
            open_dialog: None,
            #[cfg(not(target_arch = "wasm32"))]
            native_dialog: None,
            replay_error: None,
        };
        workbench.select(0);
        workbench
    }

    /// Names of the labs in the list, in order.
    pub fn lab_names(&self) -> Vec<&'static str> {
        self.labs.iter().map(|lab| lab.name).collect()
    }

    /// Position in the list of the lab that is selected, if any.
    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// The open lab's run, if a lab is open.
    pub fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    pub fn session_mut(&mut self) -> Option<&mut Session> {
        self.session.as_mut()
    }

    pub fn viewport(&self) -> &Viewport {
        &self.viewport
    }

    /// Removes and returns what has gone wrong: labs that would not open,
    /// frames the 3D viewport could not draw.
    pub fn take_problems(&mut self) -> Vec<String> {
        std::mem::take(&mut self.problems)
    }

    /// The recorded run being replayed, if one is open.
    pub fn replay(&self) -> Option<&ReplayPlayer> {
        self.replay.as_ref()
    }

    pub fn replay_mut(&mut self) -> Option<&mut ReplayPlayer> {
        self.replay.as_mut()
    }

    /// Opens a recorded run, with its stress file if one is given, in
    /// place of the lab, replacing any run open before.
    pub fn open_replay(&mut self, run: &Path, stress: Option<&Path>) -> Result<(), ReplayError> {
        self.show_replay(ReplayRun::open(run, stress)?);
        Ok(())
    }

    /// Shows a run already read, in place of the lab, replacing any run
    /// open before.
    pub fn show_replay(&mut self, run: ReplayRun) {
        self.close_replay();
        self.dissecting = false;
        self.replay = Some(ReplayPlayer::new(run, &self.graphics));
        self.replay_error = None;
    }

    /// Shows `message` under the recorded runs: something asked of the run
    /// that could not be done.
    pub fn note_replay_error(&mut self, message: String) {
        self.replay_error = Some(message);
    }

    /// Closes the recorded run, if one is open, and shows the lab again.
    pub fn close_replay(&mut self) {
        if let Some(player) = self.replay.take() {
            player.close(&mut self.graphics.egui_renderer.write());
        }
    }

    /// The dissection view, if it is being shown.
    pub fn dissection(&self) -> Option<&Dissection> {
        self.dissection.as_ref().filter(|_| self.dissecting)
    }

    pub fn dissection_mut(&mut self) -> Option<&mut Dissection> {
        self.dissection.as_mut().filter(|_| self.dissecting)
    }

    /// Shows the dissection view in place of the lab or run, as it was left
    /// or, the first time, whole. If it cannot be made, the reason is among
    /// the problems and what was shown stays. Waits until it is ready;
    /// the switch in the header does not.
    pub fn show_dissection(&mut self) {
        if self.dissection.is_none() {
            let made = Dissection::new(&self.graphics);
            self.keep_dissection(made);
        } else {
            self.dissecting = true;
        }
    }

    /// Turns to the dissection view without waiting for it, as the switch in
    /// the header does: until it is ready, [`Self::ui`] says so.
    pub fn turn_to_dissection(&mut self) {
        self.dissecting = true;
    }

    fn keep_dissection(&mut self, made: Result<Dissection, DissectionError>) {
        match made {
            Ok(dissection) => {
                self.dissection = Some(dissection);
                self.dissecting = true;
            }
            Err(error) => {
                let message = format!("The dissection view could not start: {error}");
                self.dissection_error = Some(message.clone());
                self.problems.push(message);
                self.dissecting = false;
            }
        }
    }

    /// Shows the dissection view, or that it is being prepared, which it
    /// does on another thread the first time.
    fn dissection_ui(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        if self.dissection.is_none() {
            let reading = self
                .reading
                .take()
                .unwrap_or_else(|| std::thread::spawn(Anatomy::read));
            if reading.is_finished() {
                let made = match reading.join() {
                    Ok(read) => read
                        .map_err(DissectionError::from)
                        .and_then(|anatomy| Dissection::showing(anatomy, &self.graphics)),
                    // A panic on that thread is a panic here.
                    Err(panic) => std::panic::resume_unwind(panic),
                };
                self.keep_dissection(made);
                ui.ctx().request_repaint();
            } else {
                self.reading = Some(reading);
                egui::CentralPanel::default().show(ui, |ui| {
                    ui.centered_and_justified(|ui| ui.label("Laying out the arm…"));
                });
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(50));
            }
        }
        if let Some(dissection) = self.dissection.as_mut() {
            let problems = dissection.ui(ui, &self.graphics, palette);
            self.note_problems(problems);
        }
    }

    /// Shows `message` beside the switch to the dissection view: something
    /// asked of it that could not be done.
    pub fn note_dissection_error(&mut self, message: String) {
        self.dissection_error = Some(message);
    }

    /// Shows the lab or run again; the dissection keeps its arrangement.
    pub fn leave_dissection(&mut self) {
        self.dissecting = false;
    }

    /// Opens lab `index` from the list, replacing the current one.
    pub fn select(&mut self, index: usize) {
        if index >= self.labs.len() {
            return;
        }
        self.close_replay();
        self.dissecting = false;
        let Some(lab) = self.labs.get(index) else {
            return;
        };
        self.selected = Some(index);
        match Session::open(lab.name) {
            Ok(session) => {
                self.viewport
                    .camera_mut()
                    .set_home(lab_scene::framing(session.view()));
                // The lab's named surfaces go to the GPU once, here.
                if let Err(error) = self.viewport.set_assets(session.assets()) {
                    self.problems.push(format!(
                        "The surfaces of the laboratory `{}` could not be prepared: {error}",
                        lab.name
                    ));
                }
                self.session = Some(session);
                self.open_error = None;
            }
            Err(error) => {
                let message = format!("The laboratory `{}` could not start: {error}", lab.name);
                self.session = None;
                self.problems.push(message.clone());
                self.open_error = Some(message);
            }
        }
    }

    /// Puts the camera at once where `framing` asks, direction included.
    pub fn look_from(&mut self, framing: Framing) {
        self.viewport.camera_mut().set_home(framing);
    }

    /// Opens the lab called `name`. Returns whether the list has such a lab.
    pub fn select_named(&mut self, name: &str) -> bool {
        match self.labs.iter().position(|lab| lab.name == name) {
            Some(index) => {
                self.select(index);
                true
            }
            None => false,
        }
    }

    /// Advances a playing lab by the real time since the last frame, and
    /// glides the camera towards the view the lab asks for. Returns whether
    /// the lab is playing or the camera still gliding, so the caller knows
    /// to keep drawing frames.
    pub fn tick(&mut self, elapsed_seconds: f64) -> bool {
        if self.dissecting {
            return false; // it changes only when something is done to it
        }
        if let Some(player) = self.replay.as_mut() {
            return player.tick(elapsed_seconds);
        }
        let Some(session) = self.session.as_mut() else {
            return false;
        };
        session.tick(elapsed_seconds);
        // The camera closes this share of the remaining distance each frame,
        // so it arrives in about half a second whatever the frame rate.
        let blend = 1.0 - (-elapsed_seconds.max(0.0) / VIEW_GLIDE_SECONDS).exp();
        let gliding = self
            .viewport
            .camera_mut()
            .follow(lab_scene::framing(session.view()), blend as f32);
        session.playing() || gliding
    }

    /// Lays out and draws the whole interface.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let theme = if ui.visuals().dark_mode {
            Theme::Dark
        } else {
            Theme::Light
        };
        let palette = Palette::of(theme);
        // The panels below cover everything; this is what shows if one ever
        // falls short, instead of whatever the window was cleared to.
        ui.painter().rect_filled(
            ui.max_rect(),
            egui::CornerRadius::ZERO,
            ui.visuals().panel_fill,
        );

        let mut dissecting = self.dissecting;
        let refused = egui::Panel::top("header")
            .show(ui, |ui| {
                header(ui, &mut dissecting, self.dissection_error.as_deref())
            })
            .inner;
        self.note_problems(refused);
        if dissecting {
            self.turn_to_dissection();
        } else {
            self.leave_dissection();
        }
        if self.dissecting {
            self.dissection_ui(ui, palette);
            return;
        }
        let chosen = egui::Panel::left("labs")
            .resizable(true)
            .default_size(240.0)
            .size_range(160.0..=480.0)
            .show(ui, |ui| self.lab_list(ui))
            .inner;
        if let Some(index) = chosen {
            self.select(index);
        }
        self.show_open_dialog(ui.ctx());
        #[cfg(not(target_arch = "wasm32"))]
        self.poll_native_dialog(ui.ctx());

        if let Some(player) = self.replay.as_mut() {
            let problems = player.ui(ui, &self.graphics, palette);
            self.note_problems(problems);
            return;
        }

        if let Some(session) = self.session.as_mut() {
            egui::Panel::right("inspector")
                .resizable(true)
                .default_size(340.0)
                .size_range(240.0..=640.0)
                .show(ui, |ui| inspector(ui, session));
            if !session.description().plots.is_empty() {
                egui::Panel::bottom("plots")
                    .resizable(true)
                    .default_size(300.0)
                    .size_range(140.0..=900.0)
                    .show(ui, |ui| plot_row(ui, session, palette));
            }
        }
        egui::CentralPanel::default().show(ui, |ui| self.stage(ui, palette));
    }

    /// Keeps each of `problems` that is not already noted.
    fn note_problems(&mut self, problems: impl IntoIterator<Item = String>) {
        for problem in problems {
            if !self.problems.contains(&problem) {
                self.problems.push(problem);
            }
        }
    }

    /// The open-run dialog, while it is open; opens what it chooses.
    fn show_open_dialog(&mut self, context: &egui::Context) {
        let Some(dialog) = self.open_dialog.as_mut() else {
            return;
        };
        match dialog.show(context) {
            DialogOutcome::Open => {}
            DialogOutcome::Cancelled => self.open_dialog = None,
            DialogOutcome::Chosen { run, stress } => {
                self.open_dialog = None;
                if let Err(error) = self.open_replay(&run, stress.as_deref()) {
                    self.replay_error =
                        Some(format!("{} could not be opened: {error}", run.display()));
                }
            }
        }
    }

    /// Opens what the desktop's dialog chose once it closes; until then,
    /// keeps frames coming so that its answer is noticed.
    #[cfg(not(target_arch = "wasm32"))]
    fn poll_native_dialog(&mut self, context: &egui::Context) {
        let Some(dialog) = self.native_dialog.as_ref() else {
            return;
        };
        match dialog.poll() {
            NativeOutcome::Waiting => {
                context.request_repaint_after(std::time::Duration::from_millis(100));
            }
            NativeOutcome::Cancelled => self.native_dialog = None,
            NativeOutcome::Refused(reason) => {
                self.native_dialog = None;
                self.replay_error = Some(format!("Nothing was opened: {reason}."));
            }
            NativeOutcome::Chosen { run, stress } => {
                self.native_dialog = None;
                if let Err(error) = self.open_replay(&run, stress.as_deref()) {
                    self.replay_error =
                        Some(format!("{} could not be opened: {error}", run.display()));
                }
            }
        }
    }

    /// The recorded runs: the one open, and the buttons that open another.
    fn replay_list(&mut self, ui: &mut egui::Ui) {
        ui.strong("Recorded runs");
        ui.separator();
        if let Some(player) = &self.replay {
            let _ = ui.selectable_label(true, player.title());
            if ui.small_button("Close the run").clicked() {
                self.close_replay();
            }
        }
        if ui.button("Open a recording…").clicked() {
            self.open_dialog = Some(OpenDialog::at_default_folder());
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let waiting = self.native_dialog.is_some();
            let button = ui
                .add_enabled(!waiting, egui::Button::new("Open with the system dialog…"))
                .on_hover_text(
                    "The desktop's own file dialog. Choose a recording, or a recording and its \
                     stress file together.",
                );
            if button.clicked() {
                match NativeDialog::open(&crate::replay::open::default_folder()) {
                    Ok(dialog) => self.native_dialog = Some(dialog),
                    Err(reason) => self.replay_error = Some(reason),
                }
            }
            if waiting {
                ui.weak("The system dialog is open.");
            }
        }
        if let Some(error) = &self.replay_error {
            ui.colored_label(ui.visuals().warn_fg_color, error.as_str());
        }
        ui.add_space(8.0);
    }

    /// The list of labs. Returns the index of one the user just chose.
    fn lab_list(&mut self, ui: &mut egui::Ui) -> Option<usize> {
        let mut chosen = None;
        ui.add_space(4.0);
        self.replay_list(ui);
        ui.strong("Laboratories");
        ui.separator();
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                for (index, lab) in self.labs.iter().enumerate() {
                    let response = ui
                        .selectable_label(
                            self.replay.is_none() && self.selected == Some(index),
                            lab.title.as_str(),
                        )
                        .on_hover_text(lab.name);
                    if response.clicked() {
                        chosen = Some(index);
                    }
                }
            });
        chosen
    }

    /// Title, summary, transport buttons, notice and the 3D viewport.
    fn stage(&mut self, ui: &mut egui::Ui, palette: &Palette) {
        let Some(session) = self.session.as_mut() else {
            ui.centered_and_justified(|ui| {
                ui.label(
                    self.open_error
                        .as_deref()
                        .unwrap_or("Choose a laboratory from the list."),
                );
            });
            return;
        };

        ui.heading(session.description().title.as_str());
        ui.label(session.description().summary.as_str());
        ui.add_space(4.0);

        ui.horizontal(|ui| {
            let play = if session.playing() { "Pause" } else { "Play" };
            // Wide enough for either word, so the row does not shift.
            let wide = egui::vec2(64.0, 0.0);
            if ui.add(egui::Button::new(play).min_size(wide)).clicked() {
                session.set_playing(!session.playing());
            }
            if ui.button("Step").clicked() {
                session.step();
            }
            if ui.button("Reset").clicked() {
                session.reset();
            }
            if ui.button("Reset view").clicked() {
                self.viewport.camera_mut().reset();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.monospace(format!("t = {:.2} s", session.frame().time));
            });
        });

        // The notice line is always present so the viewport below does not
        // jump when a notice appears.
        let notice = session.notice();
        let notice_color = ui.visuals().warn_fg_color;
        ui.label(
            RichText::new(if notice.is_empty() { " " } else { notice })
                .strong()
                .color(notice_color),
        );

        // Laid out from the bottom: the hint takes its line at the foot and
        // the viewport everything that is left above it.
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            ui.label(RichText::new(VIEW_HINT).size(HINT_FONT_SIZE).weak());
            session.set_view_width(f64::from(ui.available_width()));
            self.viewport.show(
                ui,
                &self.graphics.device,
                &self.graphics.egui_renderer,
                &session.frame().scene,
                palette,
                lab_scene::framing(session.view()).azimuth,
            );
        });
        if let Some(error) = self.viewport.last_error() {
            let message = format!("the 3D viewport could not draw: {error}");
            if !self.problems.contains(&message) {
                self.problems.push(message);
            }
        }
    }
}

/// The title, the switch between the laboratories and the dissection view,
/// the theme and the tissue solver's back end; returns a problem when the
/// chosen back end was refused.
fn header(ui: &mut egui::Ui, dissecting: &mut bool, failed: Option<&str>) -> Option<String> {
    ui.horizontal(|ui| {
        ui.heading("Kenoma");
        ui.selectable_value(dissecting, false, "Laboratories")
            .on_hover_text("Teaching laboratories and recorded runs");
        ui.selectable_value(dissecting, true, "Dissection")
            .on_hover_text("Take the arm apart");
        if let Some(reason) = failed {
            ui.colored_label(ui.visuals().warn_fg_color, reason);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            egui::widgets::global_theme_preference_buttons(ui);
            ui.weak("Theme");
            ui.separator();
            crate::solver_choice::ui(ui)
        })
        .inner
    })
    .inner
}

/// Controls, readouts and sources of the open lab.
fn inspector(ui: &mut egui::Ui, session: &mut Session) {
    egui::ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            ui.add_space(4.0);
            ui.strong("Controls");
            // Changes are collected and applied after the loop, because
            // applying one re-reads the lab while its description is borrowed.
            let mut changes = Vec::new();
            for (index, control) in session.description().controls.iter().enumerate() {
                if let Some(value) = session.control_value(index) {
                    if let Some(changed) = control_widget(ui, control, value) {
                        changes.push((index, changed));
                    }
                }
            }
            for (index, value) in changes {
                session.set_control(index, value);
            }

            ui.add_space(8.0);
            ui.separator();
            ui.strong("Readouts");
            egui::Grid::new("readouts")
                .num_columns(2)
                .striped(true)
                .spacing([16.0, 4.0])
                .show(ui, |ui| {
                    for readout in &session.frame().readouts {
                        ui.label(readout.label.as_str());
                        // Fixed-width numbers, right-aligned so digits line up.
                        ui.monospace(
                            format!("{:>10} {}", format_readout(readout.value), readout.unit)
                                .trim_end(),
                        );
                        ui.end_row();
                    }
                });

            ui.add_space(8.0);
            ui.separator();
            ui.strong("Sources");
            for source in &session.description().sources {
                ui.horizontal_wrapped(|ui| {
                    ui.monospace(source.id.as_str());
                    ui.label(format!("— {}", source.used_for));
                });
            }
        });
}

/// One control with its label. Returns the new value if the user changed it.
fn control_widget(ui: &mut egui::Ui, control: &Control, value: f64) -> Option<f64> {
    ui.add_space(6.0);
    let label = ui
        .horizontal_wrapped(|ui| {
            let label = ui.label(control.label.as_str());
            if control.restarts {
                ui.weak("(restarts the run)");
            }
            label
        })
        .inner;
    match &control.kind {
        ControlKind::Range { min, max, step } => {
            let mut edited = value;
            ui.spacing_mut().slider_width = (ui.available_width() - 96.0).max(80.0);
            let mut slider =
                egui::Slider::new(&mut edited, *min..=*max).clamping(egui::SliderClamping::Always);
            if *step > 0.0 {
                // Show as many decimals as the step has, and no more: a 0.5 N
                // step reads "4.5 N", a 1 ms step reads "20 ms".
                slider = slider
                    .step_by(*step)
                    .min_decimals(0)
                    .max_decimals(decimals_of(*step));
            }
            if !control.unit.is_empty() {
                slider = slider.suffix(format!(" {}", control.unit));
            }
            let response = ui.add(slider).labelled_by(label.id);
            // The slider snaps a value off its step's grid onto it as it is
            // drawn and reports that as a change, so a lab whose value lies
            // between steps (the vein lab's resting pressure, 9.27 mmHg on a
            // 0.1 mmHg step) would be set, and a restarting lab restarted,
            // on the first frame with no input. Only a value other than the
            // one the slider shows is the user's change.
            let shown = on_the_grid(value, (*min, *max), *step);
            (response.changed() && edited != value && edited != shown).then_some(edited)
        }
        ControlKind::Choice { options } => {
            let current = (value.round().max(0.0) as usize).min(options.len().saturating_sub(1));
            let mut chosen = current;
            egui::ComboBox::from_id_salt(("control", control.name.as_str()))
                .width((ui.available_width() - 8.0).max(80.0))
                .selected_text(options.get(current).map_or("", String::as_str))
                .show_ui(ui, |ui| {
                    for (index, option) in options.iter().enumerate() {
                        ui.selectable_value(&mut chosen, index, option.as_str());
                    }
                })
                .response
                .labelled_by(label.id);
            (chosen != current).then_some(chosen as f64)
        }
    }
}

/// The lab's plots, side by side, filling the panel's height.
fn plot_row(ui: &mut egui::Ui, session: &Session, palette: &Palette) {
    let description = session.description();
    let frame = session.frame();
    // A resizable panel takes the size of its contents, so the contents must
    // claim exactly the panel's height: any less and the panel would shrink
    // a little every frame, any more and it would grow.
    ui.take_available_space();
    let title_height = ui.text_style_height(&egui::TextStyle::Body) + ui.spacing().item_spacing.y;
    let height = (ui.available_height() - title_height).floor().max(60.0);
    ui.columns(description.plots.len().max(1), |columns| {
        for (column, spec) in columns.iter_mut().zip(&description.plots) {
            let data = frame.plots.iter().find(|data| data.name == spec.name);
            plots::show(
                column,
                (description.name.as_str(), spec.name.as_str()),
                spec,
                data,
                palette,
                height,
            );
        }
    });
}

/// `value` as a slider over `range` with `step` shows it: clamped to the
/// range and moved to the nearest step from its start, at the step's
/// decimals (egui's `Slider` with `SliderClamping::Always`, `step_by` and
/// `max_decimals`, as [`control_widget`] builds it). A step of zero leaves
/// the value as it is, clamped.
fn on_the_grid(value: f64, (min, max): (f64, f64), step: f64) -> f64 {
    let clamped = value.clamp(min.min(max), max.max(min));
    if step > 0.0 {
        let snapped = min + ((clamped - min) / step).round() * step;
        egui::emath::round_to_decimals(snapped, decimals_of(step))
    } else {
        clamped
    }
}

/// How many decimal places are needed to write `step` exactly, up to six:
/// 0 for 1 or 5, 1 for 0.5, 2 for 0.25.
pub fn decimals_of(step: f64) -> usize {
    (0..6)
        .find(|decimals| {
            let scaled = step * 10f64.powi(*decimals);
            (scaled - scaled.round()).abs() < 1e-9 * scaled.abs().max(1.0)
        })
        .map_or(6, |decimals| decimals as usize)
}

/// A readout value in the browser viewer's format: three decimals below 10,
/// two below 100, one above; exponent form for very small and very large
/// magnitudes; a dash for a value that is not a number.
pub fn format_readout(value: f64) -> String {
    if !value.is_finite() {
        return "—".to_owned();
    }
    let magnitude = value.abs();
    if magnitude != 0.0 && !(1e-3..1e5).contains(&magnitude) {
        format!("{value:.2e}")
    } else if magnitude >= 100.0 {
        format!("{value:.1}")
    } else if magnitude >= 10.0 {
        format!("{value:.2}")
    } else {
        format!("{value:.3}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readouts_use_fewer_decimals_as_values_grow() {
        assert_eq!(format_readout(0.0), "0.000");
        assert_eq!(format_readout(2.0), "2.000");
        assert_eq!(format_readout(-9.81), "-9.810");
        assert_eq!(format_readout(12.3456), "12.35");
        assert_eq!(format_readout(123.456), "123.5");
        assert_eq!(format_readout(99_999.0), "99999.0");
    }

    /// Own-mesh stage 9: the vein lab's resting pressure (9.27 mmHg) lies
    /// between its slider's 0.1 mmHg steps. Drawn with no input, the slider
    /// snaps it to 9.3 and reports a change; that is not the user's, so the
    /// control is not set and the run is not restarted (the whole-window
    /// screenshot of `vein-tube-law` stood at t = 0 before).
    #[test]
    fn a_value_between_steps_drawn_with_no_input_is_not_a_change() {
        assert_eq!(on_the_grid(9.2667, (-5.0, 60.0), 0.1), 9.3);
        assert_eq!(on_the_grid(70.0, (-5.0, 60.0), 0.1), 60.0);
        assert_eq!(on_the_grid(9.2667, (-5.0, 60.0), 0.0), 9.2667);
        let control = Control {
            name: "pressure".into(),
            label: "Transmural pressure".into(),
            unit: "mmHg".into(),
            kind: ControlKind::Range {
                min: -5.0,
                max: 60.0,
                step: 0.1,
            },
            default: 9.2667,
            restarts: true,
        };
        let context = egui::Context::default();
        for frame in 0..3 {
            let input = egui::RawInput {
                time: Some(f64::from(frame) / 60.0),
                ..egui::RawInput::default()
            };
            let mut changed = None;
            let _ = context.run_ui(input, |ui| changed = control_widget(ui, &control, 9.2667));
            assert_eq!(changed, None, "frame {frame}");
        }
    }

    #[test]
    fn slider_decimals_follow_the_step() {
        assert_eq!(decimals_of(1.0), 0);
        assert_eq!(decimals_of(5.0), 0);
        assert_eq!(decimals_of(0.5), 1);
        assert_eq!(decimals_of(0.25), 2);
        assert_eq!(decimals_of(0.001), 3);
        assert_eq!(decimals_of(1.0 / 3.0), 6);
    }

    #[test]
    fn readouts_switch_to_exponent_form_at_the_extremes() {
        assert_eq!(format_readout(0.000_123_4), "1.23e-4");
        assert_eq!(format_readout(150_000.0), "1.50e5");
        assert_eq!(format_readout(0.001), "0.001");
        assert_eq!(format_readout(f64::NAN), "—");
        assert_eq!(format_readout(f64::INFINITY), "—");
    }
}
