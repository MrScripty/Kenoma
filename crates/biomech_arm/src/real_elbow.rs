//! The arm with a real elbow.
//!
//! In the plain arm the ulna turns on the humerus about a fixed hinge. Here
//! the ulna has six freedoms relative to the humerus (three slides and three
//! turns) and is held in place by what holds a real elbow together: the
//! cartilage-covered joint surfaces pressing on each other, the collateral
//! ligaments, and the muscles. The radius stays on the ulna by the forearm's
//! rotation hinge, which stands for the annular ligament and the
//! radio-ulnar joints, and its head bears on the capitellum. With the
//! ligaments as bodies the radius can instead be freed to slide on the ulna
//! square to the forearm's axis ([`ElbowOptions::radius_free`]): its head
//! then bears on the ulna's radial notch and is held there by the annular
//! ligament.
//!
//! The elbow is described by a second definition file
//! ([`ElbowDefinition`], `models/arm/elbow.json`, written by the
//! `arm_builder` tool from the atlas bones and `models/arm/elbow-spec.toml`).
//! [`RealElbow::assemble`] puts it into an arm definition in place of the
//! hinge. With the five new coordinates at zero the arm is exactly the
//! hinged arm.

use std::sync::Arc;

use biomech::joint::contact::{
    sphere_cap_patch, ArticularSurface, ContactPair, ContactState, Foundation, FoundationLaw,
    PatchPoint, Profile, Revolution,
};
use biomech::joint::ligament::{BundleState, LigamentBundle};
use biomech::joint::solid_ligament::{SolidLigamentState, SolidLigaments};
use biomech::joint::statics::{
    StaticIterate, StaticProblem, StaticSettings, StaticSolution, StaticsError,
};
use biomech::joint::{ElementError, ForceElement, SkeletonState};
use biomech::ligament::LigamentLaw;
use biomech::model::{Muscle, Tendon};
use biomech::multibody::MultibodyError;
use biomech::muscle::unit::MuscleError;
use nalgebra::{DVector, Matrix3, Vector3, Vector6};
use serde::{Deserialize, Serialize};

use crate::cartilage_layers::{
    CartilageLayers, CartilageLayersDefinition, CartilageLayersError, CartilageOptions,
};
use crate::definition::{
    ArmDefinition, BodyDefinition, JointDefinition, JointKind, PointDefinition, Provenance,
    Surface, WrapDefinition,
};
use crate::elbow_incongruity::{notch_cells, NotchIncongruity};
use crate::elbow_layers::{DishLayers, FlankDefinition, NotchLayers, NotchOutline};
use crate::elbow_seating::{seat_forearm, SeatingDefinition, SeatingError};
use crate::forearm_paths::{
    AxialSpring, AxialState, ForearmPaths, ForearmPathsDefinition, SeatRotation,
    ANNULAR_CAPTURE_STIFFNESS, ANNULAR_CAPTURE_TOE, AXIAL_RANGE, MEMBRANE_STIFFNESS,
    MEMBRANE_TOE_STRAIN, PRONATION, RADIUS_AXIAL_SLIDE, RESIDUAL_STIFFNESS, RESTRAINTS,
};
use crate::ligament_solids::{
    LigamentSolidOptions, LigamentSolids, LigamentSolidsDefinition, LigamentSolidsError,
};
use crate::radial_play::{AnnularSpring, AnnularState, RadialPlay};
use crate::{path_on, Arm, ArmError, ATLAS_ARM_JSON};

/// The real elbow built from the anatomy atlas, as written to
/// `models/arm/elbow.json` by the `arm_builder` tool.
pub const ATLAS_ELBOW_JSON: &str = include_str!("../../../models/arm/elbow.json");

/// The elbow file format version this crate reads.
pub const ELBOW_SCHEMA: u32 = 1;

/// A muscle's wrapping surface on the humerus is carried by the forearm
/// bone instead when the muscle's point on that bone lies closer to the
/// surface than this, in metres (see [`ElbowDefinition::applied_to`]).
const WRAP_MARGIN: f64 = 2e-3;

/// Characteristic step of a sliding coordinate when solving for balance, in metres.
const SLIDE_STEP: f64 = 1e-3;
/// Characteristic step of a turning coordinate when solving for balance, in radians.
const TURN_STEP: f64 = 0.05;

/// Names of the radius's two slides on the ulna when it is freed.
pub const RADIUS_SLIDES: [&str; 2] = ["radius_shift_to_notch", "radius_shift_across_notch"];

/// Names of the radius's two slides in its ring ([`ElbowOptions::radial_play`]):
/// towards the back of the forearm (dorsal) and towards the thumb side
/// (lateral), square to the forearm's axis in the reference pose.
pub const RADIAL_PLAY_SLIDES: [&str; 2] = ["radius_play_dorsal", "radius_play_lateral"];

/// Names of the radius's two tilts on the distal radio-ulnar joint, which
/// take the place of [`RADIAL_PLAY_SLIDES`] when the play pivots there
/// ([`ForearmPaths::pivot`], joint round 13): a positive tilt moves the
/// radial head dorsally, and laterally, as the slides do.
pub const PIVOT_TURNS: [&str; 2] = ["radius_pivot_dorsal", "radius_pivot_lateral"];

/// The massless body between the ulna and the radius that carries the
/// pivot's two tilts, its joint centre on the forearm's axis at the ulnar
/// head.
pub const PIVOT_BODY: &str = "radius_druj_pivot";

/// Names of the pivot's two slides on the ulna when the distal radio-ulnar
/// joint is lax ([`ForearmPaths::druj`], joint round 14): dorsal and
/// lateral (across the joint, away from the ulna), square to the forearm's
/// axis in the reference pose, as [`RADIAL_PLAY_SLIDES`].
pub const DRUJ_SLIDES: [&str; 2] = ["radius_druj_dorsal", "radius_druj_lateral"];

/// The elbow definition file. Positions and directions are in the world
/// frame in the arm's reference pose, in metres.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ElbowDefinition {
    pub schema: u32,
    pub name: String,
    /// The body that carries the trochlea and the capitellum.
    pub humerus: String,
    /// The body that carries the trochlear notch; its joint is replaced.
    pub ulna: String,
    /// The body that carries the radial head.
    pub radius: String,
    /// The six freedoms of the ulna on the humerus, from the humerus
    /// outward: three slides, then three turns, the first turn being the
    /// hinge's flexion coordinate.
    pub joints: Vec<JointDefinition>,
    pub humeroulnar: HumeroulnarDefinition,
    pub humeroradial: HumeroradialDefinition,
    pub ligaments: Vec<LigamentDefinition>,
    pub fits: SurfaceFits,
    /// Where the values come from.
    pub provenance: Vec<Provenance>,
    /// How the forearm bones are moved from the atlas pose to sit on the
    /// humerus (issue I16); absent when the elbow is built in the atlas
    /// pose. Every position of this definition is in the pose it gives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seating: Option<SeatingDefinition>,
    /// The radial head's play in its ring when the elbow is built from this
    /// definition (joint round 4: written for the seated elbow, the owner's
    /// approval); absent for a radius that only turns on the ulna.
    /// [`ElbowOptions::rigid_radius`] leaves it out and
    /// [`ElbowOptions::radial_play`] replaces it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radial_play: Option<RadialPlay>,
}

/// The cartilage between a pair of joint surfaces.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CartilageDefinition {
    /// Young's modulus, in pascals.
    pub youngs_modulus: f64,
    pub poisson_ratio: f64,
    /// Combined thickness of the two layers, in metres.
    pub thickness: f64,
    /// Use the large-strain pressure law instead of the linear one.
    pub large_strain: bool,
    /// The exponent `B` of the strain-stiffening law, `p = (S/B)(e^{B d/h}
    /// − 1)` ([`FoundationLaw::Exponential`]; joint round J22, R51a); when
    /// given it replaces the law [`CartilageDefinition::large_strain`]
    /// picks. Absent in definitions written before J22.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stiffening_exponent: Option<f64>,
    /// The strain-stiffening law's scale `A`, in pascals, when it is
    /// calibrated; absent, `A = S/B`, which keeps the slope at zero depth at
    /// the small-strain law's (joint round J22).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stiffening_scale: Option<f64>,
    /// Viscous pressure per unit speed of approach, in Pa·s/m.
    pub damping: f64,
    /// Overlap at which the viscous pressure is fully engaged, in metres.
    pub damping_depth: f64,
}

impl CartilageDefinition {
    /// The pressure law of the elastic foundation this cartilage stands for.
    pub fn law(&self) -> FoundationLaw {
        match (self.stiffening_exponent, self.large_strain) {
            (Some(stiffening), _) => match self.stiffening_scale {
                Some(scale) => FoundationLaw::Exponential { stiffening, scale },
                None => FoundationLaw::exponential_matching(stiffening, self.confined_modulus()),
            },
            (None, true) => FoundationLaw::LargeStrain,
            (None, false) => FoundationLaw::SmallStrain,
        }
    }

    /// Stiffness `S` of the layers against a squeeze that cannot spread
    /// sideways, in pascals ([`Foundation::confined_modulus`]).
    pub fn confined_modulus(&self) -> f64 {
        Foundation {
            youngs_modulus: self.youngs_modulus,
            poisson_ratio: self.poisson_ratio,
            thickness: self.thickness,
            law: FoundationLaw::SmallStrain,
        }
        .confined_modulus()
    }

    /// The elastic foundation: this cartilage's material, combined
    /// thickness and law.
    pub fn foundation(&self) -> Foundation {
        Foundation {
            youngs_modulus: self.youngs_modulus,
            poisson_ratio: self.poisson_ratio,
            thickness: self.thickness,
            law: self.law(),
        }
    }

    /// The largest overlap of the undeformed surfaces, as a share of the
    /// combined thickness, for which the pressure law is meant.
    ///
    /// - Strain-stiffening law: **0.30**, the measured range of the human
    ///   short-time curve its exponent is fitted to (`robinson2016cartilage`,
    ///   human knee plugs pressed to 30 % at 20 %/s; joint round J22, R51a).
    ///   Past it the one analogue measured further (`li2021cartilage`,
    ///   canine, to 40 %) stiffens less than the exponential. 19.8 MPa
    ///   under the elbow's law (derived).
    /// - Linear and large-strain laws: **0.25**, chosen with the real elbow
    ///   (2026-11-13) for the linear law and kept for the large-strain law
    ///   (joint round J21); no measurement sets it, and under the elbow's
    ///   large-strain law it is a pressure cap of 3.70 MPa (derived).
    pub fn deepest_valid_overlap(&self) -> f64 {
        deepest_valid_overlap(self.law())
    }

    /// Takes `other`'s pressure law, keeping this cartilage's material and
    /// thickness.
    pub fn take_law(&mut self, other: &CartilageDefinition) {
        self.large_strain = other.large_strain;
        self.stiffening_exponent = other.stiffening_exponent;
        self.stiffening_scale = other.stiffening_scale;
    }
}

