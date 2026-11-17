//! Labs for the whole arm: the model built from the anatomy atlas, drawn
//! with its bones and every muscle the model file contains.

mod bones;
mod elbow_strength;
mod fit_to_person;
mod joint_levers;
mod measured;
mod strength;
mod support;
mod weight_curl;
mod whole_arm;

use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &[
    "whole-arm",
    "elbow-strength",
    "weight-curl",
    "joint-levers",
    "fit-to-person",
];

/// The bone surfaces the arm labs draw, each with the name of the body that
/// carries it (see [`bones`]).
pub(crate) fn bone_surfaces(
    arm: &biomech_arm::Arm,
) -> Result<Vec<(String, crate::view::MeshAsset)>, LabError> {
    Ok(bones::Bones::load(arm)?.into_surfaces())
}

fn boxed<L: Lab + 'static>(lab: Result<L, LabError>) -> Option<Result<Box<dyn Lab>, LabError>> {
    Some(lab.map(|lab| Box::new(lab) as Box<dyn Lab>))
}

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    match name {
        "whole-arm" => boxed(whole_arm::WholeArmLab::new()),
        "elbow-strength" => boxed(elbow_strength::ElbowStrengthLab::new()),
        "weight-curl" => boxed(weight_curl::WeightCurlLab::new()),
        "joint-levers" => boxed(joint_levers::JointLeversLab::new()),
        "fit-to-person" => boxed(fit_to_person::FitToPersonLab::new()),
        _ => None,
    }
}
