//! Which muscles move the tissue arm's elbow: those with bodies of tissue (ten
//! since tissue round 24), and the forearm's muscles that have no body yet and pull beside
//! them as lines. The lab compares what each group can do about the elbow.

use biomech::muscle::unit::MuscleError;
use biomech_arm::tissue_arm::forearm_line_muscles;
use biomech_arm::tissue_definition::TissueDefinition;
use biomech_arm::Arm;
use nalgebra::DVector;

use super::figure::Figure;
use super::support::{
    arm_error, atlas_arm, callouts, cite, coordinate, exact_series, midpoint, model_series,
    model_sources, plot_spec, readout, skeleton_error, sweep, words, Tag, ELBOW,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, MeshAsset, PlotData, Role};
use crate::{Lab, LabError};

/// The weight of the tissue arm's curl, kilograms.
const CURL_LOAD: f64 = 2.0;
const FIRST_ANGLE: f64 = 10.0;
const LAST_ANGLE: f64 = 140.0;
const SWEEP_PERIOD: f64 = 12.0;
const HOME: Camera = Camera {
    target: [0.1, 1.0, 0.2],
    extent: [0.7, 0.7],
    azimuth: 90.0,
    elevation: 5.0,
};

/// One muscle's leverage about the elbow and the elbow moment it makes
/// fully active, N·m (positive bends the elbow).
#[derive(Clone, Debug)]
pub(crate) struct Pull {
    pub(crate) name: String,
    pub(crate) moment_arm: f64,
    pub(crate) moment: f64,
}

/// What every muscle in `names` does about the elbow, fully active, at
/// `angle` degrees with every other joint as the atlas draws it.
pub(crate) fn pulls(arm: &Arm, names: &[String], angle: f64) -> Result<Vec<Pull>, LabError> {
    let index = coordinate(arm, ELBOW)?;
    let q = posture(arm, angle)?;
    let kinematics = arm
        .model
        .skeleton()
        .kinematics(&q)
        .map_err(skeleton_error)?;
    let mut found = Vec::new();
    for muscle in arm.model.muscles() {
        if !names.contains(&muscle.name) {
            continue;
        }
        let path = muscle
            .path
            .state_in(arm.model.skeleton(), &q, &kinematics)
            .map_err(|error| LabError::Model(format!("{}: {error}", words(&muscle.name))))?;
        let force = match muscle.parameters.equilibrium(path.length, 0.0, 1.0) {
            Ok(state) => state.tendon_force,
            Err(MuscleError::TooShort { .. }) => 0.0,
            Err(error) => return Err(LabError::Model(format!("{}: {error}", muscle.name))),
        };
        let moment_arm = path.moment_arms[index];
        found.push(Pull {
            name: muscle.name.clone(),
            moment_arm,
            moment: moment_arm * force,
        });
    }
    Ok(found)
}

fn posture(arm: &Arm, angle: f64) -> Result<DVector<f64>, LabError> {
    let mut q = arm.reference_pose();
    q[coordinate(arm, ELBOW)?] = angle.to_radians();
    Ok(q)
}

/// The bending moment of the group, fully active: the sum over the muscles
/// that bend the elbow in this pose.
fn bending(pulls: &[Pull]) -> f64 {
    pulls.iter().map(|pull| pull.moment.max(0.0)).sum()
}

/// Against elbow angle: the bodies' bending moment, the line muscles', and
/// the moment that holds the forearm, hand and weight still.
type Curves = (Vec<[f64; 2]>, Vec<[f64; 2]>, Vec<[f64; 2]>);

pub(crate) struct BesideTheBodiesLab {
    arm: Arm,
    /// The same arm carrying the curl's weight at the grip.
    loaded: Arm,
    figure: Figure,
    /// The muscles with tissue bodies, and the line muscles beside them.
    pub(crate) bodies: Vec<String>,
    pub(crate) lines: Vec<String>,
    curves: Curves,
    panel: Panel,
    time: f64,
}

