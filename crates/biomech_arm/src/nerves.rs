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

pub use bed::{Bed, BedLine, BedPoint};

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
    /// The path from the start to each station (the last: the whole line).
    prefixes: Vec<Option<MusclePath>>,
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
    /// end.
    pub excursion: f64,
    /// Arc length from the line's start along its bed, metres.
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

fn line_path(arm: &Arm, file: &LineFile, upto: usize) -> Result<MusclePath, NerveError> {
    let points: Vec<PointDefinition> = file.stations[..=upto]
        .iter()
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
            after_point: wrap.after_station,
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

fn length_of(
    arm: &Arm,
    path: &MusclePath,
    q: &DVector<f64>,
    line: &str,
) -> Result<(f64, DVector<f64>), NerveError> {
    let state = path
        .state(arm.model.skeleton(), q)
        .map_err(|e| NerveError::Path {
            line: line.into(),
            source: ArmError::Path {
                muscle: line.into(),
                source: e,
            },
        })?;
    Ok((state.length, state.moment_arms))
}

/// Each line's station arcs along its bed and their moment arms in a pose.
type Beds = Vec<(Vec<f64>, Vec<DVector<f64>>)>;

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
            let mut prefixes = vec![None];
            for k in 1..=last {
                prefixes.push(Some(line_path(arm, line, k)?));
            }
            let mut reference_arcs = vec![0.0];
            for prefix in prefixes.iter().flatten() {
                reference_arcs.push(length_of(arm, prefix, &reference, &line.name)?.0);
            }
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
                let mut arcs = vec![0.0];
                let mut arms = vec![DVector::zeros(q.len())];
                for prefix in line.prefixes.iter().flatten() {
                    let (length, arm_k) = length_of(arm, prefix, q, &line.file.name)?;
                    arcs.push(length);
                    arms.push(arm_k);
                }
                Ok((arcs, arms))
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
            .map(|(line, (arcs, arms))| {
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
                        let mean =
                            span.iter().map(|&(_, t)| t).sum::<f64>() / span.len().max(1) as f64;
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
                        excursion: excursions[k],
                        arc: arcs[k],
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
            })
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
    /// body, so that the place is a fixed point of the bed.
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
            if &neighbour.body != body {
                return Err(problem(format!(
                    "{distance} m from `{station}` does not lie on spans within one body"
                )));
            }
            let arc = found.reference_arcs[next];
            if (distance >= 0.0 && arc >= target) || (distance < 0.0 && arc <= target) {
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
}

impl NerveMotion<'_> {
    /// The pose the nerves are in.
    pub fn pose(&self) -> &DVector<f64> {
        &self.pose
    }

    /// Moves the arm straight from its pose to `q`, in steps of at most
    /// [`MOTION_STEP`] in any coordinate, and returns the nerves' state
    /// there.
    pub fn move_to(&mut self, arm: &Arm, q: &DVector<f64>) -> Result<NerveState, NerveError> {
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
        let mut beds = Vec::new();
        for s in 1..=steps {
            let at = &from + &change * (s as f64 / steps as f64);
            beds = self.set.beds(arm, &at)?;
            let arcs: Vec<Vec<f64>> = beds.iter().map(|(a, _)| a.clone()).collect();
            self.set
                .layout
                .solve(&self.set.law, &self.set.bed, &arcs, &mut self.memory)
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
}
