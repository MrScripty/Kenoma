//! Labs for the one-dimensional muscle, tendon and ligament part of the book.

mod activation;
mod balance;
mod fibre_force;
mod fibre_load;
mod pennation;
mod sarcomere;
mod support;
mod tendon_stretch;

use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &[
    "sarcomere",
    "fibre-load",
    "activation",
    "fibre-force",
    "pennation",
    "tendon-stretch",
    "fibre-tendon-balance",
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
        _ => None,
    }
}
