//! Labs for the one-dimensional muscle, tendon and ligament part of the book.

// Stage 1 and stage 2: one muscle on one arm, first with a tendon that cannot
// stretch, then with the tendon as a spring.
mod fixed_end_contraction;
mod muscle_on_bone_geometry;
mod muscle_on_bone_lift;
mod muscle_tendon_lift;
mod stage_arm;

use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &[
    // Stage 1: a muscle straight onto bone.
    "muscle-on-bone-geometry",
    "muscle-on-bone-lift",
    // Stage 2: muscle, tendon, bone.
    "fixed-end-contraction",
    "muscle-tendon-lift",
];

fn boxed<L: Lab + 'static>(lab: Result<L, LabError>) -> Result<Box<dyn Lab>, LabError> {
    lab.map(|lab| Box::new(lab) as Box<dyn Lab>)
}

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    Some(match name {
        // Stage 1: a muscle straight onto bone.
        "muscle-on-bone-geometry" => boxed(muscle_on_bone_geometry::MuscleOnBoneGeometryLab::new()),
        "muscle-on-bone-lift" => boxed(muscle_on_bone_lift::MuscleOnBoneLiftLab::new()),
        // Stage 2: muscle, tendon, bone.
        "fixed-end-contraction" => boxed(fixed_end_contraction::FixedEndContractionLab::new()),
        "muscle-tendon-lift" => boxed(muscle_tendon_lift::MuscleTendonLiftLab::new()),
        _ => return None,
    })
}
