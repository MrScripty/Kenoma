//! Labs for the one-dimensional muscle, tendon and ligament part of the book.

mod activation;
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

use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &[
    "sarcomere",
    "fibre-load",
    "activation",
    "fibre-force",
    "pennation",
    "tendon-stretch",
    "fibre-tendon-balance",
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
        "sarcomere" => boxed(Ok(sarcomere::SarcomereLab::new())),
        "fibre-load" => boxed(Ok(fibre_load::FibreLoadLab::new())),
        "activation" => boxed(Ok(activation::ActivationLab::new())),
        "fibre-force" => boxed(fibre_force::FibreForceLab::new()),
        "pennation" => boxed(pennation::PennationLab::new()),
        "tendon-stretch" => boxed(Ok(tendon_stretch::TendonStretchLab::new())),
        "fibre-tendon-balance" => boxed(balance::BalanceLab::new()),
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
