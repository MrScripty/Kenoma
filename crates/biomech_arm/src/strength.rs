//! How hard each muscle is driven in a maximal strength test, matched to
//! the conditions of the study the test is compared with (muscle refit
//! round, 2026-11-19; the rules of report R19c, approved by the owner).
//!
//! A measured joint moment is net. The people measured drove their prime
//! movers a little short of fully (voluntary activation), drove the finger
//! muscles as hard as their hand's task asked, and co-contracted the
//! muscles on the other side of the joint. A strength comparison that runs
//! every agonist at full activation and every antagonist at rest
//! ([`Protocol::Full`], the rule before this round) compares a model's
//! upper bound with a net moment.
//!
//! Each [`Protocol`] gives every muscle an activation from the muscle's
//! group ([`Group`]), whether it pulls the tested way, the joint's angle
//! and the direction of the effort. Its [`Record`] lists the sources and
//! the subjects' metadata, so that a later personalised model can take
//! another subject's values. Every value is measured unless its record
//! marks it as a judgement.

use biomech::model::Muscle;

use crate::Arm;

/// Voluntary activation of a prime mover in a maximal effort: 96.0 (SD 3.7)
/// per cent in 14 young men by transcranial magnetic stimulation
/// (`arney2025`, elbow flexors, forearm supinated) and 93.0 (5.2) in 11
/// men by motor-point stimulation (`kohn2018`); R19c's central value. It
/// is measured for the elbow flexors only and applied to every prime mover
/// (judgement: no wrist, shoulder or finger muscle's has been read).
pub const VOLUNTARY: f64 = 0.96;

/// The activation of a muscle at rest, as in [`Protocol::Full`].
pub const REST: f64 = 0.01;

/// What a muscle is, for the activation rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    /// A muscle that crosses the elbow and acts mainly there: brachialis,
    /// brachioradialis, pronator teres, anconeus, the lateral and medial
    /// heads of triceps.
    Elbow,
    /// The two heads of biceps, which cross the shoulder too. In every
    /// protocol but [`Protocol::Shoulder`] they are as [`Group::Elbow`].
    Biceps,
    /// The long head of triceps, which crosses the shoulder too. In every
    /// protocol but [`Protocol::Shoulder`] it is as [`Group::Elbow`].
    TricepsLong,
    /// Flexor digitorum superficialis.
    FingerFlexorSuperficial,
    /// Flexor digitorum profundus, with flexor pollicis longus taken as it
    /// (judgement).
    FingerFlexorDeep,
    /// The long extensors of the fingers and thumb, taken as extensor
    /// digitorum (judgement for the thumb's). Since carpus round 3 abductor
    /// pollicis longus is among them: a thumb muscle in the first
    /// compartment beside extensor pollicis brevis, for which no EMG in a
    /// maximal wrist effort was found, so R19c's judged rule for the thumb's
    /// and fingers' muscles drives it (judged), not the wrist's prime movers'
    /// voluntary activation. Held in front of the flexion axis, where research
    /// puts it, it flexes the wrist.
    DigitExtensor,
    /// The wrist's own muscles and the other forearm muscles.
    Forearm,
    /// Every muscle that crosses only the shoulder.
    Shoulder,
}

impl Group {
    /// The group of a muscle of `models/arm/arm.json`, by name.
    pub fn of(name: &str) -> Self {
        if name.starts_with("biceps") {
            return Group::Biceps;
        }
        if name.starts_with("triceps_long") {
            return Group::TricepsLong;
        }
        let elbow = [
            "brachialis",
            "brachioradialis",
            "pronator_teres",
            "anconeus",
            "triceps",
        ];
        if elbow.iter().any(|prefix| name.starts_with(prefix)) {
            Group::Elbow
        } else if name.starts_with("flexor_digitorum_superficialis") {
            Group::FingerFlexorSuperficial
        } else if name.starts_with("flexor_digitorum_profundus")
            || name.starts_with("flexor_pollicis_longus")
        {
            Group::FingerFlexorDeep
        } else if [
            "extensor_digitorum",
            "extensor_digiti_minimi",
            "extensor_indicis",
            "extensor_pollicis",
            "abductor_pollicis_longus",
        ]
        .iter()
        .any(|prefix| name.starts_with(prefix))
        {
            Group::DigitExtensor
        } else if [
            "extensor_carpi",
            "flexor_carpi",
            "palmaris",
            "supinator",
            "pronator_quadratus",
        ]
        .iter()
        .any(|prefix| name.starts_with(prefix))
        {
            Group::Forearm
        } else {
            Group::Shoulder
        }
    }

