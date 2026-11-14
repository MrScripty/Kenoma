//! Labs for the mathematics toolkit part of the book.

use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &[];

pub(crate) fn create(_name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    None
}
