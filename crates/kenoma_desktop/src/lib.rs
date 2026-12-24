//! Kenoma's native desktop application.
//!
//! The crate draws the laboratories defined in `biomech_labs` in a window
//! (egui through eframe) and renders their 3D scenes with wgpu. It contains
//! no physics: a lab describes its controls, readouts, scene and plots, and
//! this crate presents them.
//!
//! The modules, from the bottom up:
//!
//! - [`scene3d`] — the 3D viewport's renderer and camera. It depends only on
//!   wgpu and knows nothing about labs or egui, so the later arm workspace
//!   can use it unchanged.
//! - [`theme`] — colours by role for light and dark.
//! - [`lab_scene`] — converts a lab's scene items into `scene3d` drawables
//!   and text labels.
//! - [`session`] — one open lab and its run state (play, step, reset, controls).
//! - [`viewport`] — joins the above with egui: input, the rendered texture
//!   and the label overlay.
//! - [`plots`] — the lab's plots, drawn with `egui_plot`.
//! - [`replay`] — a player for recorded tissue runs (`.kenrun`, with their
//!   stress, `.kenstress`), drawn in the same viewport.
//! - [`workbench`] — the interface: lab list, viewport, controls, readouts,
//!   plots. It needs egui and a GPU device but no window.
//! - [`app`] — the eframe window that hosts the workbench, and the smoke run.
//! - [`gpu`], [`headless`] — a device without a window, and screenshots of
//!   the viewport or the whole workbench made with it.
//! - [`cli`] — the command line.
//! - [`fonts`] — egui's fonts with DejaVu Sans after them for the symbols
//!   they lack.

pub mod app;
pub mod cli;
pub mod dissect;
pub mod fonts;
pub mod gpu;
pub mod headless;
pub mod lab_scene;
pub mod plots;
pub mod replay;
pub mod scene3d;
pub mod session;
pub mod solver_choice;
mod system_theme;
pub mod theme;
pub mod viewport;
pub mod workbench;
