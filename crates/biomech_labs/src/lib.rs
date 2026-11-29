//! Teaching laboratories.
//!
//! A lab owns one small physical model and describes, without reference to any
//! renderer, what a reader can change (controls), what the model reports
//! (readouts, a 3D scene, plots) and which published values the result should
//! be compared with. The book's browser viewer and the desktop application
//! both draw these descriptions.

// See the `biomech` crate root: element access is the basic numeric operation.
#![allow(clippy::indexing_slicing)]

mod labs;
pub mod view;

use view::{Camera, Description, Frame, MeshAsset};

/// Why a lab rejected a request.
#[derive(Debug, thiserror::Error, PartialEq)]
pub enum LabError {
    #[error("there is no lab named `{0}`")]
    UnknownLab(String),
    #[error("this lab has no control named `{0}`")]
    UnknownControl(String),
    #[error("control `{name}` accepts values from {min} to {max}; received {value}")]
    OutOfRange {
        name: String,
        value: f64,
        min: f64,
        max: f64,
    },
    #[error("the model could not advance: {0}")]
    Model(String),
}

/// One interactive laboratory.
pub trait Lab {
    /// What the lab is, and the controls, plots and sources it offers.
    fn describe(&self) -> Description;
    /// The surfaces the lab's scene places by name (see [`MeshAsset`]). They
    /// belong to the lab's description and do not change while it runs, so a
    /// front end asks for them once. Most labs have none.
    fn assets(&self) -> Vec<MeshAsset> {
        Vec::new()
    }
    /// The view the scene should be shown in now, when the description's
    /// camera would not do: a lab whose scene moves about, such as a whole
    /// limb in any pose, asks its viewers to keep it in view. A viewer moves
    /// smoothly towards this view, keeps whatever the reader has turned or
    /// zoomed, and returns to it on "Reset view". `None`, which most labs
    /// give, keeps the description's camera.
    fn view(&self) -> Option<Camera> {
        None
    }
    /// Tells the lab how wide its 3D view is drawn, in the viewer's pixels
    /// (CSS pixels in the browser, logical pixels on the desktop). Labels are
    /// as many pixels high in a view of any size, so a lab whose scene is
    /// mostly text, such as a chart, may lay it out again for a narrow view
    /// and ask for a view of another shape through [`Lab::view`]. Viewers
    /// call it before the first frame and whenever the width changes. Most
    /// labs draw the same scene at any width and ignore it.
    fn set_view_width(&mut self, _pixels: f64) {}
    /// Changes one control. The model keeps its current time and state unless
    /// the control's description says that changing it restarts the experiment.
    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError>;
    /// Returns the model to its initial state, keeping the control values.
    fn reset(&mut self);
    /// Advances simulated time.
    fn advance(&mut self, seconds: f64) -> Result<(), LabError>;
    /// The current time, readouts, scene and plot data.
    fn frame(&self) -> Frame;
}

/// Names of every available lab, in book order.
pub fn names() -> Vec<&'static str> {
    labs::names()
}

/// Creates a lab in its default state.
pub fn create(name: &str) -> Result<Box<dyn Lab>, LabError> {
    labs::create(name)
}

/// The bone surfaces the arm labs draw for `arm` (at its atlas size), each
/// with the name of the body that carries it. Each surface is in its body's
/// frame: origin at the body's joint centre, axes parallel to the world's in
/// the atlas pose. A viewer of a recorded run places them with the
/// skeleton's kinematics, as the labs do.
pub fn arm_bone_surfaces(arm: &biomech_arm::Arm) -> Result<Vec<(String, MeshAsset)>, LabError> {
    labs::bone_surfaces(arm)
}