impl BesideTheBodiesLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        // The tissue arm holds its weight in the grasp, whose lumped
        // interossei are one of the line muscles; its shoulder is held, with
        // the shoulder blade where the atlas draws it.
        let arm = Arm::assemble_as_drawn(
            atlas_arm()?.definition.with_grasp().map_err(arm_error)?,
            biomech::model::Tendon::Rigid,
        )
        .map_err(arm_error)?;
        let tissue =
            TissueDefinition::atlas().map_err(|error| LabError::Model(error.to_string()))?;
        let bodies: Vec<String> = tissue.muscles.iter().map(|m| m.name.clone()).collect();
        let lines = forearm_line_muscles(&arm.definition, &tissue);
        let figure = Figure::new(&arm, HOME)?;
        let panel = Panel::new().range(
            "elbow",
            "Elbow: bend",
            "°",
            (FIRST_ANGLE, LAST_ANGLE, 1.0),
            110.0,
            false,
        );
        let loaded = Arm::assemble_as_drawn(
            arm.definition
                .clone()
                .carrying("grip", CURL_LOAD)
                .map_err(arm_error)?,
            biomech::model::Tendon::Rigid,
        )
        .map_err(arm_error)?;
        let mut lab = Self {
            loaded,
            arm,
            figure,
            bodies,
            lines,
            curves: (Vec::new(), Vec::new(), Vec::new()),
            panel,
            time: 0.0,
        };
        let mut angle = FIRST_ANGLE;
        while angle <= LAST_ANGLE + 1e-9 {
            lab.curves
                .0
                .push([angle, bending(&pulls(&lab.arm, &lab.bodies, angle)?)]);
            lab.curves
                .1
                .push([angle, bending(&pulls(&lab.arm, &lab.lines, angle)?)]);
            lab.curves.2.push([angle, lab.holding(angle)?]);
            angle += 5.0;
        }
        Ok(lab)
    }

    /// The elbow moment that holds the forearm, the hand and the curl's
    /// weight still at `angle`, N·m: the rate at which their potential
    /// energy rises as the elbow bends.
    pub(crate) fn holding(&self, angle: f64) -> Result<f64, LabError> {
        let index = coordinate(&self.loaded, ELBOW)?;
        let step = 1e-5;
        let energy = |turn: f64| -> Result<f64, LabError> {
            let mut q = posture(&self.loaded, angle)?;
            q[index] += turn;
            self.loaded
                .model
                .skeleton()
                .potential_energy(&q)
                .map_err(skeleton_error)
        };
        Ok((energy(step)? - energy(-step)?) / (2.0 * step))
    }

    fn angle(&self) -> f64 {
        sweep(
            self.panel.get("elbow"),
            (FIRST_ANGLE, LAST_ANGLE),
            self.time,
            SWEEP_PERIOD,
        )
    }
}

