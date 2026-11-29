//! A player for recorded tissue runs.
//!
//! A run of the tissue arm writes a recording (`.kenrun`, through
//! `TISSUE_RECORDING_OUT`) and, when asked, its internal stress beside it
//! (`.kenstress`, through `TISSUE_STRESS_OUT`). The player opens both,
//! places the bones from the recorded joint angles, and shows the run frame
//! by frame: play, pause, speed, scrub and step; the joint angle, its
//! target and the tissue's joint moment; each muscle's activation and pull;
//! the bones and the deformed muscle surfaces in an orbiting view, each
//! muscle shown or hidden, see-through, cut open by a plane; the muscles
//! coloured by a stress quantity with a colour bar in its unit, and the
//! value under the pointer.
//!
//! - [`run`] — reading and checking the files; everything a frame needs.
//! - [`stress`] — the stress values and their colour scales.
//! - [`playback`] — which frame is shown and how it moves on.
//! - [`geometry`] — the cut plane and finding the point under the pointer.
//! - [`player`] — the interface.
//! - [`section`] — cutting a closed surface exactly at the cut plane and
//!   filling the cut face.
//! - [`inside`] — the stress inside the bodies (stress file version 3): the
//!   values a cut face shows, recovered or raw.
//! - [`open`] — the dialog that chooses the files, drawn in the window;
//!   `native_dialog` — the desktop's own, beside it.

pub mod geometry;
pub mod inside;
#[cfg(not(target_arch = "wasm32"))]
pub mod native_dialog;
pub mod open;
pub mod playback;
pub mod player;
pub mod run;
pub mod section;
pub mod stress;

pub use open::{DialogOutcome, OpenDialog};
pub use player::ReplayPlayer;
pub use run::{ReplayError, ReplayRun};
