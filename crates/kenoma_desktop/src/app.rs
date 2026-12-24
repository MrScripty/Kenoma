//! The application window: an eframe window that hosts the [`Workbench`],
//! advances the open lab in real time, and can run itself unattended for a
//! fixed number of frames as a smoke check.

use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use eframe::egui;

use crate::gpu::describe_adapter;
use crate::headless::{DissectRequest, ReplayRequest};
use crate::replay::ReplayRun;
use crate::system_theme;
use crate::workbench::{Graphics, Workbench};

/// How long a smoke run may take before it is abandoned.
const SMOKE_TIMEOUT: Duration = Duration::from_secs(60);

/// Why the window could not run.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    /// No adapter, no surface the adapter can draw to, or no device.
    #[error(
        "no suitable GPU adapter could be used for the window ({0}). Kenoma needs a Vulkan \
         or OpenGL ES 3 capable graphics driver"
    )]
    Gpu(String),
    #[error("the window could not be opened: {0}")]
    Window(String),
    #[error("the window closed before the smoke run finished")]
    SmokeInterrupted,
}

/// What a `--smoke-frames` run observed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SmokeReport {
    /// Frames the run was asked for.
    pub frames_wanted: u32,
    /// Frames in which the interface was laid out and painted.
    pub frames_drawn: u32,
    /// Frames in which the 3D viewport rendered a lab scene.
    pub viewport_frames: u64,
    /// Every lab that was on screen for at least one frame.
    pub labs_shown: Vec<String>,
    /// Every lab the application lists.
    pub labs_listed: Vec<String>,
    /// Anything that went wrong: a lab that would not open, a frame that would not draw.
    pub problems: Vec<String>,
    /// The GPU adapter the window rendered with.
    pub adapter: String,
}

impl SmokeReport {
    /// The reason the run does not count as a pass, if there is one.
    pub fn failure(&self) -> Option<String> {
        if let Some(problem) = self.problems.first() {
            return Some(problem.clone());
        }
        if self.frames_drawn < self.frames_wanted {
            return Some(format!(
                "only {} of {} frames were drawn",
                self.frames_drawn, self.frames_wanted
            ));
        }
        if self.viewport_frames < u64::from(self.frames_wanted) {
            return Some(format!(
                "the 3D viewport rendered in only {} of {} frames",
                self.viewport_frames, self.frames_wanted
            ));
        }
        let missing: Vec<&str> = self
            .labs_listed
            .iter()
            .filter(|lab| !self.labs_shown.contains(lab))
            .map(String::as_str)
            .collect();
        if !missing.is_empty() {
            return Some(format!(
                "these labs were never shown: {}",
                missing.join(", ")
            ));
        }
        None
    }
}

/// What the window opens on in place of the first lab.
pub enum Opening {
    /// A recorded run. A smoke run then plays it, round and round, instead
    /// of showing the labs.
    Replay(Box<ReplayRun>, ReplayRequest),
    /// The dissection view.
    Dissection(DissectRequest),
}

/// Opens the window and runs until it is closed.
///
/// With `smoke_frames`, the application instead shows every lab in turn,
/// playing, for that many frames in total, closes itself and returns what it saw.
pub fn run(
    smoke_frames: Option<u32>,
    opening: Option<Opening>,
) -> Result<Option<SmokeReport>, AppError> {
    let outcome = Rc::new(Cell::new(None));
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Kenoma")
            .with_app_id("kenoma")
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([760.0, 520.0]),
        ..eframe::NativeOptions::default()
    };
    let smoke = smoke_frames.map(|frames_wanted| Smoke {
        frames_wanted,
        frames_drawn: 0,
        labs_shown: Vec::new(),
        problems: Vec::new(),
        started: Instant::now(),
        outcome: Rc::clone(&outcome),
        finished: false,
    });
    eframe::run_native(
        "Kenoma",
        options,
        Box::new(move |context| Ok(Box::new(KenomaApp::new(context, smoke, opening)))),
    )
    .map_err(|error| match error {
        eframe::Error::Wgpu(error) => AppError::Gpu(error.to_string()),
        other => AppError::Window(other.to_string()),
    })?;

    match (smoke_frames, outcome.take()) {
        (Some(_), None) => Err(AppError::SmokeInterrupted),
        (_, report) => Ok(report),
    }
}