    /// A muscle that crosses the elbow and acts mainly there, the two-joint
    /// arm muscles included.
    pub fn crosses_elbow(self) -> bool {
        matches!(self, Group::Elbow | Group::Biceps | Group::TricepsLong)
    }

    /// A long muscle of the fingers or thumb.
    pub fn is_digit(self) -> bool {
        matches!(
            self,
            Group::FingerFlexorSuperficial | Group::FingerFlexorDeep | Group::DigitExtensor
        )
    }
}

/// The two directions of an effort about a coordinate: positive is wrist
/// flexion, ulnar deviation, elbow flexion, the grasp's closing and the
/// shoulder coordinates' positive sense.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Positive,
    Negative,
}

/// Seo et al. 2008's grip levels (Table 1, read in R19c).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeoGrip {
    Minimum,
    Preferred,
    Maximum,
}

/// The activation rule of one study's strength test.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Protocol {
    /// The rule before this round: every muscle that pulls the tested way
    /// fully active, every other at rest.
    Full,
    /// `delp1996`, wrist flexion and extension: fingers held flexed by
    /// rubber bands and the subjects told to include the finger muscles;
    /// the agonists' drive falls to 0.4 at the end of the range where they
    /// are longest; wrist extensors co-contract at 0.25 in flexion in
    /// mid-range.
    Delp1996FlexionExtension,
    /// `delp1996`, radial and ulnar deviation: fingers free and their
    /// muscles not recorded; R19c's central judged values.
    Delp1996Deviation,
    /// A handle gripped (`yoshii2015`, `ikeda2025`, `ladelfa2015`,
    /// `plewa2016`, `holzbaur2007mom`'s wrist): `seo2008`'s preferred grip.
    HandleGripped,
    /// `seo2008` itself, at one of its grip levels, every recorded muscle
    /// at its measured share of its maximal EMG.
    Seo2008(SeoGrip),
    /// `decostre2015`: the metacarpals in a padded support, the fingers
    /// free and not gripping (`seo2008`'s least grip).
    Decostre2015,
    /// Elbow flexion and extension (`freylaw2012`, `holzbaur2007mom`).
    Elbow,
    /// Shoulder strength (`holzbaur2007mom`, `hughes1999`): prime movers at
    /// the elbow flexors' voluntary activation, others at rest.
    Shoulder,
    /// Grip strength (O'Driscoll et al. 1992, by way of `mcfarland2023`):
    /// the finger flexors at the elbow flexors' voluntary activation,
    /// others at rest.
    Grip,
}

/// A study's conditions, for the record and for the later personalisation.
#[derive(Clone, Debug, PartialEq)]
pub struct Record {
    /// Registry ids of the activation values.
    pub sources: &'static [&'static str],
    /// Who was measured, as far as the sources say.
    pub subjects: &'static str,
    /// What the hand did and how the limb was held.
    pub conditions: &'static str,
    /// Which values are judgements, not measurements.
    pub judged: &'static str,
}

/// One muscle in one effort.
#[derive(Clone, Copy, Debug)]
pub struct Effort {
    pub group: Group,
    /// Whether the muscle pulls the tested way.
    pub agonist: bool,
    pub direction: Direction,
    /// The tested coordinate's value and range, in degrees.
    pub angle: f64,
    pub range: [f64; 2],
    /// Whether the tested coordinate is the shoulder's flexion.
    pub shoulder_flexion: bool,
}