/// The largest overlap share `d/h` for which `law` is meant
/// ([`CartilageDefinition::deepest_valid_overlap`] gives the reasons).
pub fn deepest_valid_overlap(law: FoundationLaw) -> f64 {
    match law {
        FoundationLaw::Exponential { .. } => 0.30,
        FoundationLaw::SmallStrain | FoundationLaw::LargeStrain => 0.25,
    }
}

/// One contact's deepest overlap against its law's validity bound (joint
/// round J23).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverlapCheck {
    /// The contact's name.
    pub contact: &'static str,
    /// Its largest overlap over the combined thickness at that point.
    pub share: f64,
    /// Its pressure law's bound ([`deepest_valid_overlap`]).
    pub bound: f64,
}

impl OverlapCheck {
    /// Whether the overlap is within the bound.
    pub fn valid(&self) -> bool {
        self.share <= self.bound
    }
}

/// The trochlea, a solid of revolution on the humerus, and the trochlear
/// notch of the ulna that fits over it.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HumeroulnarDefinition {
    /// A point on the axis of the trochlea.
    pub axis_point: [f64; 3],
    /// Unit vector along the axis, pointing to the subject's right (lateral).
    pub axis: [f64; 3],
    /// Radius of the cartilage surface as a polynomial of position `s` along
    /// the axis from `axis_point`: `Σ cₖ ((s − centre) / half_width)ᵏ`.
    pub profile_centre: f64,
    pub profile_half_width: f64,
    pub profile_coefficients: Vec<f64>,
    /// Length of the curvature ramp that continues the profile beyond each
    /// end of its range (joint round 5, R18h section 2.4; see
    /// [`Profile::ramp`]); absent, the profile runs straight on from its
    /// ends.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profile_ramp: Option<f64>,
    /// The notch covers the trochlea between these positions along the axis…
    pub notch_along: [f64; 2],
    /// …and between these angles about it, measured from `zero_direction`
    /// by the right-hand rule, in the reference pose.
    pub notch_angles: [f64; 2],
    pub zero_direction: [f64; 3],
    /// Number of patch points along and around.
    pub notch_grid: [usize; 2],
    /// Gap left between the two cartilage surfaces in the reference pose.
    pub clearance: f64,
    pub cartilage: CartilageDefinition,
    /// The notch's measured incongruity (joint round 3): absent, the notch
    /// is the trochlea's mate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub incongruity: Option<NotchIncongruity>,
    /// The cells of the notch's grid (in the order of its patch points) that
    /// lie on the ulna's own articular surface (joint round 4, R17 section
    /// 4): the denominator of Eckstein's contact fraction. Used by tests
    /// only; absent when not measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub articular_cells: Option<Vec<usize>>,
    /// The trochlea beyond the crest of its lateral ridge as fitted to the
    /// atlas humerus by position and angle (joint round 8); absent, the
    /// profile's continuation ([`HumeroulnarDefinition::profile_ramp`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flank: Option<FlankDefinition>,
    /// The notch widened laterally to its measured extent (joint round 8),
    /// kept as a toggle: off by default since the owner's ruling of
    /// 2026-11-19 (it moved no test into its band and its surface beyond the
    /// atlas ulna is constructed). Tests switch it on with
    /// `ELBOW_VARIANT=widened`; absent when the notch is already widened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widened: Option<WidenedNotch>,
    /// The notch's measured outline where it was widened (joint round 8):
    /// cells beyond its retreating tips carry no area; absent, the whole
    /// rectangle bears.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outline: Option<NotchOutline>,
    /// Cartilage of varying thickness (joint round 8); absent, the
    /// combined [`CartilageDefinition::thickness`] acts everywhere.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<NotchLayers>,
}

/// The notch's patch widened laterally to MULTIS's mean extent (joint round
/// 8): the fields of [`HumeroulnarDefinition`] that change with the width.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct WidenedNotch {
    pub notch_along: [f64; 2],
    pub notch_grid: [usize; 2],
    pub articular_cells: Option<Vec<usize>>,
}

impl HumeroulnarDefinition {
    /// Switches the notch to its widened form, if it has one (joint round
    /// 8's toggle); returns whether it did.
    pub fn widen(&mut self) -> bool {
        match self.widened.take() {
            Some(widened) => {
                self.notch_along = widened.notch_along;
                self.notch_grid = widened.notch_grid;
                self.articular_cells = widened.articular_cells;
                true
            }
            None => false,
        }
    }
}

/// The capitellum, a ball on the humerus, and the dish of the radial head.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct HumeroradialDefinition {
    pub centre: [f64; 3],
    /// Radius of the cartilage surface of the capitellum.
    pub radius: f64,
    /// Unit vector from the capitellum's centre to the middle of the dish.
    pub dish_pole: [f64; 3],
    /// The dish covers the ball within this angle of the pole, in radians
    /// (about the centre of the dish's own sphere when `dish` is given).
    pub dish_half_angle: f64,
    /// Number of rings and of patch points per ring.
    pub dish_grid: [usize; 2],
    /// Gap left between the two cartilage surfaces in the reference pose.
    pub clearance: f64,
    pub cartilage: CartilageDefinition,
    /// The dish's own cartilage surface, when it is not a mate of the ball.
    /// Absent: the dish is the ball's surface moved out by the clearance.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dish: Option<DishDefinition>,
    /// Cartilage of varying thickness (joint round 8); absent, the
    /// combined [`CartilageDefinition::thickness`] acts everywhere.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<DishLayers>,
}

/// A dish of the radial head with a curvature of its own: the part of a
/// sphere within `dish_half_angle` of `axis` about its centre, placed so
/// that it lies `clearance` from the ball at its nearest point.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct DishDefinition {
    pub centre: [f64; 3],
    pub radius: f64,
    /// Unit vector from the centre to the middle of the dish (away from the
    /// capitellum); a different clearance moves the dish along it.
    pub axis: [f64; 3],
}

/// One bundle of a ligament.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct LigamentDefinition {
    pub name: String,
    /// The path from origin to insertion.
    pub points: Vec<PointDefinition>,
    #[serde(default)]
    pub wraps: Vec<WrapDefinition>,
    /// Newtons per metre of elongation in the linear region.
    pub stiffness: f64,
    /// Length at which the bundle starts to carry load, in metres.
    pub zero_load_length: f64,
    /// The linear region begins at twice this strain.
    pub toe_strain: f64,
    /// Dashpot in parallel, in N·s/m.
    pub damping: f64,
    /// Strain at which the ligament has been measured to fail, if a
    /// measurement was found.
    pub failure_strain: Option<f64>,
    pub provenance: Vec<Provenance>,
    /// A bundle of an optional group: it takes part only when the group is
    /// asked for ([`ElbowOptions::ligament_groups`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// A bundle that the named groups replace: it is left out when any of
    /// them is asked for. Written as one name, or as a list for several.
    #[serde(default, skip_serializing_if = "Vec::is_empty", with = "one_or_many")]
    pub replaced_by: Vec<String>,
}

/// A list of names written as a single string when it has one entry.
mod one_or_many {
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    #[derive(Deserialize, Serialize)]
    #[serde(untagged)]
    enum Names {
        One(String),
        Many(Vec<String>),
    }

    pub fn serialize<S: Serializer>(names: &[String], serializer: S) -> Result<S::Ok, S::Error> {
        match names {
            [one] => one.serialize(serializer),
            many => many.serialize(serializer),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<String>, D::Error> {
        Ok(match Names::deserialize(deserializer)? {
            Names::One(one) => vec![one],
            Names::Many(many) => many,
        })
    }
}

/// How well the smooth joint surfaces fit the atlas bones. Lengths in
/// metres, angles in radians.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct SurfaceFits {
    /// Root-mean-square distance of the humerus's trochlea points from the
    /// fitted bone surface of revolution, and the number of points.
    pub trochlea_rms: f64,
    pub trochlea_points: usize,
    /// The same for the capitellum points and the fitted ball.
    pub capitellum_rms: f64,
    pub capitellum_points: usize,
    /// Angle between the fitted axis and the atlas's flexion axis (the line
    /// through the landmark centres of capitellum and trochlea), and the
    /// distance between the two axes at the elbow centre.
    pub axis_angle_to_hinge: f64,
    pub axis_offset_from_hinge: f64,
    /// Radial space between the notch points of the atlas ulna and the
    /// fitted bone surface of the trochlea, in the atlas pose.
    pub notch_space_mean: f64,
    pub notch_space_min: f64,
    pub notch_space_max: f64,
    pub notch_points: usize,
    /// After moving the ulna rigidly so that its notch points best fit a
    /// surface parallel to the trochlea: the root-mean-square misfit, the
    /// uniform space left, and the size of the move.
    pub notch_seated_rms: f64,
    pub notch_seated_space: f64,
    pub notch_seated_shift: f64,
    pub notch_seated_turn: f64,
    /// Space between the proximal face of the atlas radius and the fitted
    /// bone ball of the capitellum, in the atlas pose.
    pub dish_space_mean: f64,
    pub dish_space_min: f64,
    pub dish_space_max: f64,
    pub dish_points: usize,
}

#[derive(Debug, thiserror::Error)]
pub enum ElbowError {
    #[error("the elbow definition is not valid JSON for schema {ELBOW_SCHEMA}: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("the elbow definition is schema {found}; this build reads schema {ELBOW_SCHEMA}")]
    Schema { found: u32 },
    #[error(
        "the elbow needs three slides followed by three turns, the first turn being the \
         hinge coordinate `{hinge}`"
    )]
    Joints { hinge: String },
    #[error("the arm's body `{body}` should have exactly one joint, the elbow hinge")]
    NotAHinge { body: String },
    #[error("the arm has no body `{0}`")]
    UnknownBody(String),
    #[error("the elbow has no ligament whose name starts with `{0}`")]
    UnknownLigament(String),
    #[error("expected {expected} values but received {found}")]
    WrongLength { expected: usize, found: usize },
    #[error(transparent)]
    Arm(#[from] ArmError),
    #[error(transparent)]
    Element(#[from] ElementError),
    #[error(transparent)]
    Statics(#[from] StaticsError),
    #[error(transparent)]
    Skeleton(#[from] MultibodyError),
    #[error(transparent)]
    Solids(#[from] LigamentSolidsError),
    #[error(transparent)]
    Cartilage(#[from] CartilageLayersError),
    #[error("the cartilage layers are built for the elbow's own clearance; it cannot be replaced")]
    LayersKeepClearance,
    #[error(
        "the radius can be freed on the ulna only with ligament bodies whose definition \
         describes the proximal radio-ulnar joint: the annular ligament must hold it"
    )]
    RadiusNeedsRing,
    #[error(transparent)]
    Seating(#[from] SeatingError),
    #[error("no ligament of the elbow belongs to the group `{0}`")]
    UnknownGroup(String),
    #[error(
        "the seated elbow has ligament bodies and cartilage layers built for the atlas pose \
         only: use line bundles and the elastic foundation with it"
    )]
    SeatedNeedsLines,
    #[error("the radius is either freed on its notch or given play in its ring, not both")]
    PlayAndFree,
    #[error(
        "the radial head's seat height and the distal restraints need the radius's axial slide"
    )]
    SeatNeedsSlide,
    #[error("the relaxed muscle `{muscle}` has no passive tension: {source}")]
    Passive { muscle: String, source: MuscleError },
}

