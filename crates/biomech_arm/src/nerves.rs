//! The nerves of the arm as lines held in their beds (nerves rounds 1 and
//! 2, reports R18a and R23a).
//!
//! Each nerve is a **tension-only line**: a cable that carries pull and goes
//! slack instead of pushing. It runs from a tie at its spinal root to a tie
//! where it ends (a digital nerve in a finger, a muscle's entry, a cutaneous
//! exit) and passes its measured fixed points (**stations**): the arcade of
//! Struthers, the cubital tunnel, between the heads of pronator teres, under
//! the arch of flexor digitorum superficialis, the arcade of Frohse, the
//! carpal tunnel, Guyon's canal and others (`models/arm/nerves/nerve-spec.toml`
//! says which, where and from what). A station is carried by a bone, as a
//! muscle's via point is. In front of and behind the elbow the line is held
//! on a cylinder about the flexion axis at the nerve's own distance from the
//! axis, as the elbow's muscles are, so that its bed lengthens or shortens by
//! that distance times the turn.
//!
//! **The bed** ([`bed`], round 2, R23a section 3). The nerve does not slide
//! freely: the loose tissue round it and its branches hold it with a
//! distributed shear, elastic up to a limit *f* per unit length of nerve and
//! sliding beyond it, with the slip remembered. So a motion is followed in
//! steps from the reference pose ([`NerveMotion`]), the excursion falls
//! away from the joint whose bed lengthens, and the strain gathers there. Two
//! conditions are carried ([`BedCondition`]):
//!
//! - **living**, the default: *f* = 0.05 N/m, derived by fitting the living
//!   median nerve's measured excursion and forearm strain (`tomazin2026`,
//!   `dilley2003`);
//! - **cadaver**: *f* = 18.7 N/m, the mean of the embalmed median nerve's
//!   measured tension gradients (`kleinrensink1995`), used only where the
//!   model is compared with a cadaver study.
//!
//! **Round 3.** On a motion with tissue states (a recorded tissue run,
//! [`NerveSet::follow_recording`], the default for one) the bed's ground
//! moves with the tissue round the nerve ([`ground`]); set motions keep the
//! bones' frames. A specimen's condition can be built: a nerve cut where the
//! specimen was cut ([`NerveFile::cut_at`], its end free) and a stretch
//! dissected out of its bed ([`NerveSet::opened`]).
//!
//! **Round 4.** The ground is the tissue each stretch of nerve is
//! anatomically embedded in ([`embedding`]: a muscle body it runs through
//! or within, a fascial septum, or the bones' stations, each sourced), not
//! any muscle belly within reach.
//!
//! **Neurovascular round 4** (R42a section 6.1 item 1). The ulnar nerve's
//! turn round the elbow starts on the groove behind the medial epicondyle,
//! above its tunnel: a ring on the humerus where it enters the groove, then
//! the held cylinder. The cubital tunnel's station is a **roof station**
//! ([`Roof`]): its retinaculum runs from the epicondyle (humerus) to the
//! olecranon (ulna), so the station is where the line passes nearest the
//! roof's edge, and it moves distally along the course as the elbow bends.
//! The bed's ground there is still the bone's course: the station's node
//! keeps its share of the span between the bone stations either side, and
//! the station reports its arc and the nerve's slide past it at the roof's
//! edge. The bed's own length from the arcade of Struthers to the roof's
//! edge therefore grows with flexion (Mihata's no-slide bound, nought
//! before).
//!
//! With *f* = 0 ([`Bed::FRICTIONLESS`]) a line is round 1's: its tension, and
//! with one cross-section its strain, are the same all along it. Lines with
//! no registered cross-section (the anterior interosseous and axillary
//! nerves) cannot balance a bed's force against a tension, so the bed does
//! not grip them.
//!
//! **One-way coupled.** A line reads the skeleton's pose and pushes nothing
//! back: R18a section 5 showed that a nerve's pull is at most about 2.5 % of
//! the forearm's gravity moment in normal motion (7 % at an extreme
//! neurodynamic end position). [`LineState::moments`] reports the moment the
//! line would exert, so that the claim can be checked in every motion.
//!
//! **Branches.** The radial nerve divides into the posterior interosseous
//! and superficial radial nerves; the division is the nerve's own material,
//! one node where the trunk's pull balances its branches' (each branch
//! taking its share of the trunk's area). The anterior interosseous nerve is
//! a *passenger*: its origin slides with the median nerve, which it does not
//! hold back (it is a small branch of a large trunk).
//!
//! **Law** (R18a 3.4, composite): σ = A(e^{Bε} − 1) up to the toe's end ε*,
//! then linear with slope E; A and B are fixed by the rabbit's in situ point
//! (kwan1992) and by the slope E at ε*. Strain ε is from the slack length,
//! which is set so that every line carries the in situ strain in the
//! reference pose.
//!
//! **Outputs.** Each line's mean and largest strain, its strain beyond the
//! in situ length against R18a's thresholds (conduction affected from about
//! 6 %, blood flow halved at about 8 %, …; checked on the largest local
//! strain), its stress and largest tension, the excursion at every station
//! and its profile along the bed. Pressure in the tunnels is not computed:
//! that needs the tunnels' walls and a nerve with a cross-section in contact
//! (R18a section 8 step 5); [`NerveSet::pressure_thresholds`] holds the
//! thresholds, and `models/arm/nerves/tunnel-pressures.toml` the measured
//! pressures by posture (R23a section 5), that a later model will compare
//! with.

pub mod bed;
mod course;
pub mod embedding;
pub mod ground;

pub use bed::{Bed, BedLine, BedPoint};
pub use embedding::{Embedding, Ground, EMBEDDING};
pub use ground::{StretchBinding, TissueBinding, TissueMotion, TISSUE_REACH};

use nalgebra::{DVector, Vector3};
use serde::Deserialize;

use crate::definition::{PointDefinition, Surface, WrapDefinition, WrapSense};
use crate::{path_on, Arm, ArmError};
use biomech::path::MusclePath;

/// The arm's nerves built from the anatomy atlas and R18a, as written by
/// `tools/meshes/nerves_from_annotations.py`.
pub const ATLAS_NERVES_JSON: &str = include_str!("../../../models/arm/nerves/nerves.json");

