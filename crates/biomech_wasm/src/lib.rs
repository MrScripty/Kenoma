//! WebAssembly bindings for the laboratories.
//!
//! The browser viewer creates a [`LabHandle`] by name and exchanges JSON text
//! with it. All physics stays in Rust; the viewer only draws.

use biomech_labs::{Lab, LabError};
use wasm_bindgen::prelude::*;

fn js_error(error: LabError) -> JsError {
    JsError::new(&error.to_string())
}

fn to_json<T: serde::Serialize>(value: &T) -> Result<String, JsError> {
    serde_json::to_string(value).map_err(|error| JsError::new(&error.to_string()))
}

/// JSON array of the available lab names, in book order.
#[wasm_bindgen]
pub fn lab_names() -> Result<String, JsError> {
    to_json(&biomech_labs::names())
}

/// One running laboratory.
#[wasm_bindgen]
pub struct LabHandle {
    lab: Box<dyn Lab>,
}

#[wasm_bindgen]
impl LabHandle {
    #[wasm_bindgen(constructor)]
    pub fn new(name: &str) -> Result<LabHandle, JsError> {
        Ok(Self {
            lab: biomech_labs::create(name).map_err(js_error)?,
        })
    }

    /// JSON description: title, controls, plots, sources and camera.
    pub fn describe(&self) -> Result<String, JsError> {
        to_json(&self.lab.describe())
    }

    /// JSON array of the surfaces the scene places by name: each has a
    /// `name`, `vertices` (metres, in the asset's own frame) and `triangles`.
    /// They do not change while the lab runs, so the viewer reads them once.
    pub fn assets(&self) -> Result<String, JsError> {
        to_json(&self.lab.assets())
    }

    /// JSON camera that fits the scene as it is now, or `null` when the
    /// description's camera is the one to use. The viewer follows it.
    pub fn view(&self) -> Result<String, JsError> {
        to_json(&self.lab.view())
    }

    /// Says how wide, in CSS pixels, the 3D view is drawn; a lab may lay
    /// out its scene again and ask for another view (see `Lab::set_view_width`).
    pub fn set_view_width(&mut self, pixels: f64) {
        self.lab.set_view_width(pixels);
    }

    pub fn set(&mut self, control: &str, value: f64) -> Result<(), JsError> {
        self.lab.set(control, value).map_err(js_error)
    }

    pub fn reset(&mut self) {
        self.lab.reset();
    }

    pub fn advance(&mut self, seconds: f64) -> Result<(), JsError> {
        self.lab.advance(seconds).map_err(js_error)
    }

    /// JSON frame: time, readouts, scene items, plot data and any notice.
    pub fn frame(&self) -> Result<String, JsError> {
        to_json(&self.lab.frame())
    }
}
