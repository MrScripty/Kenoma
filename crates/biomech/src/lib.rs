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
pub mod inertia;
pub mod integrate;
pub mod multibody;
pub mod rotation;
pub mod spatial;