/// What holds the elbow's bones together besides cartilage contact.
#[derive(Clone, Debug, PartialEq)]
pub enum LigamentModel {
    /// The line bundles of the elbow definition
    /// ([`biomech::joint::ligament::LigamentBundle`]).
    Lines,
    /// The deformable bodies of a ligament definition
    /// ([`crate::ligament_solids`]), in place of every line bundle; the
    /// elbow's `cut` applies to them by name.
    Solids {
        definition: Box<LigamentSolidsDefinition>,
        options: LigamentSolidOptions,
    },
}

impl LigamentModel {
    /// The bodies built from the anatomy atlas, with the given options.
    pub fn atlas_solids(options: LigamentSolidOptions) -> Result<Self, LigamentSolidsError> {
        Ok(Self::Solids {
            definition: Box::new(LigamentSolidsDefinition::atlas()?),
            options,
        })
    }
}

/// How the joint surfaces press on each other.
#[derive(Clone, Debug, PartialEq)]
pub enum CartilageModel {
    /// Two rigid surfaces through an elastic foundation (the default,
    /// [`biomech::joint::contact`]).
    Foundation,
    /// Solid layers of cartilage bonded to the bones, pressing on each
    /// other ([`crate::cartilage_layers`]).
    Layers {
        definition: Box<CartilageLayersDefinition>,
        options: CartilageOptions,
    },
}

impl CartilageModel {
    /// The layers built for the atlas elbow.
    pub fn atlas_layers(options: CartilageOptions) -> Result<Self, CartilageLayersError> {
        Ok(Self::Layers {
            definition: Box::new(CartilageLayersDefinition::atlas()?),
            options,
        })
    }
}

/// Variations of the elbow, for experiments.
#[derive(Clone, Debug, PartialEq)]
pub struct ElbowOptions {
    /// Ligament bundles to leave out ("cut"): every bundle whose name starts
    /// with one of these.
    pub cut: Vec<String>,
    /// Whether the radial head bears on the capitellum.
    pub radial_head: bool,
    /// Replaces the clearance of both pairs of joint surfaces, in metres.
    pub clearance: Option<f64>,
    /// Whether the dashpots of ligaments and cartilage act.
    pub damped: bool,
    /// Line bundles (the default) or deformable bodies.
    pub ligaments: LigamentModel,
    /// Whether the radius may slide on the ulna square to the forearm's
    /// axis, its head bearing on the radial notch and held by the annular
    /// ligament, instead of turning on the forearm's hinge alone. Needs
    /// ligament bodies; two coordinates are added
    /// ([`ElbowCoordinates::radius_slides`]).
    pub radius_free: bool,
    /// The elastic foundation (the default) or solid layers of cartilage
    /// for the humero-ulnar and humero-radial joints. The proximal
    /// radio-ulnar joint, when the radius is freed, keeps its foundation.
    pub cartilage: CartilageModel,
    /// Optional groups of line bundles to put in (see
    /// [`LigamentDefinition::group`]); none by default.
    pub ligament_groups: Vec<String>,
    /// Leave out the notch's incongruity when the definition has one
    /// ([`HumeroulnarDefinition::incongruity`]): the notch is then the
    /// trochlea's mate. Off by default, so a definition's incongruity acts.
    pub congruent_notch: bool,
    /// The radial head's play in its ring (joint round 3): the radius may
    /// slide on the ulna square to the forearm's axis, held by a spring
    /// ([`crate::radial_play`]). `None` takes the definition's
    /// ([`ElbowDefinition::radial_play`]: on for the seated elbow, absent
    /// from the atlas one); two coordinates are added
    /// ([`ElbowCoordinates::radius_slides`]).
    pub radial_play: Option<RadialPlay>,
    /// Leave out the definition's radial play (joint round 4): the radius
    /// only turns on the ulna, as before the play was on by default.
    /// [`ElbowOptions::radial_play`], when given, still applies.
    pub rigid_radius: bool,
    /// The forearm's axial load paths (joint round 9,
    /// [`crate::forearm_paths`]). `None` takes the definition's default
    /// ([`ElbowOptions::default_forearm`]): for the seated elbow
    /// [`ForearmPaths::PIVOTED_CONTACT`] (joint round 17: joint round 14's
    /// lax distal radio-ulnar joint with its cartilage contact), for the
    /// atlas one none.
    pub forearm: Option<ForearmPaths>,
    /// The olecranon's contact in its fossa, the bony extension stop (joint
    /// round 17, [`crate::olecranon_stop`]); built for the seated elbow only,
    /// whose pose its geometry is written in. On by default (joint round
    /// 17).
    pub olecranon_stop: bool,
    /// What the muscles carry in a balance when [`Loads::muscle_tensions`]
    /// is empty (joint round 19, [`RelaxedMuscles`]).
    pub relaxed_muscles: RelaxedMuscles,
}

/// What relaxed muscles carry in [`RealElbow::settle`] and
/// [`RealElbow::applied`] when no tensions are given (joint round 19,
/// `reports/joint-round19.md`; the default since passive round M1,
/// `reports/passive-m1.md`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RelaxedMuscles {
    /// Each muscle's passive fibre tension at its path's length, from the
    /// line model's own fibre lengths, tendon slack lengths and passive
    /// force–length curve, with the arm's tendon model (a rigid tendon at
    /// slack length, or a stretchy one balanced against the fibres). What a
    /// living relaxed arm carries. The default since passive round M1, when
    /// the relaxed elbow met all three measured properties of living elbows
    /// (`real_elbow_round19`: its rest, its stiffness about rest and its
    /// resistance beyond full extension).
    #[default]
    Passive,
    /// Nothing: the muscles carry no tension, as in a specimen whose muscles
    /// were dissected away (the cadaver rigs, [`ElbowOptions::cadaver`]) and
    /// as every balance was found before joint round 19.
    Slack,
}

impl ElbowOptions {
    /// The default elbow as a cadaver specimen: the muscles carry nothing
    /// ([`RelaxedMuscles::Slack`]). Every comparison with a rig whose
    /// specimens were stripped of muscle, or with a measurement of the
    /// joint's own structures, takes it, like for like (passive round M1).
    pub fn cadaver() -> Self {
        Self {
            relaxed_muscles: RelaxedMuscles::Slack,
            ..Self::default()
        }
    }

    /// The forearm's paths an elbow is built with when none are asked for
    /// (joint round 12, the owner's rule that validated anatomy is on by
    /// default): the seated elbow gets [`ForearmPaths::PIVOTED`] (joint round
    /// 13: the restrained forearm of joint round 12, its play pivoting on the
    /// distal radio-ulnar joint), which meets the like-for-like rigs as well
    /// as or better than [`ForearmPaths::RESTRAINED`] and the rigid forearm
    /// (`reports/joint-round12.md`, `reports/joint-round13.md`). Joint round
    /// 14: the pivot is lax at the distal radio-ulnar joint's measured
    /// stiffness ([`ForearmPaths::PIVOTED_LAX`]), which keeps T4k and
    /// Biewener, brings Markolf's neutral case into its band and T6h to 10 of
    /// 12 (`reports/joint-round14.md`). Joint round 17: with the joint's
    /// cartilage contact ([`ForearmPaths::PIVOTED_CONTACT`]), which leaves
    /// every rig's reading as it was (`reports/joint-round17.md`). The
    /// unseated atlas elbow, for which
    /// the paths' footprints were not placed, gets none.
    pub fn default_forearm(definition: &ElbowDefinition) -> ForearmPaths {
        if definition.seating.is_some() {
            ForearmPaths::PIVOTED_CONTACT
        } else {
            ForearmPaths::OFF
        }
    }
}

impl Default for ElbowOptions {
    fn default() -> Self {
        Self {
            cut: Vec::new(),
            radial_head: true,
            clearance: None,
            damped: true,
            ligaments: LigamentModel::Lines,
            radius_free: false,
            cartilage: CartilageModel::Foundation,
            ligament_groups: Vec::new(),
            congruent_notch: false,
            radial_play: None,
            rigid_radius: false,
            forearm: None,
            olecranon_stop: true,
            relaxed_muscles: RelaxedMuscles::default(),
        }
    }
}

/// Indices of the elbow's six joint coordinates in the arm's coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElbowCoordinates {
    pub slides: [usize; 3],
    pub flexion: usize,
    /// The second turn: positive carries the hand away from the body (valgus).
    pub valgus: usize,
    /// The third turn, about the long axis of the forearm.
    pub axial: usize,
    /// The radius's two slides on the ulna, when it is freed
    /// ([`ElbowOptions::radius_free`]): towards the radial notch, and
    /// across it.
    pub radius_slides: Option<[usize; 2]>,
    /// The radius's slide along the forearm's axis, when the forearm's axial
    /// paths give it one ([`ForearmPaths::slide`]).
    pub radius_axial: Option<usize>,
    /// When the radial play pivots on the distal radio-ulnar joint
    /// ([`ForearmPaths::pivot`]), `radius_slides` are its two tilts
    /// ([`PIVOT_TURNS`], radians) and this is the distance from the pivot to
    /// the radial head, in metres: a tilt of θ moves the head by θ times it.
    pub pivot_length: Option<f64>,
    /// The pivot's two slides on the ulna when the distal radio-ulnar joint
    /// is lax ([`ForearmPaths::druj`], [`DRUJ_SLIDES`]).
    pub druj_slides: Option<[usize; 2]>,
}

impl ElbowCoordinates {
    /// The five coordinates the hinge did not have.
    pub fn loose(&self) -> [usize; 5] {
        let [x, y, z] = self.slides;
        [x, y, z, self.valgus, self.axial]
    }

    /// The five loose coordinates and, when the radius is freed, its two
    /// slides on the ulna.
    pub fn free(&self) -> Vec<usize> {
        let mut free = self.loose().to_vec();
        if let Some(slides) = self.radius_slides {
            free.extend(slides);
        }
        free.extend(self.radius_axial);
        free.extend(self.druj_slides.into_iter().flatten());
        free
    }

