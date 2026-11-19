//! The forearm's axial load paths (joint rounds 9-10, options).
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
//!   linear spring along the axis at the ulnar head, 11.75 N/mm, **derived**
//!   from `shepard2001jor` (abstract): with the membrane cut, 25 N on the
//!   wrist closed a 2 mm radiocapitellar gap; of it 94 % enters the radius in
//!   the hand-loaded rigs (`pfaeffle2005`, abstract; joint round 10, like for
//!   like: 82 % in round 9 came from `palmer1984`'s tendon-loaded wrists), so
//!   0.94 × 25 N / 2 mm. Because the hand rides on the radius, this spring is
//!   also the wrist's ulnar path: its force is the share of a hand load that
//!   crosses to the ulna through the TFCC.
//! - **the membrane's central band** as two tension-only rods, its proximal
//!   and distal margins, at `noda2009`'s footprint end-points (as quoted by
//!   `shiode2024` and `jang2021`): radius 64 / 53 %, ulna 44 / 29 % of bone
//!   length from distal. Joint round 10 turns each rod to 21° from the
//!   forearm's axis (`skahen1997`, abstract), keeping its levels: on the
//!   atlas bones the crests stand only 4-10 mm apart at the band, so the
//!   ulnar end lies inside the atlas ulna, standing for the measured width
//!   (`models/arm/elbow-forearm-paths.json`,
//!   `tools/research/jr10/forearm_paths.py`). R18d's derived law: a
//!   quadratic toe to 1 mm, then 43.53 N/mm for
//!   the whole band (`carrillo2020`, full, mean of 5; its median is 34.02),
//!   split equally between the rods. Each rod's zero-load length is its
//!   length with the forearm in neutral rotation and the radius at its seat
//!   (constructed: the band's shear-wave stiffness is least near neutral,
//!   `rougereau2022`, abstract).
//! - **the radial head's seat height**: the radius's rest position along
//!   the axis, positive towards the elbow, in metres (default 0, the
//!   seating's), and how it follows rotation ([`ForearmPaths::seat_rotation`],
//!   joint round 10): the spring's rest is a function of the rotation angle,
//!   so its energy is too, and the spring puts the matching couple about
//!   the rotation joint's axis on the radius and the ulna.
//! - **a prescribed wrist split** for a rigid forearm (no slide): the
//!   fraction of a hand load put on the ulnar head instead of the hand
//!   ([`wrist_loads`]); [`WRIST_ULNAR_FRACTION`] is the hand-loaded rigs' 6 %.
//!
//! All are off by default: with every option off the elbow is built exactly
//! as before. [`ForearmPaths::MEASURED`] switches them all on with the
//! measured seat.

use biomech::joint::{ElementError, ElementKind, ElementLoad, ForceElement, SkeletonState};
use nalgebra::{Vector3, Vector6};
use serde::{Deserialize, Serialize};

/// Where the forearm's load paths attach, as written by
/// `tools/research/jr9/forearm_paths.py` for the seated atlas elbow.
pub const ATLAS_FOREARM_PATHS_JSON: &str =
    include_str!("../../../models/arm/elbow-forearm-paths.json");

/// The name of the radius's slide along the forearm's axis.
pub const RADIUS_AXIAL_SLIDE: &str = "radius_axial";

/// The forearm's rotation coordinate (0 is neutral, positive pronation).
pub const PRONATION: &str = "forearm_pronation";

/// Range of the axial slide, in metres.
pub const AXIAL_RANGE: f64 = 6e-3;

/// The share of a hand load that enters the radius at the wrist in the
/// hand-loaded rigs (`pfaeffle2005`, abstract: 94 ± 3 % in the distal radius,
/// 136 N to the hand, neutral rotation; joint round 10).
pub const WRIST_RADIAL_FRACTION: f64 = 0.94;

/// The radio-ulnar complex's axial stiffness without the membrane, N/m
/// (derived; see the module's documentation).
pub const RESIDUAL_STIFFNESS: f64 = WRIST_RADIAL_FRACTION * 25.0 / 2e-3;

/// How far the radius rides towards the elbow per radian of pronation from
/// neutral, m/rad (joint round 10, **derived**): 0.021 mm per degree, the
/// mean of `fu2009` (full; 5 people, dual fluoroscopy, elbow at 0°: 0.82 ±
/// 0.59 mm at mid-pronation, taken as 40°) and `shiode2024` (full; 20
/// forearms: 1.8 ± 0.8 mm over the arc, most proximal at full pronation,
/// most distal near neutral, so about 1.75 mm over about 80° of
/// pronation). 1.26 mm at 60°. In supination the two disagree (`fu2009`
/// −1.10 mm at mid-supination, `shiode2024` slightly proximal of neutral),
/// so the model keeps the neutral seat there.
pub const SEAT_PRONATION_SLOPE: f64 = 0.021e-3 * 180.0 / std::f64::consts::PI;

/// The membrane's central band in its linear region, whole band, N/m
/// (`carrillo2020`, mean of five specimens).
pub const MEMBRANE_STIFFNESS: f64 = 43.53e3;

/// Elongation at the end of the band's toe, m (R18d section 2.2).
pub const MEMBRANE_TOE: f64 = 1e-3;

