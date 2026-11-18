//! Lines of the glenohumeral capsule (shoulder round 1; report R18c
//! section 2.4): passive bands from the glenoid's rim to the humerus that
//! are slack in the middle of the joint's range and pull at its ends.
//!
//! A line is a path like a muscle's, over the head of the humerus. Its
//! tension follows either the Veronda–Westmann law fitted to capsule tissue
//! (`voycheck2010`, `rainis2012`), stretched along the line over a stated
//! cross-section, or a measured structural stiffness past a toe region
//! (`boardman1996`, by the ligament law of [`biomech::ligament`]). The
//! capsule is a sheet, not bands (`moore2010`): six lines are the
//! one-dimensional stand-in R18c proposes for the end-range restraint, not a
//! model of its strain field.

use biomech::joint::{ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState};
use biomech::ligament::LigamentLaw;
use biomech::path::MusclePath;
use nalgebra::Vector6;

use crate::definition::CapsuleLaw;

/// Tension (N) and stored energy (J) of a Veronda–Westmann line of
/// zero-load length `l0` (m) at length `l` (m), stretched uniaxially as an
/// incompressible solid: with stretch `λ`, `Ĩ₁ = λ² + 2/λ`, `Ĩ₂ = 2λ + 1/λ²`
/// and nominal stress `dW/dλ`.
///
/// Past [`FITTED_STRETCH`], the stretch to which the coefficients were
/// fitted, the stress goes on rising at the slope it has there: the
/// exponential is not extrapolated beyond the data (the tissue fails at 13
/// to 15 per cent strain, `mcmahon1999`, abstract).
pub fn veronda_westmann(c1: f64, c2: f64, area: f64, l0: f64, l: f64) -> (f64, f64) {
    let lambda = l / l0;
    if lambda <= 1.0 {
        return (0.0, 0.0);
    }
    let at = |lambda: f64| {
        let i1 = lambda * lambda + 2.0 / lambda;
        let i2 = 2.0 * lambda + 1.0 / (lambda * lambda);
        let d1 = 2.0 * lambda - 2.0 / (lambda * lambda);
        let dd1 = 2.0 + 4.0 / lambda.powi(3);
        let growth = (c2 * (i1 - 3.0)).exp();
        let energy = c1 * (growth - 1.0) - 0.5 * c1 * c2 * (i2 - 3.0);
        let stress = c1 * c2 * growth * d1 - 0.5 * c1 * c2 * (2.0 - 2.0 / lambda.powi(3));
        let slope = c1 * c2 * growth * (c2 * d1 * d1 + dd1) - 3.0 * c1 * c2 / lambda.powi(4);
        (energy, stress, slope)
    };
    if lambda <= FITTED_STRETCH {
        let (energy, stress, _) = at(lambda);
        return (area * stress, area * l0 * energy);
    }
    let (energy, stress, slope) = at(FITTED_STRETCH);
    let beyond = lambda - FITTED_STRETCH;
    (
        area * (stress + slope * beyond),
        area * l0 * (energy + stress * beyond + 0.5 * slope * beyond * beyond),
    )
}

/// The stretch to which the capsule's Veronda–Westmann coefficients were
/// fitted: uniaxial tests to about 15 per cent (`voycheck2010`).
pub const FITTED_STRETCH: f64 = 1.15;

/// One line of the capsule as a force element.
#[derive(Clone, Debug)]
pub struct CapsuleLine {
    pub name: String,
    pub path: MusclePath,
    pub zero_load_length: f64,
    pub law: CapsuleLaw,
}

impl CapsuleLine {
    /// Tension (N) and stored energy (J) at path length `length` (m).
    pub fn tension(&self, length: f64) -> (f64, f64) {
        match self.law {
            CapsuleLaw::VerondaWestmann { c1, c2, area } => {
                veronda_westmann(c1, c2, area, self.zero_load_length, length)
            }
            CapsuleLaw::Linear {
                stiffness,
                toe_strain,
            } => {
                let state = LigamentLaw::from_linear_stiffness(
                    self.zero_load_length,
                    stiffness,
                    toe_strain,
                )
                .state(length);
                (state.force, state.energy)
            }
        }
    }
}

impl ForceElement for CapsuleLine {
    fn name(&self) -> &str {
        &self.name
    }

    fn kind(&self) -> ElementKind {
        ElementKind::Ligament
    }

    fn apply(
        &self,
        state: &SkeletonState<'_>,
        forces: &mut [Vector6<f64>],
    ) -> Result<ElementLoad, ElementError> {
        let pull = self
            .path
            .unit_tension_forces(state.skeleton, state.kinematics)
            .map_err(|source| ElementError::Path {
                element: self.name.clone(),
                source,
            })?;
        let (tension, energy) = self.tension(pull.length);
        if tension > 0.0 {
            for (total, per_unit) in forces.iter_mut().zip(&pull.forces) {
                *total += per_unit * tension;
            }
        }
        Ok(ElementLoad {
            energy,
            dissipation: 0.0,
        })
    }
}