    /// Whether `index` is one of the slides (of the ulna or the radius).
    /// The pivot's tilts are turns and are not slides.
    pub fn is_slide(&self, index: usize) -> bool {
        self.slides.contains(&index)
            || (self.pivot_length.is_none()
                && self
                    .radius_slides
                    .is_some_and(|slides| slides.contains(&index)))
            || self.radius_axial == Some(index)
            || self
                .druj_slides
                .is_some_and(|slides| slides.contains(&index))
    }

    /// The characteristic step of coordinate `index` when solving for
    /// balance: a slide's, a turn's, or for a pivot's tilt the turn that
    /// moves the radial head by a slide's step.
    fn balance_step(&self, index: usize) -> f64 {
        match self.pivot_length {
            Some(length)
                if self
                    .radius_slides
                    .is_some_and(|slides| slides.contains(&index)) =>
            {
                SLIDE_STEP / length
            }
            _ if self.is_slide(index) => SLIDE_STEP,
            _ => TURN_STEP,
        }
    }
}

/// A force on a body, for [`RealElbow::settle`].
#[derive(Clone, Debug, PartialEq)]
pub struct BodyForce {
    pub body: String,
    /// Where the force acts, as a position in the reference pose that moves
    /// with the body.
    pub at: Vector3<f64>,
    /// The force in newtons, in world axes. With `follows` it is given as it
    /// points in the reference pose and turns with the body.
    pub force: Vector3<f64>,
    pub follows: bool,
}

/// What acts on the arm besides gravity, ligaments and joint contact.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Loads {
    /// Tension of every muscle, in newtons, in the order of the model's
    /// muscles, each the whole tension of its tendon (active and passive);
    /// empty for relaxed muscles, which then carry what
    /// [`RealElbow::relaxed_muscles`] says.
    pub muscle_tensions: Vec<f64>,
    /// Joint forces applied directly to coordinates (index, N·m or N).
    pub coordinate_forces: Vec<(usize, f64)>,
    pub body_forces: Vec<BodyForce>,
}

/// What the elbow's tissues are doing in one pose at rest.
#[derive(Clone, Debug)]
pub struct ElbowState {
    /// Each ligament bundle by name.
    pub ligaments: Vec<(String, BundleState)>,
    pub humeroulnar: ContactState,
    pub humeroradial: Option<ContactState>,
    /// The radial head on the radial notch, when the radius is freed.
    pub radioulnar: Option<ContactState>,
    /// The ring's spring, when the radius has play.
    pub annular: Option<AnnularState>,
    /// The radio-ulnar complex's axial spring, when the radius slides along
    /// the forearm.
    pub axial: Option<AxialState>,
    /// The membrane's rods by name, when the forearm has them.
    pub membrane: Vec<(String, BundleState)>,
    /// The radius's distal restraints by name (joint round 11).
    pub restraints: Vec<(String, BundleState)>,
    /// The distal radio-ulnar joint's cartilage contact (joint round 17),
    /// the force on the ulna's seat.
    pub druj_contact: Option<ContactState>,
    /// The olecranon's contact in its fossa (joint round 17), the force on
    /// the ulna's tip.
    pub olecranon: Option<ContactState>,
}

impl ElbowState {
    /// Sum of the two contact forces on the humerus, in world axes, in newtons.
    pub fn joint_force(&self) -> Vector3<f64> {
        self.humeroulnar.force_on_surface
            + self
                .humeroradial
                .map_or_else(Vector3::zeros, |contact| contact.force_on_surface)
    }
}

/// The arm with its real elbow.
#[derive(Clone, Debug)]
pub struct RealElbow {
    pub arm: Arm,
    pub definition: ElbowDefinition,
    pub coordinates: ElbowCoordinates,
    pub humeroulnar: Arc<ContactPair>,
    pub humeroradial: Option<Arc<ContactPair>>,
    /// The radial head on the radial notch, when the radius is freed.
    pub radioulnar: Option<Arc<ContactPair>>,
    /// The ring's spring, when the radius has play.
    pub annular: Option<Arc<AnnularSpring>>,
    /// The distal radio-ulnar joint's spring, when the pivot is lax
    /// ([`ForearmPaths::druj`], joint round 14).
    pub druj: Option<Arc<crate::druj_laxity::DrujSpring>>,
    /// The distal radio-ulnar joint's cartilage contact, the ulnar head's
    /// seat on the sigmoid notch ([`ForearmPaths::druj_contact`], joint
    /// round 17).
    pub druj_contact: Option<Arc<ContactPair>>,
    /// The olecranon's contact in its fossa ([`ElbowOptions::olecranon_stop`],
    /// joint round 17).
    pub olecranon: Option<Arc<ContactPair>>,
    /// The radio-ulnar complex's axial spring, when the radius slides along
    /// the forearm ([`ForearmPaths::slide`]).
    pub axial: Option<Arc<AxialSpring>>,
    /// The membrane's rods ([`ForearmPaths::membrane`]).
    pub membrane: Vec<Arc<LigamentBundle>>,
    /// The radius's distal restraints ([`ForearmPaths::restraints`]).
    pub restraints: Vec<Arc<LigamentBundle>>,
    /// The forearm's paths the elbow was built with (joint round 12: the
    /// options' or the definition's default).
    pub forearm: ForearmPaths,
    /// The line bundles; empty when the ligaments are bodies.
    pub ligaments: Vec<Arc<LigamentBundle>>,
    /// The ligament bodies, when the elbow is held by them.
    pub solid_ligaments: Option<Arc<SolidLigaments>>,
    /// The cartilage layers, when the joint surfaces are solid layers; the
    /// pairs `humeroulnar` and `humeroradial` are then not elements of the
    /// arm (they are kept for their geometry).
    pub cartilage_layers: Option<Arc<SolidLigaments>>,
    /// What the muscles carry when a balance is given no tensions
    /// ([`ElbowOptions::relaxed_muscles`]).
    pub relaxed_muscles: RelaxedMuscles,
}

fn vector(v: &[f64; 3]) -> Vector3<f64> {
    Vector3::new(v[0], v[1], v[2])
}

/// The definition with only the bundles that take part when `groups` are
/// asked for: every bundle without a group, less those a chosen group
/// replaces, and the bundles of the chosen groups.
fn with_groups(
    mut elbow: ElbowDefinition,
    groups: &[String],
) -> Result<ElbowDefinition, ElbowError> {
    for group in groups {
        if !elbow
            .ligaments
            .iter()
            .any(|ligament| ligament.group.as_ref() == Some(group))
        {
            return Err(ElbowError::UnknownGroup(group.clone()));
        }
    }
    let chosen = |name: &String| groups.contains(name);
    elbow.ligaments.retain(|ligament| {
        ligament.group.as_ref().is_none_or(chosen) && !ligament.replaced_by.iter().any(chosen)
    });
    Ok(elbow)
}

impl ElbowDefinition {
    /// The arm definition with this elbow's six joints in place of the hinge.
    ///
    /// One more thing changes. Behind the elbow the arm's muscles pass round
    /// cylinders about the hinge axis that are fixed to the humerus, and a
    /// muscle's attachment on the ulna can lie a fraction of a millimetre
    /// outside such a cylinder (the triceps on the olecranon, until elbow
    /// round E4 fixed its surfaces to the ulna itself). On a hinge
    /// that distance never changes; with the ulna free to shift, the
    /// attachment could pass inside the cylinder, where no path exists. A
    /// cylinder with a forearm attachment that close is therefore carried by
    /// the forearm bone. On the hinge this changes nothing, because a
    /// cylinder turning about its own axis is the same cylinder.
    pub fn applied_to(&self, mut arm: ArmDefinition) -> Result<ArmDefinition, ElbowError> {
        if self.schema != ELBOW_SCHEMA {
            return Err(ElbowError::Schema { found: self.schema });
        }
        if let Some(seating) = &self.seating {
            arm = seat_forearm(arm, seating, &self.ulna, &self.radius)?;
        }
        let ulna = arm
            .bodies
            .iter_mut()
            .find(|body| body.name == self.ulna)
            .ok_or_else(|| ElbowError::UnknownBody(self.ulna.clone()))?;
        let [hinge] = ulna.joints.as_slice() else {
            return Err(ElbowError::NotAHinge {
                body: self.ulna.clone(),
            });
        };
        let kinds: Vec<JointKind> = self.joints.iter().map(|joint| joint.kind).collect();
        let expected = [
            JointKind::Slide,
            JointKind::Slide,
            JointKind::Slide,
            JointKind::Turn,
            JointKind::Turn,
            JointKind::Turn,
        ];
        if kinds != expected || self.joints[3].coordinate != hinge.coordinate {
            return Err(ElbowError::Joints {
                hinge: hinge.coordinate.clone(),
            });
        }
        ulna.joints = self.joints.clone();
        let forearm = [self.ulna.as_str(), self.radius.as_str()];
        for muscle in &mut arm.muscles {
            for wrap in &mut muscle.wraps {
                let Surface::Cylinder {
                    point,
                    axis,
                    radius,
                    ..
                } = &wrap.surface
                else {
                    continue;
                };
                if wrap.body != self.humerus {
                    continue;
                }
                let (point, axis) = (vector(point), vector(axis).normalize());
                let near = [wrap.after_point, wrap.after_point + 1]
                    .into_iter()
                    .filter_map(|index| muscle.points.get(index))
                    .find(|end| {
                        let offset = vector(&end.at) - point;
                        let from_axis = (offset - axis * offset.dot(&axis)).norm();
                        forearm.contains(&end.body.as_str()) && from_axis - radius < WRAP_MARGIN
                    });
                if let Some(end) = near {
                    wrap.body = end.body.clone();
                }
            }
        }
        Ok(arm)
    }
}

