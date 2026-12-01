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
//!   the distal radio-ulnar joint's ligaments; not the annular ligament,
//!   which gives no elastic resistance to the head riding up out of its
//!   ring, joint round 12): a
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
//!   quadratic toe (since joint round J27 to 1 % strain, where
//!   `carrillo2020` found the band's curve linear; it was 1 mm), then
//!   43.53 N/mm for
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
//! - **the radius's distal restraints** (`restraints`, joint round 11): the
//!   fibres that run the other way from the central band, so that a radius
//!   pulled away from the elbow stretches them, as tension-only rods at
//!   `noda2009`'s attachment centres (the proximal oblique cord, the dorsal
//!   oblique accessory cord and the distal oblique bundle; see
//!   [`RESTRAINTS`]), and the annular ligament's capture of the radial head
//!   ([`ANNULAR_CAPTURE_STIFFNESS`]). The central band gives no distal
//!   restraint: `shepard2001jbjs` (abstract) found its force fall to 0 as the
//!   radius was shortened 6 mm, because the band slackens.
//!
//! - **the ring net of the forearm's fibres** (`ring`, joint round 12): the
//!   proximal radio-ulnar joint's ring spring fitted to `biewener2019` with
//!   the fibres above built, so that each restraint is counted once
//!   ([`RingNet`]).
//!
//! With every option off the elbow is built exactly as before.
//! [`ForearmPaths::MEASURED`] switches joint round 10's on with the measured
//! seat; [`ForearmPaths::RESTRAINED`] adds the distal restraints and the net
//! ring, and since joint round 12 is the seated elbow's default
//! (`crate::real_elbow::ElbowOptions::default_forearm`).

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

/// The band's toe, as the law's `toe_strain` (half the strain at which the
/// toe ends): the quadratic toe runs to 1 % strain of each rod's zero-load
/// length. **Measured** (joint round J27): `carrillo2020` (full; 5 forearms,
/// 3 M 2 F, 65 ± 10 y) found the central band's force-displacement curve
/// linear "between 1% and 3% of the strain", as it read the oblique cords'
/// from 1-1.3 %, so the band takes the restraints' toe ([`RESTRAINTS`]).
/// Until J27 the toe ran to 1 mm (R18d section 2.2: "about 1.5-2 % of a
/// 60 mm fibre"), which on the model's rods (36.9 and 50.5 mm) is 2.7 and
/// 2.0 %.
pub const MEMBRANE_TOE_STRAIN: f64 = 0.005;

/// The wrist's ulnar share of an axial hand load in the hand-loaded rigs
/// with the radial head seated: 1 − [`WRIST_RADIAL_FRACTION`] (joint round
/// 10). `palmer1984`'s 18 % (as quoted) and `ekenstam1984`'s 15 % (full)
/// come from wrists loaded through their tendons, `markolf1998` (2.8 %) and
/// `shepard2001jbjs` (7.1 %) from hand-loaded rigs like the model's.
pub const WRIST_ULNAR_FRACTION: f64 = 1.0 - WRIST_RADIAL_FRACTION;

/// One of the radius's distal restraints: the rod's stiffness along its line
/// (N/m, already weighted by how often the structure is present) and the
/// strain at the end of its toe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Restraint {
    pub name: &'static str,
    pub stiffness: f64,
    pub toe_strain: f64,
}

/// Where a structure is found in only some forearms, the model's default is
/// the mean of the population (the owner's rule): its stiffness times its
/// prevalence (constructed).
///
/// - **Dorsal oblique accessory cord**: 77.2 ± 48.9 N/mm along the fibres
///   (`carrillo2020`, full, CC BY; 4 of 5 fresh-frozen forearms, 3 M 2 F,
///   65 ± 10 y; bone-ligament-bone pull along the fibres after 25 cycles to
///   1 % strain), present in 4 of 5: 61.8 N/mm.
/// - **Proximal oblique cord**: no tensile test. **Derived**: the central
///   band's 13.1 N/mm per mm of width (`pfaeffle1996`, abstract; 18
///   fresh-frozen, 45-70 y) times the cord's mean width 6.7 mm (9 / 7 / 4 mm
///   along it, `tubbs2007`, abstract), 87.8 N/mm, times its prevalence
///   52.6 % (`tubbs2007`): 46.2 N/mm. Probably high: Tubbs calls it "very
///   small calibre", and `carrillo2020` found it in none of 5.
/// - **Distal oblique bundle**: 23.6 N/mm (`carrillo2020`, the one forearm
///   that had it), times its prevalence pooled by count, 26 of 61
///   (`kitamura2011` 4/10, fresh-frozen; `seu2025` 21/46, embalmed;
///   `carrillo2020` 1/5; abstracts except carrillo2020): 10.1 N/mm.
///
/// Toe: the linear region starts at 1-1.3 % strain in `carrillo2020`, so the
/// quadratic toe runs to 1 % (`toe_strain` 0.5 %).
pub const RESTRAINTS: [Restraint; 3] = [
    Restraint {
        name: "oblique_cord",
        stiffness: 13.1e3 * 6.7 * 0.526,
        toe_strain: 0.005,
    },
    Restraint {
        name: "dorsal_oblique_accessory_cord",
        stiffness: 77.2e3 * 0.8,
        toe_strain: 0.005,
    },
    Restraint {
        name: "distal_oblique_bundle",
        stiffness: 23.6e3 * 26.0 / 61.0,
        toe_strain: 0.005,
    },
];

