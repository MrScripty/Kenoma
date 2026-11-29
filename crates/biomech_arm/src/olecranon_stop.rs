//! The olecranon's contact in its fossa, the elbow's bony extension stop
//! (joint round 17).
//!
//! Until joint round 17 the seated elbow had no contact behind the joint:
//! the notch's patch covers the trochlear notch only, and extension stopped
//! at `elbow_flexion`'s range (`cdc-normal-rom`). In the body the
//! olecranon's tip enters the olecranon fossa in full extension and bone
//! meets bone there. This module adds that contact as an elastic foundation
//! ([`ContactPair`]): a sphere on the ulna fitted to the tip's apex (moved
//! out by the cartilage of the notch's olecranon part, `miyamura2019`) and
//! the fossa's bone surface as points on the humerus, on the elbow's
//! cartilage law. The geometry is written by
//! `tools/research/jr17/olecranon_contact.py` from the model's own bones
//! (`models/arm/elbow-olecranon.json`, the seated elbow's reference pose);
//! see `reports/joint-round17.md`.

use biomech::joint::contact::{
    ArticularSurface, ContactPair, Foundation, FoundationLaw, PatchPoint,
};
use nalgebra::Vector3;
use serde::{Deserialize, Serialize};

use crate::real_elbow::CartilageDefinition;

/// The olecranon's contact for the seated atlas elbow.
pub const ATLAS_OLECRANON_JSON: &str = include_str!("../../../models/arm/elbow-olecranon.json");

/// The tip's sphere (metres, the seated reference pose; the layer's surface).
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TipDefinition {
    pub centre: [f64; 3],
    pub radius: f64,
}

/// The layers, millimetres.
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OlecranonLayers {
    pub tip: f64,
    pub fossa: f64,
}

/// How the geometry was fitted (diagnostics written with it).
#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OlecranonFit {
    /// The hinge's flexion (degrees) at which bone meets bone, turned
    /// rigidly about the trochlea's axis.
    pub bone_meets_deg: f64,
    /// The same for the tip's layer.
    pub layer_meets_deg: f64,
    pub tip_radius_mm: f64,
    pub tip_rms_mm: f64,
    pub fossa_area_mm2: f64,
}

/// The contact's definition file.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct OlecranonContactDefinition {
    pub schema: u32,
    pub note: String,
    pub tip: TipDefinition,
    /// The fossa's surface: position (m, seated reference pose) and the area
    /// it stands for (m²).
    pub fossa: Vec<[f64; 4]>,
    pub layers_mm: OlecranonLayers,
    pub cartilage: CartilageDefinition,
    pub fit: OlecranonFit,
}

impl OlecranonContactDefinition {
    /// The definition for the seated atlas elbow.
    pub fn atlas() -> Result<Self, serde_json::Error> {
        serde_json::from_str(ATLAS_OLECRANON_JSON)
    }

    /// The contact pair between the ulna (the tip) and the humerus (the
    /// fossa), each link's frame parallel to the world in the reference pose
    /// with its origin at `*_origin`.
    pub fn pair(
        &self,
        ulna: (usize, Vector3<f64>),
        humerus: (usize, Vector3<f64>),
        damped: bool,
    ) -> ContactPair {
        let cartilage = &self.cartilage;
        ContactPair {
            name: "olecranon_fossa".into(),
            surface_link: ulna.0,
            surface: ArticularSurface::Sphere {
                centre: Vector3::from(self.tip.centre) - ulna.1,
                radius: self.tip.radius,
            },
            patch_link: humerus.0,
            points: self
                .fossa
                .iter()
                .map(|&[x, y, z, area]| PatchPoint {
                    position: Vector3::new(x, y, z) - humerus.1,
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
    fn the_stop_reads_with_the_measured_layer() -> Result<(), serde_json::Error> {
        let stop = OlecranonContactDefinition::atlas()?;
        // miyamura2019: the notch's olecranon part, 0.78 mm.
        assert_eq!(stop.layers_mm.tip, 0.78);
        assert!((stop.cartilage.thickness - 0.78e-3).abs() < 1e-12);
        // Bone meets bone a few degrees beyond straight, and the layer
        // first.
        assert!(stop.fit.layer_meets_deg > stop.fit.bone_meets_deg);
        assert!(stop.fit.bone_meets_deg < 0.0 && stop.fit.bone_meets_deg > -10.0);
        assert!(!stop.fossa.is_empty());
        Ok(())
    }
}