/// `delp1996`'s agonist drive at the ends of the range: constant over the
/// middle of the range and about 0.4 of it where the agonists are longest
/// (flexors with the wrist fully extended, extensors fully flexed); taken
/// to fall linearly from 40° to the end of the coordinate's range
/// (judgement: the paper gives the end value, not the shape).
fn end_of_range(effort: &Effort) -> f64 {
    let (from, to) = match effort.direction {
        Direction::Positive => (-40.0, effort.range[0]),
        Direction::Negative => (40.0, effort.range[1]),
    };
    let past = (effort.angle - from) / (to - from);
    if past <= 0.0 {
        1.0
    } else {
        1.0 - 0.6 * past.min(1.0)
    }
}

impl Protocol {
    /// The activation of one muscle in one effort.
    pub fn activation(&self, effort: &Effort) -> f64 {
        use Direction::{Negative, Positive};
        use Group::{DigitExtensor, FingerFlexorDeep, FingerFlexorSuperficial};
        let digit = effort.group.is_digit();
        let a = match self {
            Protocol::Full => {
                if effort.agonist {
                    1.0
                } else {
                    REST
                }
            }
            Protocol::Delp1996FlexionExtension => match (effort.agonist, digit) {
                (true, _) => VOLUNTARY * end_of_range(effort),
                // The other side's finger muscles: the fingers held flexed
                // by bands, not gripping (seo2008's least grip, 0.11-0.12).
                (false, true) => 0.12,
                // Wrist extensors co-contracted at 25 per cent in maximal
                // flexion between 40° of extension and 20° of flexion;
                // the flexors hardly at all in extension.
                (false, false) => match effort.direction {
                    Positive if (-40.0..=20.0).contains(&effort.angle) => 0.25,
                    Positive => REST,
                    Negative => 0.05,
                },
            },
            Protocol::Delp1996Deviation => match (effort.group, effort.agonist) {
                // The finger extensors that deviate the wrist ulnarly
                // co-contract at 63 per cent in radial pulls (rezende2023).
                (DigitExtensor, false) if effort.direction == Negative => 0.63,
                // Judged (R19c; register code.toml): no finger EMG has been
                // recorded in a wrist-deviation effort, so the finger
                // extensors' 0.15 (0.10-0.36) and the finger flexors' 0.30
                // (0-0.65) are judgements, not measurements.
                (DigitExtensor, _) => 0.15,
                (FingerFlexorSuperficial | FingerFlexorDeep, _) => 0.30,
                (_, true) => VOLUNTARY,
                // The radial deviators at 26 per cent in ulnar pulls
                // (rezende2023, FCR); none recorded in radial pulls.
                (_, false) => match effort.direction {
                    Positive => 0.26,
                    Negative => REST,
                },
            },
            Protocol::HandleGripped => match (effort.direction, effort.group, effort.agonist) {
                (Positive, FingerFlexorSuperficial, _) => 0.57,
                (Positive, FingerFlexorDeep, _) => 0.76,
                (Positive, DigitExtensor, _) => 0.10,
                (Negative, FingerFlexorSuperficial, _) => 0.19,
                (Negative, FingerFlexorDeep, _) => 0.17,
                // A long thumb or finger extensor that flexes the wrist
                // (abductor pollicis longus, in front of the flexion axis
                // since carpus round 3) pulls against a gripped extension:
                // it is driven as the other antagonists are (judged).
                (Negative, DigitExtensor, false) => 0.11,
                (Negative, DigitExtensor, true) => VOLUNTARY,
                (_, _, true) => VOLUNTARY,
                (Positive, _, false) => 0.12,
                (Negative, _, false) => 0.11,
            },
            Protocol::Seo2008(grip) => {
                // Table 1: FCR, ECR, FDS, FDP in maximal flexion and
                // extension at each grip level; FCU and PL as FCR, ECU as
                // ECR, as Seo did; the finger extensors as ECR (judgement).
                let (fcr, ecr, fds, fdp) = match (effort.direction, grip) {
                    (Positive, SeoGrip::Minimum) => (0.68, 0.11, 0.32, 0.64),
                    (Positive, SeoGrip::Preferred) => (0.76, 0.12, 0.57, 0.76),
                    (Positive, SeoGrip::Maximum) => (0.84, 0.13, 0.85, 0.90),
                    (Negative, SeoGrip::Minimum) => (0.10, 0.75, 0.11, 0.12),
                    (Negative, SeoGrip::Preferred) => (0.11, 0.79, 0.19, 0.17),
                    (Negative, SeoGrip::Maximum) => (0.23, 0.85, 0.30, 0.28),
                };
                match effort.group {
                    FingerFlexorSuperficial => fds,
                    FingerFlexorDeep => fdp,
                    // Wrist extensors and finger extensors: ECR's level.
                    DigitExtensor => ecr,
                    _ => {
                        // A wrist muscle: a flexor pulls the positive way.
                        let flexor = effort.agonist == (effort.direction == Positive);
                        if flexor {
                            fcr
                        } else {
                            ecr
                        }
                    }
                }
            }
            Protocol::Decostre2015 => match (effort.direction, effort.group, effort.agonist) {
                (Positive, FingerFlexorSuperficial, _) => 0.32,
                (Positive, FingerFlexorDeep, _) => 0.64,
                (Positive, DigitExtensor, _) => 0.10,
                (Negative, FingerFlexorSuperficial, _) => 0.11,
                (Negative, FingerFlexorDeep, _) => 0.12,
                // A long thumb or finger extensor that flexes the wrist
                // (abductor pollicis longus, in front of the flexion axis
                // since carpus round 3) pulls against a gripped extension:
                // it is driven as the other antagonists are (judged).
                (Negative, DigitExtensor, false) => 0.10,
                (Negative, DigitExtensor, true) => VOLUNTARY,
                (_, _, true) => VOLUNTARY,
                (Positive, _, false) => 0.11,
                (Negative, _, false) => 0.10,
            },
            Protocol::Elbow => match (effort.group, effort.agonist) {
                (group, true) if group.crosses_elbow() => VOLUNTARY,
                // Triceps co-contracts in maximal flexion: 26 (SD 19) per
                // cent of its own maximal EMG (bazzucchi2006, abstract),
                // an upper value because of crosstalk; R19c's central 0.10.
                // Biceps, brachialis, brachioradialis and pronator teres
                // at 0.05 in maximal extension (bazzucchi2006, 5.7 per
                // cent).
                (group, false) if group.crosses_elbow() => match effort.direction {
                    Positive => 0.10,
                    Negative => 0.05,
                },
                // The wrist and finger muscles that cross the elbow: 0.3
                // when they pull the tested way (judgement: not recorded).
                (_, true) => 0.3,
                (_, false) => REST,
            },
            Protocol::Shoulder => match (effort.group, effort.agonist) {
                // Biceps in maximal shoulder flexion with the elbow
                // straight: 75.7 (SD 28.0) to 85.1 per cent of its own
                // maximal EMG between 90 and 130 degrees of flexion, no
                // trend with angle (Aronis et al. 2025, 14 men, full text);
                // their mean, 0.80. Taken for every flexion angle and elbow
                // posture (judgement: measured from 90 degrees up, elbow
                // straight).
                (Group::Biceps, true)
                    if effort.shoulder_flexion && effort.direction == Positive =>
                {
                    0.80
                }
                // The two-joint arm muscles in every other shoulder effort:
                // judged 0.3, R19c's value for a muscle that acts mainly at
                // another joint (the wrist and finger muscles in the elbow
                // test). No EMG of the long head of triceps or of biceps in
                // a maximal shoulder adduction, abduction, extension or
                // rotation was found (shoulder round 6).
                (Group::Biceps | Group::TricepsLong, true) => 0.3,
                (_, true) => VOLUNTARY,
                (_, false) => REST,
            },
            Protocol::Grip => {
                if effort.agonist {
                    VOLUNTARY
                } else {
                    REST
                }
            }
        };
        a.max(REST)
    }