impl Lab for BesideTheBodiesLab {
    fn describe(&self) -> Description {
        let mut sources = model_sources(&self.arm);
        cite(&mut sources, "bodyparts3d-2009", "Shapes of the bones.");
        cite(
            &mut sources,
            "holzbaur2007vol",
            "The elbow muscles' shares of the volume, which set their strength.",
        );
        Description {
            name: "beside-the-bodies".into(),
            title: "Line muscles beside the bodies".into(),
            summary: format!(
                "The tissue arm moves its elbow with {} muscles that have bodies of tissue and \
                 {} forearm muscles that have none yet, which pull beside them as lines. The \
                 plot compares how hard each group can bend the elbow when fully active with \
                 the moment that holds the forearm, the hand and a 2 kg weight still. A line muscle has no volume: it \
                 presses on nothing and nothing presses on it.",
                self.bodies.len(),
                self.lines.len()
            ),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "groups",
                "Largest elbow bending moment of each group",
                "elbow angle (°)",
                "moment (N·m)",
            )],
            sources,
            camera: HOME,
            frame_seconds: 1.0 / 30.0,
        }
    }

    fn assets(&self) -> Vec<MeshAsset> {
        self.figure.assets()
    }

    fn view(&self) -> Option<Camera> {
        let q = posture(&self.arm, self.angle()).ok()?;
        let kinematics = self.arm.model.skeleton().kinematics(&q).ok()?;
        self.figure.view_of(
            &self.arm,
            &kinematics,
            &["humerus", "ulna", "radius", "hand"],
            &[],
        )
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time += seconds.max(0.0);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let angle = self.angle();
        let mut scene = Vec::new();
        let mut notice = String::new();
        let mut readouts = vec![readout("Elbow angle", angle, "°")];
        let drawn = posture(&self.arm, angle).and_then(|q| {
            let kinematics = self
                .arm
                .model
                .skeleton()
                .kinematics(&q)
                .map_err(skeleton_error)?;
            self.figure.bones(&mut scene, &self.arm, &kinematics)?;
            // Each group's first muscle is drawn on its own, so that its
            // label can name it; the rest of the group follows.
            let mut tags = Vec::new();
            let mut clear = Vec::new();
            for (group, role, kind) in [
                (&self.bodies, Role::Muscle, "a body of tissue"),
                (&self.lines, Role::Tendon, "a line"),
            ] {
                let Some((first, rest)) = group.split_first() else {
                    continue;
                };
                let points =
                    Figure::muscles(&mut scene, &self.arm, &q, &kinematics, &[(first, role)]);
                if let Some(names) = midpoint(&points) {
                    tags.push(Tag {
                        text: format!("{}: {kind}", words(first)),
                        names,
                    });
                }
                clear.extend(points);
                let rest: Vec<(&str, Role)> =
                    rest.iter().map(|name| (name.as_str(), role)).collect();
                clear.extend(Figure::muscles(
                    &mut scene,
                    &self.arm,
                    &q,
                    &kinematics,
                    &rest,
                ));
            }
            callouts(&mut scene, tags, &clear);
            Ok(())
        });
        if let Err(error) = drawn {
            notice = error.to_string();
        }
        let groups = pulls(&self.arm, &self.bodies, angle)
            .and_then(|bodies| Ok((bodies, pulls(&self.arm, &self.lines, angle)?)));
        match (groups, self.holding(angle)) {
            (Ok((bodies, lines)), Ok(holding)) => {
                let (b, l) = (bending(&bodies), bending(&lines));
                readouts.push(readout(
                    "The muscles with bodies, fully active: bending moment",
                    b,
                    "N·m",
                ));
                readouts.push(readout(
                    "The line muscles beside them, fully active: bending moment",
                    l,
                    "N·m",
                ));
                readouts.push(readout("Line muscles' share", l / (b + l).max(1e-9), ""));
                readouts.push(readout(
                    "Moment that holds the forearm, hand and 2 kg still",
                    holding,
                    "N·m",
                ));
                let mut strongest = lines.clone();
                strongest.sort_by(|a, b| b.moment.total_cmp(&a.moment));
                for pull in strongest.iter().take(3) {
                    readouts.push(readout(
                        format!("{}: moment arm", words(&pull.name)),
                        1e3 * pull.moment_arm,
                        "mm",
                    ));
                }
                return Frame {
                    time: self.time,
                    readouts,
                    scene,
                    plots: self.plots(Some([angle, l])),
                    notice,
                };
            }
            (Err(error), _) | (_, Err(error)) => notice = error.to_string(),
        }
        Frame {
            time: self.time,
            readouts,
            scene,
            plots: self.plots(None),
            notice,
        }
    }
}

impl BesideTheBodiesLab {
    fn plots(&self, cursor: Option<[f64; 2]>) -> Vec<PlotData> {
        vec![PlotData {
            name: "groups".into(),
            series: vec![
                model_series(
                    format!("The {} muscles with bodies", self.bodies.len()),
                    self.curves.0.clone(),
                ),
                model_series(
                    format!("The {} line muscles beside them", self.lines.len()),
                    self.curves.1.clone(),
                ),
                exact_series(
                    "Holding the forearm, hand and 2 kg still",
                    self.curves.2.clone(),
                ),
            ],
            cursor,
        }]
    }
}