/// The massless body that carries the radius's play as two tilts on the
/// distal radio-ulnar joint (joint round 13, [`ForearmPaths::pivot`]).
///
/// The pivot is the forearm's rotation axis's point at the ulnar head: the
/// axis runs from the radial head's centre through the ulnar head, near the
/// fovea at its base (the seating's `forearm_axis`), and in Biewener's rig
/// the distal radio-ulnar joint held the radius's lower end while the head
/// was pushed (`biewener2019`, full). The ulnar head's centre is
/// [`ForearmPathsDefinition::ulnar_head_corrected`], projected on the axis.
/// A tilt of θ about `axis × direction` through it moves the head by L θ
/// along `direction` (L the pivot-to-head distance), and a point of the
/// radius at a fraction f of L from the pivot by f L θ. Each tilt's range is
/// the play's, carried to the head.
fn pivot_body(
    radius: &BodyDefinition,
    axis: &Vector3<f64>,
    directions: [&Vector3<f64>; 2],
    play: &RadialPlay,
    druj: Option<&crate::druj_laxity::DrujLaxity>,
) -> Result<BodyDefinition, ElbowError> {
    let head = vector(&radius.joint_centre);
    let ulnar_head = ForearmPathsDefinition::atlas()?.ulnar_head_corrected(axis);
    let pivot = head + axis * (ulnar_head - head).dot(axis);
    let length = (head - pivot).norm();
    // From the pivot towards the head.
    let up = (head - pivot) / length;
    let tilt = |name: &str, direction: &Vector3<f64>| {
        let about = up.cross(direction);
        JointDefinition {
            coordinate: name.into(),
            kind: JointKind::Turn,
            axis: [about.x, about.y, about.z],
            reference_angle: 0.0,
            range: [-play.range / length, play.range / length],
            source: String::new(),
        }
    };
    // Joint round 14: the joint's laxity, two slides of the pivot on the
    // ulna before its tilts.
    let mut joints: Vec<JointDefinition> = druj
        .map(|laxity| {
            DRUJ_SLIDES
                .iter()
                .zip(directions)
                .map(|(name, along)| JointDefinition {
                    coordinate: (*name).into(),
                    kind: JointKind::Slide,
                    axis: [along.x, along.y, along.z],
                    reference_angle: 0.0,
                    range: [-laxity.range, laxity.range],
                    source: String::new(),
                })
                .collect()
        })
        .unwrap_or_default();
    joints.push(tilt(PIVOT_TURNS[0], directions[0]));
    joints.push(tilt(PIVOT_TURNS[1], directions[1]));
    Ok(BodyDefinition {
        name: PIVOT_BODY.into(),
        parent: radius.parent.clone(),
        joint_centre: [pivot.x, pivot.y, pivot.z],
        joints,
        mass: 0.0,
        centre_of_mass: [pivot.x, pivot.y, pivot.z],
        inertia: [[0.0; 3]; 3],
        meshes: Vec::new(),
        source:
            "Joint round 13: the radial play's pivot on the distal radio-ulnar joint (massless)."
                .into(),
    })
}

/// The forearm's axial spring and membrane rods (joint round 9), for the
/// arm already assembled with the radius's axial slide when asked for.
#[allow(clippy::type_complexity)]
fn forearm_elements(
    arm: &Arm,
    elbow: &ElbowDefinition,
    paths: &ForearmPaths,
) -> Result<
    (
        Option<Arc<AxialSpring>>,
        Vec<Arc<LigamentBundle>>,
        Vec<Arc<LigamentBundle>>,
    ),
    ElbowError,
> {
    if !paths.any() {
        return Ok((None, Vec::new(), Vec::new()));
    }
    if (paths.seat_height != 0.0 || paths.seat_rotation != [0.0; 2] || paths.restraints)
        && !paths.slide
    {
        return Err(ElbowError::SeatNeedsSlide);
    }
    let definition = ForearmPathsDefinition::atlas()?;
    let body = |name: &str| {
        arm.body(name)
            .map(|body| (body.link, body.reference_origin))
            .ok_or_else(|| ElbowError::UnknownBody(name.into()))
    };
    let (radius, radius_origin) = body(&elbow.radius)?;
    let (ulna, ulna_origin) = body(&elbow.ulna)?;
    // Joint round 12: the ulnar head where a wrist of the measured ulnar
    // variance has it (a move along the axis, so no force changes).
    let head = definition.ulnar_head_corrected(&vector(&elbow.joints[5].axis).normalize());
    // The rest's dependence on rotation (joint round 10), about the
    // rotation joint's own axis in the seated arm. With the rotation held
    // (an arm built `holding` it; joint round 12, now that the paths are the
    // seated default) the forearm stays in the reference pose's rotation,
    // the atlas's supination, where the seat does not move: no dependence.
    let pronation_joint = arm
        .definition
        .bodies
        .iter()
        .flat_map(|body| body.joints.iter())
        .find(|joint| joint.coordinate == PRONATION);
    let rotation = match (
        paths.seat_rotation == [0.0; 2],
        arm.coordinate(PRONATION),
        pronation_joint,
    ) {
        (true, ..) | (false, None, _) | (false, _, None) => None,
        (false, Some(coordinate), Some(joint)) => Some(SeatRotation {
            coordinate,
            axis_in_ulna: vector(&joint.axis).normalize(),
            slope: paths.seat_rotation,
        }),
    };
    let axial = paths.slide.then(|| {
        Arc::new(AxialSpring {
            name: "radioulnar_axial".into(),
            radius_link: radius,
            ulna_link: ulna,
            on_radius: head - radius_origin,
            on_ulna: head - ulna_origin,
            axis_in_ulna: vector(&elbow.joints[5].axis).normalize(),
            stiffness: RESIDUAL_STIFFNESS,
            rest: paths.seat_height,
            rotation,
        })
    });
    // Zero-load length of a rod: its length in neutral rotation with the
    // radius at its seat (constructed). With the rotation held, in the held
    // (reference) rotation instead.
    let mut neutral = arm.reference_pose();
    if let Some(index) = arm.coordinate("forearm_pronation") {
        neutral[index] = 0.0;
    }
    let skeleton = arm.model.skeleton();
    let kinematics = skeleton.kinematics(&neutral)?;
    let state = SkeletonState {
        skeleton,
        q: &neutral,
        kinematics: &kinematics,
        motion: None,
    };
    let rod = |name: &str,
               on_radius: [f64; 3],
               on_ulna: [f64; 3],
               stiffness: f64,
               toe: f64,
               over_arc: bool|
     -> Result<Arc<LigamentBundle>, ElbowError> {
        let points = [
            PointDefinition {
                body: elbow.radius.clone(),
                at: on_radius,
            },
            PointDefinition {
                body: elbow.ulna.clone(),
                at: on_ulna,
            },
        ];
        let path = path_on(name, &points, &[], &arm.bodies)?;
        let probe = LigamentBundle {
            name: name.into(),
            path: path.clone(),
            law: LigamentLaw::from_linear_stiffness(1.0, 0.0, 0.01),
            damping: 0.0,
        };
        let mut length = probe.state(&state)?.length;
        if over_arc {
            // Just taut where it is longest over ±60° of rotation, the
            // radius at its seat (joint round 11, constructed): the atlas's
            // lines change length 6-15 % over that arc against 3-5 % in vivo
            // (`shiode2024`), so rotation alone is not let tension them.
            if let Some(index) = arm.coordinate(PRONATION) {
                for step in -12..=12 {
                    let mut q = neutral.clone();
                    q[index] = (5.0 * f64::from(step)).to_radians();
                    let kinematics = skeleton.kinematics(&q)?;
                    let turned = SkeletonState {
                        skeleton,
                        q: &q,
                        kinematics: &kinematics,
                        motion: None,
                    };
                    length = length.max(probe.state(&turned)?.length);
                }
            }
        }
        Ok(Arc::new(LigamentBundle {
            name: name.into(),
            path,
            law: LigamentLaw::from_linear_stiffness(length, stiffness, 0.5 * toe / length),
            damping: 0.0,
        }))
    };
    // Joint round 15: the rods' ulnar ends where the shortened ulna has them.
    let towards_elbow = vector(&elbow.joints[5].axis).normalize();
    let mut membrane = Vec::new();
    if paths.membrane {
        let per_rod = MEMBRANE_STIFFNESS / definition.membrane.len().max(1) as f64;
        for found in &definition.membrane {
            let on_ulna = definition.on_ulna_corrected(&found.on_ulna, &towards_elbow);
            // Joint round J27: the toe runs to 1 % strain, as the restraints'.
            let length = (vector(&found.on_radius) - on_ulna).norm();
            membrane.push(rod(
                &found.name,
                found.on_radius,
                on_ulna.into(),
                per_rod,
                2.0 * MEMBRANE_TOE_STRAIN * length,
                false,
            )?);
        }
    }
    let mut restraints = Vec::new();
    if paths.restraints {
        for restraint in RESTRAINTS {
            let found = definition
                .restraints
                .iter()
                .find(|r| r.name == restraint.name)
                .ok_or_else(|| ElbowError::UnknownBody(restraint.name.into()))?;
            let on_ulna = definition.on_ulna_corrected(&found.on_ulna, &towards_elbow);
            let length = (vector(&found.on_radius) - on_ulna).norm();
            restraints.push(rod(
                restraint.name,
                found.on_radius,
                on_ulna.into(),
                restraint.stiffness,
                2.0 * restraint.toe_strain * length,
                true,
            )?);
        }
        // The annular capture: a rod along the rotation axis from the
        // radius's joint centre (held by the ulna, where the ring is) to a
        // point 20 mm towards the hand on the radius. Both ends lie on the
        // axis, so rotation leaves it alone; a radius moving towards the hand
        // stretches it by as much (constructed).
        let along = {
            // The rotation joint's axis, or the forearm's when the rotation
            // is held.
            let a = pronation_joint.map_or(towards_elbow, |joint| vector(&joint.axis).normalize());
            if a.dot(&towards_elbow) < 0.0 {
                -a
            } else {
                a
            }
        };
        let centre = radius_origin;
        let below = centre - along * 0.02;
        restraints.push(rod(
            "annular_capture",
            below.into(),
            centre.into(),
            ANNULAR_CAPTURE_STIFFNESS,
            ANNULAR_CAPTURE_TOE,
            false,
        )?);
    }
    Ok((axial, membrane, restraints))
}

impl RealElbow {
    /// The atlas arm with the atlas elbow.
    pub fn atlas(tendon: Tendon) -> Result<Self, ElbowError> {
        Self::assemble(
            serde_json::from_str(ATLAS_ARM_JSON)?,
            serde_json::from_str(ATLAS_ELBOW_JSON)?,
            tendon,
            &ElbowOptions::default(),
        )
    }

