//! Labs for the part of the book on surfaces, sheets and tendons: how the
//! surfaces of bodies are sampled, how they touch, how they are joined or
//! slide, and how they are kept from crossing.

mod barrier_table;
mod contact_patch;
mod remesh;
mod sliding_strips;

use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &[
    // Even triangles.
    "remesh",
    // Surfaces that touch everywhere.
    "contact-patch-test",
    // Stuck, sliding, or free to part.
    "sliding-subtendons",
    // Barriers that never let surfaces cross.
    "penalty-augmented-barrier",
];

fn boxed<L: Lab + 'static>(lab: Result<L, LabError>) -> Option<Result<Box<dyn Lab>, LabError>> {
    Some(lab.map(|lab| Box::new(lab) as Box<dyn Lab>))
}

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    match name {
        "remesh" => boxed(remesh::RemeshLab::new()),
        "contact-patch-test" => boxed(Ok(contact_patch::ContactPatchLab::new())),
        "sliding-subtendons" => boxed(sliding_strips::SlidingStripsLab::new()),
        "penalty-augmented-barrier" => boxed(Ok(barrier_table::BarrierTableLab::new())),
        _ => None,
    }
}
