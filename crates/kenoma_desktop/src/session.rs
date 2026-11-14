//! One open laboratory and its run state: playing or paused, the current
//! control values, the latest frame and any error to show.
//!
//! This holds no drawing code; the window and the headless path both drive a
//! lab through it.

use biomech_labs::view::{Camera, ControlKind, Description, Frame, MeshAsset};
use biomech_labs::{Lab, LabError};

/// The most simulated time one rendered frame may add while playing, in
/// seconds. A stalled window therefore resumes smoothly instead of jumping.
pub const MAX_SECONDS_PER_FRAME: f64 = 0.05;
/// The Step button advances this many of the lab's frame intervals.
pub const FRAMES_PER_STEP: f64 = 6.0;

/// Why a control could not be set by name.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SettingError {
    #[error("the lab `{lab}` has no control named `{name}`; it has: {known}")]
    UnknownControl {
        lab: String,
        name: String,
        known: String,
    },
    #[error("`{value}` is not a number, which the slider `{name}` needs")]
    NotANumber { name: String, value: String },
    #[error("`{value}` is not one of the choices of `{name}`: {options}")]
    NotAChoice {
        name: String,
        value: String,
        options: String,
    },
    #[error("the lab refused `{name} = {value}`: {reason}")]
    Refused {
        name: String,
        value: String,
        reason: String,
    },
}

pub struct Session {
    lab: Box<dyn Lab>,
    description: Description,
    /// The surfaces the lab's scene places by name, read once when it opened.
    assets: Vec<MeshAsset>,
    frame: Frame,
    /// The view the lab asks for with that frame, if it asks for one.
    view: Option<Camera>,
    /// Current value of each control, in the order of `description.controls`.
    values: Vec<f64>,
    playing: bool,
    /// The last request the lab rejected, until a later request succeeds.
    error: Option<String>,
    /// How wide the lab was last told its view is, in logical pixels.
    view_width: Option<f64>,
}

impl Session {
    /// Creates the named lab in its default state, paused.
    pub fn open(name: &str) -> Result<Self, LabError> {
        let lab = biomech_labs::create(name)?;
        let description = lab.describe();
        let assets = lab.assets();
        let frame = lab.frame();
        let view = lab.view();
        let values = description.controls.iter().map(|c| c.default).collect();
        Ok(Self {
            lab,
            description,
            assets,
            frame,
            view,
            values,
            playing: false,
            error: None,
            view_width: None,
        })
    }

    /// Tells the lab how wide its 3D view is, in logical pixels, when that
    /// has changed; a lab may then draw its scene for that width and ask
    /// for another view (`Lab::set_view_width`).
    pub fn set_view_width(&mut self, pixels: f64) {
        if self.view_width != Some(pixels) {
            self.view_width = Some(pixels);
            self.lab.set_view_width(pixels);
            self.refresh();
        }
    }

    pub fn description(&self) -> &Description {
        &self.description
    }

    /// The surfaces the lab's scene places by name. They do not change while
    /// the lab is open, so a viewport takes them once.
    pub fn assets(&self) -> &[MeshAsset] {
        &self.assets
    }

    /// The lab's current time, readouts, scene and plot data.
    pub fn frame(&self) -> &Frame {
        &self.frame
    }

    /// The view to show the current frame in: the one the lab asks for as
    /// its scene moves, or else the description's camera.
    pub fn view(&self) -> &Camera {
        self.view.as_ref().unwrap_or(&self.description.camera)
    }

    pub fn playing(&self) -> bool {
        self.playing
    }

    /// Starts or pauses playback. While the lab shows a notice (the run has
    /// ended or left its valid range) playback pauses again after one frame,
    /// as in the browser viewer.
    pub fn set_playing(&mut self, playing: bool) {
        self.playing = playing;
    }

    /// Advances a playing lab by the real time since the last frame, capped at
    /// [`MAX_SECONDS_PER_FRAME`]. Does nothing while paused.
    pub fn tick(&mut self, elapsed_seconds: f64) {
        if self.playing {
            self.advance(elapsed_seconds.clamp(0.0, MAX_SECONDS_PER_FRAME));
        }
    }

    /// Pauses and advances by [`FRAMES_PER_STEP`] frame intervals.
    pub fn step(&mut self) {
        self.playing = false;
        self.advance(self.description.frame_seconds * FRAMES_PER_STEP);
    }

    /// Pauses and returns the model to its initial state, keeping the controls.
    pub fn reset(&mut self) {
        self.playing = false;
        self.error = None;
        self.lab.reset();
        self.refresh();
    }