/// The annular ligament's resistance to the radial head being pulled out of
/// its ring towards the hand, N/m along the forearm's axis. **Derived** (no
/// adult tensile or pull-through test exists, R16, R18d and joint round 11):
/// a ring of hoop stiffness EA pressed outwards by a head whose surface
/// tapers at α to the axis gives k = 2π EA tan²α / r over the whole ring,
/// times the ring's share of the circumference. E 55 MPa (the middle of R16's
/// derived 34-77 MPa), A = 9.5 mm (height, `barnes2018`, abstract) × 1 mm
/// (thickness, assumed: the quadrate ligament's 1 mm, `tubbs2006`), r 11 mm
/// (the model's radial head), α 20° (assumed: the head's distal bevel into
/// the neck), 279° of 360° (`traverso2026`): 30.7 N/mm. The only measured
/// pull-out, a 3-year-old's whole elbow (`meadows2024`, full, 2 elbows of
/// one donor: the ligament slipped at 20-31 N after 2.6-4.6 mm, secant about
/// 6 N/mm), is a lower bound for an adult's.
pub const ANNULAR_CAPTURE_STIFFNESS: f64 =
    2.0 * std::f64::consts::PI * 55e6 * 9.5e-6 * 0.36397023426620234 * 0.36397023426620234 / 11e-3
        * (279.0 / 360.0);

/// The annular capture's toe, m (constructed: the ring fits the head
/// snugly, so it engages at once, with a 0.5 mm toe).
pub const ANNULAR_CAPTURE_TOE: f64 = 0.5e-3;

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
    /// The radius's distal restraints (joint round 11), by the names of
    /// [`RESTRAINTS`], written by `tools/research/jr11/forearm_restraints.py`.
    #[serde(default)]
    pub restraints: Vec<MembraneRod>,
}

impl ForearmPathsDefinition {
    /// The definition for the seated atlas elbow.
    pub fn atlas() -> Result<Self, serde_json::Error> {
        serde_json::from_str(ATLAS_FOREARM_PATHS_JSON)
    }

    /// Where the wrist's ulnar path enters the ulna (joint rounds 12-13): the
    /// atlas's ulnar head (`elbow-forearm-paths.json`, written from the atlas
    /// as drawn) moved along the forearm's axis by
    /// [`ULNAR_VARIANCE_CORRECTION`], towards the elbow, where the arm
    /// builder's shortened ulna has it (to within the 5° between the ulna's
    /// line and that axis: 0.02 mm), and seated in the radius's sigmoid
    /// notch by [`ULNAR_HEAD_SEAT`] (joint round 15), carried into the seated
    /// elbow's frame. `towards_elbow` is the forearm's axis (unit) in the
    /// reference pose.
    pub fn ulnar_head_corrected(&self, towards_elbow: &Vector3<f64>) -> Vector3<f64> {
        Vector3::from(self.ulnar_head)
            + towards_elbow * ULNAR_VARIANCE_CORRECTION
            + ulnar_head_seat_seated()
    }

