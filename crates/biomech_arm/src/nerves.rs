//! The nerves of the arm as sliding lines (nerves round 1, report R18a).
//!
//! Each nerve is a **tension-only line**: a cable that carries pull and goes
//! slack instead of pushing. It runs from a tie on the brachial plexus's
//! cords to a tie where it ends (a branch point in the palm, a muscle's
//! entry, a cutaneous exit) and passes through **rings** at its measured
//! fixed points: the arcade of Struthers, the cubital tunnel, between the
//! heads of pronator teres, under the arch of flexor digitorum
//! superficialis, the arcade of Frohse, the carpal tunnel, Guyon's canal and
//! others (`models/arm/nerves/nerve-spec.toml` says which, where and from
//! what). A ring is carried by a bone, as a muscle's via point is, and the
//! nerve slides through it without friction. In front of and behind the
//! elbow the line is held on a cylinder about the flexion axis at the
//! nerve's own distance from the axis, as the elbow's muscles are, so that
//! its bed lengthens or shortens by that distance times the turn.
//!
//! **One-way coupled.** A line reads the skeleton's pose and pushes nothing
//! back: R18a section 5 showed that a nerve's pull is at most about 2.5 % of
//! the forearm's gravity moment in normal motion (7 % at an extreme
//! neurodynamic end position). [`LineState::moments`] reports the moment the
//! line would exert, so that the claim can be checked in every motion.
//!
//! **What follows from frictionless rings.** Between its ends a line's
//! tension is the same everywhere, so its strain is too (with one
//! cross-section). The **excursion** at a ring, the nerve's slide through
//! it, is then fixed by where the ring sits along the bed: a ring near the
//! joint whose bed lengthens sees the nerve slide towards that joint, and
//! the ends see none. A nerve stuck to its bed would concentrate the strain
//! over the joint instead (R18a 4.4); that needs a measured bed shear
//! stiffness, which no source gives.
//!
//! **Branches.** The radial nerve divides into the posterior interosseous
//! and superficial radial nerves; the division point is the nerve's own
//! material and is found where the trunk's pull equals its branches' pulls
//! (each branch taking its share of the trunk's area). The anterior
//! interosseous nerve is a *passenger*: its origin slides with the median
//! nerve, which it does not hold back (it is a small branch of a large
//! trunk).
//!
//! **Law** (R18a 3.4, composite): σ = A(e^{Bε} − 1) up to the toe's end ε*,
//! then linear with slope E; A and B are fixed by the rabbit's in situ point
//! (kwan1992) and by the slope E at ε*. Strain ε is from the slack length,
//! which is set so that every line carries the in situ strain in the
//! reference pose.
//!
//! **Outputs.** Each line's strain, its strain beyond the in situ length
//! against R18a's thresholds (conduction affected from about 6 %, blood
//! flow halved at about 8 %, …), its stress and tension, and the excursion
//! at every station. Pressure in the tunnels is not computed: that needs
//! the tunnels' walls and a nerve with a cross-section in contact
//! (R18a section 8 step 5); [`NerveSet::pressure_thresholds`] holds the
//! thresholds a later model will compare with.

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
    pub lines: Vec<LineFile>,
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

#[derive(Clone, Debug)]
struct Line {
    file: LineFile,
    /// The whole path, and the path from the start to each station.
    path: MusclePath,
    prefixes: Vec<Option<MusclePath>>,
    reference_length: f64,
    reference_arcs: Vec<f64>,
    rest_length: f64,
    area: Option<f64>,
}

/// The arm's nerve lines, built on one assembled arm.
#[derive(Clone, Debug)]
pub struct NerveSet {
    lines: Vec<Line>,
    law: NerveLaw,
    thresholds: Vec<Threshold>,
    pressure_thresholds: Vec<PressureThreshold>,
    reference: DVector<f64>,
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
}

/// One line's state.
#[derive(Clone, Debug, PartialEq)]
pub struct LineState {
    pub name: String,
    pub nerve: String,
    /// Length of the nerve material between its ends (the bed's length,
    /// corrected for a sliding branch point), metres.
    pub length: f64,
    pub rest_length: f64,
    /// Strain from slack length.
    pub strain: f64,
    /// Strain beyond the in situ length: the length over its length in the
    /// reference pose, less one. R18a's thresholds are on this.
    pub strain_beyond_in_situ: f64,
    /// Stress, Pa.
    pub stress: f64,
    /// Tension, N, where the line's cross-section is registered.
    pub tension: Option<f64>,
    /// The moment the tension would exert about each joint coordinate (N·m,
    /// N for a slide) if it were applied, which it is not (one-way
    /// coupling).
    pub moments: Option<DVector<f64>>,
    /// The thresholds the strain has passed.
    pub passed: Vec<String>,
    pub stations: Vec<StationState>,
}