    /// The current value of control `index`, if there is one.
    pub fn control_value(&self, index: usize) -> Option<f64> {
        self.values.get(index).copied()
    }

    /// Changes control `index`. A value the lab rejects leaves the control
    /// where it was and is reported through [`Self::error`].
    pub fn set_control(&mut self, index: usize, value: f64) {
        let Some(control) = self.description.controls.get(index) else {
            return;
        };
        match self.lab.set(&control.name, value) {
            Ok(()) => {
                let stored = match control.kind {
                    ControlKind::Range { .. } => value,
                    ControlKind::Choice { .. } => value.round(),
                };
                if let Some(slot) = self.values.get_mut(index) {
                    *slot = stored;
                }
                self.error = None;
            }
            Err(error) => self.error = Some(error.to_string()),
        }
        self.refresh();
    }

    /// Changes the control called `name` to the value written in `text`: a
    /// number for a slider; for a choice, the text of one of its options or
    /// the option's number, counted from 0.
    pub fn set_named(&mut self, name: &str, text: &str) -> Result<(), SettingError> {
        let controls = &self.description.controls;
        let Some(index) = controls.iter().position(|control| control.name == name) else {
            return Err(SettingError::UnknownControl {
                lab: self.description.name.clone(),
                name: name.into(),
                known: controls
                    .iter()
                    .map(|control| control.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", "),
            });
        };
        let number = text.trim().parse::<f64>().ok();
        let value = match controls.get(index).map(|control| &control.kind) {
            Some(ControlKind::Choice { options }) => options
                .iter()
                .position(|option| option == text)
                .map(|option| option as f64)
                .or(number)
                .ok_or_else(|| SettingError::NotAChoice {
                    name: name.into(),
                    value: text.into(),
                    options: options.join(", "),
                })?,
            _ => number.ok_or_else(|| SettingError::NotANumber {
                name: name.into(),
                value: text.into(),
            })?,
        };
        self.set_control(index, value);
        match self.error.take() {
            Some(reason) => Err(SettingError::Refused {
                name: name.into(),
                value: text.into(),
                reason,
            }),
            None => Ok(()),
        }
    }

    /// What the lab last refused to do, if the refusal still stands.
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// The sentence to show in the notice area: a standing error, otherwise
    /// the lab's own notice (empty while the run is in its valid range).
    pub fn notice(&self) -> &str {
        self.error.as_deref().unwrap_or(&self.frame.notice)
    }

    fn advance(&mut self, seconds: f64) {
        match self.lab.advance(seconds) {
            Ok(()) => self.error = None,
            Err(error) => {
                self.playing = false;
                self.error = Some(error.to_string());
            }
        }
        self.refresh();
    }