    /// Where the arm builder's shortened ulna has the point `on_ulna` of the
    /// ulna as drawn (a membrane rod's or a distal restraint's end; joint
    /// round 15). The builder moves a point of the ulna towards the elbow
    /// by the correction times a share that is 1 over the bone's distal
    /// 25 mm, 0 beyond 70 % of its length from the styloid tip, and linear
    /// between (`crates/arm_builder/src/ulna_length.rs`). Here the share is
    /// read along the forearm's axis from the ulnar head, which lies
    /// [`ULNAR_HEAD_TO_TIP`] short of the tip, with the bone's length along
    /// that axis (constructed; the ulna's line is 5° from the axis, so the
    /// share is within about 0.01 of the builder's). Joint rounds 13 and 14
    /// left these ends where the atlas draws them, up to 1.5 mm from the
    /// bone; at 3.85 mm the distal oblique bundle's would lie 3.5 mm away.
    pub fn on_ulna_corrected(
        &self,
        on_ulna: &[f64; 3],
        towards_elbow: &Vector3<f64>,
    ) -> Vector3<f64> {
        let point = Vector3::from(*on_ulna);
        let from_tip =
            (point - Vector3::from(self.ulnar_head)).dot(towards_elbow) + ULNAR_HEAD_TO_TIP;
        let fixed = (1.0 - 0.30) * self.bone_length.ulna;
        let share = ((fixed - from_tip) / (fixed - 25e-3)).clamp(0.0, 1.0);
        point + (towards_elbow * ULNAR_VARIANCE_CORRECTION + ulnar_head_seat_seated()) * share
    }
}

/// How far the arm builder moves the ulnar head into the radius's sigmoid
/// notch, m, in the builder's world axes as the atlas draws the ulna (joint
/// round 15; research beats the atlas). The atlas's distal radio-ulnar joint
/// stands open: 2.4 mm bone to bone against 0.12-0.28 mm in the three CT
/// wrists of `andreassen2026data`, its head 3.8 mm further ulnar on the
/// registered radius. One weighted fit of every measured forearm and wrist
/// relation (`tools/research/jr15/joint_fit.py`) moves it 2.31 mm towards
/// the radius and 0.91 mm volarly, square to the ulna's line, by the
/// shortening's ramp (`crates/arm_builder/src/ulna_length.rs`), with the
/// shortening [`ULNAR_VARIANCE_CORRECTION`] and the carpus re-seated
/// (`carpus_seating_jr15.json`, which records the same vector). Joint round
/// 16 re-ran the fit with R24a's and R24b's relations (the length
/// difference at its measured SD, the olecranon free,
/// [`OLECRANON_EXTENSION`]): 2.34 mm and 0.81 mm.
pub const ULNAR_HEAD_SEAT: [f64; 3] = [0.000_778_488, 0.000_457_149, 0.002_303_098];

/// [`ULNAR_HEAD_SEAT`] in the seated elbow's frame, where the forearm's
/// paths lie: turned by the seating's rotation of the ulna
/// ([`crate::elbow_seating::ATLAS_SEATED_ELBOW_JSON`]).
pub fn ulnar_head_seat_seated() -> Vector3<f64> {
    static SEAT: std::sync::OnceLock<Vector3<f64>> = std::sync::OnceLock::new();
    *SEAT.get_or_init(|| {
        let seat = Vector3::from(ULNAR_HEAD_SEAT);
        let parsed: Result<serde_json::Value, _> =
            serde_json::from_str(crate::elbow_seating::ATLAS_SEATED_ELBOW_JSON);
        let rotation = parsed.ok().and_then(|value| {
            let rows = value["seating"]["ulna"]["rotation"].as_array()?.clone();
            let mut m = nalgebra::Matrix3::zeros();
            for (i, row) in rows.iter().enumerate().take(3) {
                for j in 0..3 {
                    m[(i, j)] = row.get(j)?.as_f64()?;
                }
            }
            Some(m)
        });
        rotation.map_or(seat, |m| m * seat)
    })
}

/// How far the ulnar head's centre lies short of the styloid tip, m: the
/// arm builder takes the centre as the mean of the surface 5-15 mm short of
/// the tip (`crates/arm_builder/src/skeleton.rs`), so 10 mm (constructed).
pub const ULNAR_HEAD_TO_TIP: f64 = 10e-3;

/// The atlas's ulnar variance, m (+ the ulna reaching further towards the
/// hand): the ulnar dome's most distal point against the radius's most
/// distal point within 8 mm of the ulna (joint round 11's constructed rule,
/// `tools/research/jr11/druj_relation.py`), read along the radius's own
/// distal-shaft axis, as radiographs read variance square to the radius
/// (joint round 13, `tools/research/jr13/forearm_lengths.py`). Joint round
/// 12's +4.26 mm read the atlas along the seated forearm's rotation axis,
/// 13° from that shaft, against the CT wrists read along theirs: unlike
/// frames.
pub const ATLAS_ULNAR_VARIANCE: f64 = 2.69e-3;