    /// Builds the arm with the elbow described by `elbow` in place of its hinge.
    pub fn assemble(
        arm: ArmDefinition,
        elbow: ElbowDefinition,
        tendon: Tendon,
        options: &ElbowOptions,
    ) -> Result<Self, ElbowError> {
        let elbow = with_groups(elbow, &options.ligament_groups)?;
        let forearm = options
            .forearm
            .unwrap_or_else(|| ElbowOptions::default_forearm(&elbow));
        if elbow.seating.is_some()
            && (!matches!(options.ligaments, LigamentModel::Lines)
                || !matches!(options.cartilage, CartilageModel::Foundation))
        {
            return Err(ElbowError::SeatedNeedsLines);
        }
        let radioulnar = if options.radius_free {
            let LigamentModel::Solids { definition, .. } = &options.ligaments else {
                return Err(ElbowError::RadiusNeedsRing);
            };
            Some(
                definition
                    .radioulnar
                    .clone()
                    .ok_or(ElbowError::RadiusNeedsRing)?,
            )
        } else {
            None
        };
        // The play asked for, else the definition's unless the radius is
        // held rigid.
        let radial_play = options
            .radial_play
            .or(elbow.radial_play.filter(|_| !options.rigid_radius));
        if options.radius_free && radial_play.is_some() {
            return Err(ElbowError::PlayAndFree);
        }
        let mut arm = elbow.applied_to(arm)?;
        // The play's slide directions in the reference pose and the forearm
        // rotation the radius is seated in.
        let mut play_frame = None;
        let mut pivot_length = None;
        let mut druj_centre = None;
        if let Some(play) = &radial_play {
            let body = arm
                .bodies
                .iter_mut()
                .find(|body| body.name == elbow.radius)
                .ok_or_else(|| ElbowError::UnknownBody(elbow.radius.clone()))?;
            let axis = vector(&elbow.joints[5].axis).normalize();
            // The thumb side is the subject's lateral one in the reference
            // pose; the builder places the seated axis's proximal point in
            // the same frame (joint round J24).
            let (dorsal, lateral) = crate::radial_play::slide_directions(
                &axis,
                &vector(&elbow.joints[0].axis),
                &vector(&elbow.joints[2].axis),
            );
            let slide = |name: &str, along: &Vector3<f64>| JointDefinition {
                coordinate: name.into(),
                kind: JointKind::Slide,
                axis: [along.x, along.y, along.z],
                reference_angle: 0.0,
                range: [-play.range, play.range],
                source: String::new(),
            };
            let reference_rotation = body
                .joints
                .iter()
                .find(|joint| joint.kind == JointKind::Turn)
                .map_or(0.0, |joint| joint.reference_angle);
            play_frame = Some((dorsal, lateral, reference_rotation));
            if forearm.pivot {
                let pivot = pivot_body(
                    body,
                    &axis,
                    [&dorsal, &lateral],
                    play,
                    forearm.druj.as_ref(),
                )?;
                druj_centre = forearm.druj.map(|_| vector(&pivot.joint_centre));
                pivot_length =
                    Some((vector(&body.joint_centre) - vector(&pivot.joint_centre)).norm());
                body.parent = Some(PIVOT_BODY.into());
                let at = arm
                    .bodies
                    .iter()
                    .position(|body| body.name == elbow.radius)
                    .ok_or_else(|| ElbowError::UnknownBody(elbow.radius.clone()))?;
                arm.bodies.insert(at, pivot);
            } else {
                let mut joints = vec![
                    slide(RADIAL_PLAY_SLIDES[0], &dorsal),
                    slide(RADIAL_PLAY_SLIDES[1], &lateral),
                ];
                joints.append(&mut body.joints);
                body.joints = joints;
            }
        }
        if let Some(joint) = &radioulnar {
            let body = arm
                .bodies
                .iter_mut()
                .find(|body| body.name == elbow.radius)
                .ok_or_else(|| ElbowError::UnknownBody(elbow.radius.clone()))?;
            let slide = |name: &str, axis: &[f64; 3]| JointDefinition {
                coordinate: name.into(),
                kind: JointKind::Slide,
                axis: *axis,
                reference_angle: 0.0,
                range: [-joint.slide_range, joint.slide_range],
                source: String::new(),
            };
            let mut joints = vec![
                slide(RADIUS_SLIDES[0], &joint.slides[0]),
                slide(RADIUS_SLIDES[1], &joint.slides[1]),
            ];
            joints.append(&mut body.joints);
            body.joints = joints;
        }
        if forearm.slide {
            let body = arm
                .bodies
                .iter_mut()
                .find(|body| body.name == elbow.radius)
                .ok_or_else(|| ElbowError::UnknownBody(elbow.radius.clone()))?;
            body.joints.insert(
                0,
                JointDefinition {
                    coordinate: RADIUS_AXIAL_SLIDE.into(),
                    kind: JointKind::Slide,
                    axis: elbow.joints[5].axis,
                    reference_angle: 0.0,
                    range: [-AXIAL_RANGE, AXIAL_RANGE],
                    source: String::new(),
                },
            );
        }
        let mut arm = Arm::assemble(arm, tendon)?;
        let index = |joint: usize| {
            arm.coordinate(&elbow.joints[joint].coordinate)
                .ok_or_else(|| ElbowError::Joints {
                    hinge: elbow.joints[3].coordinate.clone(),
                })
        };
        let coordinates = ElbowCoordinates {
            slides: [index(0)?, index(1)?, index(2)?],
            flexion: index(3)?,
            valgus: index(4)?,
            axial: index(5)?,
            radius_slides: {
                let find = |name: &str| {
                    arm.coordinate(name)
                        .ok_or_else(|| ElbowError::UnknownBody(name.into()))
                };
                match (&radioulnar, &radial_play) {
                    (Some(_), _) => Some([find(RADIUS_SLIDES[0])?, find(RADIUS_SLIDES[1])?]),
                    (None, Some(_)) if pivot_length.is_some() => {
                        Some([find(PIVOT_TURNS[0])?, find(PIVOT_TURNS[1])?])
                    }
                    (None, Some(_)) => {
                        Some([find(RADIAL_PLAY_SLIDES[0])?, find(RADIAL_PLAY_SLIDES[1])?])
                    }
                    (None, None) => None,
                }
            },
            radius_axial: if forearm.slide {
                Some(
                    arm.coordinate(RADIUS_AXIAL_SLIDE)
                        .ok_or_else(|| ElbowError::UnknownBody(RADIUS_AXIAL_SLIDE.into()))?,
                )
            } else {
                None
            },
            pivot_length,
            druj_slides: match druj_centre {
                Some(_) => {
                    let find = |name: &str| {
                        arm.coordinate(name)
                            .ok_or_else(|| ElbowError::UnknownBody(name.into()))
                    };
                    Some([find(DRUJ_SLIDES[0])?, find(DRUJ_SLIDES[1])?])
                }
                None => None,
            },
        };
        let body = |name: &str| {
            arm.body(name)
                .map(|body| (body.link, body.reference_origin))
                .ok_or_else(|| ElbowError::UnknownBody(name.into()))
        };
        let (humerus, humerus_origin) = body(&elbow.humerus)?;
        let (ulna, ulna_origin) = body(&elbow.ulna)?;
        let (radius, radius_origin) = body(&elbow.radius)?;
        // Every link frame is parallel to the world in the reference pose,
        // so a reference position becomes a link position by a shift.
        let shifted = |points: Vec<PatchPoint>, origin: Vector3<f64>| -> Vec<PatchPoint> {
            points
                .into_iter()
                .map(|point| PatchPoint {
                    position: point.position - origin,
                    area: point.area,
                })
                .collect()
        };
        let foundation = CartilageDefinition::foundation;
        let damping = |cartilage: &CartilageDefinition| {
            if options.damped {
                (cartilage.damping, cartilage.damping_depth)
            } else {
                (0.0, 0.0)
            }
        };

        let pair = &elbow.humeroulnar;
        let trochlea = Revolution {
            point: vector(&pair.axis_point),
            axis: vector(&pair.axis).normalize(),
            profile: Profile {
                centre: pair.profile_centre,
                half_width: pair.profile_half_width,
                coefficients: pair.profile_coefficients.clone(),
                ramp: pair.profile_ramp.unwrap_or(0.0),
            },
            flank: pair.flank.as_ref().map(FlankDefinition::flank),
        };
        let notch_range = (
            (pair.notch_along[0], pair.notch_along[1]),
            (pair.notch_angles[0], pair.notch_angles[1]),
            vector(&pair.zero_direction).normalize(),
            (pair.notch_grid[0], pair.notch_grid[1]),
            options.clearance.unwrap_or(pair.clearance),
        );
        let mut notch = match (&pair.incongruity, options.congruent_notch) {
            (Some(gap), false) => gap.patch(
                &trochlea,
                notch_range.0,
                notch_range.1,
                &notch_range.2,
                notch_range.3,
                notch_range.4,
            ),
            _ => trochlea.patch(
                notch_range.0,
                notch_range.1,
                &notch_range.2,
                notch_range.3,
                notch_range.4,
            ),
        };
        if let Some(outline) = &pair.outline {
            outline.trim(
                &mut notch,
                pair.notch_along,
                pair.notch_angles,
                pair.notch_grid,
            );
        }
        let layers = pair.layers.as_ref().map(|layers| {
            let cells = notch_cells(
                layers.coronoid_angle,
                notch_range.0,
                notch_range.1,
                notch_range.3,
            );
            layers.layers(&cells, &humerus_origin)
        });
        let (viscous, depth) = damping(&pair.cartilage);
        let humeroulnar = Arc::new(ContactPair {
            name: "humeroulnar".into(),
            surface_link: humerus,
            surface: ArticularSurface::Revolution(Revolution {
                point: trochlea.point - humerus_origin,
                ..trochlea
            }),
            patch_link: ulna,
            points: shifted(notch, ulna_origin),
            foundation: foundation(&pair.cartilage),
            damping: viscous,
            damping_depth: depth,
            layers,
        });

        let pair = &elbow.humeroradial;
        let humeroradial = if options.radial_head {
            let centre = vector(&pair.centre);
            let pole = vector(&pair.dish_pole).normalize();
            let reach = pair.radius + options.clearance.unwrap_or(pair.clearance);
            // A mate of the ball, or a sphere of its own.
            let (dish_centre, dish_radius, middle) = match &pair.dish {
                Some(own) => {
                    let axis = vector(&own.axis).normalize();
                    let further = options.clearance.map_or(0.0, |c| c - pair.clearance);
                    (vector(&own.centre) + axis * further, own.radius, axis)
                }
                None => (centre, reach, pole),
            };
            let dish = sphere_cap_patch(
                &dish_centre,
                dish_radius,
                &middle,
                pair.dish_half_angle,
                (pair.dish_grid[0], pair.dish_grid[1]),
            );
            let layers = pair.layers.as_ref().map(|layers| {
                layers.layers(
                    &dish,
                    (&dish_centre, &middle, pair.dish_half_angle),
                    &humerus_origin,
                )
            });
            let (viscous, depth) = damping(&pair.cartilage);
            Some(Arc::new(ContactPair {
                name: "humeroradial".into(),
                surface_link: humerus,
                surface: ArticularSurface::Sphere {
                    centre: centre - humerus_origin,
                    radius: pair.radius,
                },
                patch_link: radius,
                points: shifted(dish, radius_origin),
                foundation: foundation(&pair.cartilage),
                damping: viscous,
                damping_depth: depth,
                layers,
            }))
        } else {
            None
        };

        let radioulnar = match &radioulnar {
            Some(joint) => {
                let head = Revolution {
                    point: vector(&joint.axis_point),
                    axis: vector(&joint.axis).normalize(),
                    profile: Profile {
                        centre: 0.0,
                        half_width: 1.0,
                        coefficients: vec![joint.radius],
                        ramp: 0.0,
                    },
                    flank: None,
                };
                let notch = head.patch(
                    (joint.notch_along[0], joint.notch_along[1]),
                    (joint.notch_angles[0], joint.notch_angles[1]),
                    &vector(&joint.zero_direction).normalize(),
                    (joint.notch_grid[0], joint.notch_grid[1]),
                    joint.clearance,
                );
                let (viscous, depth) = damping(&joint.cartilage);
                Some(Arc::new(ContactPair {
                    name: "radioulnar".into(),
                    surface_link: radius,
                    surface: ArticularSurface::Revolution(Revolution {
                        point: head.point - radius_origin,
                        ..head
                    }),
                    patch_link: ulna,
                    points: shifted(notch, ulna_origin),
                    foundation: foundation(&joint.cartilage),
                    damping: viscous,
                    damping_depth: depth,
                    layers: None,
                }))
            }
            None => None,
        };

        let solids = match &options.ligaments {
            LigamentModel::Lines => {
                for prefix in &options.cut {
                    if !elbow
                        .ligaments
                        .iter()
                        .any(|ligament| ligament.name.starts_with(prefix.as_str()))
                    {
                        return Err(ElbowError::UnknownLigament(prefix.clone()));
                    }
                }
                None
            }
            LigamentModel::Solids {
                definition,
                options: solid_options,
            } => {
                let mut chosen = solid_options.clone();
                chosen.cut.extend(options.cut.iter().cloned());
                let start = arm.reference_pose();
                Some(Arc::new(LigamentSolids::element(
                    &arm, definition, &chosen, start,
                )?))
            }
        };
        let mut ligaments = Vec::new();
        for ligament in elbow.ligaments.iter().filter(|_| solids.is_none()) {
            if options
                .cut
                .iter()
                .any(|prefix| ligament.name.starts_with(prefix.as_str()))
            {
                continue;
            }
            ligaments.push(Arc::new(LigamentBundle {
                name: ligament.name.clone(),
                path: path_on(
                    &ligament.name,
                    &ligament.points,
                    &ligament.wraps,
                    &arm.bodies,
                )?,
                law: LigamentLaw::from_linear_stiffness(
                    ligament.zero_load_length,
                    ligament.stiffness,
                    ligament.toe_strain,
                ),
                damping: if options.damped {
                    ligament.damping
                } else {
                    0.0
                },
            }));
        }

        let layers = match &options.cartilage {
            CartilageModel::Foundation => None,
            CartilageModel::Layers {
                definition,
                options: chosen,
            } => {
                if options.clearance.is_some() {
                    return Err(ElbowError::LayersKeepClearance);
                }
                let mut kept = (**definition).clone();
                if !options.radial_head {
                    kept.contacts
                        .retain(|contact| contact.name != "humeroradial");
                }
                Some(Arc::new(CartilageLayers::element(
                    &arm,
                    &kept,
                    chosen,
                    arm.reference_pose(),
                )?))
            }
        };
        let mut elements: Vec<Arc<dyn ForceElement>> = Vec::new();
        match &layers {
            Some(layers) => elements.push(layers.clone()),
            None => {
                elements.push(humeroulnar.clone());
                if let Some(pair) = &humeroradial {
                    elements.push(pair.clone());
                }
            }
        }
        if let Some(pair) = &radioulnar {
            elements.push(pair.clone());
        }
        let annular = match (&radial_play, play_frame) {
            (Some(play), Some((dorsal, lateral, reference_rotation))) => {
                let point = vector(&elbow.seating.as_ref().map_or_else(
                    || {
                        arm.definition
                            .bodies
                            .iter()
                            .find(|body| body.name == elbow.radius)
                            .map_or([0.0; 3], |body| body.joint_centre)
                    },
                    |seating| seating.forearm_point,
                ));
                let spring = Arc::new(AnnularSpring {
                    name: "annular_play".into(),
                    radius_link: radius,
                    ulna_link: ulna,
                    on_radius: point - radius_origin,
                    on_ulna: point - ulna_origin,
                    axis_in_ulna: vector(&elbow.joints[5].axis).normalize(),
                    dorsal_in_ulna: dorsal,
                    lateral_in_ulna: lateral,
                    marker_in_radius: dorsal,
                    reference_rotation,
                    play: *play,
                    // Joint round 12: the ring net of the forearm's fibres.
                    // The dorsal slide points back, so anterior travel is
                    // its negative sense; the lateral one points away from
                    // the notch.
                    signed: forearm.ring.map(|net| {
                        [
                            [net.anterior, net.posterior],
                            [play.stiffness[1], net.lateral],
                        ]
                    }),
                });
                elements.push(spring.clone());
                Some(spring)
            }
            _ => None,
        };
        // Joint round 14: the distal radio-ulnar joint's spring, at the pivot.
        let druj = match (forearm.druj, druj_centre, play_frame) {
            (Some(laxity), Some(centre), Some((dorsal, lateral, reference_rotation))) => {
                let spring = Arc::new(crate::druj_laxity::DrujSpring {
                    name: "druj_laxity".into(),
                    radius_link: radius,
                    ulna_link: ulna,
                    on_radius: centre - radius_origin,
                    on_ulna: centre - ulna_origin,
                    axis_in_ulna: vector(&elbow.joints[5].axis).normalize(),
                    dorsal_in_ulna: dorsal,
                    lateral_in_ulna: lateral,
                    marker_in_radius: dorsal,
                    reference_rotation,
                    laxity,
                });
                elements.push(spring.clone());
                Some(spring)
            }
            _ => None,
        };
        // Joint round 17: the distal radio-ulnar joint's cartilage contact.
        // It and the olecranon's stop take the humero-ulnar cartilage's law
        // (joint round J22), so that the one law of `elbow-spec.toml` acts
        // in every cartilage contact of the elbow and forearm.
        let elbow_cartilage = &elbow.humeroulnar.cartilage;
        let druj_contact = if forearm.druj_contact {
            let mut druj = crate::druj_contact::DrujContactDefinition::atlas()?;
            druj.cartilage.take_law(elbow_cartilage);
            let pair =
                Arc::new(druj.pair((ulna, ulna_origin), (radius, radius_origin), options.damped));
            elements.push(pair.clone());
            Some(pair)
        } else {
            None
        };
        // Joint round 17: the olecranon's contact in its fossa.
        let olecranon = if options.olecranon_stop && elbow.seating.is_some() {
            let mut stop = crate::olecranon_stop::OlecranonContactDefinition::atlas()?;
            stop.cartilage.take_law(elbow_cartilage);
            let pair = Arc::new(stop.pair(
                (ulna, ulna_origin),
                (humerus, humerus_origin),
                options.damped,
            ));
            elements.push(pair.clone());
            Some(pair)
        } else {
            None
        };
        let (axial, membrane, restraints) = forearm_elements(&arm, &elbow, &forearm)?;
        if let Some(spring) = &axial {
            elements.push(spring.clone());
        }
        for rod in membrane.iter().chain(&restraints) {
            elements.push(rod.clone());
        }
        for ligament in &ligaments {
            elements.push(ligament.clone());
        }
        if let Some(solids) = &solids {
            elements.push(solids.clone());
        }
        arm.model = arm.model.with_elements(elements);
        Ok(Self {
            arm,
            definition: elbow,
            coordinates,
            humeroulnar,
            humeroradial,
            radioulnar,
            annular,
            druj,
            druj_contact,
            olecranon,
            axial,
            membrane,
            restraints,
            forearm,
            ligaments,
            solid_ligaments: solids,
            cartilage_layers: layers,
            relaxed_muscles: options.relaxed_muscles,
        })
    }

