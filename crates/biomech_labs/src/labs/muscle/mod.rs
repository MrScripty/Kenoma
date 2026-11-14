//! Labs for the one-dimensional muscle, tendon and ligament part of the book.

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
    // Leverage, load sharing and ligaments.
    "path-moment-arm",
    "wrapping",
    "load-sharing",
    "reach-task",
    "ligament-law",
    "ligament-restraint",
];

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    leverage_lab(name)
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