/// The measured ulnar variance by the same rule, m: the mean of the three
/// healthy wrists of `andreassen2026data` (static CT, −0.58, −0.86 and
/// −0.87 mm along each radius's own distal-shaft axis; joint round 13). It
/// lies inside the healthy distribution on 3-D imaging (joint round 12:
/// cone-beam CT −1.6 ± 1.5 mm, men −1.9, in 121 wrists; the 3-D
/// Steyers–Blair rule a median −0.4 mm in 59; 100 cadaver forearms
/// −0.9 ± 1.8 mm).
pub const MEASURED_ULNAR_VARIANCE: f64 = -0.77e-3;

/// How far the atlas ulna is shortened, m (joint rounds 13 and 15; research
/// beats the atlas): its head moved this far towards the elbow along its own
/// line by the arm builder (`crates/arm_builder/src/ulna_length.rs`).
///
/// 3.85 mm reaches [`MEASURED_ULNAR_VARIANCE`] by the same rule
/// (`tools/research/jr13/ulna_correction.py`: −0.77 mm; the secant there
/// gave 3.88 mm to 0.01 mm of its sampling; the line runs 5° from the
/// forearm's axis and more from the radius's shaft, so a millimetre along it
/// moves the variance by less than a millimetre). Joint round 13 took only
/// 1.70 mm, because with the carpus as carpus round 1 seated it the
/// lunate-to-ulna joint space opened beyond the same three wrists' CT
/// window (2.04-4.71 mm). Joint round 15 re-seated the carpus together with
/// the shortened ulna (`tools/research/jr15/joint_reseat.py`,
/// `carpus_seating_jr15.json`): every one of the 17 joint spaces is inside
/// its window at 3.85 mm, so the variance is the measured mean
/// (`reports/joint-round15.md` section 1). Joint round 15's weighted fit
/// chose 3.86 mm with the head's seat; joint round 16's, with the
/// olecranon free, 3.91 mm (`reports/joint-round16.md` section 3).
pub const ULNAR_VARIANCE_CORRECTION: f64 = 3.911e-3;

/// How far the arm builder extends the olecranon's tip region proximally
/// along the ulna's line, m (joint round 16; research beats the atlas). On
/// nine MULTIS CT donors (4 F, 5 M, 39-65 y, no age trend) the olecranon
/// tip stands 27.46 ± 1.52 mm proximal of the coronoid tip along the
/// ulna's axis, where the atlas reads 23.93 mm (R24b,
/// `reports/r24b-multis-elbow-wrist.md`). The weighted fit of every
/// measured relation (`tools/research/jr15/joint_fit.py`, with the length
/// difference ulna − radius at `hong2021`'s per-donor SD) chose it with the
/// ulna's shortening and the head's seat (`reports/joint-round16.md`
/// section 3). The builder moves the tip region by its ramp
/// (`crates/arm_builder/src/ulna_length.rs`, `OLECRANON_REACH`) and holds
/// it to the seating file's `ulna.olecranon_mm`.
pub const OLECRANON_EXTENSION: f64 = 3.563e-3;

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
    /// The radius's distal restraints (joint round 11; need `slide` to carry
    /// load): the oblique fibres of [`RESTRAINTS`] and the annular capture.
    pub restraints: bool,
    /// The ring's spring net of the forearm's fibres (joint round 12):
    /// when given, it replaces the seated play's stiffness by the sense of
    /// the head's travel. `None` keeps the play's.
    pub ring: Option<RingNet>,
    /// The radial head's play pivots on the distal radio-ulnar joint (joint
    /// round 13): the radius tilts about the forearm's axis's point at the
    /// ulnar head, so a point of the radius moves in proportion to its
    /// distance from that joint, instead of sliding as a whole. Applies only
    /// when the elbow has radial play (see [`crate::radial_play`] and
    /// `crate::real_elbow::PIVOT_TURNS`).
    pub pivot: bool,
    /// The distal radio-ulnar joint's laxity (joint round 14): with
    /// [`Self::pivot`], the pivot may translate dorsally-palmarly and across
    /// the joint, held by the joint's measured spring
    /// ([`crate::druj_laxity`]), instead of being a perfect pin. `None`
    /// keeps the pin.
    pub druj: Option<crate::druj_laxity::DrujLaxity>,
    /// The distal radio-ulnar joint's cartilage contact, the ulnar head's
    /// seat on the sigmoid notch (joint round 17, [`crate::druj_contact`]).
    pub druj_contact: bool,
}

