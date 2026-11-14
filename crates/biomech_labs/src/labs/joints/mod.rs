//! Labs for the part of the book on real joints: the elbow held together by
//! cartilage contact and ligaments.

mod elbow;
mod kit;
mod six_freedoms;

use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &["six-freedoms"];

fn boxed<L: Lab + 'static>(lab: Result<L, LabError>) -> Option<Result<Box<dyn Lab>, LabError>> {
    Some(lab.map(|lab| Box::new(lab) as Box<dyn Lab>))
}

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    match name {
        "six-freedoms" => boxed(six_freedoms::SixFreedomsLab::new()),
        _ => None,
    }
}