    /// What the cartilage layers are doing with the arm at rest in pose `q`
    /// (they are balanced there first); `None` with the elastic foundation.
    pub fn cartilage_state(
        &self,
        q: &DVector<f64>,
    ) -> Result<Option<SolidLigamentState>, ElbowError> {
        let Some(layers) = &self.cartilage_layers else {
            return Ok(None);
        };
        let skeleton = self.arm.model.skeleton();
        let kinematics = skeleton.kinematics(q)?;
        let state = SkeletonState {
            skeleton,
            q,
            kinematics: &kinematics,
            motion: None,
        };
        let mut forces = vec![Vector6::zeros(); skeleton.link_count()];
        layers.apply(&state, &mut forces)?;
        Ok(layers.last_state())
    }

    /// What the ligament bodies are doing with the arm at rest in pose `q`
    /// (they are balanced there first); `None` when the ligaments are lines.
    pub fn solid_state(&self, q: &DVector<f64>) -> Result<Option<SolidLigamentState>, ElbowError> {
        let Some(solids) = &self.solid_ligaments else {
            return Ok(None);
        };
        let skeleton = self.arm.model.skeleton();
        let kinematics = skeleton.kinematics(q)?;
        let state = SkeletonState {
            skeleton,
            q,
            kinematics: &kinematics,
            motion: None,
        };
        let mut forces = vec![Vector6::zeros(); skeleton.link_count()];
        solids.apply(&state, &mut forces)?;
        Ok(solids.last_state())
    }