#[derive(Debug, thiserror::Error)]
pub enum NerveError {
    #[error("the nerve file is not valid: {0}")]
    Parse(#[from] serde_json::Error),
    #[error("nerve line `{line}`: {source}")]
    Path { line: String, source: ArmError },
    #[error("nerve line `{line}`: {problem}")]
    Definition { line: String, problem: String },
    #[error("the nerve law: {0}")]
    Law(String),
    #[error("the nerves' bed: {0}")]
    Bed(String),
    #[error("the tissue round the nerves: {0}")]
    Tissue(String),
    #[error(transparent)]
    Recording(#[from] crate::tissue_recording::RecordingError),
    #[error(transparent)]
    Arm(#[from] ArmError),
}

// ------------------------------------------------------------------ the file

#[derive(Clone, Debug, Deserialize)]
pub struct NerveFile {
    pub law: LawFile,
    pub thresholds: Vec<Threshold>,
    pub pressure_thresholds: Vec<PressureThreshold>,
    pub areas_m2: std::collections::BTreeMap<String, f64>,
    pub bed: BedFile,
    pub lines: Vec<LineFile>,
}

/// The bed's grip (R23a section 3): the slip to its limit and the limit in
/// each condition.
#[derive(Clone, Debug, Deserialize)]
pub struct BedFile {
    /// The condition the model uses unless told otherwise.
    pub default: BedCondition,
    pub slip_to_limit_m: f64,
    pub slip_to_limit_kind: String,
    pub slip_to_limit_note: String,
    pub living: BedConditionFile,
    pub cadaver: BedConditionFile,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BedConditionFile {
    /// The limit of the bed's shear, N per metre of nerve.
    pub resistance_n_per_m: f64,
    pub kind: String,
    pub sources: Vec<String>,
    pub note: String,
}

/// Whose tissue the bed is: a living person's, or a cadaver's.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BedCondition {
    /// Derived from living measurements; the default.
    Living,
    /// From embalmed and fresh-frozen measurements, for comparisons with
    /// cadaver studies only.
    Cadaver,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LawFile {
    pub in_situ_strain: f64,
    pub toe_end_strain: f64,
    pub linear_modulus_pa: f64,
    /// Strain and stress (Pa) the toe passes through.
    pub in_situ_point: [f64; 2],
    /// Failure strain and stress (Pa), for margins only.
    pub failure: [f64; 2],
}

/// A strain beyond the in situ length at which a nerve's function is known
/// to suffer (R18a summary, point 5; mostly animal).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Threshold {
    pub name: String,
    pub effect: String,
    pub strain_beyond_in_situ: f64,
    pub sources: Vec<String>,
}

/// A pressure on a nerve at which its function is known to suffer.
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct PressureThreshold {
    pub name: String,
    pub effect: String,
    /// Lower and upper end of the reported range, mmHg.
    pub mmhg: [f64; 2],
    pub sources: Vec<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LineFile {
    pub name: String,
    pub nerve: String,
    pub origin: Origin,
    /// Key into `areas_m2`, or none where no cross-section is registered.
    pub area: Option<String>,
    pub stations: Vec<StationFile>,
    pub wraps: Vec<HeldCylinder>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Origin {
    /// Tied where it starts (on the cords).
    Tie,
    /// Starts at a station of another line and slides with it, without
    /// holding it back.
    Passenger { of: String, fork: String },
    /// Starts where another line ends, sharing its pull with the other
    /// branches by `area_fraction` of the trunk's area each.
    Division { of: String, area_fraction: f64 },
    /// Starts free, untied: a nerve cut where a specimen was cut
    /// ([`NerveFile::cut_at`]). Not used by the atlas's lines.
    Free,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum StationKind {
    /// A fixed end.
    Tie,
    /// A fixed point the nerve slides through.
    Ring,
    /// A branch point.
    Fork,
    /// A place on the bed where excursion is reported (a branch origin
    /// that the nerve does not need as a ring).
    Site,
}

#[derive(Clone, Debug, Deserialize)]
pub struct StationFile {
    pub name: String,
    pub kind: StationKind,
    pub body: String,
    /// World position in the reference pose, metres.
    pub at: [f64; 3],
    pub provenance: String,
    pub note: String,
    /// How far R18a's landmarks moved the annotated point, mm.
    #[serde(default)]
    pub moved_mm: Option<f64>,
    /// A ring held by a fibrous roof between two bones (neurovascular round
    /// 4: the cubital tunnel's retinaculum, from the medial epicondyle to the
    /// olecranon): the station is not a point of one bone but the place
    /// where the line passes nearest the roof's edge, the chord between its
    /// two attachments, so that it moves along the course as the bones
    /// turn. `at` is then the chord's midpoint in the reference pose.
    #[serde(default)]
    pub roof: Option<Roof>,
}

/// A roof's two attachments, each carried by its bone (world positions in
/// the reference pose, as a station's).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct Roof {
    pub from: PointDefinition,
    pub to: PointDefinition,
}

#[derive(Clone, Debug, Deserialize)]
pub struct HeldCylinder {
    pub after_station: usize,
    pub body: String,
    pub radius: f64,
    pub sense: String,
    pub point: [f64; 3],
    pub axis: [f64; 3],
    /// The turn about the axis from the first point to the second is taken
    /// between this and a full turn more (radians; `Obstacle::Spool`).
    pub least_turn: f64,
    pub note: String,
}

impl NerveFile {
    pub fn atlas() -> Result<Self, NerveError> {
        Ok(serde_json::from_str(ATLAS_NERVES_JSON)?)
    }

    /// The same nerves with line `line` cut at its station `station`: the
    /// stations before it are gone and the line starts there free, as the
    /// nerve of a specimen cut there (nerves round 3: `mihata2025`'s
    /// specimens ended at the scapula). The line must start with a tie, and
    /// no passenger may start on the stretch cut away.
    pub fn cut_at(&self, line: &str, station: &str) -> Result<Self, NerveError> {
        let problem = |p: String| NerveError::Definition {
            line: line.into(),
            problem: p,
        };
        let mut file = self.clone();
        let found = file
            .lines
            .iter_mut()
            .find(|l| l.name == line)
            .ok_or_else(|| problem("no such line".into()))?;
        if found.origin != Origin::Tie {
            return Err(problem("only a line tied at its root can be cut".into()));
        }
        let k = found
            .stations
            .iter()
            .position(|s| s.name == station)
            .ok_or_else(|| problem(format!("no station `{station}`")))?;
        if k + 1 >= found.stations.len() {
            return Err(problem("a cut line needs a station after the cut".into()));
        }
        let gone: Vec<String> = found.stations[..k].iter().map(|s| s.name.clone()).collect();
        found.stations.drain(..k);
        found.origin = Origin::Free;
        let wraps = std::mem::take(&mut found.wraps);
        found.wraps = wraps
            .into_iter()
            .filter(|w| w.after_station >= k)
            .map(|mut w| {
                w.after_station -= k;
                w
            })
            .collect();
        let passengers = file.lines.iter().any(|l| {
            matches!(&l.origin, Origin::Passenger { of, fork } if of == line && gone.contains(fork))
        });
        if passengers {
            return Err(problem("a passenger starts on the stretch cut away".into()));
        }
        Ok(file)
    }
}

// ------------------------------------------------------------------ the law

/// R18a's composite toe-linear law of a nerve in tension.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NerveLaw {
    /// Strain from slack length in the reference pose.
    pub in_situ_strain: f64,
    pub toe_end_strain: f64,
    /// Slope of the linear part, Pa.
    pub linear_modulus: f64,
    /// The toe's scale A, Pa.
    pub toe_scale: f64,
    /// The toe's rate B.
    pub toe_rate: f64,
    pub failure_strain: f64,
    pub failure_stress: f64,
}

impl NerveLaw {
    /// The law whose toe passes through `point` (strain, stress) and meets
    /// the linear part with equal slope at `toe_end_strain`.
    pub fn new(file: &LawFile) -> Result<Self, NerveError> {
        let [e0, s0] = file.in_situ_point;
        let (end, modulus) = (file.toe_end_strain, file.linear_modulus_pa);
        if !(e0 > 0.0 && e0 < end && s0 > 0.0 && modulus > 0.0) {
            return Err(NerveError::Law(format!(
                "the toe point ({e0}, {s0}) must lie inside the toe (end {end}) with a positive modulus"
            )));
        }
        // Slope at the toe's end, for the rate B with A fixed by the point:
        // A = s0 / (e^{B e0} − 1), slope A B e^{B end}. Increasing in B.
        let slope = |b: f64| s0 / (b * e0).exp_m1() * b * (b * end).exp();
        let (mut low, mut high) = (1e-6, 1.0);
        while slope(high) < modulus {
            high *= 2.0;
            if high > 1e4 {
                return Err(NerveError::Law("no toe meets the modulus".into()));
            }
        }
        if slope(low) > modulus {
            return Err(NerveError::Law(
                "the toe is already steeper than the modulus".into(),
            ));
        }
        for _ in 0..200 {
            let middle = 0.5 * (low + high);
            if slope(middle) < modulus {
                low = middle;
            } else {
                high = middle;
            }
        }
        let rate = 0.5 * (low + high);
        Ok(Self {
            in_situ_strain: file.in_situ_strain,
            toe_end_strain: end,
            linear_modulus: modulus,
            toe_scale: s0 / (rate * e0).exp_m1(),
            toe_rate: rate,
            failure_strain: file.failure[0],
            failure_stress: file.failure[1],
        })
    }

    /// Stress (Pa) at strain `e` from slack; zero when slack.
    pub fn stress(&self, e: f64) -> f64 {
        if e <= 0.0 {
            0.0
        } else if e <= self.toe_end_strain {
            self.toe_scale * (self.toe_rate * e).exp_m1()
        } else {
            self.toe_stress() + self.linear_modulus * (e - self.toe_end_strain)
        }
    }

    /// Stress at the toe's end, Pa.
    pub fn toe_stress(&self) -> f64 {
        self.toe_scale * (self.toe_rate * self.toe_end_strain).exp_m1()
    }
}

// ------------------------------------------------------------------ the lines on an arm

/// The largest change of any coordinate in one step of a motion (1°, or
/// 17 mm for a slide): the bed remembers its slip, so a motion is followed
/// in steps. R23a's 1-D model takes 40 steps for 90°; steps of a quarter of
/// this change the cadaver ulnar results by under 0.001 mm and 0.001 %
/// (`tests/nerves.rs`, `the_motion_step_is_fine_enough`).
pub const MOTION_STEP: f64 = std::f64::consts::PI / 180.0;

#[derive(Clone, Debug)]
struct Line {
    file: LineFile,
    /// The path from the start to each station (the last: the whole line;
    /// `None` at the start and at a roof station).
    prefixes: Vec<Option<MusclePath>>,
    /// Each roof station's roof edge (`None` at every other station).
    roofs: Vec<Option<MusclePath>>,
    /// Each roof station's share of its span in the reference pose.
    shares: Vec<f64>,
    reference_length: f64,
    reference_arcs: Vec<f64>,
    rest_length: f64,
    /// The cross-section carried, m² (a division's branch: its share).
    area: Option<f64>,
    /// The line's chain in the bed's layout.
    chain: usize,
}

/// The arm's nerve lines, built on one assembled arm.
#[derive(Clone, Debug)]
pub struct NerveSet {
    lines: Vec<Line>,
    law: NerveLaw,
    thresholds: Vec<Threshold>,
    pressure_thresholds: Vec<PressureThreshold>,
    reference: DVector<f64>,
    layout: bed::Layout,
    living: Bed,
    cadaver: Bed,
    bed: Bed,
}

/// One station's state.
#[derive(Clone, Debug, PartialEq)]
pub struct StationState {
    pub name: String,
    pub kind: StationKind,
    /// The nerve's slide through the station since the reference pose,
    /// metres, distal positive: the nerve material that lay at the station
    /// in the reference pose now lies this far beyond it, towards the line's
    /// end. Through a roof station: past the roof's edge, wherever it now
    /// lies.
    pub excursion: f64,
    /// Arc length from the line's start along its bed, metres (a roof
    /// station's: where its roof's edge now lies).
    pub arc: f64,
    /// The same in the reference pose, metres.
    pub reference_arc: f64,
}

/// One line's state.
#[derive(Clone, Debug, PartialEq)]
pub struct LineState {
    pub name: String,
    pub nerve: String,
    /// Length of the nerve material between its ends, metres.
    pub length: f64,
    pub rest_length: f64,
    /// The length in the reference pose, metres.
    pub reference_length: f64,
    /// Mean strain from slack along the line.
    pub strain: f64,
    /// Mean strain beyond the in situ length: the length over its length in
    /// the reference pose, less one.
    pub strain_beyond_in_situ: f64,
    /// The largest local strain beyond the in situ length along the line.
    /// R18a's thresholds are checked on this.
    pub peak_strain_beyond_in_situ: f64,
    /// Stress where the strain is largest, Pa.
    pub stress: f64,
    /// The largest tension along the line, N, where its cross-section is
    /// registered.
    pub tension: Option<f64>,
    /// The moment the line would exert about each joint coordinate (N·m,
    /// N for a slide) if it were applied, which it is not (one-way
    /// coupling): each span's mean tension times the change of the span's
    /// length with the coordinate.
    pub moments: Option<DVector<f64>>,
    /// The thresholds the largest strain has passed.
    pub passed: Vec<String>,
    pub stations: Vec<StationState>,
    /// The nerve along its bed, node by node (at most [`bed::MAX_ELEMENT`]
    /// apart).
    pub profile: Vec<BedPoint>,
}

impl LineState {
    pub fn station(&self, name: &str) -> Option<&StationState> {
        self.stations.iter().find(|s| s.name == name)
    }

    /// The excursion (m) of the nerve material that lay at reference arc
    /// `reference_arc` along the bed.
    pub fn excursion_at(&self, reference_arc: f64) -> Option<f64> {
        bed::excursion_at(&self.profile, reference_arc)
    }

    /// The strain from slack of the nerve material that lay between
    /// reference arcs `from` and `to` (m) in the reference pose.
    pub fn strain_between(&self, from: f64, to: f64) -> Option<f64> {
        let in_situ = self.reference_length / self.rest_length;
        bed::strain_between(&self.profile, from, to, in_situ)
    }

    /// The strain from slack of the nerve material that lay between two
    /// stations in the reference pose.
    pub fn strain_between_stations(&self, from: &str, to: &str) -> Option<f64> {
        let (a, b) = (self.station(from)?, self.station(to)?);
        self.strain_between(a.reference_arc, b.reference_arc)
    }
}

/// Every line's state in one pose.
#[derive(Clone, Debug, PartialEq)]
pub struct NerveState {
    pub lines: Vec<LineState>,
}

impl NerveState {
    pub fn line(&self, name: &str) -> Option<&LineState> {
        self.lines.iter().find(|l| l.name == name)
    }
}

/// The body a station is carried by on this arm: the two-row carpus's
/// bodies fall back to the radius and the hand on an arm with a rigid wrist.
fn carried_by<'a>(arm: &Arm, body: &'a str) -> &'a str {
    if arm.body(body).is_some() {
        return body;
    }
    match body {
        crate::carpus::PROXIMAL_ROW => "radius",
        crate::carpus::PISIFORM => "hand",
        other => other,
    }
}

/// The index among the line's path points (its stations less its roof
/// stations, which are not points of a bone) of station `k`, which must not
/// be a roof station.
fn path_index(file: &LineFile, k: usize) -> Result<usize, NerveError> {
    let problem = |p: String| NerveError::Definition {
        line: file.name.clone(),
        problem: p,
    };
    match file.stations.get(k) {
        Some(s) if s.roof.is_none() => Ok(file.stations[..k]
            .iter()
            .filter(|s| s.roof.is_none())
            .count()),
        Some(s) => Err(problem(format!(
            "`{}` is a roof station, not a point",
            s.name
        ))),
        None => Err(problem(format!("no station {k}"))),
    }
}

fn line_path(arm: &Arm, file: &LineFile, upto: usize) -> Result<MusclePath, NerveError> {
    let points: Vec<PointDefinition> = file.stations[..=upto]
        .iter()
        .filter(|s| s.roof.is_none())
        .map(|s| PointDefinition {
            body: carried_by(arm, &s.body).to_string(),
            at: s.at,
        })
        .collect();
    let mut wraps = Vec::new();
    for wrap in file.wraps.iter().filter(|w| w.after_station < upto) {
        let sense = match wrap.sense.as_str() {
            "positive" => WrapSense::Positive,
            "negative" => WrapSense::Negative,
            other => {
                return Err(NerveError::Definition {
                    line: file.name.clone(),
                    problem: format!("unknown wrap sense `{other}`"),
                })
            }
        };
        wraps.push(WrapDefinition {
            after_point: path_index(file, wrap.after_station)?,
            body: wrap.body.clone(),
            surface: Surface::Cylinder {
                point: wrap.point,
                axis: wrap.axis,
                radius: wrap.radius,
                sense,
                // Held: the line keeps its distance from the axis on the
                // concave side (no bowstring).
                least_turn: wrap.least_turn,
                ends: None,
                held: true,
                rims: false,
                friction: 0.0,
                cam: None,
            },
        });
    }
    path_on(&file.name, &points, &wraps, &arm.bodies).map_err(|source| NerveError::Path {
        line: file.name.clone(),
        source,
    })
}

fn path_state(
    arm: &Arm,
    path: &MusclePath,
    q: &DVector<f64>,
    line: &str,
) -> Result<biomech::path::PathState, NerveError> {
    path.state(arm.model.skeleton(), q)
        .map_err(|e| NerveError::Path {
            line: line.into(),
            source: ArmError::Path {
                muscle: line.into(),
                source: e,
            },
        })
}

/// One line's bed in a pose: its station arcs, their moment arms, the
/// stations' world positions and the whole line as a polyline (world, m).
#[derive(Clone, Debug)]
struct LineBed {
    /// Each station's node's arc along the bed (a roof station's at its
    /// reference share of its span: `line_bed`).
    arcs: Vec<f64>,
    /// Each station's own arc: a roof station's where its roof's edge is.
    marks: Vec<f64>,
    /// Each roof station's share of its span where its roof's edge is (0
    /// at every other station).
    shares: Vec<f64>,
    arms: Vec<DVector<f64>>,
    stations: Vec<Vector3<f64>>,
    polyline: Vec<Vector3<f64>>,
}

/// Each line's bed in a pose.
type Beds = Vec<LineBed>;

/// The path between a roof's two attachments (its edge, a chord).
fn roof_path(arm: &Arm, file: &LineFile, roof: &Roof) -> Result<MusclePath, NerveError> {
    let point = |p: &PointDefinition| PointDefinition {
        body: carried_by(arm, &p.body).to_string(),
        at: p.at,
    };
    path_on(
        &file.name,
        &[point(&roof.from), point(&roof.to)],
        &[],
        &arm.bodies,
    )
    .map_err(|source| NerveError::Path {
        line: file.name.clone(),
        source,
    })
}

/// The closest points of segments `p0 p1` and `q0 q1`: their parameters
/// along each (0 to 1) and the distance between them (Ericson, *Real-Time
/// Collision Detection*, 5.1.9).
fn closest_between(
    (p0, p1): (Vector3<f64>, Vector3<f64>),
    (q0, q1): (Vector3<f64>, Vector3<f64>),
) -> (f64, f64, f64) {
    let (d1, d2, r) = (p1 - p0, q1 - q0, p0 - q0);
    let (a, e, f) = (d1.dot(&d1), d2.dot(&d2), d2.dot(&r));
    let (s, t) = if a <= f64::EPSILON && e <= f64::EPSILON {
        (0.0, 0.0)
    } else if a <= f64::EPSILON {
        (0.0, (f / e).clamp(0.0, 1.0))
    } else {
        let c = d1.dot(&r);
        if e <= f64::EPSILON {
            ((-c / a).clamp(0.0, 1.0), 0.0)
        } else {
            let b = d1.dot(&d2);
            let denominator = a * e - b * b;
            let mut s = if denominator > 0.0 {
                ((b * f - c * e) / denominator).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mut t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
            (s, t)
        }
    };
    let gap = (p0 + d1 * s - (q0 + d2 * t)).norm();
    (s, t, gap)
}

/// Where the span `span` (a polyline from one station to the next) passes
/// nearest the roof's edge `edge`: the share of the span's polyline length
/// before that place, the place, and the segment it lies on.
fn roof_crossing(
    span: &[Vector3<f64>],
    edge: (Vector3<f64>, Vector3<f64>),
) -> Option<(f64, Vector3<f64>, usize)> {
    let mut best: Option<(f64, f64, Vector3<f64>, usize)> = None;
    let mut before = 0.0;
    for (i, pair) in span.windows(2).enumerate() {
        let (s, _, gap) = closest_between((pair[0], pair[1]), edge);
        let piece = (pair[1] - pair[0]).norm();
        if best.is_none_or(|(g, ..)| gap < g) {
            best = Some((
                gap,
                before + s * piece,
                pair[0] + (pair[1] - pair[0]) * s,
                i,
            ));
        }
        before += piece;
    }
    let (_, along, at, segment) = best?;
    (before > 0.0).then_some((along / before, at, segment))
}

/// The point at share `share` of the polyline `span`'s length, and the
/// segment it lies on.
fn along(span: &[Vector3<f64>], share: f64) -> (Vector3<f64>, usize) {
    let total: f64 = span.windows(2).map(|p| (p[1] - p[0]).norm()).sum();
    let mut left = share * total;
    for (i, pair) in span.windows(2).enumerate() {
        let piece = (pair[1] - pair[0]).norm();
        if left <= piece || i + 2 == span.len() {
            let t = if piece > 0.0 {
                (left / piece).clamp(0.0, 1.0)
            } else {
                0.0
            };
            return (pair[0] + (pair[1] - pair[0]) * t, i);
        }
        left -= piece;
    }
    (span.first().copied().unwrap_or_default(), 0)
}

/// Line `file`'s bed in pose `q`, from its paths to each station
/// (`prefixes`, `None` for a roof station) and its roofs' edges (`roofs`).
///
/// A roof station is not a point of the bed's ground: the bed between its
/// neighbouring stations is the bone's course, which the roof's edge moves
/// along. So its node in the bed keeps its reference share of the span
/// between its neighbours (`shares`, the shares in the reference pose;
/// `None` while they are being found, in the reference pose itself), with
/// the arc, moment arm and polyline vertex that share gives, and the roof's
/// own place, where the span passes nearest the roof's edge, is its mark
/// (`LineBed::marks`): the arc through which the nerve's slide at the
/// station is read.
fn line_bed(
    arm: &Arm,
    file: &LineFile,
    prefixes: &[Option<MusclePath>],
    roofs: &[Option<MusclePath>],
    shares: Option<&[f64]>,
    q: &DVector<f64>,
) -> Result<LineBed, NerveError> {
    let n = file.stations.len();
    let problem = |p: String| NerveError::Definition {
        line: file.name.clone(),
        problem: p,
    };
    let state = |path: &MusclePath| path_state(arm, path, q, &file.name);
    let mut bed = LineBed {
        arcs: vec![0.0; n],
        marks: vec![0.0; n],
        shares: vec![0.0; n],
        arms: vec![DVector::zeros(q.len()); n],
        stations: vec![Vector3::zeros(); n],
        polyline: Vec::new(),
    };
    let mut last = 0;
    let mut roof_at: Option<usize> = None;
    let mut inserts: Vec<(usize, Vector3<f64>)> = Vec::new();
    for (k, prefix) in prefixes.iter().enumerate().take(n).skip(1) {
        let Some(prefix) = prefix.as_ref() else {
            if roof_at.replace(k).is_some() || k + 1 == n {
                return Err(problem(
                    "a roof station needs a station of a bone after it, and one roof per span"
                        .into(),
                ));
            }
            continue;
        };
        let now = state(prefix)?;
        if last == 0 {
            bed.stations[0] = now.points.first().copied().unwrap_or_default();
        }
        bed.arcs[k] = now.length;
        bed.marks[k] = now.length;
        bed.arms[k] = now.moment_arms.clone();
        bed.stations[k] = now.points.last().copied().unwrap_or_default();
        if let Some(r) = roof_at.take() {
            let roof = roofs[r]
                .as_ref()
                .ok_or_else(|| problem("a roof station without its roof".into()))?;
            // the span's polyline, from the station before the roof on
            let start = if last == 0 {
                0
            } else {
                let at = bed.stations[last];
                now.points
                    .iter()
                    .rposition(|x| (x - at).norm() < 1e-9)
                    .ok_or_else(|| problem("a station lies off its line".into()))?
            };
            let span = &now.points[start..];
            let edge = state(roof)?.points;
            let (Some(&a), Some(&b)) = (edge.first(), edge.last()) else {
                return Err(problem("a roof without its edge".into()));
            };
            let (share, ..) = roof_crossing(span, (a, b))
                .ok_or_else(|| problem("a roof over a span of no length".into()))?;
            let fixed = shares.map_or(share, |s| s[r]);
            if !(fixed > 1e-6 && fixed < 1.0 - 1e-6) {
                return Err(problem(format!(
                    "the roof `{}` lies at an end of its span (share {fixed})",
                    file.stations[r].name
                )));
            }
            let (a_i, a_k) = (bed.arcs[last], bed.arcs[k]);
            bed.arcs[r] = a_i + (a_k - a_i) * fixed;
            bed.marks[r] = a_i + (a_k - a_i) * share;
            bed.shares[r] = share;
            bed.arms[r] = &bed.arms[last] + (&bed.arms[k] - &bed.arms[last]) * fixed;
            let (at, segment) = along(span, fixed);
            bed.stations[r] = at;
            inserts.push((start + segment + 1, at));
        }
        if k + 1 == n {
            bed.polyline = now.points;
        }
        last = k;
    }
    for (index, at) in inserts.into_iter().rev() {
        bed.polyline.insert(index.min(bed.polyline.len()), at);
    }
    Ok(bed)
}

impl NerveSet {
    /// The lines of `file` on `arm`, their slack lengths set so that each
    /// carries the in situ strain in the arm's reference pose, in the bed
    /// the file names as its default.
    pub fn on(arm: &Arm, file: &NerveFile) -> Result<Self, NerveError> {
        let law = NerveLaw::new(&file.law)?;
        let reference = arm.reference_pose();
        let bed_of = |c: &BedConditionFile| {
            Bed::new(c.resistance_n_per_m, file.bed.slip_to_limit_m).map_err(NerveError::Bed)
        };
        let (living, cadaver) = (bed_of(&file.bed.living)?, bed_of(&file.bed.cadaver)?);
        let mut layout = bed::Layout::default();
        let mut lines: Vec<Line> = Vec::with_capacity(file.lines.len());
        for line in &file.lines {
            let problem = |p: String| NerveError::Definition {
                line: line.name.clone(),
                problem: p,
            };
            if line.stations.len() < 2 {
                return Err(problem("a line needs at least two stations".into()));
            }
            let last = line.stations.len() - 1;
            if line.stations[0].roof.is_some() {
                return Err(problem("a line cannot start at a roof station".into()));
            }
            let mut prefixes = vec![None];
            let mut roofs = vec![None];
            for k in 1..=last {
                match &line.stations[k].roof {
                    Some(roof) => {
                        prefixes.push(None);
                        roofs.push(Some(roof_path(arm, line, roof)?));
                    }
                    None => {
                        prefixes.push(Some(line_path(arm, line, k)?));
                        roofs.push(None);
                    }
                }
            }
            let found = line_bed(arm, line, &prefixes, &roofs, None, &reference)?;
            let (reference_arcs, shares) = (found.arcs, found.shares);
            let reference_length = reference_arcs[last];
            // Every origin must name a line before it.
            let parent = |of: &str| {
                lines
                    .iter()
                    .find(|l| l.file.name == of)
                    .ok_or_else(|| problem(format!("its origin `{of}` is not a line before it")))
            };
            let (start, fraction) = match &line.origin {
                Origin::Tie => (bed::Start::Tie, 1.0),
                Origin::Free => (bed::Start::Free, 1.0),
                Origin::Passenger { of, fork } => {
                    let p = parent(of)?;
                    let station = p
                        .file
                        .stations
                        .iter()
                        .position(|s| &s.name == fork)
                        .ok_or_else(|| problem(format!("`{of}` has no station `{fork}`")))?;
                    (
                        bed::Start::Follows {
                            chain: p.chain,
                            station,
                        },
                        1.0,
                    )
                }
                Origin::Division { of, area_fraction } => (
                    bed::Start::Shares {
                        chain: parent(of)?.chain,
                    },
                    *area_fraction,
                ),
            };
            let area = match &line.area {
                Some(key) => Some(
                    fraction
                        * *file
                            .areas_m2
                            .get(key)
                            .ok_or_else(|| problem(format!("no area `{key}`")))?,
                ),
                None => None,
            };
            // A trunk's end is its division, shared with its branches; every
            // other end is tied.
            let divides = file
                .lines
                .iter()
                .any(|l| matches!(&l.origin, Origin::Division { of, .. } if of == &line.name));
            let chain = layout
                .add_chain(&reference_arcs, area, start, !divides)
                .map_err(problem)?;
            lines.push(Line {
                file: line.clone(),
                prefixes,
                roofs,
                shares,
                reference_length,
                reference_arcs,
                rest_length: reference_length / (1.0 + law.in_situ_strain),
                area,
                chain,
            });
        }
        layout.finish().map_err(NerveError::Bed)?;
        let bed = match file.bed.default {
            BedCondition::Living => living,
            BedCondition::Cadaver => cadaver,
        };
        Ok(Self {
            lines,
            law,
            thresholds: file.thresholds.clone(),
            pressure_thresholds: file.pressure_thresholds.clone(),
            reference,
            layout,
            living,
            cadaver,
            bed,
        })
    }

    /// The atlas arm's nerves, in the living bed.
    pub fn atlas(arm: &Arm) -> Result<Self, NerveError> {
        Self::on(arm, &NerveFile::atlas()?)
    }

    /// The same lines in the file's bed for `condition`.
    pub fn in_condition(mut self, condition: BedCondition) -> Self {
        self.bed = self.bed_for(condition);
        self
    }

    /// The same lines in bed `bed` (for instance [`Bed::FRICTIONLESS`],
    /// round 1's rings).
    pub fn with_bed(mut self, bed: Bed) -> Self {
        self.bed = bed;
        self
    }

    /// The bed the lines lie in.
    pub fn bed(&self) -> Bed {
        self.bed
    }

    /// The same lines with no bed on line `line` between reference arcs
    /// `from` and `to` (metres along it from its start): a stretch of nerve
    /// dissected out of its bed, as in a specimen exposed to mark it
    /// (nerves round 3). The rest of the bed is unchanged.
    pub fn opened(mut self, line: &str, from: f64, to: f64) -> Result<Self, NerveError> {
        let chain = self
            .lines
            .iter()
            .find(|l| l.file.name == line)
            .ok_or_else(|| NerveError::Definition {
                line: line.into(),
                problem: "no such line".into(),
            })?
            .chain;
        self.layout.open(chain, from, to).map_err(NerveError::Bed)?;
        Ok(self)
    }

    /// The same lines with waviness (staged, judged; [`bed::Layout::slacken`])
    /// on line `line` between reference arcs `from` and `to`: that material's
    /// slack length is longer by `extra` of its course. No atlas line uses
    /// it (neurovascular round 4: no source sizes the waviness).
    pub fn with_waviness(
        mut self,
        line: &str,
        from: f64,
        to: f64,
        extra: f64,
    ) -> Result<Self, NerveError> {
        let chain = self
            .lines
            .iter()
            .find(|l| l.file.name == line)
            .ok_or_else(|| NerveError::Definition {
                line: line.into(),
                problem: "no such line".into(),
            })?
            .chain;
        self.layout
            .slacken(chain, from, to, extra)
            .map_err(NerveError::Bed)?;
        Ok(self)
    }

    /// The mean slack factor of line `line`'s material between reference
    /// arcs `from` and `to` (one where it is not wavy): a chord strain
    /// against the wavy slack length is `(1 + strain) / factor - 1` of the
    /// strain [`LineState::strain_between`] gives.
    pub fn slack_between(&self, line: &str, from: f64, to: f64) -> Option<f64> {
        let chain = self.lines.iter().find(|l| l.file.name == line)?.chain;
        self.layout.slack_between(chain, from, to)
    }

    /// A station's reference arc along its line, metres.
    pub fn station_arc(&self, line: &str, station: &str) -> Option<f64> {
        let line = self.lines.iter().find(|l| l.file.name == line)?;
        let k = line.file.stations.iter().position(|s| s.name == station)?;
        line.reference_arcs.get(k).copied()
    }

    /// The file's bed for `condition`.
    pub fn bed_for(&self, condition: BedCondition) -> Bed {
        match condition {
            BedCondition::Living => self.living,
            BedCondition::Cadaver => self.cadaver,
        }
    }

    pub fn law(&self) -> &NerveLaw {
        &self.law
    }

    pub fn thresholds(&self) -> &[Threshold] {
        &self.thresholds
    }

    /// R18a's pressure thresholds. No pressure is computed yet (see the
    /// module's "Outputs").
    pub fn pressure_thresholds(&self) -> &[PressureThreshold] {
        &self.pressure_thresholds
    }

    pub fn line_names(&self) -> impl Iterator<Item = &str> {
        self.lines.iter().map(|l| l.file.name.as_str())
    }

    /// The reference-pose position of a station, world metres.
    pub fn station_position(&self, line: &str, station: &str) -> Option<Vector3<f64>> {
        let line = self.lines.iter().find(|l| l.file.name == line)?;
        let s = line.file.stations.iter().find(|s| s.name == station)?;
        Some(Vector3::from(s.at))
    }

    /// A motion of the nerves starting at rest in the reference pose.
    pub fn motion(&self) -> NerveMotion<'_> {
        NerveMotion {
            set: self,
            pose: self.reference.clone(),
            memory: self.layout.at_rest(),
            tissue: vec![None; self.layout.nodes()],
            ground: None,
        }
    }

    /// The lines' state in pose `q` (the arm's coordinates), reached by
    /// moving straight from the reference pose. The bed remembers its slip:
    /// for a state along a motion, follow it with [`NerveSet::motion`].
    pub fn state(&self, arm: &Arm, q: &DVector<f64>) -> Result<NerveState, NerveError> {
        self.motion().move_to(arm, q)
    }

    /// Each line's station arcs and their moment arms in pose `q`.
    fn beds(&self, arm: &Arm, q: &DVector<f64>) -> Result<Beds, NerveError> {
        self.lines
            .iter()
            .map(|line| {
                line_bed(
                    arm,
                    &line.file,
                    &line.prefixes,
                    &line.roofs,
                    Some(&line.shares),
                    q,
                )
            })
            .collect()
    }

    /// The lines' state from the bed's memory, with their stations where
    /// `beds` has them.
    fn read(&self, beds: &Beds, memory: &bed::Memory) -> NerveState {
        let in_situ = 1.0 + self.law.in_situ_strain;
        let lines = self
            .lines
            .iter()
            .zip(beds)
            .map(
                |(
                    line,
                    LineBed {
                        arcs, marks, arms, ..
                    },
                )| {
                    let profile = self.layout.profile(line.chain, arcs, memory);
                    let elements = self.layout.elements(&self.law, line.chain, arcs, memory);
                    let material = |p: Option<&BedPoint>| p.map_or(0.0, |p| p.arc + p.excursion);
                    let length = material(profile.last()) - material(profile.first());
                    let peak = elements
                        .iter()
                        .flatten()
                        .fold(f64::MIN, |a, &(e, _)| a.max(e));
                    let peak_beyond = (1.0 + peak) / in_situ - 1.0;
                    let tension = line.area.map(|_| {
                        elements
                            .iter()
                            .flatten()
                            .fold(0.0, |a: f64, &(_, t)| a.max(t))
                    });
                    let moments = line.area.map(|_| {
                        let mut m = DVector::zeros(self.reference.len());
                        for (k, span) in elements.iter().enumerate() {
                            let mean = span.iter().map(|&(_, t)| t).sum::<f64>()
                                / span.len().max(1) as f64;
                            m += (&arms[k + 1] - &arms[k]) * mean;
                        }
                        m
                    });
                    let excursions = self.layout.station_excursions(line.chain, memory);
                    let stations = line
                        .file
                        .stations
                        .iter()
                        .enumerate()
                        .map(|(k, s)| StationState {
                            name: s.name.clone(),
                            kind: s.kind,
                            // through a roof station, the slide past its
                            // roof's edge: the material at its node less how far
                            // the edge lies beyond the node
                            excursion: excursions[k] - (marks[k] - arcs[k]),
                            arc: marks[k],
                            reference_arc: line.reference_arcs[k],
                        })
                        .collect();
                    LineState {
                        name: line.file.name.clone(),
                        nerve: line.file.nerve.clone(),
                        length,
                        rest_length: line.rest_length,
                        reference_length: line.reference_length,
                        strain: length / line.rest_length - 1.0,
                        strain_beyond_in_situ: length / line.reference_length - 1.0,
                        peak_strain_beyond_in_situ: peak_beyond,
                        stress: self.law.stress(peak),
                        tension,
                        moments,
                        passed: self
                            .thresholds
                            .iter()
                            .filter(|t| peak_beyond >= t.strain_beyond_in_situ)
                            .map(|t| t.name.clone())
                            .collect(),
                        stations,
                        profile,
                    }
                },
            )
            .collect();
        NerveState { lines }
    }

    fn index(&self, name: &str) -> usize {
        self.lines
            .iter()
            .position(|l| l.file.name == name)
            .unwrap_or(usize::MAX)
    }

    /// The excursion (metres, distal positive) at the place on line `line`'s
    /// bed `distance` beyond station `station` (negative: before it), which
    /// must lie on spans whose stations are all carried by the station's
    /// body, so that the place is a fixed point of the bed (a roof station,
    /// which moves along the bed, may be `station` itself but not an end of
    /// the span holding the place).
    pub fn excursion_beyond(
        &self,
        state: &NerveState,
        line: &str,
        station: &str,
        distance: f64,
    ) -> Result<f64, NerveError> {
        let problem = |p: String| NerveError::Definition {
            line: line.into(),
            problem: p,
        };
        let i = self.index(line);
        let found = self
            .lines
            .get(i)
            .ok_or_else(|| problem("no such line".into()))?;
        let k = found
            .file
            .stations
            .iter()
            .position(|s| s.name == station)
            .ok_or_else(|| problem(format!("no station `{station}`")))?;
        // Walk the stations the place lies beyond: every one up to the span
        // that holds it must be carried by the station's body.
        let body = &found.file.stations[k].body;
        let target = found.reference_arcs[k] + distance;
        let mut j = k;
        loop {
            let next = if distance >= 0.0 {
                j + 1
            } else {
                j.checked_sub(1).unwrap_or(usize::MAX)
            };
            let neighbour = found
                .file
                .stations
                .get(next)
                .ok_or_else(|| problem("the place lies beyond the line's end".into()))?;
            // a roof station moves along the bed: only a span between two
            // stations of the body is a fixed part of it
            if &neighbour.body != body || neighbour.roof.is_some() {
                return Err(problem(format!(
                    "{distance} m from `{station}` does not lie on spans within one body"
                )));
            }
            let arc = found.reference_arcs[next];
            if (distance >= 0.0 && arc >= target) || (distance < 0.0 && arc <= target) {
                if found.file.stations[j].roof.is_some() {
                    return Err(problem(format!(
                        "{distance} m from `{station}` lies next to a roof station, which \
                         moves along the bed"
                    )));
                }
                break;
            }
            j = next;
        }
        state
            .line(line)
            .ok_or_else(|| problem("not in the state".into()))?
            .excursion_at(target)
            .ok_or_else(|| problem("the place lies off the line".into()))
    }

    /// The arm's reference pose the slack lengths were set in.
    pub fn reference_pose(&self) -> &DVector<f64> {
        &self.reference
    }
}

/// The nerves followed along a motion: the bed remembers how far each
/// stretch of nerve has slid, so the state in a pose depends on the way
/// there.
#[derive(Clone, Debug)]
pub struct NerveMotion<'s> {
    set: &'s NerveSet,
    pose: DVector<f64>,
    memory: bed::Memory,
    /// Each node's tissue displacement since the reference pose (world,
    /// m), where tissue holds it ([`NerveMotion::move_with_tissue`]).
    tissue: Vec<Option<Vector3<f64>>>,
    /// The ground offsets of the last step (none on the bones' frames).
    ground: Option<Vec<f64>>,
}

impl NerveMotion<'_> {
    /// For each line, the least and largest ground offset (m, distal
    /// positive) of the last step: how far the tissue round it has moved
    /// along the bed against the bone-carried bed. None when the last move
    /// was on the bones' frames.
    pub fn ground_offsets(&self) -> Option<Vec<(String, f64, f64)>> {
        let offsets = self.ground.as_ref()?;
        let places = self.set.layout.places();
        Some(
            self.set
                .lines
                .iter()
                .map(|line| {
                    let (low, high) = places
                        .iter()
                        .zip(offsets)
                        .filter(|(p, _)| p.is_some_and(|p| p.chain == line.chain))
                        .fold((0.0_f64, 0.0_f64), |(a, b), (_, &u)| (a.min(u), b.max(u)));
                    (line.file.name.clone(), low, high)
                })
                .collect(),
        )
    }

