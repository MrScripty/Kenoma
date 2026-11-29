//! The arm's blood vessels: arteries as pressurised rods that can buckle
//! (R18b, `docs/plans/accurate-arm-baseline/reports/r18b-vessels.md`,
//! section 6 step 3; plan and status in `reports/vessels-round2.md`), and
//! veins as compressible channels (section 6 step 2; `reports/vessels-round3.md`).
//!
//! - [`wall`]: the calibrated fibre law (GOH, `jadidi2021`) of a thin tube,
//!   its inflation by the lumen pressure, and the effective axial force
//!   that pressure leaves the tube with.
//! - [`hydrostatic`]: the pressure in the arm's vessels by height, 0.77 mmHg
//!   per centimetre below the heart (`trudnowski1974`).
//! - [`rod`]: the rod itself, tied at its branch points, sliding within a
//!   channel, and folding with self-contact once the joint takes up its
//!   slack.
//! - [`tube_law`]: a vein's lumen against its transmural pressure, measured
//!   in the brachial vein (`oue2017`) through distension, Shapiro's buckled
//!   tube through collapse.
//! - [`channel`]: a deep vein as a line of stations whose lumen follows the
//!   tube law at the venous pressure (posture, the blood column) less the
//!   tissue's pressure outside; coupled to the tissue one way in
//!   `biomech_arm::veins`.
//!
//! The arteries' rods are not connected to the arm model yet: their rest
//! geometry is `models/atlas/bodyparts3d/vessels_interim/centrelines.json`
//! and their ties are its junctions.

pub mod channel;
pub mod hydrostatic;
pub mod rod;
pub mod tube_law;
pub mod wall;
