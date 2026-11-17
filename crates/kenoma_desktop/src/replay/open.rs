//! The dialog that chooses a recording, and its stress file, to open.
//!
//! It is drawn by egui inside the application, so it works the same on
//! every desktop and in the headless path. (The desktop's own dialog is
//! offered beside it, [`super::native_dialog`].) It lists one folder at a
//! time: its sub-folders and the files
//! a player can open (`.kenrun`, `.kenstress`). Choosing a recording fills
//! in the stress file of the same name beside it, when there is one.

use std::path::{Path, PathBuf};

use egui::RichText;

/// Extension of a recording, and of the stress file written beside it.
pub const RUN_EXTENSION: &str = "kenrun";
pub const STRESS_EXTENSION: &str = "kenstress";

/// What the dialog asks the caller to do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DialogOutcome {
    /// Keep showing it.
    Open,
    /// Open this recording, with this stress file if one is given.
    Chosen {
        run: PathBuf,
        stress: Option<PathBuf>,
    },
    Cancelled,
}

/// One entry of the folder shown.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    name: String,
    path: PathBuf,
    folder: bool,
}

pub struct OpenDialog {
    folder: PathBuf,
    entries: Vec<Entry>,
    /// Why the folder could not be listed, if it could not.
    listing_error: Option<String>,
    run: String,
    stress: String,
}

/// The stress file of the same name beside `run`, if there is one.
pub fn companion_stress(run: &Path) -> Option<PathBuf> {
    let candidate = run.with_extension(STRESS_EXTENSION);
    candidate.is_file().then_some(candidate)
}

/// The folder a dialog opens in: the model's recordings folder when the
/// program runs from the workspace, otherwise the working folder.
pub fn default_folder() -> PathBuf {
    let here = std::env::current_dir().unwrap_or_default();
    let recordings = here.join("models").join("arm").join("recordings");
    if recordings.is_dir() {
        recordings
    } else {
        here
    }
}

impl OpenDialog {
    /// A dialog showing `folder`.
    pub fn new(folder: PathBuf) -> Self {
        let mut dialog = Self {
            folder: PathBuf::new(),
            entries: Vec::new(),
            listing_error: None,
            run: String::new(),
            stress: String::new(),
        };
        dialog.enter(folder);
        dialog
    }

    /// A dialog showing [`default_folder`].
    pub fn at_default_folder() -> Self {
        Self::new(default_folder())
    }

    fn enter(&mut self, folder: PathBuf) {
        self.folder = folder;
        self.entries.clear();
        self.listing_error = None;
        match std::fs::read_dir(&self.folder) {
            Ok(listing) => {
                for item in listing.flatten() {
                    let path = item.path();
                    let folder = path.is_dir();
                    let wanted = path
                        .extension()
                        .and_then(|e| e.to_str())
                        .is_some_and(|e| e == RUN_EXTENSION || e == STRESS_EXTENSION);
                    let hidden = item.file_name().to_string_lossy().starts_with('.');
                    if (folder || wanted) && !hidden {
                        self.entries.push(Entry {
                            name: item.file_name().to_string_lossy().into_owned(),
                            path,
                            folder,
                        });
                    }
                }
                self.entries
                    .sort_by(|a, b| b.folder.cmp(&a.folder).then_with(|| a.name.cmp(&b.name)));
            }
            Err(error) => self.listing_error = Some(error.to_string()),
        }
    }

    /// Takes `path` as the recording, or as the stress file when it has the
    /// stress file's extension.
    fn pick(&mut self, path: &Path) {
        let is_stress = path.extension().and_then(|e| e.to_str()) == Some(STRESS_EXTENSION);
        if is_stress {
            self.stress = path.display().to_string();
        } else {
            self.run = path.display().to_string();
            self.stress = companion_stress(path)
                .map(|p| p.display().to_string())
                .unwrap_or_default();
        }
    }

