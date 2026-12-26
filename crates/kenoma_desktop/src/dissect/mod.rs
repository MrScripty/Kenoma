//! The dissection view: every surface of the arm the project has, to be
//! taken apart by hand and put back.
//!
//! - [`catalogue`] — the structures: their shapes, names and where each
//!   comes from, and for a muscle what the model knows of it.
//! - [`peel`] — the order in which structures can be lifted off from the
//!   outside inwards, worked out from their shapes alone.
//! - [`motion`] — how each structure is carried when the joints move.
//! - [`arrangement`] — what has been removed, made see-through, moved,
//!   spread or cut, with undo and redo.
//! - [`view`] — the interface and the 3D view.
//!
//! The view shows the anatomy in the atlas's pose, or with its joints moved as
//! the model moves them; it runs no simulation. The numbers it shows are read
//! from the model's files and computed by `biomech_arm`, never kept here.

pub mod arrangement;
mod ball;
pub mod catalogue;
mod drape;
mod film;
pub mod motion;
pub mod near;
pub mod peel;
mod seat;
pub mod view;

pub use catalogue::{Catalogue, CatalogueError};
pub use view::{Anatomy, Dissection, DissectionError};