/// The state of a `--smoke-frames` run.
struct Smoke {
    frames_wanted: u32,
    frames_drawn: u32,
    labs_shown: Vec<String>,
    problems: Vec<String>,
    started: Instant,
    /// Where the report goes when the run ends; read by [`run`] after the window closes.
    outcome: Rc<Cell<Option<SmokeReport>>>,
    finished: bool,
}

struct KenomaApp {
    /// `None` only if the window was created without the wgpu renderer.
    workbench: Option<Workbench>,
    adapter: String,
    last_tick: Instant,
    smoke: Option<Smoke>,
}

impl KenomaApp {
    fn new(
        context: &eframe::CreationContext<'_>,
        smoke: Option<Smoke>,
        opening: Option<Opening>,
    ) -> Self {
        // Where the windowing layer cannot say whether the desktop is light
        // or dark (X11), ask the desktop. egui uses this only while its theme
        // preference is "System" and the windowing layer stays silent.
        if let Some(theme) = system_theme::detect() {
            context
                .egui_ctx
                .options_mut(|options| options.fallback_theme = theme);
        }

        crate::fonts::install(&context.egui_ctx);
        let render_state = context.wgpu_render_state.as_ref();
        Self {
            workbench: render_state.map(|state| {
                let mut workbench = Workbench::new(Graphics {
                    device: state.device.clone(),
                    queue: state.queue.clone(),
                    egui_renderer: state.renderer.clone(),
                });
                match opening {
                    Some(Opening::Replay(run, request)) => {
                        workbench.show_replay(*run);
                        let configured = workbench
                            .replay_mut()
                            .map(|player| request.configure(player));
                        if let Some(Err(message)) = configured {
                            workbench.note_replay_error(message);
                        }
                    }
                    Some(Opening::Dissection(request)) => {
                        workbench.show_dissection();
                        let configured = workbench
                            .dissection_mut()
                            .map(|dissection| request.configure(dissection));
                        if let Some(Err(message)) = configured {
                            workbench.note_dissection_error(message);
                        }
                    }
                    None => {}
                }
                workbench
            }),
            adapter: render_state.map_or_else(
                || "none".to_owned(),
                |state| describe_adapter(&state.adapter.get_info()),
            ),
            last_tick: Instant::now(),
            smoke,
        }
    }

