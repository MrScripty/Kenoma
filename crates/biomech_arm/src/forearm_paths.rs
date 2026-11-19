//! The forearm's axial load paths (joint round 9, options).
//!
//! In the seated elbow the radius turns on the ulna and, with its play,
//! slides square to the forearm's axis, but it cannot slide along the axis:
//! a load put on the hand reaches the humerus through the radial head and
//! the trochlea only in the proportion the rigid forearm's contacts set. In
//! a real forearm most of a load on the hand enters the radius at the wrist
//! (`pfaeffle2005`, abstract: 94 ± 3 % in the distal radius), the radius
//! rides up on the ulna until its head bears on the capitellum, and the
//! interosseous membrane and the wrist's ulnar side carry part of the load
//! across to the ulna (R18d section 2, R21d section 5). This module adds,
//! each as an option of [`ForearmPaths`]:
//!
//! - **the radius's axial slide** on the ulna (`radius_axial`), held by the
//!   radio-ulnar complex that remains when the membrane is cut (the TFCC and
//!   the distal radio-ulnar joint's ligaments, with the annular ligament): a
//!   linear spring along the axis at the ulnar head, 10.25 N/mm, **derived**
//!   from `shepard2001jor` (abstract): with the membrane cut, 25 N on the
//!   wrist closed a 2 mm radiocapitellar gap; of it 82 % enters the radius
//!   (`palmer1984`, as quoted), so 0.82 × 25 N / 2 mm. Because the hand rides
//!   on the radius, this spring is also the wrist's ulnar path: its force is
//!   the share of a hand load that crosses to the ulna through the TFCC.
//! - **the membrane's central band** as two tension-only rods, its proximal
//!   and distal parts, attached at `shiode2024`'s percentages of bone length
//!   on the atlas bones' interosseous borders
//!   (`models/arm/elbow-forearm-paths.json`, `tools/research/jr9/forearm_paths.py`),
//!   with R18d's derived law: a quadratic toe to 1 mm, then 43.53 N/mm for
//!   the whole band (`carrillo2020`, full, mean of 5; its median is 34.02),
//!   split equally between the rods. Each rod's zero-load length is its
//!   length with the forearm in neutral rotation and the radius at its seat
//!   (constructed: the band's shear-wave stiffness is least near neutral,
//!   `rougereau2022`, abstract).
//! - **the radial head's seat height**: the radius's rest position along
//!   the axis, positive towards the elbow, in metres (default 0, the
//!   seating's).
//! - **a prescribed wrist split** for a rigid forearm (no slide): the
//!   fraction of a hand load put on the ulnar head instead of the hand
//!   ([`wrist_loads`]); 0.18 is `palmer1984`'s ulnocarpal share as quoted
//!   (R18d section 3; the original was not read).
//!
//! All are off by default: with every option off the elbow is built exactly
//! as before.

use biomech::joint::{ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState};
use nalgebra::{Vector3, Vector6};
use serde::{Deserialize, Serialize};

/// Where the forearm's load paths attach, as written by
/// `tools/research/jr9/forearm_paths.py` for the seated atlas elbow.
pub const ATLAS_FOREARM_PATHS_JSON: &str =
    include_str!("../../../models/arm/elbow-forearm-paths.json");

/// The name of the radius's slide along the forearm's axis.
pub const RADIUS_AXIAL_SLIDE: &str = "radius_axial";

/// Range of the axial slide, in metres.
pub const AXIAL_RANGE: f64 = 6e-3;

/// The radio-ulnar complex's axial stiffness without the membrane, N/m
/// (derived; see the module's documentation).
pub const RESIDUAL_STIFFNESS: f64 = 0.82 * 25.0 / 2e-3;

/// The membrane's central band in its linear region, whole band, N/m
/// (`carrillo2020`, mean of five specimens).
pub const MEMBRANE_STIFFNESS: f64 = 43.53e3;

/// Elongation at the end of the band's toe, m (R18d section 2.2).
pub const MEMBRANE_TOE: f64 = 1e-3;

/// The wrist's ulnocarpal share of an axial hand load (`palmer1984`, as
/// quoted in R18d; a lead).
pub const WRIST_ULNAR_FRACTION: f64 = 0.18;

/// One rod of the membrane: its ends on the radius and on the ulna, in the
/// seated reference pose (m).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct MembraneRod {
    pub name: String,
    pub on_radius: [f64; 3],
    pub on_ulna: [f64; 3],
}

/// The bones' lengths along the forearm's axis (m).
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BoneLengths {
    pub radius: f64,
    pub ulna: f64,
}

/// The attachments of the forearm's load paths.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ForearmPathsDefinition {
    pub schema: u32,
    pub note: String,
    pub bone_length: BoneLengths,
    pub membrane: Vec<MembraneRod>,
    /// The ulnar head's centre (m), where the wrist's ulnar share enters.
    pub ulnar_head: [f64; 3],
}

impl ForearmPathsDefinition {
    /// The definition for the seated atlas elbow.
    pub fn atlas() -> Result<Self, serde_json::Error> {
        serde_json::from_str(ATLAS_FOREARM_PATHS_JSON)
    }
}

/// Which of the forearm's axial load paths the elbow is built with.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ForearmPaths {
    /// The radius slides along the forearm's axis on the ulna, held by the
    /// radio-ulnar complex's spring.
    pub slide: bool,
    /// The membrane's central band (needs `slide` to carry load).
    pub membrane: bool,
    /// The radius's rest position along the axis, towards the elbow (m).
    pub seat_height: f64,
}