    /// The study's conditions and sources.
    pub fn record(&self) -> Record {
        match self {
            Protocol::Full => Record {
                sources: &[],
                subjects: "none: the model's upper bound",
                conditions: "every muscle that pulls the tested way fully active, every other at rest (0.01)",
                judged: "all",
            },
            Protocol::Delp1996FlexionExtension => Record {
                sources: &["delp1996", "seo2008", "arney2025", "kohn2018"],
                subjects: "10 healthy men, 23-33 y; height and mass not given",
                conditions: "seated, shoulder abducted 90 deg, elbow 90 deg, forearm 90 deg supinated; a cast at the distal metacarpals on a 6-axis load cell; interphalangeal joints held flexed by rubber bands, the subjects told to include the finger flexors and extensors",
                judged: "voluntary activation 0.96 (measured for the elbow flexors); the linear fall to 0.4 from 40 deg and its application to the finger muscles; the thumb's muscles taken as the fingers'",
            },
            Protocol::Delp1996Deviation => Record {
                sources: &["delp1996", "rezende2023", "seo2008", "arney2025", "kohn2018"],
                subjects: "10 healthy men, 23-33 y; height and mass not given (rezende2023: 22 adults, 14 F, 8 M, 24.5 y, a vertical handle gripped)",
                conditions: "seated, shoulder abducted 90 deg, elbow 90 deg, forearm neutral; fingers free, no finger EMG recorded",
                judged: "finger flexors 0.30 (0-0.65) and extensors 0.15 (0.10-0.36): no deviation-task finger flexor EMG exists; voluntary activation 0.96",
            },
            Protocol::HandleGripped => Record {
                sources: &["seo2008", "arney2025", "kohn2018"],
                subjects: "seo2008: 6 men and 6 women, 18-35 y (27.1, SD 5.4), pooled",
                conditions: "a handle gripped at the subject's preferred grip; seated, elbow about 90 deg, forearm semi-prone",
                judged: "finger extensors 0.10 in flexion and fully driven in extension (not recorded); voluntary activation 0.96; that each handle study gripped as Seo's preferred grip",
            },
            Protocol::Seo2008(_) => Record {
                sources: &["seo2008"],
                subjects: "6 men and 6 women, 18-35 y (27.1, SD 5.4), pooled; grip strength 462 (61) N in men",
                conditions: "seated, elbow about 90 deg, forearm semi-prone on a table, wrist neutral; power grip on a grip dynamometer at a set level",
                judged: "the finger extensors at ECR's level; the men's own means, whose grip level is not stated, taken at the preferred grip",
            },
            Protocol::Decostre2015 => Record {
                sources: &["decostre2015", "seo2008", "arney2025", "kohn2018"],
                subjects: "decostre2015's men of 20-29 (right side), with their stature and mass",
                conditions: "elbow 60 deg, shoulder abducted and flexed 30 deg, forearm neutral; the metacarpals in a padded U-shaped support, the fingers not gripping (seo2008's least grip)",
                judged: "finger extensors 0.10 in flexion and fully driven in extension; voluntary activation 0.96",
            },
            Protocol::Elbow => Record {
                sources: &["arney2025", "kohn2018", "bazzucchi2006", "cadigan2017"],
                subjects: "arney2025: 14 young men, 24.0 y, 1.79 m, 81.9 kg; kohn2018: 11 men, 23 y; bazzucchi2006: 12 men",
                conditions: "maximal isometric elbow flexion or extension, forearm supinated",
                judged: "triceps 0.10 of a measured 0.26 (crosstalk); the wrist and finger muscles that cross the elbow 0.3; voluntary activation of the extensors taken as the flexors'",
            },
            Protocol::Shoulder => Record {
                sources: &["arney2025", "kohn2018", "aronis2025"],
                subjects: "as the elbow flexors'; aronis2025: 14 men, 37.1 (12.6) y, 1.81 m, 87.9 kg",
                conditions: "maximal isometric shoulder effort",
                judged: "voluntary activation 0.96 from the elbow flexors; antagonists at rest (no co-contraction source read); biceps at 0.80 in flexion at every angle and elbow posture (measured 90-130 deg, elbow straight); biceps and the long head of triceps at 0.3 in every other effort (no EMG found)",
            },
            Protocol::Grip => Record {
                sources: &["arney2025", "kohn2018"],
                subjects: "as the elbow flexors' (no grip source read)",
                conditions: "maximal power grip",
                judged: "voluntary activation 0.96 from the elbow flexors; the finger extensors at rest, though rezende2023 found EDC at 95 per cent of its maximum in grip (not applied)",
            },
        }
    }
}

