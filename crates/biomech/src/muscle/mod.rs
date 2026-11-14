//! Hill-type muscle–tendon actuator.
//!
//! The formulation is that of De Groote, Kinney, Rao & Fregly (2016),
//! *Ann. Biomed. Eng.* 44:2922–2936, in the corrected form implemented as
//! `DeGrooteFregly2016Muscle` in OpenSim 4.6: every curve is a smooth closed
//! form, which suits both the equilibrium solves here and the continuum fibre
//! law built on the same curves. The corrections relative to the paper's
//! supplement (a squared denominator in the active force–length curve,
//! full-precision coefficients, a passive curve shifted to stay non-negative,
//! and a tendon curve that is zero at slack length) are listed with their
//! evidence in `reference/muscle-models/degroote2016.md`.
//!
//! Lengths are normalised as in the source: fibre length by the optimal fibre
//! length, tendon length by the tendon slack length, fibre velocity by the
//! maximum shortening velocity (positive when lengthening), and forces by the
//! maximum isometric force.

pub mod activation;
pub mod curves;
pub mod derived;
pub mod unit;
