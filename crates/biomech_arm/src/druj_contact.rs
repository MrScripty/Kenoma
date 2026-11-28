//! The distal radio-ulnar joint's cartilage contact (joint round 17).
//!
//! Joint round 16 found that nothing touches at the distal radio-ulnar joint
//! (DRUJ): the lax joint's spring ([`crate::druj_laxity::DrujSpring`]) is a
//! stiffness only, and the radius turned rigidly on the model's forearm axis
//! passes up to 1.9 mm into the ulnar head mid-arc. This module adds the
//! joint's articular contact, the ulnar head's seat against the radius's
//! sigmoid notch, as an elastic foundation ([`ContactPair`]) on the same
//! cartilage law as the elbow's (the seated large-strain law; `bei2004`,
//! `kahmann2023`), so that the radius is carried round the head by the
//! joint's slides ([`crate::real_elbow::DRUJ_SLIDES`]) and its play, as a
//! living joint is.
//!
//! The geometry is written by `tools/research/jr17/druj_contact.py` from the
//! model's own bones (`models/arm/elbow-druj.json`): the seat is a surface of
//! revolution fitted to the ulnar head where the notch sweeps it, moved out
//! by the head's cartilage layer, and the notch is the atlas radius's notch
//! (sized to its measured articular area, `yi2026` and `malone2016`) moved
//! out by the notch's layer (`miyamura2020`). The seat's surface is set back
//! by a clearance that gives the bone space at neutral rotation the relaxed
//! living gap (`li2026druj`). See `reports/joint-round17.md`.

use biomech::joint::contact::{
    ArticularSurface, ContactPair, Foundation, FoundationLaw, PatchPoint, Profile, Revolution,
};
use nalgebra::Vector3;
use serde::{Deserialize, Serialize};

use crate::real_elbow::CartilageDefinition;

/// The DRUJ's contact for the seated atlas elbow.
pub const ATLAS_DRUJ_JSON: &str = include_str!("../../../models/arm/elbow-druj.json");

/// The ulnar head's seat: a surface of revolution in the seated reference
/// pose (metres), its radius `Σ cₖ ((s − centre) / half_width)ᵏ` at position
/// `s` along `axis` from `point` (the cartilage surface).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SeatDefinition {
    pub point: [f64; 3],
    pub axis: [f64; 3],
    pub profile_centre: f64,
    pub profile_half_width: f64,
    pub profile_coefficients: Vec<f64>,
}

/// The two cartilage layers, millimetres.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DrujLayers {
    pub notch: f64,
    pub head: f64,
}

/// How the geometry was fitted (diagnostics written with it).
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DrujFit {
    pub reach_mm: f64,
    pub notch_area_mm2: f64,
    pub notch_dorsal_volar_mm: f64,
    pub seat_rms_mm: f64,
    pub seat_radius_mm: f64,
}

/// The contact's definition file.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DrujContactDefinition {
    pub schema: u32,
    pub note: String,
    pub head: SeatDefinition,
    /// The notch's cartilage surface: position (m, seated reference pose)
    /// and the area it stands for (m²).
    pub notch: Vec<[f64; 4]>,
    pub layers_mm: DrujLayers,
    /// How far the seat's contact surface is set back from its cartilage
    /// surface, mm (derived: the bone space at neutral rotation made
    /// `li2026druj`'s relaxed living gap, 1.3 mm).
    pub clearance_mm: f64,
    pub cartilage: CartilageDefinition,
    pub fit: DrujFit,
}

impl DrujContactDefinition {
    /// The definition for the seated atlas elbow.
    pub fn atlas() -> Result<Self, serde_json::Error> {
        serde_json::from_str(ATLAS_DRUJ_JSON)
    }

    /// The seat's contact surface (its cartilage surface set back by the
    /// clearance) in the world of the reference pose.
    pub fn seat(&self) -> Revolution {
        let mut coefficients = self.head.profile_coefficients.clone();
        if let Some(first) = coefficients.first_mut() {
            *first -= self.clearance_mm * 1e-3;
        }
        Revolution {
            point: Vector3::from(self.head.point),
            axis: Vector3::from(self.head.axis).normalize(),
            profile: Profile {
                centre: self.head.profile_centre,
                half_width: self.head.profile_half_width,
                coefficients,
                ramp: 0.0,
            },
            flank: None,
        }
    }

    /// The contact pair between the ulna (the seat) and the radius (the
    /// notch), each link's frame parallel to the world in the reference pose
    /// with its origin at `*_origin`; `damped` adds the elbow's viscous
    /// pressure.
    pub fn pair(
        &self,
        ulna: (usize, Vector3<f64>),
        radius: (usize, Vector3<f64>),
        damped: bool,
    ) -> ContactPair {
        let seat = self.seat();
        let cartilage = &self.cartilage;
        ContactPair {
            name: "distal_radioulnar".into(),
            surface_link: ulna.0,
            surface: ArticularSurface::Revolution(Revolution {
                point: seat.point - ulna.1,
                ..seat
            }),
            patch_link: radius.0,
            points: self
                .notch
                .iter()
                .map(|&[x, y, z, area]| PatchPoint {
                    position: Vector3::new(x, y, z) - radius.1,
                    area,
                })
                .collect(),
            foundation: Foundation {
                youngs_modulus: cartilage.youngs_modulus,
                poisson_ratio: cartilage.poisson_ratio,
                thickness: cartilage.thickness,
                law: if cartilage.large_strain {
                    FoundationLaw::LargeStrain
                } else {
                    FoundationLaw::SmallStrain
                },
            },
            damping: if damped { cartilage.damping } else { 0.0 },
            damping_depth: if damped { cartilage.damping_depth } else { 0.0 },
            layers: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_contact_reads_with_the_measured_notch_and_layers() -> Result<(), serde_json::Error> {
        let druj = DrujContactDefinition::atlas()?;
        // The notch is sized to its measured articular area (yi2026 63.1 ±
        // 8.6 mm², 11 cadavers; malone2016 80.75 mm², 24; n-weighted 75.2).
        let area: f64 = druj.notch.iter().map(|p| p[3]).sum();
        assert!((area * 1e6 - 75.2).abs() < 2.0, "{}", area * 1e6);
        assert!((druj.fit.notch_area_mm2 - area * 1e6).abs() < 0.1);
        // The notch's layer is miyamura2020's mean; the foundation's
        // thickness is the two layers.
        assert_eq!(druj.layers_mm.notch, 0.64);
        let total = (druj.layers_mm.notch + druj.layers_mm.head) * 1e-3;
        assert!((druj.cartilage.thickness - total).abs() < 1e-9);
        assert!(druj.cartilage.large_strain);
        Ok(())
    }
}