/// The proximal radio-ulnar joint's ring net of the forearm's fibres (joint
/// round 12, **derived**), N/m by the sense of the head's travel.
///
/// R16's ring spring is `biewener2019`'s whole-joint secant (full: 8
/// fresh-frozen arms, 5 F 3 M, 81.6 ± 9.4 y; "stripped to the proximal
/// radio-ulnar joint and the forearm ligaments", distal ulna clamped, 40 N on
/// the proximal radius). The specimens kept the interosseous membrane and
/// the oblique fibres, so the secant already holds what they carry. Once the
/// model builds those fibres apart, the ring must carry only the rest — the
/// annular and quadrate ligaments, the capsule and the head's seat in the
/// notch — or each fibre is counted twice (joint round 11's 1.24 mm against
/// 1.5). So each sense is fitted to its own measurement with the fibres
/// built: k = (40 N − what the fibres carry at the measured travel) / the
/// measured travel, in the model's own Biewener rig (`real_elbow_round3.rs`,
/// `radial_head_under_40_n_against_biewener`): anterior 1.5 mm, posterior
/// 1.6 mm, lateral (away from the notch) 0.7 mm. Medially the head bears on
/// the notch and the play's 57 N/mm is kept.
///
/// The fibres take part because the play moves the whole radius (see
/// [`crate::radial_play`]): a fibre near the wrist travels with the head,
/// where a radius pivoting on the distal radio-ulnar joint would move it
/// less. Fitting the ring in the same kinematics keeps the joint's total.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingNet {
    pub anterior: f64,
    pub posterior: f64,
    pub lateral: f64,
}

/// [`RingNet`] for [`ForearmPaths::RESTRAINED`]'s fibres (the membrane's
/// central band and the distal restraints), fitted in joint round 12.
pub const RING_NET_RESTRAINED: RingNet = RingNet {
    anterior: 16.8e3,
    posterior: 24.1e3,
    lateral: 52.6e3,
};

/// [`RingNet`] for [`ForearmPaths::PIVOTED`]: the same fit as
/// [`RING_NET_RESTRAINED`], with the radius pivoting on the distal
/// radio-ulnar joint (joint round 13).
pub const RING_NET_PIVOT: RingNet = RingNet {
    anterior: 25.6e3,
    posterior: 24.0e3,
    lateral: 55.6e3,
};

impl ForearmPaths {
    /// Whether any path changes the elbow.
    pub fn any(&self) -> bool {
        self.slide
            || self.ring.is_some()
            || self.membrane
            || self.restraints
            || self.seat_height != 0.0
            || self.seat_rotation != [0.0; 2]
            || self.pivot
            || self.druj.is_some()
            || self.druj_contact
    }

    /// Every path off: the elbow as before joint round 9.
    pub const OFF: Self = Self {
        slide: false,
        membrane: false,
        seat_height: 0.0,
        seat_rotation: [0.0; 2],
        restraints: false,
        ring: None,
        pivot: false,
        druj: None,
        druj_contact: false,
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
        restraints: false,
        ring: None,
        pivot: false,
        druj: None,
        druj_contact: false,
    };

    /// [`Self::MEASURED`] with the radius's distal restraints (joint round 11).
    ///
    /// Joint round 12: with the ring net of the fibres ([`RING_NET_RESTRAINED`]),
    /// so each restraint is counted once.
    pub const RESTRAINED: Self = Self {
        restraints: true,
        ring: Some(RING_NET_RESTRAINED),
        ..Self::MEASURED
    };

    /// Joint round 11's [`Self::RESTRAINED`], the ring at the seated play's
    /// whole-joint stiffness (counts the fibres twice in Biewener's rig).
    pub const RESTRAINED_JR11: Self = Self {
        restraints: true,
        ..Self::MEASURED
    };

    /// [`Self::RESTRAINED`] with the play pivoting on the distal radio-ulnar
    /// joint (joint round 13) and the ring net of the fibres refitted in that
    /// kinematics ([`RING_NET_PIVOT`]).
    pub const PIVOTED: Self = Self {
        pivot: true,
        ring: Some(RING_NET_PIVOT),
        ..Self::RESTRAINED
    };

    /// [`Self::PIVOTED`] with the distal radio-ulnar joint's measured laxity
    /// in place of the pin (joint round 14, [`crate::druj_laxity::DRUJ_MEASURED`]).
    pub const PIVOTED_LAX: Self = Self {
        druj: Some(crate::druj_laxity::DRUJ_MEASURED),
        ..Self::PIVOTED
    };