/// The factor on the model's values that fits the measurements best by
/// weighted least squares, `Σ w m y / Σ w m²`, over points `(m, y, w)`: the
/// model's value, the measured value and the point's weight (not negative).
/// `None` when `Σ w m²` is not positive. The muscle refit round fits the
/// specific tension with it (`tests/strength_refit.rs`); that it makes the
/// weighted squared misfit least is proved in `proofs/Kenoma/Strength.lean`
/// (`fitted_factor_is_least_squares`).
pub fn fitted_factor(points: &[(f64, f64, f64)]) -> Option<f64> {
    let (cross, square) = points.iter().fold((0.0, 0.0), |(c, s), (m, y, w)| {
        (c + w * m * y, s + w * m * m)
    });
    (square > 0.0).then(|| cross / square)
}

/// An error evaluating a strength.
#[derive(Debug, thiserror::Error)]
pub enum StrengthError {
    #[error("no coordinate `{0}`")]
    Coordinate(String),
    #[error("{0}")]
    Model(String),
}

/// The largest isometric moments about `coordinate` in pose `q` (radians),
/// with stretching tendons in balance, under `protocol`: first in the
/// coordinate's positive direction, then in its negative direction (both
/// as positive numbers). Passive forces are included.
pub fn strength(
    arm: &Arm,
    coordinate: &str,
    q: &nalgebra::DVector<f64>,
    protocol: Protocol,
) -> Result<(f64, f64), StrengthError> {
    strength_with(arm, coordinate, q, protocol, false)
}