/// The wrist's ulnar share of an axial hand load in the hand-loaded rigs
/// with the radial head seated: 1 − [`WRIST_RADIAL_FRACTION`] (joint round
/// 10). `palmer1984`'s 18 % (as quoted) and `ekenstam1984`'s 15 % (full)
/// come from wrists loaded through their tendons, `markolf1998` (2.8 %) and
/// `shepard2001jbjs` (7.1 %) from hand-loaded rigs like the model's.
pub const WRIST_ULNAR_FRACTION: f64 = 1.0 - WRIST_RADIAL_FRACTION;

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
    /// The radius's rest position along the axis in neutral rotation,
    /// towards the elbow (m).
    pub seat_height: f64,
    /// How the rest moves with rotation (joint round 10): metres towards
    /// the elbow per radian of pronation, for pronation (`[1]`, the
    /// coordinate positive) and for supination (`[0]`, negative). The rest
    /// is `seat_height + slope · angle`, so a radius that rides towards the
    /// elbow as the forearm pronates has a positive `[1]`.
    pub seat_rotation: [f64; 2],
}

impl ForearmPaths {
    /// Whether any path changes the elbow.
    pub fn any(&self) -> bool {
        self.slide || self.membrane || self.seat_height != 0.0 || self.seat_rotation != [0.0; 2]
    }

    /// Every path off: the elbow as before joint round 9.
    pub const OFF: Self = Self {
        slide: false,
        membrane: false,
        seat_height: 0.0,
        seat_rotation: [0.0; 2],
    };

    /// Every path on, with joint round 10's measured seat: the radius at the
    /// seating's height in neutral rotation (in vivo the radiocapitellar
    /// cartilage is apposed at rest: `omori2016`, `bian2021`, abstracts;
    /// `kohyama2024`, full; the head level with the lesser sigmoid notch's
    /// proximal edge, `vanriet2007`, abstract), rising towards the elbow
    /// in pronation by [`SEAT_PRONATION_SLOPE`], and not moving in supination
    /// (the studies disagree in sign; see that constant). Not the default:
    /// joint round 10 found the valgus rigs fail with it
    /// (`reports/joint-round10.md`).
    pub const MEASURED: Self = Self {
        slide: true,
        membrane: true,
        seat_height: 0.0,
        seat_rotation: [0.0, SEAT_PRONATION_SLOPE],
    };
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
    /// Rest position of the radius along the axis in neutral rotation (m,
    /// towards the elbow).
    pub rest: f64,
    /// The rest's dependence on rotation, when it has one.
    pub rotation: Option<SeatRotation>,
}

/// How the axial spring's rest follows the forearm's rotation.
#[derive(Clone, Debug)]
pub struct SeatRotation {
    /// The `forearm_pronation` coordinate's index.
    pub coordinate: usize,
    /// The rotation joint's axis in the ulna's frame (its positive sense).
    pub axis_in_ulna: Vector3<f64>,
    /// Metres towards the elbow per radian, in supination and in pronation
    /// ([`ForearmPaths::seat_rotation`]).
    pub slope: [f64; 2],
}

impl SeatRotation {
    /// The rest's offset from neutral and its derivative at `angle`.
    fn offset(&self, angle: f64) -> (f64, f64) {
        let slope = if angle >= 0.0 {
            self.slope[1]
        } else {
            self.slope[0]
        };
        (slope * angle, slope)
    }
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
    /// The rest at this rotation (m, towards the elbow).
    pub rest: f64,
    /// The spring's moment on the radius about the rotation joint's axis
    /// (N·m, positive towards pronation): the rest follows the rotation, so
    /// the energy depends on the angle too.
    pub moment_on_radius: f64,
}

impl AxialSpring {
    pub fn state(&self, state: &SkeletonState<'_>) -> Result<AxialState, ElementError> {
        let k = state.kinematics;
        let axis = k.rotation(self.ulna_link)? * self.axis_in_ulna;
        let slide = (k.point(self.radius_link, &self.on_radius)?
            - k.point(self.ulna_link, &self.on_ulna)?)
        .dot(&axis);
        let (offset, slope) = match &self.rotation {
            Some(rotation) => {
                let angle = state.q.get(rotation.coordinate).copied().ok_or_else(|| {
                    ElementError::UnknownLink {
                        element: self.name.clone(),
                        link: rotation.coordinate,
                    }
                })?;
                rotation.offset(angle)
            }
            None => (0.0, 0.0),
        };
        let rest = self.rest + offset;
        let stretch = slide - rest;
        Ok(AxialState {
            slide,
            force_on_radius: -self.stiffness * stretch,
            energy: 0.5 * self.stiffness * stretch * stretch,
            rest,
            // -dE/dangle with E = k (slide - rest(angle))² / 2.
            moment_on_radius: self.stiffness * stretch * slope,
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
        let mut on_radius = k.force_on_link(self.radius_link, &force, &at)?;
        let mut on_ulna = k.force_on_link(self.ulna_link, &(-force), &at)?;
        if let Some(rotation) = &self.rotation {
            // The couple about the rotation joint's axis, in each link's
            // frame (angular part first).
            let couple =
                k.rotation(self.ulna_link)? * rotation.axis_in_ulna * found.moment_on_radius;
            let radius_couple = k.rotation(self.radius_link)?.transpose() * couple;
            let ulna_couple = k.rotation(self.ulna_link)?.transpose() * couple;
            for i in 0..3 {
                on_radius[i] += radius_couple[i];
                on_ulna[i] -= ulna_couple[i];
            }
        }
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
        // 94 % of 25 N over 2 mm (joint round 10; 82 % in joint round 9).
        assert!((RESIDUAL_STIFFNESS - 11_750.0).abs() < 1e-9);
    }
}