impl ForearmPaths {
    /// Whether any path changes the elbow.
    pub fn any(&self) -> bool {
        self.slide || self.membrane || self.seat_height != 0.0
    }
}

/// The radio-ulnar complex's axial spring between radius and ulna.
#[derive(Clone, Debug)]
pub struct AxialSpring {
    pub name: String,
    pub radius_link: usize,
    pub ulna_link: usize,
    /// The ulnar head's centre in each link's frame (the same world point in
    /// the reference pose).
    pub on_radius: Vector3<f64>,
    pub on_ulna: Vector3<f64>,
    /// The forearm's axis in the ulna's frame, towards the elbow.
    pub axis_in_ulna: Vector3<f64>,
    /// N/m.
    pub stiffness: f64,
    /// Rest position of the radius along the axis (m, towards the elbow).
    pub rest: f64,
}

/// What the axial spring is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AxialState {
    /// The radius's displacement along the axis on the ulna from its seat in
    /// the reference pose (m, towards the elbow).
    pub slide: f64,
    /// The spring's force on the radius along the axis (N, towards the elbow).
    pub force_on_radius: f64,
    pub energy: f64,
}

impl AxialSpring {
    pub fn state(&self, state: &SkeletonState<'_>) -> Result<AxialState, ElementError> {
        let k = state.kinematics;
        let axis = k.rotation(self.ulna_link)? * self.axis_in_ulna;
        let slide = (k.point(self.radius_link, &self.on_radius)?
            - k.point(self.ulna_link, &self.on_ulna)?)
        .dot(&axis);
        let stretch = slide - self.rest;
        Ok(AxialState {
            slide,
            force_on_radius: -self.stiffness * stretch,
            energy: 0.5 * self.stiffness * stretch * stretch,
        })
    }
}

impl ForceElement for AxialSpring {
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
        let found = self.state(state)?;
        let k = state.kinematics;
        let axis = k.rotation(self.ulna_link)? * self.axis_in_ulna;
        let at = k.point(self.radius_link, &self.on_radius)?;
        let force = axis * found.force_on_radius;
        let on_radius = k.force_on_link(self.radius_link, &force, &at)?;
        let on_ulna = k.force_on_link(self.ulna_link, &(-force), &at)?;
        let unknown = |link: usize| ElementError::UnknownLink {
            element: self.name.clone(),
            link,
        };
        *forces
            .get_mut(self.radius_link)
            .ok_or_else(|| unknown(self.radius_link))? += on_radius;
        *forces
            .get_mut(self.ulna_link)
            .ok_or_else(|| unknown(self.ulna_link))? += on_ulna;
        Ok(ElementLoad {
            energy: found.energy,
            dissipation: 0.0,
        })
    }
}

/// A load of `force` newtons on the hand at the wrist's centre, along the
/// forearm's axis towards the elbow (turning with the hand), as the cadaver
/// rigs load the hand (R21d section 1). With `ulnar_fraction`, that part of
/// it is put on the ulnar head instead (the prescribed wrist split, for a
/// forearm without the axial slide).
pub fn wrist_loads(
    elbow: &crate::real_elbow::RealElbow,
    force: f64,
    ulnar_fraction: Option<f64>,
) -> Result<crate::real_elbow::Loads, crate::real_elbow::ElbowError> {
    use crate::real_elbow::{BodyForce, ElbowError, Loads};
    let definition = &elbow.definition;
    let axis = Vector3::from(definition.joints[5].axis).normalize();
    let wrist = elbow
        .arm
        .definition
        .landmarks
        .iter()
        .find(|mark| mark.name == "wrist_centre")
        .ok_or_else(|| ElbowError::UnknownBody("wrist_centre".into()))?;
    let share = ulnar_fraction.unwrap_or(0.0);
    let mut body_forces = vec![BodyForce {
        body: wrist.body.clone(),
        at: Vector3::from(wrist.at),
        force: axis * (force * (1.0 - share)),
        follows: true,
    }];
    if share > 0.0 {
        body_forces.push(BodyForce {
            body: definition.ulna.clone(),
            at: Vector3::from(ForearmPathsDefinition::atlas()?.ulnar_head),
            force: axis * (force * share),
            follows: true,
        });
    }
    Ok(Loads {
        body_forces,
        ..Loads::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_paths_read_and_the_band_runs_from_the_proximal_radius_to_the_distal_ulna(
    ) -> Result<(), serde_json::Error> {
        let paths = ForearmPathsDefinition::atlas()?;
        assert_eq!(paths.membrane.len(), 2);
        // Proximal is up (+y) in the reference pose: each rod's radial end
        // lies proximal of its ulnar end, so a radius pushed towards the
        // elbow stretches it.
        for rod in &paths.membrane {
            assert!(rod.on_radius[1] > rod.on_ulna[1] + 0.02);
        }
        assert!(paths.bone_length.ulna > paths.bone_length.radius);
        Ok(())
    }

    #[test]
    fn the_residual_spring_is_derived_from_shepards_cut_membrane() {
        // 82 % of 25 N over 2 mm.
        assert!((RESIDUAL_STIFFNESS - 10_250.0).abs() < 1e-9);
    }
}