impl LineState {
    pub fn station(&self, name: &str) -> Option<&StationState> {
        self.stations.iter().find(|s| s.name == name)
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

impl NerveSet {
    /// The lines of `file` on `arm`, their slack lengths set so that each
    /// carries the in situ strain in the arm's reference pose.
    pub fn on(arm: &Arm, file: &NerveFile) -> Result<Self, NerveError> {
        let law = NerveLaw::new(&file.law)?;
        let reference = arm.reference_pose();
        let mut lines = Vec::with_capacity(file.lines.len());
        for line in &file.lines {
            if line.stations.len() < 2 {
                return Err(NerveError::Definition {
                    line: line.name.clone(),
                    problem: "a line needs at least two stations".into(),
                });
            }
            let last = line.stations.len() - 1;
            let path = line_path(arm, line, last)?;
            let mut prefixes = vec![None];
            for k in 1..=last {
                prefixes.push(Some(line_path(arm, line, k)?));
            }
            let (reference_length, _) = length_of(arm, &path, &reference, &line.name)?;
            let mut reference_arcs = vec![0.0];
            for prefix in prefixes.iter().flatten() {
                reference_arcs.push(length_of(arm, prefix, &reference, &line.name)?.0);
            }
            let area = match &line.area {
                Some(key) => {
                    Some(
                        *file
                            .areas_m2
                            .get(key)
                            .ok_or_else(|| NerveError::Definition {
                                line: line.name.clone(),
                                problem: format!("no area `{key}`"),
                            })?,
                    )
                }
                None => None,
            };
            lines.push(Line {
                file: line.clone(),
                path,
                prefixes,
                reference_length,
                reference_arcs,
                rest_length: reference_length / (1.0 + law.in_situ_strain),
                area,
            });
        }
        // Every origin must name a line before it.
        for (i, line) in lines.iter().enumerate() {
            let parent = match &line.file.origin {
                Origin::Tie => continue,
                Origin::Passenger { of, .. } | Origin::Division { of, .. } => of,
            };
            if !lines[..i].iter().any(|l| &l.file.name == parent) {
                return Err(NerveError::Definition {
                    line: line.file.name.clone(),
                    problem: format!("its origin `{parent}` is not a line before it"),
                });
            }
        }
        Ok(Self {
            lines,
            law,
            thresholds: file.thresholds.clone(),
            pressure_thresholds: file.pressure_thresholds.clone(),
            reference,
        })
    }

    /// The atlas arm's nerves.
    pub fn atlas(arm: &Arm) -> Result<Self, NerveError> {
        Self::on(arm, &NerveFile::atlas()?)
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

    /// The lines' state in pose `q` (the arm's coordinates).
    pub fn state(&self, arm: &Arm, q: &DVector<f64>) -> Result<NerveState, NerveError> {
        // Bed lengths and arcs first.
        let mut beds = Vec::with_capacity(self.lines.len());
        for line in &self.lines {
            let (length, arms) = length_of(arm, &line.path, q, &line.file.name)?;
            let mut arcs = vec![0.0];
            for prefix in line.prefixes.iter().flatten() {
                arcs.push(length_of(arm, prefix, q, &line.file.name)?.0);
            }
            beds.push((length, arms, arcs));
        }
        // The slide of each line's start along its bed (metres, distal
        // positive), and the extra length the start's slide adds.
        let mut slide = vec![0.0; self.lines.len()];
        let mut end_slide = vec![0.0; self.lines.len()];
        let mut divided = vec![false; self.lines.len()];
        for (i, line) in self.lines.iter().enumerate() {
            match &line.file.origin {
                Origin::Tie => {}
                Origin::Passenger { of, fork } => {
                    let p = self.index(of);
                    let k = self.lines[p]
                        .file
                        .stations
                        .iter()
                        .position(|s| &s.name == fork)
                        .ok_or_else(|| NerveError::Definition {
                            line: line.file.name.clone(),
                            problem: format!("`{of}` has no station `{fork}`"),
                        })?;
                    slide[i] = self.excursion(p, &beds[p], k, slide[p], end_slide[p]);
                }
                Origin::Division { of, .. } => {
                    let p = self.index(of);
                    if !divided[p] {
                        divided[p] = true;
                        let x = self.divide(p, &beds)?;
                        end_slide[p] = x;
                        for (j, other) in self.lines.iter().enumerate() {
                            if matches!(&other.file.origin, Origin::Division { of: o, .. } if o == of)
                            {
                                slide[j] = x;
                            }
                        }
                    }
                }
            }
        }
        let mut lines = Vec::with_capacity(self.lines.len());
        for (i, line) in self.lines.iter().enumerate() {
            let (bed, arms, arcs) = &beds[i];
            let length = self.material_length(i, *bed, slide[i], end_slide[i]);
            let strain = length / line.rest_length - 1.0;
            let beyond = length / line.reference_length - 1.0;
            let stress = self.law.stress(strain);
            let tension = line.area.map(|a| a * stress * self.fraction(i));
            let stations = line
                .file
                .stations
                .iter()
                .enumerate()
                .map(|(k, s)| StationState {
                    name: s.name.clone(),
                    kind: s.kind,
                    excursion: self.excursion(i, &beds[i], k, slide[i], end_slide[i]),
                    arc: arcs[k],
                })
                .collect();
            lines.push(LineState {
                name: line.file.name.clone(),
                nerve: line.file.nerve.clone(),
                length,
                rest_length: line.rest_length,
                strain,
                strain_beyond_in_situ: beyond,
                stress,
                tension,
                moments: tension.map(|t| arms * t),
                passed: self
                    .thresholds
                    .iter()
                    .filter(|t| beyond >= t.strain_beyond_in_situ)
                    .map(|t| t.name.clone())
                    .collect(),
                stations,
            });
        }
        Ok(NerveState { lines })
    }

    fn index(&self, name: &str) -> usize {
        self.lines
            .iter()
            .position(|l| l.file.name == name)
            .unwrap_or(usize::MAX)
    }

    fn fraction(&self, i: usize) -> f64 {
        match &self.lines[i].file.origin {
            Origin::Division { area_fraction, .. } => *area_fraction,
            _ => 1.0,
        }
    }

    /// The nerve material's length: the bed, with the start slid by `start`
    /// along it (a branch's start moves with its trunk's material, or with
    /// the division; distal positive shortens the branch, which leaves the
    /// trunk running the same way) and the end slid by `end` (a trunk's end
    /// is its division).
    fn material_length(&self, i: usize, bed: f64, start: f64, end: f64) -> f64 {
        match &self.lines[i].file.origin {
            Origin::Tie => bed + end,
            Origin::Passenger { .. } | Origin::Division { .. } => bed - start + end,
        }
    }

    /// Excursion at station `k` of line `i`, given its bed and the slides
    /// of its start and end.
    fn excursion(
        &self,
        i: usize,
        bed: &(f64, DVector<f64>, Vec<f64>),
        k: usize,
        start: f64,
        end: f64,
    ) -> f64 {
        let line = &self.lines[i];
        let stretch = self.material_length(i, bed.0, start, end) / line.reference_length;
        // The station's distance from the line's material start.
        let arc = match &line.file.origin {
            Origin::Tie => bed.2[k],
            Origin::Passenger { .. } | Origin::Division { .. } => bed.2[k] - start,
        };
        // Material that lay at the station in the reference pose lies at
        // stretch × its reference arc now.
        stretch * line.reference_arcs[k] - arc
    }

    /// Where the radial nerve's division slides to, metres distal along the
    /// bed: the trunk's pull equals the sum of its branches'.
    fn divide(
        &self,
        trunk: usize,
        beds: &[(f64, DVector<f64>, Vec<f64>)],
    ) -> Result<f64, NerveError> {
        let name = &self.lines[trunk].file.name;
        let branches: Vec<(usize, f64)> = self
            .lines
            .iter()
            .enumerate()
            .filter_map(|(j, l)| match &l.file.origin {
                Origin::Division { of, area_fraction } if of == name => Some((j, *area_fraction)),
                _ => None,
            })
            .collect();
        // A slight linear stiffness keeps the balance unique when every part
        // is slack (it changes the stress by under 1e-9 of the toe's).
        let tiny = 1e-9 * self.law.toe_stress();
        let stress = |i: usize, length: f64| {
            let e = length / self.lines[i].rest_length - 1.0;
            self.law.stress(e) + tiny * e
        };
        let balance = |x: f64| {
            let pull = stress(trunk, beds[trunk].0 + x);
            let held: f64 = branches
                .iter()
                .map(|&(j, f)| f * stress(j, beds[j].0 - x))
                .sum();
            pull - held
        };
        let (mut low, mut high) = (-0.05, 0.05);
        if balance(low) > 0.0 || balance(high) < 0.0 {
            return Err(NerveError::Definition {
                line: name.clone(),
                problem: "the division's balance lies more than 50 mm from its fork".into(),
            });
        }
        for _ in 0..100 {
            let middle = 0.5 * (low + high);
            if balance(middle) < 0.0 {
                low = middle;
            } else {
                high = middle;
            }
        }
        Ok(0.5 * (low + high))
    }

    /// The excursion (metres, distal positive) at the place on line `line`'s
    /// bed `distance` beyond station `station` (negative: before it), which
    /// must lie on spans whose stations are all carried by the station's
    /// body, so that the bed there does not change length.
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
        let at = state
            .line(line)
            .ok_or_else(|| problem("not in the state".into()))?;
        let stretch = at.length / found.reference_length;
        // ξ = λ a_ref − a with a = a_k + d on a span whose bed is fixed:
        // ξ_k + (λ − 1) d.
        Ok(at.stations[k].excursion + (stretch - 1.0) * distance)
    }

    /// The arm's reference pose the slack lengths were set in.
    pub fn reference_pose(&self) -> &DVector<f64> {
        &self.reference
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
