//! Muscle shapes built from a few numbers, and the coordinates and meshes
//! that come with them.
//!
//! The atlas gives each muscle as thousands of triangle corners. A muscle
//! can instead be described by a handful of named numbers: a line along it,
//! and at each place on that line a cross-section whose outline is a short
//! Fourier series. This module builds such shapes and what they make
//! possible:
//!
//! - [`fourier`]: one cross-section as a radius that varies round a centre,
//!   `r(θ) = a₀ + Σ (aₖ cos kθ + bₖ sin kθ)`, its area in closed form, and
//!   its least-squares fit to equally spaced radii.
//! - [`spline`]: clamped cubic B-splines, which carry each number of the
//!   section smoothly along the muscle, and their least-squares fit.
//! - [`sweep`]: a closed surface cut into sections square to a straight
//!   axis, the swept shape fitted to them, its volume by Cavalieri's rule,
//!   its error, and its surface.
//! - [`map`]: a muscle as a map from the unit cube, fibre templates drawn in
//!   the cube and pushed forward through the map's Jacobian.
//! - [`hex`]: conforming meshes of eight-cornered bricks that follow a swept
//!   muscle (an O-grid, or the polar grid that shrinks to the axis), and the
//!   quality of each brick judged by its Jacobian, with the Bernstein test
//!   that certifies a positive Jacobian everywhere in a brick.
//!
//! Lengths are in metres and angles in radians. The section frame is the
//! plane square to the x axis, with the angle θ measured from +y towards +z.

pub mod fourier;
pub mod hex;
pub mod map;
pub mod spline;
pub mod sweep;

/// Why a shape could not be built or fitted.
#[derive(Clone, Debug, thiserror::Error, PartialEq)]
pub enum ShapeError {
    #[error("{rays} radii cannot carry {harmonics} harmonics: more than twice as many are needed")]
    TooFewRays { rays: usize, harmonics: usize },
    #[error("a clamped cubic spline needs at least 4 control points; {0} were asked for")]
    TooFewControls(usize),
    #[error("{samples} samples cannot fix {controls} control points")]
    TooFewSamples { samples: usize, controls: usize },
    #[error("a value that must be finite is not: {0}")]
    NotFinite(&'static str),
    #[error("the surface has no extent along the axis")]
    NoLength,
    #[error("the section at {at:.4} m has no outline")]
    EmptySection { at: f64 },
    #[error("a mesh needs at least {needed} {what}; {given} were asked for")]
    TooFewCells {
        what: &'static str,
        needed: usize,
        given: usize,
    },
    #[error("the geometry failed: {0}")]
    Geometry(String),
}