    /// The pose the nerves are in.
    pub fn pose(&self) -> &DVector<f64> {
        &self.pose
    }

    /// Moves the arm straight from its pose to `q`, in steps of at most
    /// [`MOTION_STEP`] in any coordinate, and returns the nerves' state
    /// there. The bed's ground is carried by the bones' stations: for a
    /// motion with no tissue states.
    pub fn move_to(&mut self, arm: &Arm, q: &DVector<f64>) -> Result<NerveState, NerveError> {
        self.step_to(arm, q, None)
    }

    /// As [`NerveMotion::move_to`], with the bed's ground moving with the
    /// tissue round the nerve where there is any (nerves round 3): `tissue`
    /// gives each bound node's tissue displacement in pose `q`, taken
    /// linearly from the last pose's over the steps between.
    pub fn move_with_tissue(
        &mut self,
        arm: &Arm,
        q: &DVector<f64>,
        tissue: &TissueMotion,
    ) -> Result<NerveState, NerveError> {
        self.step_to(arm, q, Some(tissue))
    }

    fn step_to(
        &mut self,
        arm: &Arm,
        q: &DVector<f64>,
        tissue: Option<&TissueMotion>,
    ) -> Result<NerveState, NerveError> {
        if q.len() != self.pose.len() {
            return Err(NerveError::Bed(format!(
                "a pose of {} coordinates for an arm of {}",
                q.len(),
                self.pose.len()
            )));
        }
        let change = q - &self.pose;
        let largest = change.amax();
        if !largest.is_finite() {
            return Err(NerveError::Bed("the pose is not finite".into()));
        }
        let steps = ((largest / MOTION_STEP).ceil() as usize).max(1);
        let from = self.pose.clone();
        let tissue_from = self.tissue.clone();
        let mut beds = Vec::new();
        for s in 1..=steps {
            let fraction = s as f64 / steps as f64;
            let at = &from + &change * fraction;
            beds = self.set.beds(arm, &at)?;
            let ground = match tissue {
                Some(target) => {
                    let now = target.from(&tissue_from, fraction)?;
                    let offsets = self.set.ground_offsets(&beds, target, &now)?;
                    self.tissue = now;
                    Some(offsets)
                }
                None => None,
            };
            self.ground.clone_from(&ground);
            let arcs: Vec<Vec<f64>> = beds.iter().map(|b| b.arcs.clone()).collect();
            self.set
                .layout
                .solve(
                    &self.set.law,
                    &self.set.bed,
                    &arcs,
                    ground.as_deref(),
                    &mut self.memory,
                )
                .map_err(NerveError::Bed)?;
        }
        self.pose = q.clone();
        Ok(self.set.read(&beds, &self.memory))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn law() -> Result<NerveLaw, NerveError> {
        NerveLaw::new(&LawFile {
            in_situ_strain: 0.08,
            toe_end_strain: 0.18,
            linear_modulus_pa: 15e6,
            in_situ_point: [0.11, 0.05e6],
            failure: [0.35, 4e6],
        })
    }

    #[test]
    fn the_composite_law_is_r18a_s() -> Result<(), NerveError> {
        // R18a 3.1: for E 15 MPa, A = 1.583 kPa, B = 31.67, σ(ε*) = 0.47 MPa.
        let law = law()?;
        assert!((law.toe_scale - 1583.0).abs() < 1.0, "{}", law.toe_scale);
        assert!((law.toe_rate - 31.67).abs() < 0.01, "{}", law.toe_rate);
        assert!((law.toe_stress() - 0.47e6).abs() < 0.005e6);
        assert!((law.stress(0.11) - 0.05e6).abs() < 1.0);
        Ok(())
    }

    #[test]
    fn the_law_is_tension_only_continuous_and_increasing() -> Result<(), NerveError> {
        let law = law()?;
        assert_eq!(law.stress(-0.1), 0.0);
        assert_eq!(law.stress(0.0), 0.0);
        let e = law.toe_end_strain;
        let (below, above) = (law.stress(e - 1e-9), law.stress(e + 1e-9));
        assert!((above - below).abs() < 1.0);
        let slope_below = (law.stress(e) - law.stress(e - 1e-6)) / 1e-6;
        assert!((slope_below / law.linear_modulus - 1.0).abs() < 1e-3);
        let mut last = 0.0;
        for i in 1..400 {
            let s = law.stress(i as f64 * 1e-3);
            assert!(s > last);
            last = s;
        }
        Ok(())
    }

    /// Two segments' closest points: crossing segments meet, parallel ones
    /// keep their gap, and the parameters stay on the segments.
    #[test]
    fn the_closest_points_of_two_segments() {
        let x = Vector3::x();
        let y = Vector3::y();
        let (s, t, gap) = closest_between((-x, x), (-y + Vector3::z(), y + Vector3::z()));
        assert!((s - 0.5).abs() < 1e-12 && (t - 0.5).abs() < 1e-12 && (gap - 1.0).abs() < 1e-12);
        let (s, _, gap) = closest_between((Vector3::zeros(), x), (x * 2.0 + y, x * 3.0 + y));
        assert!((s - 1.0).abs() < 1e-12 && (gap - 2.0_f64.sqrt()).abs() < 1e-12);
    }

    /// Neurovascular round 4: the ulnar nerve's cubital tunnel station is
    /// its roof's edge. In the reference pose its mark is its node; as the
    /// elbow bends the roof's olecranon end turns with the ulna and the
    /// edge moves distally along the course (the bed's own length to it
    /// grows), while its node keeps its share of the span from the groove's
    /// entry to the FCU heads, whose stations are carried by bone.
    #[test]
    fn a_roof_station_moves_along_the_course_as_the_bones_turn(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let arm = Arm::atlas(biomech::model::Tendon::Rigid)?;
        let set = NerveSet::atlas(&arm)?;
        let line = set
            .lines
            .iter()
            .find(|l| l.file.name == "ulnar")
            .ok_or("no ulnar")?;
        let roof = line
            .file
            .stations
            .iter()
            .position(|s| s.roof.is_some())
            .ok_or("no roof station")?;
        let reference = line_bed(
            &arm,
            &line.file,
            &line.prefixes,
            &line.roofs,
            Some(&line.shares),
            &set.reference,
        )?;
        assert!((reference.marks[roof] - reference.arcs[roof]).abs() < 1e-12);
        let mut q = set.reference.clone();
        q[arm.coordinate("elbow_flexion").ok_or("no elbow")?] = 90_f64.to_radians();
        let bent = line_bed(
            &arm,
            &line.file,
            &line.prefixes,
            &line.roofs,
            Some(&line.shares),
            &q,
        )?;
        let (before, after) = (
            reference.marks[roof] - reference.marks[roof - 1],
            bent.marks[roof] - bent.marks[roof - 1],
        );
        assert!(after > before + 5e-3, "{before} → {after}");
        let share =
            |b: &LineBed| (b.arcs[roof] - b.arcs[roof - 1]) / (b.arcs[roof + 1] - b.arcs[roof - 1]);
        assert!((share(&bent) - share(&reference)).abs() < 1e-12);
        // its node is a vertex of the course, as every station's
        assert!(bent
            .polyline
            .iter()
            .any(|p| (p - bent.stations[roof]).norm() < 1e-12));
        Ok(())
    }
}