/// As [`strength`], with each muscle's leverage taken about the joint the
/// coordinate turns with any driven joints held still (shoulder round 6):
/// with the girdle moved by its rhythm ([`crate::Girdle::Rhythm`]), the
/// moment about the glenohumeral joint at the rhythm's posture, which is
/// what a dynamometer holding the arm measures. The shoulder blade's own
/// muscles then carry nothing, and the arm's muscles are not credited with
/// the turn of the shoulder blade that the rhythm gears to the arm. With
/// no driven joints it is [`strength`].
pub fn glenohumeral_strength(
    arm: &Arm,
    coordinate: &str,
    q: &nalgebra::DVector<f64>,
    protocol: Protocol,
) -> Result<(f64, f64), StrengthError> {
    strength_with(arm, coordinate, q, protocol, true)
}

fn strength_with(
    arm: &Arm,
    coordinate: &str,
    q: &nalgebra::DVector<f64>,
    protocol: Protocol,
    held: bool,
) -> Result<(f64, f64), StrengthError> {
    let index = arm
        .coordinate(coordinate)
        .ok_or_else(|| StrengthError::Coordinate(coordinate.to_string()))?;
    let range = arm.coordinates[index].range.map(f64::to_degrees);
    let angle = q[index].to_degrees();
    let kinematics = arm
        .model
        .skeleton()
        .kinematics(q)
        .map_err(|error| StrengthError::Model(error.to_string()))?;
    let (mut positive, mut negative) = (0.0, 0.0);
    for muscle in arm.model.muscles() {
        let path = muscle
            .path
            .state_in(arm.model.skeleton(), q, &kinematics)
            .map_err(|error| StrengthError::Model(format!("{}: {error}", muscle.name)))?;
        let lever = if held {
            let unit = muscle
                .path
                .unit_tension_forces(arm.model.skeleton(), &kinematics)
                .map_err(|error| StrengthError::Model(format!("{}: {error}", muscle.name)))?;
            arm.model
                .skeleton()
                .generalized_force_held(q, &unit.forces)
                .map_err(|error| StrengthError::Model(format!("{}: {error}", muscle.name)))?[index]
        } else {
            path.moment_arms[index]
        };
        let group = Group::of(&muscle.name);
        for direction in [Direction::Positive, Direction::Negative] {
            let agonist = match direction {
                Direction::Positive => lever > 0.0,
                Direction::Negative => lever < 0.0,
            };
            let activation = protocol.activation(&Effort {
                group,
                agonist,
                direction,
                angle,
                range,
                shoulder_flexion: coordinate == "shoulder_flexion",
            });
            let moment = lever * pull(muscle, path.length, activation)?;
            match direction {
                Direction::Positive => positive += moment,
                Direction::Negative => negative += moment,
            }
        }
    }
    Ok((positive, -negative))
}

