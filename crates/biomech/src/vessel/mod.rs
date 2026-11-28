//! The arm's arteries as pressurised rods that can buckle (R18b,
//! `docs/plans/accurate-arm-baseline/reports/r18b-vessels.md`, section 6
//! step 3; plan and status in `reports/vessels-round2.md`).
//!
//! - [`wall`]: the calibrated fibre law (GOH, `jadidi2021`) of a thin tube,
//!   its inflation by the lumen pressure, and the effective axial force
//!   that pressure leaves the tube with.
//! - [`hydrostatic`]: the pressure in the arm's vessels by height, 0.77 mmHg
//!   per centimetre below the heart (`trudnowski1974`).
//! - [`rod`]: the rod itself, tied at its branch points, sliding within a
//!   channel, and folding with self-contact once the joint takes up its
//!   slack.
//!
//! Nothing here is connected to the arm model yet: the arteries' rest
//! geometry is `models/atlas/bodyparts3d/vessels_interim/centrelines.json`
//! and their ties are its junctions; the veins are compressible channels
//! in the tissue volume, not rods.

pub mod hydrostatic;
pub mod rod;
pub mod wall;
