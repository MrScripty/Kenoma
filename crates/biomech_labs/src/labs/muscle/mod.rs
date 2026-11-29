//! Labs for the one-dimensional muscle, tendon and ligament part of the book.

mod activation;
mod anatomy;
mod balance;
mod fibre_force;
mod fibre_load;
mod pennation;
mod sarcomere;
mod support;
mod tendon_stretch;
// Leverage, load sharing and ligaments.
mod arm26;
mod leverage_kit;
mod ligament_law;
mod ligament_restraint;
mod load_sharing;
mod moment_arm;
mod reach_task;
mod wrapping;
// Stage 1 and stage 2: one muscle on one arm, first with a tendon that cannot
// stretch, then with the tendon as a spring.
mod fixed_end_contraction;
mod muscle_on_bone_geometry;
mod muscle_on_bone_lift;
mod muscle_tendon_lift;
mod stage_arm;

use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &[
    "muscle-cross-section",
    "sarcomere",
    "fibre-load",
    "activation",
    "fibre-force",
    "pennation",
    // Stage 1: a muscle straight onto bone.
    "muscle-on-bone-geometry",
    "muscle-on-bone-lift",
    "tendon-stretch",
    "fibre-tendon-balance",
    // Stage 2: muscle, tendon, bone.
    "fixed-end-contraction",
    "muscle-tendon-lift",
    // Leverage, load sharing and ligaments.
    "path-moment-arm",
    "wrapping",
    "load-sharing",
    "reach-task",
    "ligament-law",
    "ligament-restraint",
];

fn boxed<L: Lab + 'static>(lab: Result<L, LabError>) -> Option<Result<Box<dyn Lab>, LabError>> {
    Some(lab.map(|lab| Box::new(lab) as Box<dyn Lab>))
}

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    match name {
        "muscle-cross-section" => boxed(anatomy::MuscleCrossSectionLab::new()),
        "sarcomere" => boxed(Ok(sarcomere::SarcomereLab::new())),
        "fibre-load" => boxed(Ok(fibre_load::FibreLoadLab::new())),
        "activation" => boxed(Ok(activation::ActivationLab::new())),
        "fibre-force" => boxed(fibre_force::FibreForceLab::new()),
        "pennation" => boxed(pennation::PennationLab::new()),
        "tendon-stretch" => boxed(Ok(tendon_stretch::TendonStretchLab::new())),
        "fibre-tendon-balance" => boxed(balance::BalanceLab::new()),
        // Stage 1: a muscle straight onto bone.
        "muscle-on-bone-geometry" => boxed(muscle_on_bone_geometry::MuscleOnBoneGeometryLab::new()),
        "muscle-on-bone-lift" => boxed(muscle_on_bone_lift::MuscleOnBoneLiftLab::new()),
        // Stage 2: muscle, tendon, bone.
        "fixed-end-contraction" => boxed(fixed_end_contraction::FixedEndContractionLab::new()),
        "muscle-tendon-lift" => boxed(muscle_tendon_lift::MuscleTendonLiftLab::new()),
        _ => leverage_lab(name),
    }
}

/// The labs of the chapters on leverage, load sharing and ligaments.
fn leverage_lab(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    let lab: Box<dyn Lab> = match name {
        "path-moment-arm" => Box::new(moment_arm::PathMomentArmLab::new()),
        "wrapping" => Box::new(wrapping::WrappingLab::new()),
        "load-sharing" => Box::new(load_sharing::LoadSharingLab::new()),
        "reach-task" => {
            return Some(reach_task::ReachTaskLab::new().map(|lab| Box::new(lab) as Box<dyn Lab>))
        }
        "ligament-law" => Box::new(ligament_law::LigamentLawLab::new()),
        "ligament-restraint" => Box::new(ligament_restraint::LigamentRestraintLab::new()),
        _ => return None,
    };
    Some(Ok(lab))
}
