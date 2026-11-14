//! Labs for the rigid-mechanics part of the book.

mod force;
mod time_stepping;

use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &["force", "time-stepping"];

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    match name {
        "force" => Some(Ok(Box::new(force::ForceLab::new()))),
        "time-stepping" => {
            Some(time_stepping::TimeSteppingLab::new().map(|lab| Box::new(lab) as Box<dyn Lab>))
        }
        _ => None,
    }
}
