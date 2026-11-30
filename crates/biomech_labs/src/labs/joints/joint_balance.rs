//! The simulator's search for the pose in which the elbow balances a
//! sideways moment, shown one step at a time, with ligaments that can be cut.

use biomech::joint::statics::{StaticIterate, StaticSettings};
use biomech_arm::real_elbow::{ElbowOptions, Loads, RealElbow};
use nalgebra::{DVector, Vector3};

use super::elbow::{
    carried, coordinate, hinge_pose, joint_scene, search, settle, Definitions, Drawing,
};
use super::kit::{
    arrow, label, line, measured, model_error, plot, readout, series, source, trimmed,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// How far from the elbow centre the bones are drawn, in metres.
const REACH: f64 = 0.08;
/// Display length of a contact-force arrow, in metres per square root of a newton.
const FORCE_SCALE: f64 = 4.5e-3;
/// Simulated seconds for one step of the search: one press of Step.
const STEP_SECONDS: f64 = 1.0;
/// Strain of the anterior bundle at failure: the subject-weighted pool
/// (elbow ligament round LG1; `elbow-spec.toml` `failure_strain.medial`) of
/// its strain at the greatest load in a test to failure, 8.7 % (read in the
/// review of Looney et al. 2026, Table 3), and its failure stretch in
/// tension, 7.7 % (Jordan 2021, abstract): 8.2 %.
const FAILURE_STRAIN: f64 = 0.082;
/// The lab follows the joint up to this opening either way, in degrees. A
/// forearm tipped further has left the joint, and nothing the model says
/// about it means anything.
const LIMIT: f64 = 45.0;
/// Valgus rotation of eight intact elbows under 2 N·m, in degrees, at 30°,
/// 60°, 90° and 120° of bending: mean and standard deviation (Liu et al.
/// 2022, Table 2).
const MEASURED_OPENING: [(f64, f64, f64); 4] = [
    (30.0, 4.76, 1.86),
    (60.0, 3.70, 0.95),
    (90.0, 2.52, 0.80),
    (120.0, 1.17, 0.70),
];
/// The ligaments that can be cut: what the choice says, and the bundles
/// whose names begin with the prefix.
const CUTS: [(&str, &[&str]); 4] = [
    ("nothing cut", &[]),
    ("anterior bundle cut", &["mcl_anterior_bundle"]),
    ("whole medial ligament cut", &["mcl"]),
    ("whole lateral ligament cut", &["lcl"]),
];
/// The gap between the two cartilage surfaces of each pair: what the choice
/// says, and the gap in metres (`None` for the model's own).
const GAPS: [(&str, Option<f64>); 4] = [
    ("as built: 0.26 mm and 0.41 mm", None),
    ("none: surfaces just touching", Some(0.0)),
    ("0.25 mm at both pairs", Some(2.5e-4)),
    ("0.5 mm at both pairs", Some(5e-4)),
];
const BUNDLES: [(&str, &str); 5] = [
    (
        "mcl_anterior_bundle_anterior_band",
        "Tension: anterior band",
    ),
    (
        "mcl_anterior_bundle_posterior_band",
        "Tension: posterior band",
    ),
    ("mcl_posterior_bundle", "Tension: posterior bundle"),
    ("lcl_radial", "Tension: radial collateral"),
    ("lcl_lateral_ulnar", "Tension: lateral ulnar collateral"),
];

pub(crate) struct JointBalanceLab {
    panel: Panel,
    definitions: Definitions,
    elbow: RealElbow,
    drawing: Drawing,
    /// Where the unloaded joint rests at the chosen bend, when it does.
    rest: Option<DVector<f64>>,
    /// The search under the moment: its start and every accepted step.
    path: Vec<StaticIterate>,
    balanced: bool,
    time: f64,
}

impl JointBalanceLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let definitions = Definitions::load()?;
        let elbow = definitions.assemble(&ElbowOptions::cadaver(), false, 0.0)?;
        let drawing = Drawing::load(&elbow.arm, &elbow.definition, REACH)?;
        let panel = Panel::new()
            .range(
                "moment",
                "Sideways torque on the forearm (valgus is positive)",
                "N·m",
                (-4.0, 4.0, 0.25),
                2.0,
                true,
            )
            .range(
                "flexion",
                "Bend of the elbow",
                "°",
                (20.0, 130.0, 5.0),
                60.0,
                true,
            )
            .choice("cut", "Ligaments", &CUTS.map(|(name, _)| name), 0)
            .choice(
                "gap",
                "Gap between the cartilage surfaces when unloaded",
                &GAPS.map(|(name, _)| name),
                0,
            );
        let mut lab = Self {
            panel,
            definitions,
            elbow,
            drawing,
            rest: None,
            path: Vec::new(),
            balanced: false,
            time: 0.0,
        };
        lab.solve()?;
        Ok(lab)
    }

    /// Builds the joint for the chosen ligaments and gap, finds where it
    /// rests unloaded and searches for its balance under the moment.
    fn solve(&mut self) -> Result<(), LabError> {
        let cut = CUTS
            .get(self.panel.get("cut") as usize)
            .map_or(&[][..], |(_, prefixes)| *prefixes);
        let clearance = GAPS
            .get(self.panel.get("gap") as usize)
            .and_then(|(_, gap)| *gap);
        let options = ElbowOptions {
            cut: cut.iter().map(|prefix| (*prefix).to_string()).collect(),
            clearance,
            ..ElbowOptions::cadaver()
        };
        self.elbow = self.definitions.assemble(&options, false, 0.0)?;
        let start = hinge_pose(&self.elbow, self.panel.get("flexion"));
        self.rest = settle(&self.elbow, &start, &Loads::default())?;
        self.path.clear();
        self.balanced = false;
        if let Some(rest) = &self.rest {
            let loads = Loads {
                coordinate_forces: vec![(self.elbow.coordinates.valgus, self.panel.get("moment"))],
                ..Loads::default()
            };
            let found = search(&self.elbow, rest, &loads)?;
            self.balanced = found.balance.is_some();
            self.path = found.path;
            // Keep the search up to the first step past the limit.
            let valgus = self.elbow.coordinates.valgus;
            let past = self.path.iter().position(|iterate| {
                (coordinate(&iterate.q, valgus) - coordinate(rest, valgus))
                    .to_degrees()
                    .abs()
                    > LIMIT
            });
            if let Some(index) = past {
                self.path.truncate(index + 1);
                self.balanced = false;
            }
        }
        Ok(())
    }

    fn last(&self) -> usize {
        self.path.len().saturating_sub(1)
    }

    /// The step of the search being shown.
    fn shown(&self) -> usize {
        ((self.time / STEP_SECONDS + 1e-9).floor() as usize).min(self.last())
    }

    /// Opening of the joint in pose `q` from where it rests, in degrees.
    fn opening(&self, q: &DVector<f64>) -> f64 {
        let valgus = self.elbow.coordinates.valgus;
        let rest = self
            .rest
            .as_ref()
            .map_or(0.0, |rest| coordinate(rest, valgus));
        (coordinate(q, valgus) - rest).to_degrees()
    }

    fn build(&self) -> Result<Frame, LabError> {
        let (Some(rest), Some(here)) = (&self.rest, self.path.get(self.shown())) else {
            return Ok(Frame {
                time: self.time,
                readouts: Vec::new(),
                scene: Vec::new(),
                plots: self.empty_plots(),
                notice: "With these ligaments cut the unloaded joint has no pose to rest in, \
                         so there is nothing to start the search from. Choose another bend."
                    .into(),
            });
        };
        let moment = self.panel.get("moment");
        let flexion = self.panel.get("flexion");
        let state = self.elbow.state(&here.q).map_err(model_error)?;
        let opening = self.opening(&here.q);
        let tension = |name: &str| {
            state
                .ligaments
                .iter()
                .find(|(bundle, _)| bundle == name)
                .map_or(0.0, |(_, bundle)| bundle.tension)
        };
        let mut readouts = vec![
            readout("Steps taken", self.shown() as f64, ""),
            readout("Steps the search took in all", self.last() as f64, ""),
            readout(
                "Out of balance: largest force times its step",
                1e3 * here.imbalance,
                "mJ",
            ),
            readout("Opening from rest (valgus is positive)", opening, "°"),
            readout(
                "Stiffness added for this step",
                1e3 * here.added_stiffness,
                "mJ",
            ),
        ];
        readouts.extend(BUNDLES.map(|(name, text)| readout(text, tension(name), "N")));
        readouts.push(readout(
            "Push through cartilage: ulna on humerus",
            state.humeroulnar.force_on_surface.norm(),
            "N",
        ));
        readouts.push(readout(
            "Push through cartilage: radius on humerus",
            state
                .humeroradial
                .map_or(0.0, |contact| contact.force_on_surface.norm()),
            "N",
        ));

        let imbalance: Vec<[f64; 2]> = self
            .path
            .iter()
            .map(|iterate| {
                [
                    iterate.iteration as f64,
                    iterate.imbalance.max(1e-12).log10(),
                ]
            })
            .collect();
        let openings: Vec<[f64; 2]> = self
            .path
            .iter()
            .map(|iterate| [iterate.iteration as f64, self.opening(&iterate.q)])
            .collect();
        let end = self.last().max(1) as f64;
        let tolerance = StaticSettings::default().tolerance.log10();
        let mut opening_series = vec![series(
            "opening after each step",
            openings.clone(),
            SeriesKind::Model,
        )];
        if let (true, Some(last)) = (self.balanced, openings.last()) {
            opening_series.push(series(
                "opening at balance",
                vec![[0.0, last[1]], [end, last[1]]],
                SeriesKind::Exact,
            ));
        }
        // The measurement applies to the joint as tested: intact, 2 N·m of valgus.
        let published = MEASURED_OPENING
            .iter()
            .find(|(angle, _, _)| {
                (*angle - flexion).abs() < 1e-9
                    && (moment - 2.0).abs() < 1e-9
                    && self.panel.get("cut") == 0.0
            })
            .map_or_else(Vec::new, |(_, mean, sd)| {
                vec![[end, mean - sd], [end, *mean], [end, mean + sd]]
            });
        opening_series.push(measured(
            "measured in eight intact elbows under 2 N·m of valgus at 30°, 60°, 90° or 120°: \
             mean and one standard deviation either side",
            published,
            "liu2022mcl",
        ));

        let notice = if self.shown() < self.last() {
            String::new()
        } else if self.balanced {
            format!(
                "Balance after {} steps: every force and torque on the forearm cancels. Press \
                 Reset to watch again.",
                self.last()
            )
        } else {
            format!(
                "No balance exists. After {} steps the joint has opened {}° and is still \
                 opening: with this ligament cut nothing in the model resists the torque, and \
                 the lab stops following it. An elbow would be stopped by its capsule and, \
                 in the end, by bone meeting bone.",
                self.last(),
                trimmed(opening, 1)
            )
        };
        Ok(Frame {
            time: self.time,
            readouts,
            scene: self.scene(rest, &here.q, opening, moment)?,
            plots: vec![
                PlotData {
                    name: "imbalance".into(),
                    series: vec![
                        series(
                            "out of balance after each step",
                            imbalance,
                            SeriesKind::Model,
                        ),
                        series(
                            "balanced: the search stops below this",
                            vec![[0.0, tolerance], [end, tolerance]],
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: Some([here.iteration as f64, here.imbalance.max(1e-12).log10()]),
                },
                PlotData {
                    name: "opening".into(),
                    series: opening_series,
                    cursor: Some([here.iteration as f64, opening]),
                },
            ],
            notice,
        })
    }

    fn empty_plots(&self) -> Vec<PlotData> {
        ["imbalance", "opening"]
            .map(|name| PlotData {
                name: name.into(),
                series: Vec::new(),
                cursor: None,
            })
            .to_vec()
    }

    fn scene(
        &self,
        rest: &DVector<f64>,
        q: &DVector<f64>,
        opening: f64,
        moment: f64,
    ) -> Result<Vec<Item>, LabError> {
        let state = self.elbow.state(q).map_err(model_error)?;
        let mut scene = joint_scene(
            &self.drawing,
            &self.elbow,
            q,
            &state,
            FAILURE_STRAIN,
            FORCE_SCALE,
        )?;
        let centre = self.drawing.centre;
        let wrist = self.definitions.wrist()?;
        let hand = &self.elbow.definition.radius;
        // The line of the forearm at rest and now, as far as the bones are drawn.
        let along = |pose: &DVector<f64>| -> Result<Vector3<f64>, LabError> {
            let towards = carried(&self.elbow, hand, &wrist, pose)? - centre;
            Ok(centre + towards.normalize() * REACH)
        };
        let (rested, now) = (along(rest)?, along(q)?);
        scene.push(line(&[centre, rested], Role::Guide));
        scene.push(label(&rested, "forearm at rest"));
        scene.push(line(&[centre, now], Role::Accent));
        scene.push(label(
            &(centre + (now - centre) * 0.55),
            format!("opened {}°", trimmed(opening, 2)),
        ));
        if moment != 0.0 {
            // A valgus moment pushes the hand outward: the way a point of
            // the forearm moves when the tipping coordinate grows.
            let axis = self
                .elbow
                .definition
                .joints
                .get(4)
                .map_or_else(Vector3::zeros, |joint| Vector3::from(joint.axis));
            let push = axis.cross(&(now - centre)).normalize() * moment.signum();
            let name = if moment > 0.0 { "valgus" } else { "varus" };
            scene.push(arrow(
                &now,
                &(now + push * (0.012 + 0.004 * moment.abs())),
                Role::Load,
                format!("{name} {} N·m", trimmed(moment.abs(), 2)),
            ));
        }
        for (name, _) in BUNDLES {
            if !state.ligaments.iter().any(|(bundle, _)| bundle == name) {
                if let Some(at) = self
                    .elbow
                    .definition
                    .ligaments
                    .iter()
                    .find(|ligament| ligament.name == name)
                    .and_then(|ligament| ligament.points.first())
                {
                    scene.push(label(
                        &Vector3::from(at.at),
                        format!("{}: cut", super::elbow::bundle_name(name)),
                    ));
                }
            }
        }
        Ok(scene)
    }
}

impl Lab for JointBalanceLab {
    fn describe(&self) -> Description {
        let centre = self.drawing.centre;
        Description {
            name: "joint-balance".into(),
            title: "Searching for the pose where the elbow balances".into(),
            summary: "The elbow is held at one bend and a sideways torque is applied to the \
                      forearm. Its other five freedoms are free, and the simulator searches \
                      for the pose in which the pushes of cartilage and the pulls of the \
                      ligaments cancel the torque. Each press of Step shows one step of that \
                      search. The steps are steps of a calculation, not a motion in time. \
                      There are no muscles, no gravity, no joint capsule and no bone to stop \
                      the joint at the end of its range."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "imbalance",
                    "What is left out of balance after each step",
                    "steps taken",
                    "out of balance, as a power of ten (joules)",
                ),
                plot(
                    "opening",
                    "Opening of the joint after each step",
                    "steps taken",
                    "opening from rest (°)",
                ),
            ],
            sources: vec![
                source(
                    "liu2022mcl",
                    "Valgus rotation of eight intact elbows under 2 N·m at four angles of \
                     bending (Table 2).",
                ),
                source(
                    "rahman2018mcl",
                    "The cartilage pressure law and stiffness, and the ligament law's toe \
                     strain.",
                ),
                source(
                    "miguel2017",
                    "Stiffness of the ligament bundles, as used in a published elbow model.",
                ),
                source(
                    "camp2018",
                    "Where the medial bundles attach and how long they are at four angles.",
                ),
                source("miyamura2019", "Cartilage thickness at the elbow."),
                source(
                    "looney2026",
                    "Strain of the anterior bundle at its greatest load in a test to \
                     failure, 8.7 % (Table 3 of a review); pooled with Jordan 2021's \
                     7.7 %, the 8.2 % the lab marks.",
                ),
                source(
                    "jordan2021thesis",
                    "Failure stretch of the anterior bundle in tension, 1.077 (11 \
                     bundles; abstract).",
                ),
                source(
                    "bodyparts3d-2009",
                    "The surfaces of the humerus, ulna and radius.",
                ),
            ],
            camera: Camera {
                target: [centre.x + 0.01, centre.y, centre.z],
                extent: [0.19, 0.18],
                azimuth: 115.0,
                elevation: 12.0,
            },
            frame_seconds: STEP_SECONDS / 6.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        self.panel.set(control, value)?;
        self.reset();
        self.solve()
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        // Time counts steps; it runs on a little past the last one.
        let end = (self.last() + 2) as f64 * STEP_SECONDS;
        self.time = (self.time + seconds.max(0.0)).min(end);
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.build().unwrap_or_else(|error| Frame {
            time: self.time,
            readouts: Vec::new(),
            scene: Vec::new(),
            plots: self.empty_plots(),
            notice: format!("The model could not be evaluated: {error}"),
        })
    }
}