    /// Draws the dialog as a window over `context`'s interface.
    pub fn show(&mut self, context: &egui::Context) -> DialogOutcome {
        let mut outcome = DialogOutcome::Open;
        let mut open = true;
        egui::Window::new("Open a recorded run")
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_size([560.0, 420.0])
            .show(context, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Up").on_hover_text("The folder above").clicked() {
                        if let Some(parent) = self.folder.parent().map(Path::to_owned) {
                            self.enter(parent);
                        }
                    }
                    ui.label(RichText::new(self.folder.display().to_string()).monospace());
                });
                let mut chosen_folder = None;
                let mut chosen_file = None;
                egui::ScrollArea::vertical()
                    .max_height(240.0)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        if let Some(error) = &self.listing_error {
                            ui.colored_label(
                                ui.visuals().warn_fg_color,
                                format!("This folder cannot be listed: {error}"),
                            );
                        }
                        if self.entries.is_empty() && self.listing_error.is_none() {
                            ui.weak("No folders, recordings (.kenrun) or stress files (.kenstress) here.");
                        }
                        for entry in &self.entries {
                            let text = if entry.folder {
                                format!("📁 {}", entry.name)
                            } else {
                                entry.name.clone()
                            };
                            let selected = !entry.folder
                                && (self.run == entry.path.display().to_string()
                                    || self.stress == entry.path.display().to_string());
                            if ui.selectable_label(selected, text).clicked() {
                                if entry.folder {
                                    chosen_folder = Some(entry.path.clone());
                                } else {
                                    chosen_file = Some(entry.path.clone());
                                }
                            }
                        }
                    });
                if let Some(folder) = chosen_folder {
                    self.enter(folder);
                }
                if let Some(file) = chosen_file {
                    self.pick(&file);
                }
                ui.separator();
                egui::Grid::new("open-run-paths").num_columns(2).show(ui, |ui| {
                    ui.label("Recording (.kenrun)");
                    ui.add(egui::TextEdit::singleline(&mut self.run).desired_width(380.0));
                    ui.end_row();
                    ui.label("Stress (.kenstress, optional)");
                    ui.add(egui::TextEdit::singleline(&mut self.stress).desired_width(380.0));
                    ui.end_row();
                });
                ui.horizontal(|ui| {
                    let ready = !self.run.trim().is_empty();
                    if ui.add_enabled(ready, egui::Button::new("Open")).clicked() {
                        let stress = self.stress.trim();
                        outcome = DialogOutcome::Chosen {
                            run: PathBuf::from(self.run.trim()),
                            stress: (!stress.is_empty()).then(|| PathBuf::from(stress)),
                        };
                    }
                    if ui.button("Cancel").clicked() {
                        outcome = DialogOutcome::Cancelled;
                    }
                });
            });
        if !open {
            outcome = DialogOutcome::Cancelled;
        }
        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dialog_lists_folders_and_runs_and_pairs_a_run_with_its_stress_file(
    ) -> std::io::Result<()> {
        let folder =
            std::env::temp_dir().join(format!("kenoma-open-dialog-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("sub"))?;
        for name in [
            "b.kenrun",
            "b.kenstress",
            "a.kenrun",
            "notes.txt",
            ".hidden.kenrun",
        ] {
            std::fs::write(folder.join(name), b"")?;
        }
        let mut dialog = OpenDialog::new(folder.clone());
        let names: Vec<&str> = dialog.entries.iter().map(|e| e.name.as_str()).collect();
        assert_eq!(names, ["sub", "a.kenrun", "b.kenrun", "b.kenstress"]);

        dialog.pick(&folder.join("b.kenrun"));
        assert_eq!(
            dialog.stress,
            folder.join("b.kenstress").display().to_string()
        );
        dialog.pick(&folder.join("a.kenrun"));
        assert!(dialog.stress.is_empty(), "a has no stress file beside it");
        dialog.pick(&folder.join("b.kenstress"));
        assert_eq!(dialog.run, folder.join("a.kenrun").display().to_string());

        let missing = OpenDialog::new(folder.join("not-there"));
        assert!(missing.listing_error.is_some());
        std::fs::remove_dir_all(&folder)
    }
}