/// The moment about `coordinate` in pose `q` of every muscle relaxed
/// (activation 0: passive fibre force only), with stretching tendons in
/// balance as in [`strength`], positive in the coordinate's positive
/// direction. A path shorter than its tendon carries nothing.
///
/// A dynamometer study that subtracts each angle's relaxed torque from the
/// peak torque (`freylaw2012`: "Angle-specific passive torque was
/// subtracted from the respective peak torques") reports the peak less this
/// moment (and less gravity, which [`strength`] leaves out): the model's
/// like-for-like value is the [`strength`] less it in the positive
/// direction, and plus it in the negative (passive round M2).
pub fn relaxed_moment(
    arm: &Arm,
    coordinate: &str,
    q: &nalgebra::DVector<f64>,
) -> Result<f64, StrengthError> {
    let index = arm
        .coordinate(coordinate)
        .ok_or_else(|| StrengthError::Coordinate(coordinate.to_string()))?;
    let kinematics = arm
        .model
        .skeleton()
        .kinematics(q)
        .map_err(|error| StrengthError::Model(error.to_string()))?;
    let mut moment = 0.0;
    for muscle in arm.model.muscles() {
        let path = muscle
            .path
            .state_in(arm.model.skeleton(), q, &kinematics)
            .map_err(|error| StrengthError::Model(format!("{}: {error}", muscle.name)))?;
        let tension = match muscle.parameters.equilibrium(path.length, 0.0, 0.0) {
            Ok(state) => state.tendon_force,
            Err(biomech::muscle::unit::MuscleError::TooShort { .. }) => 0.0,
            Err(error) => return Err(StrengthError::Model(format!("{}: {error}", muscle.name))),
        };
        moment += path.moment_arms[index] * tension;
    }
    Ok(moment)
}

/// As [`strength`], less the relaxed muscles' moment at the same pose
/// ([`relaxed_moment`]), the way a study that subtracts each angle's relaxed
/// torque reports its peaks: `(positive − relaxed, negative + relaxed)`.
pub fn strength_less_relaxed(
    arm: &Arm,
    coordinate: &str,
    q: &nalgebra::DVector<f64>,
    protocol: Protocol,
) -> Result<(f64, f64), StrengthError> {
    let (positive, negative) = strength(arm, coordinate, q, protocol)?;
    let relaxed = relaxed_moment(arm, coordinate, q)?;
    Ok((positive - relaxed, negative + relaxed))
}

