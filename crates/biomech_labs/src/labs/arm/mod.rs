//! Labs for the whole arm: the model built from the anatomy atlas, drawn
//! with its bones and every muscle the model file contains.

mod beside_the_bodies;
mod bone_bending;
mod bones;
mod elbow_set_sizes;
mod elbow_strength;
mod figure;
mod fit_to_person;
mod grasp;
mod held_tendons;
mod joint_levers;
mod measured;
mod nerve_bed;
mod shoulder_girdle;
mod strength;
mod support;
mod two_row_wrist;
mod vein_tube_law;
mod weight_curl;
mod whole_arm;
mod wrist_strength;

use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &[
    "whole-arm",
    "elbow-set-sizes",
    "elbow-strength",
    "weight-curl",
    "joint-levers",
    "fit-to-person",
    "held-tendons",
    "two-row-wrist",
    "wrist-strength",
    "grasp",
    "shoulder-girdle",
    "bone-bending",
    "beside-the-bodies",
    "nerve-bed",
    "vein-tube-law",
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
        "elbow-set-sizes" => boxed(elbow_set_sizes::ElbowSetSizesLab::new()),
        "elbow-strength" => boxed(elbow_strength::ElbowStrengthLab::new()),
        "weight-curl" => boxed(weight_curl::WeightCurlLab::new()),
        "joint-levers" => boxed(joint_levers::JointLeversLab::new()),
        "fit-to-person" => boxed(fit_to_person::FitToPersonLab::new()),
        "held-tendons" => boxed(held_tendons::HeldTendonsLab::new()),
        "two-row-wrist" => boxed(two_row_wrist::TwoRowWristLab::new()),
        "wrist-strength" => boxed(wrist_strength::WristStrengthLab::new()),
        "grasp" => boxed(grasp::GraspLab::new()),
        "shoulder-girdle" => boxed(shoulder_girdle::ShoulderGirdleLab::new()),
        "bone-bending" => boxed(bone_bending::BoneBendingLab::new()),
        "beside-the-bodies" => boxed(beside_the_bodies::BesideTheBodiesLab::new()),
        "nerve-bed" => boxed(nerve_bed::NerveBedLab::new()),
        "vein-tube-law" => boxed(Ok(vein_tube_law::VeinTubeLawLab::new())),
        _ => None,
    }
}