    fn refresh(&mut self) {
        self.frame = self.lab.frame();
        self.view = self.lab.view();
        if !self.frame.notice.is_empty() {
            self.playing = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn force_lab() -> Session {
        match Session::open("force") {
            Ok(session) => session,
            Err(error) => panic!("the force lab should open: {error}"),
        }
    }

    #[test]
    fn a_lab_opens_paused_at_time_zero_with_default_controls() {
        let session = force_lab();
        assert!(!session.playing());
        assert_eq!(session.frame().time, 0.0);
        assert_eq!(session.control_value(0), Some(4.0));
        assert_eq!(session.control_value(1), Some(2.0));
        assert_eq!(session.control_value(2), None);
        assert_eq!(session.notice(), "");
    }

    #[test]
    fn an_unknown_lab_is_an_error_not_a_panic() {
        assert_eq!(
            Session::open("no-such-lab").err(),
            Some(LabError::UnknownLab("no-such-lab".into()))
        );
    }

    #[test]
    fn step_advances_six_frame_intervals_and_pauses() {
        let mut session = force_lab();
        session.set_playing(true);
        session.step();
        assert!(!session.playing());
        // Six frames of 1/60 s.
        assert!((session.frame().time - 0.1).abs() < 1e-12);
    }

    #[test]
    fn tick_only_advances_while_playing_and_is_capped_per_frame() {
        let mut session = force_lab();
        session.tick(0.03);
        assert_eq!(session.frame().time, 0.0);
        session.set_playing(true);
        session.tick(0.03);
        assert!((session.frame().time - 0.03).abs() < 1e-12);
        // A two-second stall adds only the cap.
        session.tick(2.0);
        assert!((session.frame().time - 0.08).abs() < 1e-12);
    }

    #[test]
    fn a_notice_pauses_playback_until_reset() {
        let mut session = force_lab();
        session.set_playing(true);
        // With the default 4 N on 2 kg the mass passes the 5 m end of the
        // ruler at √5 ≈ 2.24 s, which the lab reports in its notice.
        for _ in 0..400 {
            session.tick(1.0);
        }
        assert!(!session.playing());
        assert!(!session.notice().is_empty());
        let paused_at = session.frame().time;
        assert!((2.2..2.3).contains(&paused_at));
        // Pressing Play again moves one frame and pauses again.
        session.set_playing(true);
        session.tick(1.0);
        assert!(!session.playing());
        assert!((session.frame().time - paused_at - MAX_SECONDS_PER_FRAME).abs() < 1e-12);
        session.reset();
        assert_eq!(session.frame().time, 0.0);
        assert_eq!(session.notice(), "");
        session.set_playing(true);
        assert!(session.playing());
    }

    #[test]
    fn a_rejected_control_value_is_reported_and_not_stored() {
        let mut session = force_lab();
        session.set_control(1, 99.0);
        assert_eq!(session.control_value(1), Some(2.0));
        assert!(session.error().is_some_and(|e| e.contains("mass")));
        assert_eq!(session.notice(), session.error().unwrap_or_default());
        // The next accepted change clears the error.
        session.set_control(1, 4.0);
        assert_eq!(session.control_value(1), Some(4.0));
        assert_eq!(session.error(), None);
    }

    #[test]
    fn a_control_is_set_by_name_from_text() {
        let mut session = force_lab();
        assert_eq!(session.set_named("mass", "4"), Ok(()));
        assert_eq!(session.control_value(1), Some(4.0));
        assert!(matches!(
            session.set_named("weight", "4"),
            Err(SettingError::UnknownControl { .. })
        ));
        assert!(matches!(
            session.set_named("mass", "heavy"),
            Err(SettingError::NotANumber { .. })
        ));
        // A value the lab refuses is an error, and is not left standing.
        assert!(matches!(
            session.set_named("mass", "99"),
            Err(SettingError::Refused { .. })
        ));
        assert_eq!(session.control_value(1), Some(4.0));
        assert_eq!(session.error(), None);
    }

    #[test]
    fn a_choice_is_set_by_the_text_of_an_option_or_by_its_number() {
        let Ok(mut session) = Session::open("whole-arm") else {
            panic!("the whole-arm lab should open");
        };
        let muscle = session
            .description()
            .controls
            .iter()
            .position(|control| control.name == "muscle")
            .unwrap_or_default();
        assert_eq!(session.set_named("muscle", "triceps long"), Ok(()));
        let by_text = session.control_value(muscle);
        assert_eq!(session.set_named("muscle", "0"), Ok(()));
        assert_eq!(session.control_value(muscle), Some(0.0));
        assert_ne!(by_text, Some(0.0));
        assert!(matches!(
            session.set_named("muscle", "gluteus maximus"),
            Err(SettingError::NotAChoice { .. })
        ));
    }

    #[test]
    fn changing_a_restarting_control_restarts_the_run() {
        let mut session = force_lab();
        session.step();
        assert!(session.frame().time > 0.0);
        session.set_control(0, 6.0);
        assert_eq!(session.frame().time, 0.0);
        // Acceleration readout is force / mass = 6 / 2.
        let acceleration = session.frame().readouts.first().map(|r| r.value);
        assert_eq!(acceleration, Some(3.0));
    }

    #[test]
    fn a_lab_without_a_view_of_its_own_is_shown_through_its_description() {
        let session = force_lab();
        let (shown, described) = (session.view(), &session.description().camera);
        assert_eq!(shown.target, described.target);
        assert_eq!(shown.extent, described.extent);
    }

    #[test]
    fn the_whole_arm_asks_for_a_view_that_follows_its_pose() {
        let Ok(mut session) = Session::open("whole-arm") else {
            panic!("the whole-arm lab should open");
        };
        let before = *session.view();
        // Raising the arm forward moves the hand up and forward, and the
        // middle of the view with it.
        let raise = session
            .description()
            .controls
            .iter()
            .position(|control| control.name == "shoulder_flexion");
        assert!(raise.is_some());
        session.set_control(raise.unwrap_or_default(), 90.0);
        let after = *session.view();
        assert!(after.target[1] > before.target[1] + 0.05);
        assert_eq!(after.azimuth, before.azimuth);
    }

    #[test]
    fn every_registered_lab_opens_and_steps() {
        for name in biomech_labs::names() {
            let opened = Session::open(name);
            assert!(opened.is_ok(), "{name} should open");
            if let Ok(mut session) = opened {
                session.step();
                assert_eq!(session.error(), None, "{name} should step");
                assert_eq!(session.description().name, name);
            }
        }
    }
}
