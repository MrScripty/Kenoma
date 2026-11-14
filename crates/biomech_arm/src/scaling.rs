//! Scaling the arm to a person of another height and body mass.
//!
//! The scaled person is assumed to be the same shape, only larger or
//! smaller, and to carry any extra mass in the same proportions:
//!
//! - every length (bone, muscle path, wrapping surface, optimal fibre
//!   length, tendon slack length) scales with stature, by `s`;
//! - every mass scales with body mass, by `m`, so rotational inertia scales
//!   by `m s²`;
//! - muscle volume scales with body mass, so a muscle's cross-section
//!   (volume over fibre length) and with it its peak force scale by `m / s`.
//!
//! Joint torque is force times lever, so strength scales with body mass
//! alone. Fibre lengths scale with their paths, so every muscle works on the
//! same part of its force–length curve at the same joint angles.
//!
//! These are the assumptions of proportional scaling of body segments (de
//! Leva 1996). For muscle they are a first approximation: among the ten
//! adults measured by Holzbaur et al. (2007) each muscle kept a constant
//! share of total muscle volume, but total volume followed height and body
//! mass only loosely.

use crate::definition::{ArmDefinition, Surface};
use crate::ArmError;

fn scale3(v: &mut [f64; 3], factor: f64) {
    for value in v {
        *value *= factor;
    }
}

impl ArmDefinition {
    /// The same arm for a person of the given stature (metres) and body
    /// mass (kilograms). See the module documentation for the assumptions.
    pub fn scaled(mut self, stature_m: f64, body_mass_kg: f64) -> Result<Self, ArmError> {
        for (quantity, value) in [("stature", stature_m), ("body mass", body_mass_kg)] {
            if !(value.is_finite() && value > 0.0) {
                return Err(ArmError::NotPositive {
                    owner: self.name.clone(),
                    quantity,
                    value,
                });
            }
        }
        let length = stature_m / self.subject.stature_m;
        let mass = body_mass_kg / self.subject.body_mass_kg;
        self.subject.stature_m = stature_m;
        self.subject.body_mass_kg = body_mass_kg;
        self.subject.description = format!(
            "{} Scaled in proportion to a stature of {stature_m} m and a body mass of {body_mass_kg} kg.",
            self.subject.description
        );
        for body in &mut self.bodies {
            scale3(&mut body.joint_centre, length);
            scale3(&mut body.centre_of_mass, length);
            body.mass *= mass;
            for row in &mut body.inertia {
                scale3(row, mass * length * length);
            }
        }
        for landmark in &mut self.landmarks {
            scale3(&mut landmark.at, length);
        }
        for muscle in &mut self.muscles {
            muscle.peak_force *= mass / length;
            muscle.optimal_fibre_length *= length;
            muscle.tendon_slack_length *= length;
            for point in &mut muscle.points {
                scale3(&mut point.at, length);
            }
            for wrap in &mut muscle.wraps {
                match &mut wrap.surface {
                    Surface::Sphere { centre, radius } => {
                        scale3(centre, length);
                        *radius *= length;
                    }
                    Surface::Cylinder {
                        point,
                        radius,
                        ends,
                        ..
                    } => {
                        scale3(point, length);
                        *radius *= length;
                        for end in ends.iter_mut().flatten() {
                            *end *= length;
                        }
                    }
                }
            }
        }
        Ok(self)
    }
}