    /// Moves a smoke run along: picks the lab that should be showing now,
    /// keeps it playing, and ends the run once enough frames have been drawn.
    fn drive_smoke(&mut self, context: &egui::Context) {
        let Some(smoke) = self.smoke.as_mut().filter(|smoke| !smoke.finished) else {
            return;
        };
        context.request_repaint();
        let Some(workbench) = self.workbench.as_mut() else {
            // Nothing can be drawn; end the run at once with the reason.
            smoke.finished = true;
            smoke.outcome.set(Some(SmokeReport {
                frames_wanted: smoke.frames_wanted,
                problems: vec!["the window was created without the wgpu renderer".to_owned()],
                adapter: self.adapter.clone(),
                ..SmokeReport::default()
            }));
            context.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        smoke.problems.append(&mut workbench.take_problems());

        let timed_out = smoke.started.elapsed() > SMOKE_TIMEOUT;
        if smoke.frames_drawn >= smoke.frames_wanted || timed_out {
            if timed_out {
                smoke.problems.push(format!(
                    "the smoke run timed out after {} s",
                    SMOKE_TIMEOUT.as_secs()
                ));
            }
            smoke.finished = true;
            // A smoke run of a recorded run shows that run alone, and its
            // own viewport does the drawing.
            let (viewport_frames, labs_listed) = match workbench.replay() {
                Some(player) => (player.viewport().frames_rendered(), vec![player.title()]),
                None => (
                    workbench.viewport().frames_rendered(),
                    workbench
                        .lab_names()
                        .into_iter()
                        .map(str::to_owned)
                        .collect(),
                ),
            };
            smoke.outcome.set(Some(SmokeReport {
                frames_wanted: smoke.frames_wanted,
                frames_drawn: smoke.frames_drawn,
                viewport_frames,
                labs_shown: std::mem::take(&mut smoke.labs_shown),
                labs_listed,
                problems: std::mem::take(&mut smoke.problems),
                adapter: self.adapter.clone(),
            }));
            context.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }

        if let Some(player) = workbench.replay_mut() {
            // Play the run round and round, so that every frame is drawn.
            player.playback_mut().looping = true;
            if !player.playback().playing() {
                player.playback_mut().set_speed(1.0);
                player.playback_mut().set_playing(true);
            }
            return;
        }

        // Give each lab an equal share of the frames, in list order.
        let lab_count = workbench.lab_names().len().max(1) as u32;
        let frames_per_lab = (smoke.frames_wanted / lab_count).max(1);
        let due = ((smoke.frames_drawn / frames_per_lab).min(lab_count - 1)) as usize;
        if workbench.selected() != Some(due) {
            workbench.select(due);
        }
        if let Some(session) = workbench.session_mut().filter(|session| !session.playing()) {
            // Start the run — or restart it, if a notice has paused it — so
            // the smoke exercises stepping as well as drawing.
            if !session.notice().is_empty() {
                session.reset();
            }
            session.set_playing(true);
        }
    }
}

impl eframe::App for KenomaApp {
    fn logic(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_tick).as_secs_f64();
        self.last_tick = now;

        self.drive_smoke(context);
        if let Some(workbench) = &mut self.workbench {
            if workbench.tick(elapsed) {
                context.request_repaint();
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let Some(workbench) = &mut self.workbench else {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.label(
                    "Kenoma could not start its 3D renderer: this window was created without \
                     wgpu.",
                );
            });
            return;
        };
        workbench.ui(ui);

        if let Some(smoke) = self.smoke.as_mut().filter(|smoke| !smoke.finished) {
            smoke.frames_drawn += 1;
            let showing = match workbench.replay() {
                Some(player) => Some(player.title()),
                None => workbench
                    .selected()
                    .filter(|_| workbench.session().is_some())
                    .and_then(|index| workbench.lab_names().get(index).copied())
                    .map(str::to_owned),
            };
            if let Some(name) = showing.as_deref() {
                if !smoke.labs_shown.iter().any(|shown| shown == name) {
                    smoke.labs_shown.push(name.to_owned());
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn passing_report() -> SmokeReport {
        SmokeReport {
            frames_wanted: 60,
            frames_drawn: 60,
            viewport_frames: 60,
            labs_shown: vec!["force".into(), "time-stepping".into()],
            labs_listed: vec!["force".into(), "time-stepping".into()],
            problems: Vec::new(),
            adapter: "test adapter".into(),
        }
    }

    #[test]
    fn a_smoke_run_that_drew_every_frame_of_every_lab_passes() {
        assert_eq!(passing_report().failure(), None);
    }

    #[test]
    fn a_smoke_run_fails_for_each_thing_it_is_meant_to_catch() {
        let problem = SmokeReport {
            problems: vec!["the 3D viewport could not draw: x".into()],
            ..passing_report()
        };
        assert_eq!(
            problem.failure().as_deref(),
            Some("the 3D viewport could not draw: x")
        );

        let short = SmokeReport {
            frames_drawn: 12,
            ..passing_report()
        };
        assert_eq!(
            short.failure().as_deref(),
            Some("only 12 of 60 frames were drawn")
        );

        let blank = SmokeReport {
            viewport_frames: 0,
            ..passing_report()
        };
        assert_eq!(
            blank.failure().as_deref(),
            Some("the 3D viewport rendered in only 0 of 60 frames")
        );

        let skipped = SmokeReport {
            labs_shown: vec!["force".into()],
            ..passing_report()
        };
        assert_eq!(
            skipped.failure().as_deref(),
            Some("these labs were never shown: time-stepping")
        );
    }
}
