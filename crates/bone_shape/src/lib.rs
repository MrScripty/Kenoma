//! Statistical shape models of the long bones of the arm, built from
//! subjects' segmented surfaces (own-mesh stage 2,
//! `docs/plans/accurate-arm-baseline/reports/ownmesh-stage2.md`).
//!
//! - [`ply`]: the binary PLY surfaces stage 1 writes and this crate writes.
//! - [`fit`]: a template surface fitted to each subject by non-rigid
//!   registration held to landmarks, which gives every subject the
//!   template's vertices in correspondence (and its genus-0 topology).
//! - [`procrustes`]: alignment, and generalised Procrustes analysis with
//!   size kept or removed.
//! - [`pca`]: principal components, and the compactness, leave-one-out
//!   generalisation and specificity that justify how many modes are kept.
//! - [`rng`]: a seeded generator for the sampled measure.
//!
//! The binary `bone_shape` runs the whole build on the MULTIS donors and
//! writes the mean shapes and modes (`models/imaging/multis-invitro/shape/`).
//! Nothing here touches the simulation model.

// Mesh and matrix code indexes arrays by indices taken from the same
// meshes and matrices (triangle corners, vertex numbers, rows); every index
// is checked when the mesh is built (`TriangleMesh::new`) or comes from a
// range over the array itself, as in the `biomech` crate.
#![allow(clippy::indexing_slicing)]

pub mod fit;
pub mod pca;
pub mod ply;
pub mod procrustes;
pub mod rng;
