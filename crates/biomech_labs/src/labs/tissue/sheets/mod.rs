//! Labs for the sheets and tendons of the part "Surfaces, sheets and
//! tendons": a sleeve of membrane round a pressed body, a thin sheet of
//! bricks that locks, and the stress across a fibre-reinforced strip
//! against a rod's beam theory. They live under the tissue labs so that they
//! can build their bodies with the same block of bricks.

pub(crate) mod saint_venant;
pub(crate) mod sleeve;
pub(crate) mod thin_brick;

use crate::{Lab, LabError};

pub(crate) const NAMES: &[&str] = &[
    "pressed-sleeve",
    "thin-brick-locking",
    "saint-venant-tendon",
];

pub(crate) fn create(name: &str) -> Option<Result<Box<dyn Lab>, LabError>> {
    fn boxed<L: Lab + 'static>(lab: Result<L, LabError>) -> Result<Box<dyn Lab>, LabError> {
        lab.map(|lab| Box::new(lab) as Box<dyn Lab>)
    }
    match name {
        "pressed-sleeve" => Some(boxed(sleeve::SleeveLab::new())),
        "thin-brick-locking" => Some(boxed(thin_brick::ThinBrickLab::new())),
        "saint-venant-tendon" => Some(boxed(saint_venant::SaintVenantLab::new())),
        _ => None,
    }
}