    /// Each cartilage contact's deepest overlap in `state` against its
    /// pressure law's validity bound (joint round J23): the humero-ulnar
    /// and humero-radial joints, and the radio-ulnar, distal radio-ulnar
    /// and olecranon contacts when the elbow has them.
    pub fn overlap_checks(&self, state: &ElbowState) -> Vec<OverlapCheck> {
        let check =
            |contact: &'static str, pair: &ContactPair, found: &ContactState| OverlapCheck {
                contact,
                share: found.peak_overlap_share,
                bound: deepest_valid_overlap(pair.foundation.law),
            };
        let mut checks = vec![check("humeroulnar", &self.humeroulnar, &state.humeroulnar)];
        let others = [
            ("humeroradial", &self.humeroradial, &state.humeroradial),
            ("radioulnar", &self.radioulnar, &state.radioulnar),
            ("druj_contact", &self.druj_contact, &state.druj_contact),
            ("olecranon", &self.olecranon, &state.olecranon),
        ];
        for (contact, pair, found) in others {
            if let (Some(pair), Some(found)) = (pair, found) {
                checks.push(check(contact, pair, found));
            }
        }
        checks
    }

    /// What ligaments and cartilage are doing with the arm at rest in pose `q`.
    pub fn state(&self, q: &DVector<f64>) -> Result<ElbowState, ElbowError> {
        let skeleton = self.arm.model.skeleton();
        let kinematics = skeleton.kinematics(q)?;
        let state = SkeletonState {
            skeleton,
            q,
            kinematics: &kinematics,
            motion: None,
        };
        let mut ligaments = Vec::with_capacity(self.ligaments.len());
        for ligament in &self.ligaments {
            ligaments.push((ligament.name.clone(), ligament.state(&state)?));
        }
        // With cartilage layers, the two joints as the layers' contacts
        // report them.
        let layered = self.cartilage_state(q)?;
        let from_layers = |name: &str| -> Option<ContactState> {
            let found = layered.as_ref()?;
            let (_, load) = found.layer_loads.iter().find(|(n, _)| n == name)?;
            let thickness = if name == "humeroradial" {
                self.definition.humeroradial.cartilage.thickness
            } else {
                self.definition.humeroulnar.cartilage.thickness
            };
            let peak_depth = (-load.smallest_gap).max(0.0);
            Some(ContactState {
                force_on_surface: load.force,
                moment_on_surface: load.moment,
                total_pressure_force: load.total_pressure_force,
                area: load.area,
                peak_pressure: load.peak_pressure,
                peak_depth,
                peak_overlap_share: peak_depth / thickness,
                smallest_gap: load.smallest_gap,
                energy: 0.0,
                dissipation: 0.0,
            })
        };
        let humeroulnar = match from_layers("humeroulnar") {
            Some(found) => found,
            None => self.humeroulnar.state(&state)?,
        };
        let humeroradial = match (&self.humeroradial, layered.is_some()) {
            (Some(_), true) => from_layers("humeroradial"),
            (Some(pair), false) => Some(pair.state(&state)?),
            (None, _) => None,
        };
        Ok(ElbowState {
            ligaments,
            humeroulnar,
            humeroradial,
            radioulnar: match &self.radioulnar {
                Some(pair) => Some(pair.state(&state)?),
                None => None,
            },
            annular: match &self.annular {
                Some(spring) => Some(spring.state(&state)?),
                None => None,
            },
            axial: match &self.axial {
                Some(spring) => Some(spring.state(&state)?),
                None => None,
            },
            membrane: self
                .membrane
                .iter()
                .map(|rod| Ok((rod.name.clone(), rod.state(&state)?)))
                .collect::<Result<_, ElementError>>()?,
            restraints: self
                .restraints
                .iter()
                .map(|rod| Ok((rod.name.clone(), rod.state(&state)?)))
                .collect::<Result<_, ElementError>>()?,
            druj_contact: match &self.druj_contact {
                Some(pair) => Some(pair.state(&state)?),
                None => None,
            },
            olecranon: match &self.olecranon {
                Some(pair) => Some(pair.state(&state)?),
                None => None,
            },
        })
    }

    /// The joint forces of `loads` in pose `q`.
    pub fn applied(&self, q: &DVector<f64>, loads: &Loads) -> Result<DVector<f64>, ElbowError> {
        let model = &self.arm.model;
        let skeleton = model.skeleton();
        let mut forces = DVector::zeros(skeleton.coordinate_count());
        let kinematics = skeleton.kinematics(q)?;
        let given = !loads.muscle_tensions.is_empty();
        if given && loads.muscle_tensions.len() != model.muscles().len() {
            return Err(ElbowError::WrongLength {
                expected: model.muscles().len(),
                found: loads.muscle_tensions.len(),
            });
        }
        if given || self.relaxed_muscles == RelaxedMuscles::Passive {
            for (index, muscle) in model.muscles().iter().enumerate() {
                let path = muscle
                    .path
                    .state_in(skeleton, q, &kinematics)
                    .map_err(|source| ArmError::Path {
                        muscle: muscle.name.clone(),
                        source,
                    })?;
                let tension = match loads.muscle_tensions.get(index) {
                    Some(tension) => *tension,
                    None => passive_tension(muscle, model.tendon(), path.length)?,
                };
                forces += path.moment_arms * tension;
            }
        }
        for &(coordinate, force) in &loads.coordinate_forces {
            if coordinate >= forces.len() {
                return Err(ElbowError::WrongLength {
                    expected: forces.len(),
                    found: coordinate + 1,
                });
            }
            forces[coordinate] += force;
        }
        if !loads.body_forces.is_empty() {
            let mut on_links = vec![Vector6::zeros(); skeleton.link_count()];
            for load in &loads.body_forces {
                let body = self
                    .arm
                    .body(&load.body)
                    .ok_or_else(|| ElbowError::UnknownBody(load.body.clone()))?;
                let at = self.arm.carried(body, &load.at, &kinematics)?;
                let force = if load.follows {
                    kinematics.rotation(body.link)? * load.force
                } else {
                    load.force
                };
                on_links[body.link] += kinematics.force_on_link(body.link, &force, &at)?;
            }
            forces += skeleton.generalized_force(q, &on_links)?;
        }
        Ok(forces)
    }

    /// Each muscle's tension when relaxed in pose `q`, in newtons, in the
    /// order of the model's muscles: its passive fibre tension along the
    /// tendon (joint round 19, [`RelaxedMuscles::Passive`]), whatever
    /// [`RealElbow::relaxed_muscles`] says.
    pub fn passive_tensions(&self, q: &DVector<f64>) -> Result<Vec<f64>, ElbowError> {
        let model = &self.arm.model;
        let skeleton = model.skeleton();
        let kinematics = skeleton.kinematics(q)?;
        model
            .muscles()
            .iter()
            .map(|muscle| {
                let path = muscle
                    .path
                    .state_in(skeleton, q, &kinematics)
                    .map_err(|source| ArmError::Path {
                        muscle: muscle.name.clone(),
                        source,
                    })?;
                passive_tension(muscle, model.tendon(), path.length)
            })
            .collect()
    }

    /// The pose in which gravity, ligaments, joint contact and `loads`
    /// balance along the coordinates `free`, starting from `start`; the
    /// other coordinates keep their starting values.
    pub fn settle(
        &self,
        start: &DVector<f64>,
        free: &[usize],
        loads: &Loads,
    ) -> Result<StaticSolution, ElbowError> {
        self.settle_observed(start, free, loads, StaticSettings::default(), &mut |_| {})
    }

    /// As [`RealElbow::settle`], with the settings of the search given and
    /// with `observer` shown the starting pose and the pose after every
    /// accepted step (see [`StaticProblem::solve_observed`]). The out-of-
    /// balance force of a slide is measured over a step of one millimetre
    /// and that of a turn over a step of 0.05 radian.
    pub fn settle_observed(
        &self,
        start: &DVector<f64>,
        free: &[usize],
        loads: &Loads,
        settings: StaticSettings,
        observer: &mut dyn FnMut(&StaticIterate),
    ) -> Result<StaticSolution, ElbowError> {
        let model = &self.arm.model;
        let coordinates = self.coordinates;
        let step: Vec<f64> = free
            .iter()
            .map(|index| coordinates.balance_step(*index))
            .collect();
        let applied = |q: &DVector<f64>| {
            self.applied(q, loads)
                .map_err(|error| StaticsError::Applied(error.to_string()))
        };
        let problem = StaticProblem {
            skeleton: model.skeleton(),
            elements: model.elements(),
            free,
            step: &step,
            applied: &applied,
        };
        Ok(problem.solve_observed(start, settings, observer)?)
    }

    /// Orientation and position of the ulna in the humerus's frame.
    pub fn ulna_on_humerus(
        &self,
        q: &DVector<f64>,
    ) -> Result<(Matrix3<f64>, Vector3<f64>), ElbowError> {
        let kinematics = self.arm.model.skeleton().kinematics(q)?;
        let (humerus, ulna) = (self.humeroulnar.surface_link, self.humeroulnar.patch_link);
        let to_humerus = kinematics.rotation(humerus)?.transpose();
        Ok((
            to_humerus * kinematics.rotation(ulna)?,
            to_humerus * (kinematics.origin(ulna)? - kinematics.origin(humerus)?),
        ))
    }
}

/// A relaxed muscle's tension along its tendon at muscle–tendon length
/// `length` (no activation, at rest): with a rigid tendon the fibres take up
/// the whole length beyond the tendon's slack length; with a stretchy one
/// the tendon stretches until it carries what the fibres do. A path too
/// short for its tendon is slack and carries nothing.
fn passive_tension(muscle: &Muscle, tendon: Tendon, length: f64) -> Result<f64, ElbowError> {
    let found = match tendon {
        Tendon::Rigid => muscle.parameters.rigid_tendon(length, 0.0, 0.0),
        Tendon::Stretchy => muscle.parameters.equilibrium(length, 0.0, 0.0),
    };
    match found {
        Ok(state) => Ok(state.tendon_force),
        Err(MuscleError::TooShort { .. }) => Ok(0.0),
        Err(source) => Err(ElbowError::Passive {
            muscle: muscle.name.clone(),
            source,
        }),
    }
}

/// The screw motion that carries a body from one pose to another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Screw {
    /// Unit vector along the axis.
    pub axis: Vector3<f64>,
    /// The point of the axis nearest the origin of the frame.
    pub point: Vector3<f64>,
    /// Turn about the axis, in radians (never negative).
    pub angle: f64,
    /// Slide along the axis, in metres.
    pub slide: f64,
}

/// The screw between two poses of a body (orientation and position of its
/// frame in a fixed frame). `None` when the body did not turn.
pub fn screw_between(
    from: &(Matrix3<f64>, Vector3<f64>),
    to: &(Matrix3<f64>, Vector3<f64>),
) -> Option<Screw> {
    // A point fixed to the body moves from x to R x + t.
    let turn = to.0 * from.0.transpose();
    let shift = to.1 - turn * from.1;
    let skew = Vector3::new(
        turn[(2, 1)] - turn[(1, 2)],
        turn[(0, 2)] - turn[(2, 0)],
        turn[(1, 0)] - turn[(0, 1)],
    );
    let sine = 0.5 * skew.norm();
    let cosine = 0.5 * (turn.trace() - 1.0);
    let angle = sine.atan2(cosine);
    if sine < 1e-12 {
        return None;
    }
    let axis = skew / (2.0 * sine);
    let slide = shift.dot(&axis);
    let across = shift - axis * slide;
    // Points on the axis satisfy (1 − R) c = across; the one nearest the
    // origin is found from the two components square to the axis.
    let point = (across + axis.cross(&across) * (sine / (1.0 - cosine))) * 0.5;
    Some(Screw {
        axis,
        point,
        angle,
        slide,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use biomech::spatial::rotation_about;

    #[test]
    fn the_screw_between_two_poses_recovers_axis_point_angle_and_slide() {
        let axis = Vector3::new(0.2, -0.4, 1.0).normalize();
        let through = Vector3::new(0.03, 0.01, -0.02);
        let start = (
            rotation_about(&Vector3::x(), 0.3),
            Vector3::new(0.1, -0.2, 0.05),
        );
        let (angle, slide) = (0.7, 0.004);
        let turn = rotation_about(&axis, angle);
        // Turn about the line through `through`, then slide along it.
        let end = (
            turn * start.0,
            through + turn * (start.1 - through) + axis * slide,
        );
        let Some(found) = screw_between(&start, &end) else {
            panic!("the poses differ by a turn");
        };
        assert!((found.axis - axis).norm() < 1e-12);
        assert!((found.angle - angle).abs() < 1e-12);
        assert!((found.slide - slide).abs() < 1e-12);
        let nearest = through - axis * through.dot(&axis);
        assert!((found.point - nearest).norm() < 1e-12);
        assert!(screw_between(&start, &start).is_none());
    }
}
