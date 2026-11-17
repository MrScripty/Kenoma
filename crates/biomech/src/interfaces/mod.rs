//! Small two-dimensional models of the interfaces between bodies, for the
//! book's part "Surfaces, sheets and tendons": how two surfaces in contact
//! are tested against each other, how neighbouring bodies are joined or
//! slide, and how a barrier keeps surfaces from crossing.
//!
//! Every model here is a few hundred unknowns of linear (small-strain)
//! elasticity on bilinear quadrilaterals ([`plane`]), so that one solve
//! takes milliseconds and a laboratory can repeat it as the reader drags a
//! control. The tissue arm itself (`crate::tissue`) is three-dimensional
//! and nonlinear; these models isolate one property of an interface each,
//! where an exact answer is known.
//!
//! - [`plane`]: plane elasticity on quadrilaterals and a banded solver.
//! - [`patch_test`]: two blocks on non-matching meshes pressed together,
//!   with four ways of testing one surface against the other.
//! - [`strips`]: two strips side by side, joined by an interface law.
//! - [`barrier`]: the barrier of incremental potential contact, the time
//!   of impact of a straight path, and a block pressed onto a table by a
//!   penalty, an augmented Lagrangian or the barrier.

// `!(x > 0.0)` is written on purpose throughout: it rejects a NaN as well
// as a value that is not positive, which `x <= 0.0` would let through.
#![allow(clippy::neg_cmp_op_on_partial_ord)]

pub mod barrier;
pub mod patch_test;
pub mod plane;
pub mod strips;
