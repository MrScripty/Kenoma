//! The assembled elbow driven through its bend under a chosen load: where
//! it settles, what its ligaments and cartilage carry, and how far a
//! sideways moment opens it, beside what was measured.

use biomech::task::{Target, Tracking};
use biomech_arm::real_elbow::{BodyForce, ElbowOptions, ElbowState, Loads, RealElbow};
use nalgebra::{DVector, Vector3};

use super::elbow::{
    bundle_name, carried, coordinate, hinge_pose, joint_scene, set_coordinate, settle, Definitions,
    Drawing,
};
use super::kit::{arrow, label, measured, model_error, plot, readout, series, source};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Seconds Play takes to bend the elbow fully, straighten it and return.
const CYCLE: f64 = 16.0;
/// The bends the lab covers, in degrees.
const BEND: (f64, f64) = (10.0, 140.0);
/// Spacing of the bends at which the plotted curves are found, in degrees.
const GRID: f64 = 10.0;
/// How far from the elbow centre the bones are drawn, in metres.
const REACH: f64 = 0.08;
/// Display length of a contact-force arrow, in metres per square root of a newton.
const FORCE_SCALE: f64 = 4.5e-3;
/// Strain of the anterior bundle at failure: the subject-weighted pool
/// (elbow ligament round LG1; `elbow-spec.toml` `failure_strain.medial`) of
/// its strain at the greatest load in a test to failure, 8.7 % (read in the
/// review of Looney et al. 2026, Table 3), and its failure stretch in
/// tension, 7.7 % (Jordan 2021, abstract): 8.2 %.
const FAILURE_STRAIN: f64 = 0.082;
/// The lab follows the joint up to this tip either way, in degrees. A
/// forearm tipped further has left the joint.
const LIMIT: f64 = 45.0;
/// Valgus rotation of eight intact elbows under 2 N·m, in degrees, at 30°,
/// 60°, 90° and 120° of bending (Liu et al. 2022, Table 2).
const MEASURED_OPENING: [[f64; 2]; 4] = [[30.0, 4.76], [60.0, 3.70], [90.0, 2.52], [120.0, 1.17]];
/// A load along the forearm used in a study of how the forearm bones share
/// it, in newtons (Markolf et al. 1998, abstract).
const AXIAL_LOAD: f64 = 134.0;
/// Muscle tensions held steady in a published model's test of passive
/// bending, in newtons (Rahman, Cil and Stylianou 2018).
const TRICEPS: f64 = 40.0;
const BRACHIALIS: f64 = 20.0;

/// The weight held in the hand, in kilograms.
const HELD_WEIGHT: f64 = 2.0;
/// Rounds of "settle the joint, ask the muscles again" used to find the
/// pose in which the muscles hold the weight and the joint balances.
const HOLD_ROUNDS: usize = 5;

const LOADS: [&str; 6] = [
    "valgus torque of 2 N·m",
    "varus torque of 2 N·m",
    "forearm hanging relaxed",
    "134 N along the forearm",
    "triceps 40 N, brachialis 20 N",
    "holding 2 kg in the hand",
];
const CUTS: [(&str, &[&str]); 2] = [
    ("every ligament intact", &[]),
    ("anterior bundle cut", &["mcl_anterior_bundle"]),
];
const BUNDLES: [&str; 5] = [
    "mcl_anterior_bundle_anterior_band",
    "mcl_anterior_bundle_posterior_band",
    "mcl_posterior_bundle",
    "lcl_radial",
    "lcl_lateral_ulnar",
];

/// The joint settled at one bend.
#[derive(Clone)]
struct Settled {
    q: DVector<f64>,
    state: ElbowState,
    /// How far the load has tipped the forearm from where the unloaded
    /// joint rests, in degrees; valgus is positive.
    opening: f64,
}

/// The resting pose of the unloaded joint at one bend, and the joint settled
/// under the load there when it has a balance.
type AtBend = (DVector<f64>, Option<Settled>);

