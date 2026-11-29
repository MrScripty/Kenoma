//! Labs for the part of the book on real joints: the elbow held together by
//! cartilage contact and ligaments.

mod ball;
mod cartilage_contact;
mod circle_fit;
mod elbow;
mod joint_balance;
pub(crate) mod kit;
mod ligament_bundles;
mod newton_balance;
mod real_elbow;
mod six_freedoms;
mod surface_fit;
mod weighted_fit;

use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &[
    // What holds a joint together.
    "six-freedoms",
    // Joint surfaces: fitting shapes to bone.
    "circle-fit",
    "joint-surface-fit",
    // Cartilage in contact.
    "cartilage-contact",
    // Ligaments between real bones.
    "ligament-bundles",
    // Finding the pose where every force balances.
    "newton-balance",
    "joint-balance",
    // Stage 4: the real elbow.
    "real-elbow",
    // Fitting bones to CT scans.
    "weighted-fit",
];

fn boxed<L: Lab + 'static>(lab: Result<L, LabError>) -> Option<Result<Box<dyn Lab>, LabError>> {
    Some(lab.map(|lab| Box::new(lab) as Box<dyn Lab>))
}

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    match name {
        "six-freedoms" => boxed(six_freedoms::SixFreedomsLab::new()),
        "circle-fit" => boxed(Ok(circle_fit::CircleFitLab::new())),
        "joint-surface-fit" => boxed(surface_fit::SurfaceFitLab::new()),
        "cartilage-contact" => boxed(Ok(cartilage_contact::CartilageContactLab::new())),
        "ligament-bundles" => boxed(ligament_bundles::LigamentBundlesLab::new()),
        "newton-balance" => boxed(newton_balance::NewtonBalanceLab::new()),
        "joint-balance" => boxed(joint_balance::JointBalanceLab::new()),
        "real-elbow" => boxed(real_elbow::RealElbowLab::new()),
        "weighted-fit" => boxed(Ok(weighted_fit::WeightedFitLab::new())),
        _ => None,
    }
}
