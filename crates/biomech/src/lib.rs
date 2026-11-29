//! Musculoskeletal mechanics in SI units (metre, kilogram, second, radian).
//!
//! The crate has no I/O, windowing or browser dependency. The desktop
//! application and the book's WebAssembly labs are thin front ends over it.

// Element access on vectors and matrices is the basic operation of numerical
// mechanics, and clippy's lint also fires on nalgebra's checked `Index`
// implementations. Sizes are validated with typed errors where data enters
// the crate; inside it an out-of-range index is a programming error.
#![allow(clippy::indexing_slicing)]

pub mod anthropometry;
pub mod bone;
pub mod control;
pub mod convergence;
pub mod descent;
pub mod drive;
pub mod fit;
pub mod geometry;
pub mod inertia;
pub mod integrate;
pub mod interfaces;
pub mod joint;
pub mod ligament;
pub mod model;
pub mod multibody;
pub mod muscle;
pub mod path;
pub mod plane;
pub mod rotation;
pub mod shape;
pub mod sheath_friction;
pub mod spatial;
pub mod task;
pub mod tissue;
pub mod vessel;
pub mod wrap;