/// The joint with one set of ligaments, with and without gravity.
struct Joint {
    /// Without gravity: where the joint rests, and the sideways moments.
    free: RealElbow,
    /// With gravity: the other loads.
    weighted: RealElbow,
    /// With gravity and the weight in the hand.
    holding: RealElbow,
}

pub(crate) struct RealElbowLab {
    panel: Panel,
    definitions: Definitions,
    joint: Joint,
    /// The same joint with every ligament intact, kept when one is cut.
    intact: Option<Joint>,
    drawing: Drawing,
    /// The joint at every [`GRID`] degrees: the bend, and the settled joint
    /// where it has a balance.
    curve: Vec<(f64, Option<Settled>)>,
    /// Opening against bend with every ligament intact, shown beside a cut joint.
    intact_curve: Vec<[f64; 2]>,
    /// The joint at the bend shown, when it has a balance there.
    now: Option<Settled>,
    /// The last pose found, to start the next search from.
    warm: Option<(DVector<f64>, DVector<f64>)>,
    trouble: Option<String>,
    time: f64,
}

impl RealElbowLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let definitions = Definitions::load()?;
        let joint = Self::joint(&definitions, &[])?;
        let drawing = Drawing::load(&joint.free.arm, &joint.free.definition, REACH)?;
        let panel = Panel::new()
            .range(
                "flexion",
                "Bend of the elbow",
                "°",
                (BEND.0, BEND.1, 1.0),
                60.0,
                true,
            )
            .choice(
                "load",
                "Load (the two torques act without gravity, the others with it)",
                &LOADS,
                0,
            )
            .choice("cut", "Ligaments", &CUTS.map(|(name, _)| name), 0);
        let mut lab = Self {
            panel,
            definitions,
            joint,
            intact: None,
            drawing,
            curve: Vec::new(),
            intact_curve: Vec::new(),
            now: None,
            warm: None,
            trouble: None,
            time: 0.0,
        };
        lab.rebuild()?;
        Ok(lab)
    }

    fn joint(definitions: &Definitions, cut: &[&str]) -> Result<Joint, LabError> {
        let options = ElbowOptions {
            cut: cut.iter().map(|prefix| (*prefix).to_string()).collect(),
            ..ElbowOptions::cadaver()
        };
        Ok(Joint {
            free: definitions.assemble(&options, false, 0.0)?,
            weighted: definitions.assemble(&options, true, 0.0)?,
            holding: definitions.assemble(&options, true, HELD_WEIGHT)?,
        })
    }

    fn load(&self) -> usize {
        self.panel.get("load") as usize
    }

    /// The model the chosen load acts on, and the load.
    fn loaded<'a>(&self, joint: &'a Joint) -> Result<(&'a RealElbow, Loads), LabError> {
        let moment = |size: f64| Loads {
            coordinate_forces: vec![(joint.free.coordinates.valgus, size)],
            ..Loads::default()
        };
        Ok(match self.load() {
            0 => (&joint.free, moment(2.0)),
            1 => (&joint.free, moment(-2.0)),
            3 => (
                &joint.weighted,
                Loads {
                    body_forces: vec![BodyForce {
                        body: joint.weighted.definition.radius.clone(),
                        at: self.definitions.wrist()?,
                        force: self.definitions.forearm_axis()? * AXIAL_LOAD,
                        follows: true,
                    }],
                    ..Loads::default()
                },
            ),
            4 => (
                &joint.weighted,
                Loads {
                    muscle_tensions: joint
                        .weighted
                        .arm
                        .model
                        .muscles()
                        .iter()
                        .map(|muscle| match muscle.name.as_str() {
                            "brachialis" => BRACHIALIS,
                            "triceps_long" | "triceps_lateral" | "triceps_medial" => TRICEPS / 3.0,
                            _ => 0.0,
                        })
                        .collect(),
                    ..Loads::default()
                },
            ),
            5 => (&joint.holding, Loads::default()),
            _ => (&joint.weighted, Loads::default()),
        })
    }

    /// The pose in which the muscles hold the elbow at `degrees` with the
    /// weight in the hand and the joint's other five freedoms balance. The
    /// muscle tensions depend on the pose and the pose on the tensions, so
    /// the two are found in turn a few times: the tensions that hold the
    /// bend (the least-effort sharing of [`biomech::model::Model`]), then
    /// the pose that balances under them.
    fn held(
        model: &RealElbow,
        start: &DVector<f64>,
        degrees: f64,
    ) -> Result<Option<DVector<f64>>, LabError> {
        let muscles = &model.arm.model;
        let still = DVector::zeros(start.len());
        let target = Target::hold(DVector::from_element(1, degrees.to_radians()));
        let tracking = Tracking::critically_damped(20.0, 0.02);
        let mut q = start.clone();
        let mut activations = vec![0.02; muscles.muscles().len()];
        for _ in 0..HOLD_ROUNDS {
            let state = muscles
                .pack(&q, &still, &activations, &[])
                .map_err(model_error)?;
            let tensions = muscles
                .evaluate(&state, &activations)
                .map_err(model_error)?
                .muscles
                .iter()
                .map(|muscle| muscle.state.tendon_force)
                .collect();
            let loads = Loads {
                muscle_tensions: tensions,
                ..Loads::default()
            };
            let Some(found) = settle(model, &q, &loads)? else {
                return Ok(None);
            };
            q = found;
            let state = muscles
                .pack(&q, &still, &activations, &[])
                .map_err(model_error)?;
            activations = muscles
                .track_coordinates_ahead(
                    &state,
                    &[model.coordinates.flexion],
                    &target,
                    &target,
                    tracking,
                )
                .map_err(model_error)?
                .wanted_activations;
        }
        Ok(Some(q))
    }

    /// The joint settled under the chosen load at `degrees`, started from
    /// `warm` (the resting and loaded poses of a nearby bend) when given.
    /// Returns the resting pose with it, and nothing when the unloaded
    /// joint has no resting pose there.
    ///
    /// A search started from a nearby bend that finds no balance is made
    /// again from the joint resting unloaded at this bend, as at a fresh
    /// start. The search can stall where the force of the joint surfaces
    /// is not smooth: the trochlea's fitted profile ends at the crests of
    /// its medial flange and lateral ridge and continues beyond them as a
    /// cone, so the push of a point of the notch that crosses a crest
    /// changes direction there by a step. Holding 2 kg at 139°, reached
    /// from 140°, the search stops 2.4 µJ short of balance with a point on
    /// the lateral crest, though the joint balances there from a fresh
    /// start (round P20). Where the first search finds a balance it is
    /// kept, so this changes nothing else.
    fn settled(
        &self,
        joint: &Joint,
        degrees: f64,
        warm: Option<&(DVector<f64>, DVector<f64>)>,
    ) -> Result<Option<AtBend>, LabError> {
        let found = self.settled_from(joint, degrees, warm)?;
        let balanced = matches!(found, Some((_, Some(_))));
        if balanced || warm.is_none() || self.load() <= 1 {
            return Ok(found);
        }
        self.settled_from(joint, degrees, None)
    }

    /// [`Self::settled`] from one start, without the second try.
    fn settled_from(
        &self,
        joint: &Joint,
        degrees: f64,
        warm: Option<&(DVector<f64>, DVector<f64>)>,
    ) -> Result<Option<AtBend>, LabError> {
        let flexion = joint.free.coordinates.flexion;
        // A sideways moment is applied as it is to an elbow on the bench: at
        // each bend afresh, to the joint resting unloaded. Only a joint
        // under gravity is followed from one bend to the next.
        let warm = warm.filter(|_| self.load() > 1);
        let bent = |pose: &DVector<f64>| {
            let mut q = pose.clone();
            set_coordinate(&mut q, flexion, degrees.to_radians());
            q
        };
        let start = warm.map_or_else(|| hinge_pose(&joint.free, degrees), |(rest, _)| bent(rest));
        let Some(rest) = settle(&joint.free, &start, &Loads::default())? else {
            return Ok(None);
        };
        let (model, loads) = self.loaded(joint)?;
        // A moment is applied to the resting joint, as in the laboratory; a
        // joint under gravity is followed from one bend to the next.
        let start = match warm {
            Some((_, loaded)) if self.load() > 1 => bent(loaded),
            _ => rest.clone(),
        };
        let found = if self.load() == 5 {
            Self::held(model, &start, degrees)?
        } else {
            settle(model, &start, &loads)?
        };
        let Some(q) = found else {
            return Ok(Some((rest, None)));
        };
        let valgus = joint.free.coordinates.valgus;
        let opening = (coordinate(&q, valgus) - coordinate(&rest, valgus)).to_degrees();
        if opening.abs() > LIMIT {
            return Ok(Some((rest, None)));
        }
        let state = model.state(&q).map_err(model_error)?;
        Ok(Some((rest, Some(Settled { q, state, opening }))))
    }

    /// The curve of one joint over the whole bend.
    fn sweep(&self, joint: &Joint) -> Result<Vec<(f64, Option<Settled>)>, LabError> {
        let count = ((BEND.1 - BEND.0) / GRID).round() as u32;
        let mut curve = Vec::new();
        let mut warm: Option<(DVector<f64>, DVector<f64>)> = None;
        for i in 0..=count {
            let degrees = BEND.0 + GRID * f64::from(i);
            match self.settled(joint, degrees, warm.as_ref())? {
                Some((rest, found)) => {
                    warm = found.as_ref().map(|found| (rest, found.q.clone()));
                    curve.push((degrees, found));
                }
                None => {
                    warm = None;
                    curve.push((degrees, None));
                }
            }
        }
        Ok(curve)
    }

    /// Rebuilds the joint for the chosen ligaments and finds its curves.
    fn rebuild(&mut self) -> Result<(), LabError> {
        let cut = CUTS
            .get(self.panel.get("cut") as usize)
            .map_or(&[][..], |(_, prefixes)| *prefixes);
        self.joint = Self::joint(&self.definitions, cut)?;
        self.intact = if cut.is_empty() {
            None
        } else {
            Some(Self::joint(&self.definitions, &[])?)
        };
        self.curve = self.sweep(&self.joint)?;
        self.intact_curve = match &self.intact {
            Some(intact) => self
                .sweep(intact)?
                .iter()
                .filter_map(|(degrees, found)| found.as_ref().map(|f| [*degrees, f.opening]))
                .collect(),
            None => Vec::new(),
        };
        self.warm = None;
        self.settle_now()
    }

    /// The bend now, in degrees: the slider value, taken up to the full
    /// bend, down to the least bend and back by Play.
    fn angle(&self) -> f64 {
        let chosen = self.panel.get("flexion");
        let range = BEND.1 - BEND.0;
        let travelled = 2.0 * range * (self.time / CYCLE).clamp(0.0, 1.0);
        let up = BEND.1 - chosen;
        if travelled <= up {
            chosen + travelled
        } else if travelled <= up + range {
            BEND.1 - (travelled - up)
        } else {
            BEND.0 + (travelled - up - range)
        }
    }

    /// Settles the joint at the bend now.
    fn settle_now(&mut self) -> Result<(), LabError> {
        let found = self.settled(&self.joint, self.angle(), self.warm.as_ref())?;
        match found {
            Some((rest, Some(settled))) => {
                self.warm = Some((rest, settled.q.clone()));
                self.now = Some(settled);
            }
            _ => {
                self.warm = None;
                self.now = None;
            }
        }
        Ok(())
    }

    /// Runs `step`, keeping what went wrong for the notice.
    fn guarded(&mut self, step: fn(&mut Self) -> Result<(), LabError>) {
        self.trouble = step(self).err().map(|error| error.to_string());
    }

    fn plots(&self, angle: f64) -> Vec<PlotData> {
        let found = |pick: &dyn Fn(&Settled) -> f64| -> Vec<[f64; 2]> {
            self.curve
                .iter()
                .filter_map(|(degrees, settled)| settled.as_ref().map(|s| [*degrees, pick(s)]))
                .collect()
        };
        let strain_of = |settled: &Settled, name: &str| {
            settled
                .state
                .ligaments
                .iter()
                .find(|(bundle, _)| bundle == name)
                .map_or(f64::NAN, |(_, bundle)| 100.0 * bundle.strain)
        };
        let mut opening = vec![series(
            "this joint",
            found(&|settled| settled.opening),
            SeriesKind::Model,
        )];
        if !self.intact_curve.is_empty() {
            opening.push(series(
                "with every ligament intact",
                self.intact_curve.clone(),
                SeriesKind::Model,
            ));
        }
        // The measurement is of valgus opening under 2 N·m.
        opening.push(measured(
            "measured in eight intact elbows under 2 N·m of valgus",
            if self.load() == 0 {
                MEASURED_OPENING.to_vec()
            } else {
                Vec::new()
            },
            "liu2022mcl",
        ));
        let mut strains: Vec<_> = BUNDLES
            .iter()
            .map(|name| {
                let points: Vec<[f64; 2]> = found(&|settled| strain_of(settled, name))
                    .into_iter()
                    .filter(|point| point[1].is_finite())
                    .collect();
                series(bundle_name(name), points, SeriesKind::Model)
            })
            .collect();
        strains.push(measured(
            "strain of the anterior bundle at failure, measured",
            vec![
                [BEND.0, 100.0 * FAILURE_STRAIN],
                [BEND.1, 100.0 * FAILURE_STRAIN],
            ],
            "looney2026",
        ));
        let now = self.now.as_ref();
        let radial = |settled: &Settled| {
            settled
                .state
                .humeroradial
                .map_or(0.0, |contact| contact.force_on_surface.norm())
        };
        vec![
            PlotData {
                name: "opening".into(),
                series: opening,
                cursor: now.map(|settled| [angle, settled.opening]),
            },
            PlotData {
                name: "strain".into(),
                series: strains,
                cursor: None,
            },
            PlotData {
                name: "force".into(),
                series: vec![
                    series(
                        "both pairs of surfaces together",
                        found(&|settled| settled.state.joint_force().norm()),
                        SeriesKind::Model,
                    ),
                    series(
                        "ulna on humerus",
                        found(&|settled| settled.state.humeroulnar.force_on_surface.norm()),
                        SeriesKind::Model,
                    ),
                    series("radius on humerus", found(&radial), SeriesKind::Model),
                ],
                cursor: now.map(|settled| [angle, settled.state.joint_force().norm()]),
            },
        ]
    }

    fn build(&self) -> Result<Frame, LabError> {
        let angle = self.angle();
        let Some(settled) = &self.now else {
            return Ok(Frame {
                time: self.time,
                readouts: vec![readout("Bend of the elbow", angle, "°")],
                scene: Vec::new(),
                plots: self.plots(angle),
                notice: "No balance exists at this bend within 45° of rest: with the anterior \
                         bundle cut nothing in the model holds the joint against this load. An \
                         elbow would be held by its capsule."
                    .into(),
            });
        };
        let state = &settled.state;
        let strain = |name: &str| {
            state
                .ligaments
                .iter()
                .find(|(bundle, _)| bundle == name)
                .map_or(0.0, |(_, bundle)| 100.0 * bundle.strain)
        };
        let most = state
            .ligaments
            .iter()
            .filter(|(name, _)| name.starts_with("mcl"))
            .map(|(_, bundle)| bundle.strain)
            .fold(0.0_f64, f64::max);
        let thickness = &self.joint.free.definition;
        let ulnar_share = state.humeroulnar.peak_depth / thickness.humeroulnar.cartilage.thickness;
        let radial_share = state.humeroradial.map_or(0.0, |contact| {
            contact.peak_depth / thickness.humeroradial.cartilage.thickness
        });
        let ligament_energy: f64 = state.ligaments.iter().map(|(_, b)| b.energy).sum();
        let cartilage_energy =
            state.humeroulnar.energy + state.humeroradial.map_or(0.0, |contact| contact.energy);
        let mut readouts = vec![
            readout("Bend of the elbow", angle, "°"),
            readout(
                "Tip of the forearm from where it rests unloaded (valgus is positive)",
                settled.opening,
                "°",
            ),
        ];
        for name in BUNDLES {
            readouts.push(readout(
                &format!("Strain: {}", bundle_name(name)),
                strain(name),
                "%",
            ));
        }
        readouts.extend([
            readout(
                "Largest strain of a medial bundle, as a share of the strain at failure",
                100.0 * most / FAILURE_STRAIN,
                "%",
            ),
            readout(
                "Push through cartilage: ulna on humerus",
                state.humeroulnar.force_on_surface.norm(),
                "N",
            ),
            readout(
                "Push through cartilage: radius on humerus",
                state
                    .humeroradial
                    .map_or(0.0, |contact| contact.force_on_surface.norm()),
                "N",
            ),
            readout(
                "Push through cartilage: both together",
                state.joint_force().norm(),
                "N",
            ),
            readout(
                "Greatest pressure between ulna and humerus",
                state.humeroulnar.peak_pressure / 1e6,
                "MPa",
            ),
            readout(
                "Greatest pressure between radius and humerus",
                state
                    .humeroradial
                    .map_or(0.0, |contact| contact.peak_pressure / 1e6),
                "MPa",
            ),
            readout(
                "Area in contact between ulna and humerus",
                1e6 * state.humeroulnar.area,
                "mm²",
            ),
            readout(
                "Area in contact between radius and humerus",
                state.humeroradial.map_or(0.0, |contact| 1e6 * contact.area),
                "mm²",
            ),
            readout(
                "Deepest overlap of the cartilage, as a share of its thickness",
                100.0 * ulnar_share.max(radial_share),
                "%",
            ),
            readout("Energy stored in ligaments", 1e3 * ligament_energy, "mJ"),
            readout("Energy stored in cartilage", 1e3 * cartilage_energy, "mJ"),
        ]);

        let (model, _) = self.loaded(&self.joint)?;
        let mut scene = joint_scene(
            &self.drawing,
            model,
            &settled.q,
            state,
            FAILURE_STRAIN,
            FORCE_SCALE,
        )?;
        scene.extend(self.load_items(model, &settled.q)?);
        let notice = if self.time >= CYCLE {
            "The elbow has been bent fully, straightened and brought back. Press Reset to repeat."
                .to_string()
        } else {
            // Where the model has left the range it is good for, the lab says so.
            let mut warnings = Vec::new();
            if most >= FAILURE_STRAIN {
                warnings.push(
                    "A medial bundle (orange) is stretched beyond the strain at which the \
                     anterior bundle has been measured to fail. The model's ligaments have no \
                     breaking point and carry on.",
                );
            }
            // The pressure law's validity bound: 30 % of the thickness for
            // the strain-stiffening law, the measured human range it is
            // fitted over (robinson2016cartilage; joint round J22), and the
            // quarter chosen for the linear and large-strain laws (J21).
            let bound = thickness.humeroulnar.cartilage.deepest_valid_overlap();
            if ulnar_share.max(radial_share) > bound {
                warnings.push(
                    "The cartilage overlaps further than its pressure law is meant for (past \
                     the range over which it was measured or chosen).",
                );
            }
            warnings.join(" ")
        };
        Ok(Frame {
            time: self.time,
            readouts,
            scene,
            plots: self.plots(angle),
            notice,
        })
    }

    /// The load drawn on the forearm where the bones end.
    fn load_items(&self, model: &RealElbow, q: &DVector<f64>) -> Result<Vec<Item>, LabError> {
        let centre = self.drawing.centre;
        let wrist = self.definitions.wrist()?;
        let towards = carried(model, &model.definition.radius, &wrist, q)? - centre;
        let end = centre + towards.normalize() * REACH;
        let axis = model
            .definition
            .joints
            .get(4)
            .map_or_else(Vector3::zeros, |joint| Vector3::from(joint.axis));
        let outward = axis.cross(&towards).normalize();
        Ok(match self.load() {
            0 => vec![arrow(
                &end,
                &(end + outward * 0.02),
                Role::Load,
                "valgus torque 2 N·m",
            )],
            1 => vec![arrow(
                &end,
                &(end - outward * 0.02),
                Role::Load,
                "varus torque 2 N·m",
            )],
            3 => vec![arrow(
                &end,
                &(end - towards.normalize() * 0.03),
                Role::Load,
                "134 N along the forearm",
            )],
            4 => vec![label(&end, "triceps 40 N, brachialis 20 N, and gravity")],
            5 => vec![arrow(
                &end,
                &(end - Vector3::y() * 0.02),
                Role::Load,
                "2 kg in the hand, held by the muscles",
            )],
            _ => vec![arrow(
                &end,
                &(end - Vector3::y() * 0.02),
                Role::Load,
                "weight of the forearm and hand",
            )],
        })
    }
}

