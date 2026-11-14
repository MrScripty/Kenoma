//! Labs for the whole arm: the model built from the anatomy atlas, drawn
//! with its bones and every muscle the model file contains.

mod bones;
mod elbow_strength;
mod measured;
mod support;
mod weight_curl;
mod whole_arm;

use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &["whole-arm", "elbow-strength", "weight-curl"];

fn boxed<L: Lab + 'static>(lab: Result<L, LabError>) -> Option<Result<Box<dyn Lab>, LabError>> {
    Some(lab.map(|lab| Box::new(lab) as Box<dyn Lab>))
}

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    match name {
        "whole-arm" => boxed(whole_arm::WholeArmLab::new()),
        "elbow-strength" => boxed(elbow_strength::ElbowStrengthLab::new()),
        "weight-curl" => boxed(weight_curl::WeightCurlLab::new()),
        _ => None,
    }
}
