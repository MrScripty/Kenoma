//! The desktop's own file dialog, beside the in-app one ([`super::open`]).
//!
//! It is the `rfd` crate's: on Linux the XDG desktop portal's file chooser
//! over D-Bus (`libdbus` loaded when the dialog opens; no GTK), on Windows
//! the common item dialog, on macOS the open panel. The reader may choose a
//! recording alone, or a recording and a stress file together; with a
//! recording alone, the stress file of the same name beside it is taken, as
//! in the in-app dialog.
//!
//! **Lifecycle.** The dialog blocks the thread that shows it, so except on
//! macOS (where the open panel must run on the main thread, and the window
//! waits for it) it runs on a thread of its own, which ends when the dialog
//! closes and sends its one result over a channel. The workbench polls that
//! channel each frame ([`NativeDialog::poll`]) and owns the receiving end:
//! when the workbench drops it, the thread's send fails quietly and the
//! thread still ends with the dialog. A dialog that fails (no portal, no
//! D-Bus) returns no file, which reads as "nothing chosen"; the in-app
//! dialog is always there instead.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};

use super::open::{companion_stress, RUN_EXTENSION, STRESS_EXTENSION};

/// What the desktop's dialog has come to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NativeOutcome {
    /// Still open.
    Waiting,
    /// Closed without a file (cancelled, or the desktop has no dialog to
    /// offer).
    Cancelled,
    /// Open this recording, with this stress file if there is one.
    Chosen {
        run: PathBuf,
        stress: Option<PathBuf>,
    },
    /// Files were chosen but no recording among them, or the dialog's
    /// thread ended without an answer.
    Refused(String),
}

/// A desktop file dialog that is open, or has just closed.
pub struct NativeDialog {
    receiver: Receiver<Vec<PathBuf>>,
}

/// The recording and stress file among the files chosen.
pub fn outcome_of(chosen: &[PathBuf]) -> NativeOutcome {
    if chosen.is_empty() {
        return NativeOutcome::Cancelled;
    }
    let with = |extension: &str| {
        chosen
            .iter()
            .find(|path| path.extension().is_some_and(|e| e == extension))
            .cloned()
    };
    match with(RUN_EXTENSION) {
        Some(run) => NativeOutcome::Chosen {
            stress: with(STRESS_EXTENSION).or_else(|| companion_stress(&run)),
            run,
        },
        None => NativeOutcome::Refused(format!(
            "no recording (.{RUN_EXTENSION}) was among the files chosen"
        )),
    }
}

impl NativeDialog {
    /// Opens the desktop's dialog in `folder`, for recordings and stress
    /// files.
    pub fn open(folder: &Path) -> Result<Self, String> {
        let folder = folder.to_owned();
        Self::with(move || {
            rfd::FileDialog::new()
                .set_title("Open a recording (and its stress file)")
                .add_filter(
                    "Kenoma recordings and stress files",
                    &[RUN_EXTENSION, STRESS_EXTENSION],
                )
                .set_directory(folder)
                .pick_files()
                .unwrap_or_default()
        })
    }

    /// Runs `pick` as the dialog: on a thread of its own, or, on macOS, at
    /// once on this one.
    pub fn with(pick: impl FnOnce() -> Vec<PathBuf> + Send + 'static) -> Result<Self, String> {
        let (sender, receiver) = mpsc::channel();
        if cfg!(target_os = "macos") {
            // The open panel belongs to the main thread.
            let _ = sender.send(pick());
        } else {
            std::thread::Builder::new()
                .name("file-dialog".into())
                .spawn(move || {
                    // The workbench may have gone; then nobody is waiting.
                    let _ = sender.send(pick());
                })
                .map_err(|error| format!("the file dialog could not be started: {error}"))?;
        }
        Ok(Self { receiver })
    }

    /// Whether the dialog has closed, and with what.
    pub fn poll(&self) -> NativeOutcome {
        match self.receiver.try_recv() {
            Ok(chosen) => outcome_of(&chosen),
            Err(TryRecvError::Empty) => NativeOutcome::Waiting,
            Err(TryRecvError::Disconnected) => {
                NativeOutcome::Refused("the file dialog ended without an answer".into())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dialogs_answer_is_read_as_a_recording_and_its_stress_file(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let folder = std::env::temp_dir().join(format!("kenoma-native-{}", std::process::id()));
        std::fs::create_dir_all(&folder)?;
        let run = folder.join("a.kenrun");
        let beside = folder.join("a.kenstress");
        let elsewhere = folder.join("b.kenstress");
        for path in [&run, &beside, &elsewhere] {
            std::fs::write(path, b"")?;
        }
        // A recording alone takes the stress file of its name.
        assert_eq!(
            outcome_of(std::slice::from_ref(&run)),
            NativeOutcome::Chosen {
                run: run.clone(),
                stress: Some(beside.clone()),
            }
        );
        // A recording and a stress file chosen together go together.
        assert_eq!(
            outcome_of(&[elsewhere.clone(), run.clone()]),
            NativeOutcome::Chosen {
                run: run.clone(),
                stress: Some(elsewhere.clone()),
            }
        );
        assert!(matches!(
            outcome_of(&[elsewhere]),
            NativeOutcome::Refused(_)
        ));
        assert_eq!(outcome_of(&[]), NativeOutcome::Cancelled);

        // The answer arrives over the channel from the dialog's thread.
        let (release, wait) = mpsc::channel::<()>();
        let answer = run.clone();
        let dialog = NativeDialog::with(move || {
            let _ = wait.recv();
            vec![answer]
        })?;
        if !cfg!(target_os = "macos") {
            assert_eq!(dialog.poll(), NativeOutcome::Waiting);
        }
        release.send(())?;
        let mut outcome = NativeOutcome::Waiting;
        for _ in 0..500 {
            outcome = dialog.poll();
            if outcome != NativeOutcome::Waiting {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(
            outcome,
            NativeOutcome::Chosen {
                run,
                stress: Some(beside),
            }
        );
        std::fs::remove_dir_all(&folder)?;
        Ok(())
    }
}