impl Lab for RealElbowLab {
    fn describe(&self) -> Description {
        let centre = self.drawing.centre;
        Description {
            name: "real-elbow".into(),
            title: "The real elbow through its bend".into(),
            summary: "The elbow with its ulna free in all six directions, held by cartilage \
                      and five ligament bundles, settled at each bend under the chosen load. \
                      Bundles are green while stretched, grey while slack and orange beyond \
                      the strain at which the anterior bundle has been measured to fail. The \
                      joint surfaces of the ulna and radius are built to match the fitted \
                      surfaces of the humerus, and the gap between them was chosen with the \
                      measured valgus opening in view. There is no joint capsule and no bone \
                      to stop the joint. The muscles are not drawn: they are slack, pull with \
                      fixed tensions, or pull just hard enough to hold the weight still."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "opening",
                    "Tip of the forearm under the load, against the bend",
                    "bend of the elbow (°)",
                    "tip from rest, valgus positive (°)",
                ),
                plot(
                    "strain",
                    "Strain of every bundle against the bend",
                    "bend of the elbow (°)",
                    "strain (%)",
                ),
                plot(
                    "force",
                    "Push of the forearm on the humerus against the bend",
                    "bend of the elbow (°)",
                    "force through cartilage (N)",
                ),
            ],
            sources: vec![
                source(
                    "liu2022mcl",
                    "Valgus rotation of eight intact elbows under 2 N·m at four angles of \
                     bending (Table 2).",
                ),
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
                    "rahman2018mcl",
                    "The cartilage pressure law and stiffness, the ligament law's toe \
                     strain, and the muscle tensions of a test of passive bending.",
                ),
                source(
                    "markolf1998",
                    "The load of 134 N along the forearm (abstract only).",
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
                    "bodyparts3d-2009",
                    "The surfaces of the humerus, ulna and radius.",
                ),
            ],
            camera: Camera {
                target: [centre.x + 0.01, centre.y, centre.z],
                extent: [0.19, 0.18],
                azimuth: 140.0,
                elevation: 10.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        self.panel.set(control, value)?;
        self.time = 0.0;
        self.trouble = None;
        if control == "flexion" {
            self.settle_now()
        } else {
            self.rebuild()
        }
    }

    fn reset(&mut self) {
        self.time = 0.0;
        self.warm = None;
        self.guarded(Self::settle_now);
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time = (self.time + seconds.max(0.0)).min(CYCLE);
        self.settle_now()
    }

    fn frame(&self) -> Frame {
        let failed = |error: String| Frame {
            time: self.time,
            readouts: Vec::new(),
            scene: Vec::new(),
            plots: self.plots(self.angle()),
            notice: format!("The model could not be evaluated: {error}"),
        };
        match &self.trouble {
            Some(error) => failed(error.clone()),
            None => self
                .build()
                .unwrap_or_else(|error| failed(error.to_string())),
        }
    }
}