/// A muscle's tendon force at `activation`, in balance with its tendon.
fn pull(muscle: &Muscle, length: f64, activation: f64) -> Result<f64, StrengthError> {
    muscle
        .parameters
        .equilibrium(length, 0.0, activation)
        .map(|state| state.tendon_force)
        .map_err(|error| StrengthError::Model(format!("{}: {error}", muscle.name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn effort(group: Group, agonist: bool, direction: Direction, angle: f64) -> Effort {
        Effort {
            group,
            agonist,
            direction,
            angle,
            range: [-79.0, 70.0],
            shoulder_flexion: false,
        }
    }

    #[test]
    fn the_full_rule_is_the_old_one() {
        for group in [Group::Forearm, Group::FingerFlexorDeep, Group::Elbow] {
            let on = effort(group, true, Direction::Positive, 0.0);
            let off = effort(group, false, Direction::Negative, 0.0);
            assert_eq!(Protocol::Full.activation(&on), 1.0);
            assert_eq!(Protocol::Full.activation(&off), REST);
        }
    }

    #[test]
    fn delp_agonists_fall_to_four_tenths_where_they_are_longest() {
        let rule = Protocol::Delp1996FlexionExtension;
        let flexor =
            |angle| rule.activation(&effort(Group::Forearm, true, Direction::Positive, angle));
        assert_eq!(flexor(0.0), VOLUNTARY);
        assert_eq!(flexor(-40.0), VOLUNTARY);
        assert!((flexor(-79.0) - 0.4 * VOLUNTARY).abs() < 1e-12);
        let extensor =
            |angle| rule.activation(&effort(Group::Forearm, true, Direction::Negative, angle));
        assert_eq!(extensor(40.0), VOLUNTARY);
        assert!((extensor(70.0) - 0.4 * VOLUNTARY).abs() < 1e-12);
        // Co-contraction of the extensors in flexion only in mid-range.
        let antagonist =
            |angle| rule.activation(&effort(Group::Forearm, false, Direction::Positive, angle));
        assert_eq!(antagonist(0.0), 0.25);
        assert_eq!(antagonist(30.0), REST);
    }

    #[test]
    fn every_activation_lies_between_rest_and_full() {
        let protocols = [
            Protocol::Full,
            Protocol::Delp1996FlexionExtension,
            Protocol::Delp1996Deviation,
            Protocol::HandleGripped,
            Protocol::Seo2008(SeoGrip::Minimum),
            Protocol::Seo2008(SeoGrip::Preferred),
            Protocol::Seo2008(SeoGrip::Maximum),
            Protocol::Decostre2015,
            Protocol::Elbow,
            Protocol::Shoulder,
            Protocol::Grip,
        ];
        let groups = [
            Group::Elbow,
            Group::Biceps,
            Group::TricepsLong,
            Group::FingerFlexorSuperficial,
            Group::FingerFlexorDeep,
            Group::DigitExtensor,
            Group::Forearm,
            Group::Shoulder,
        ];
        for protocol in protocols {
            for group in groups {
                for agonist in [true, false] {
                    for direction in [Direction::Positive, Direction::Negative] {
                        for angle in [-79.0, -40.0, 0.0, 40.0, 70.0] {
                            let a = protocol.activation(&effort(group, agonist, direction, angle));
                            assert!((REST..=1.0).contains(&a), "{protocol:?} {group:?} {a}");
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_two_joint_arm_muscles_are_part_driven_in_shoulder_tests() {
        let rule = Protocol::Shoulder;
        let flexing = |group| {
            rule.activation(&Effort {
                shoulder_flexion: true,
                ..effort(group, true, Direction::Positive, 60.0)
            })
        };
        assert_eq!(flexing(Group::Biceps), 0.80);
        assert_eq!(flexing(Group::TricepsLong), 0.3);
        assert_eq!(flexing(Group::Shoulder), VOLUNTARY);
        // Adduction (negative abduction): the long head of triceps judged.
        let adducting = |group| rule.activation(&effort(group, true, Direction::Negative, 60.0));
        assert_eq!(adducting(Group::TricepsLong), 0.3);
        assert_eq!(adducting(Group::Biceps), 0.3);
        assert_eq!(adducting(Group::Shoulder), VOLUNTARY);
        // In the elbow test they are elbow muscles, as before.
        let elbow =
            |group| Protocol::Elbow.activation(&effort(group, true, Direction::Positive, 90.0));
        assert_eq!(elbow(Group::Biceps), VOLUNTARY);
        assert_eq!(elbow(Group::TricepsLong), VOLUNTARY);
        let against =
            |group| Protocol::Elbow.activation(&effort(group, false, Direction::Positive, 90.0));
        assert_eq!(against(Group::TricepsLong), 0.10);
    }

    #[test]
    fn the_groups_of_the_arms_muscles() {
        assert_eq!(Group::of("brachialis"), Group::Elbow);
        assert_eq!(Group::of("triceps_long"), Group::TricepsLong);
        assert_eq!(Group::of("triceps_lateral"), Group::Elbow);
        assert_eq!(Group::of("biceps_short"), Group::Biceps);
        assert_eq!(
            Group::of("flexor_digitorum_superficialis_radial"),
            Group::FingerFlexorSuperficial
        );
        assert_eq!(Group::of("flexor_pollicis_longus"), Group::FingerFlexorDeep);
        assert_eq!(Group::of("extensor_pollicis_brevis"), Group::DigitExtensor);
        assert_eq!(Group::of("extensor_carpi_ulnaris_ulnar"), Group::Forearm);
        assert_eq!(Group::of("pronator_quadratus"), Group::Forearm);
        assert_eq!(Group::of("abductor_pollicis_longus"), Group::DigitExtensor);
        assert_eq!(Group::of("supraspinatus"), Group::Shoulder);
    }
}