    /// [`Self::PIVOTED_LAX`] with the distal radio-ulnar joint's cartilage
    /// contact (joint round 17, [`crate::druj_contact`]).
    pub const PIVOTED_CONTACT: Self = Self {
        druj_contact: true,
        ..Self::PIVOTED_LAX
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
            at: ForearmPathsDefinition::atlas()?.ulnar_head_corrected(&axis),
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
    fn the_restraints_run_from_the_proximal_ulna_to_the_distal_radius(
    ) -> Result<(), serde_json::Error> {
        let paths = ForearmPathsDefinition::atlas()?;
        assert_eq!(paths.restraints.len(), RESTRAINTS.len());
        for (rod, restraint) in paths.restraints.iter().zip(RESTRAINTS) {
            assert_eq!(rod.name, restraint.name);
            // The other way from the band: a radius pulled towards the hand
            // stretches it.
            assert!(rod.on_ulna[1] > rod.on_radius[1] + 0.01);
        }
        // 30.7 N/mm (derived).
        assert!((ANNULAR_CAPTURE_STIFFNESS - 30.7e3).abs() < 0.1e3);
        Ok(())
    }

    #[test]
    fn the_ulnar_head_moves_towards_the_elbow_by_the_variance_correction(
    ) -> Result<(), serde_json::Error> {
        // Joint rounds 13 and 15: +2.69 mm (atlas) against -0.77 mm
        // (measured), read along each radius's own distal-shaft axis. Along
        // the ulna's own line, 3.85 mm closes it (tools/research/jr13/
        // ulna_correction.py), more than the 3.46 mm difference, because
        // that line is tilted from the radius's shaft; the carpus re-seated
        // with it keeps all 17 joint spaces in their CT windows (jr15).
        const { assert!(ULNAR_VARIANCE_CORRECTION > ATLAS_ULNAR_VARIANCE - MEASURED_ULNAR_VARIANCE) };
        assert!((ULNAR_VARIANCE_CORRECTION - 3.911e-3).abs() < 1e-12);
        let paths = ForearmPathsDefinition::atlas()?;
        let up = Vector3::new(0.0, 1.0, 0.0);
        let moved = paths.ulnar_head_corrected(&up) - Vector3::from(paths.ulnar_head);
        assert!((moved - up * ULNAR_VARIANCE_CORRECTION - ulnar_head_seat_seated()).norm() < 1e-12);
        // The seat is square to the ulna's line, 2.47 mm (2.34 radial, 0.81
        // volar; joint round 16's re-fit).
        let seat = ulnar_head_seat_seated();
        assert!((seat.norm() - 2.474e-3).abs() < 0.005e-3, "{seat}");
        Ok(())
    }

    #[test]
    fn the_ring_net_of_the_fibres_is_softer_than_the_whole_joint() {
        // Joint round 12: the fibres carry part of biewener2019's 40 N, so
        // the ring alone is softer than R16's whole-joint 25.8 / 57.1 N/mm.
        let whole = crate::radial_play::RadialPlay::r17().stiffness;
        let net = RING_NET_RESTRAINED;
        assert!(net.anterior < net.posterior && net.posterior < whole[0]);
        assert!(net.lateral < whole[1]);
        assert_eq!(ForearmPaths::RESTRAINED.ring, Some(net));
        assert_eq!(ForearmPaths::RESTRAINED_JR11.ring, None);
        // Joint round 13: with the play pivoting on the distal radio-ulnar
        // joint the fibres carry far less of the head's load (2.8 N of 40
        // anteriorly against 14.9), so the refitted ring is near the whole
        // joint's.
        let pivot = RING_NET_PIVOT;
        assert!(pivot.anterior > net.anterior && pivot.lateral > net.lateral);
        assert!(pivot.anterior < whole[0] && pivot.lateral < whole[1]);
        assert_eq!(ForearmPaths::PIVOTED.ring, Some(pivot));
        const { assert!(ForearmPaths::PIVOTED.pivot && !ForearmPaths::RESTRAINED.pivot) };
    }

    #[test]
    fn the_residual_spring_is_derived_from_shepards_cut_membrane() {
        // 94 % of 25 N over 2 mm (joint round 10; 82 % in joint round 9).
        assert!((RESIDUAL_STIFFNESS - 11_750.0).abs() < 1e-9);
    }
}
