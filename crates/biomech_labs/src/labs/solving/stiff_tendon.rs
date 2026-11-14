//! A forearm lifted by one muscle on a stretchy tendon, integrated by the
//! simulator's adaptive explicit rule and by its adaptive implicit rule.

use biomech::anthropometry::DE_LEVA_1996_MALE;
use biomech::integrate::{dopri5, tr_bdf2, Tolerance};
use biomech::model::{Model, ModelError, Muscle, Tendon};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::muscle::unit::MuscleParameters;
use biomech::path::{MusclePath, PathPoint};
use nalgebra::{DVector, Matrix3, Vector3};

use super::{failed_frame, label, plot_spec, readout, series, source, Graph};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// The arm, the person and the muscle of the book's Stage 2: stature in metres
/// and body mass in kilograms (the mean of de Leva's male group), and the
/// long head of the biceps on a straight path from `ORIGIN_ABOVE` metres above
/// the elbow to `INSERTION_BELOW` metres below it (Holzbaur et al. 2005,
/// table 1: maximum isometric force in newtons, optimal fibre length and
/// tendon slack length in metres).
const STATURE: f64 = 1.741;
const BODY_MASS: f64 = 73.0;
const GRAVITY: f64 = 9.81;
const ORIGIN_ABOVE: f64 = 0.37;
const INSERTION_BELOW: f64 = 0.047;
const MAX_FORCE: f64 = 624.3;
const OPTIMAL_FIBRE: f64 = 0.116;
const TENDON_SLACK: f64 = 0.272;
/// Mass held in the hand, in kilograms.
const WEIGHT: f64 = 2.0;
/// Activation and deactivation time constants, in seconds, and the smoothing
/// between them (De Groote et al. 2016, equations 1–2).
const ACTIVATION_TIME: f64 = 0.015;
const DEACTIVATION_TIME: f64 = 0.060;
const SMOOTHING: f64 = 0.1;
/// The muscle rests at this activation and is driven at this excitation from time zero.
const RESTING: f64 = 0.01;
const EXCITATION: f64 = 0.5;
/// Elbow angle at the start, in radians, and the length of the run, in seconds.
const START_ANGLE: f64 = 20.0 * std::f64::consts::PI / 180.0;
const DURATION: f64 = 1.0;

/// Tendon strain at the muscle's greatest force: the smaller, the stiffer the tendon.
const STRAINS: [f64; 6] = [0.10, 0.049, 0.02, 0.01, 0.005, 0.002];
const STRAIN_NAMES: [&str; 6] = [
    "10 %",
    "4.9 % (the model's own)",
    "2 %",
    "1 %",
    "0.5 %",
    "0.2 %",
];
const DEFAULT_STRAIN: usize = 1;
/// Error each rule is allowed in one step, as a fraction of each state.
const TOLERANCES: [f64; 2] = [1e-4, 1e-6];
const TOLERANCE_NAMES: [&str; 2] = ["1 part in 10 000", "1 part in 1 000 000"];
/// How far in front of the bones the muscle is drawn, in metres.
const IN_FRONT: f64 = 0.02;
/// Most points sent to a plot for one curve.
const PLOT_POINTS: usize = 400;

/// One integration of the lift: every accepted step, and the work it took.
#[derive(Default)]
struct Run {
    /// Time and state after each accepted step, starting with the initial state.
    steps: Vec<(f64, DVector<f64>)>,
    /// Times the model's equations were evaluated.
    evaluations: usize,
}

impl Run {
    /// Number of steps accepted up to `time`.
    fn steps_by(&self, time: f64) -> usize {
        self.steps
            .partition_point(|(t, _)| *t <= time + 1e-12)
            .saturating_sub(1)
    }

    fn total(&self) -> usize {
        self.steps.len().saturating_sub(1)
    }

    /// The state at `time`, on the straight line between the two nearest steps.
    fn state_at(&self, time: f64) -> Option<DVector<f64>> {
        let after = self.steps.partition_point(|(t, _)| *t <= time);
        let (t0, before) = self.steps.get(after.saturating_sub(1))?;
        match self.steps.get(after) {
            Some((t1, next)) if t1 > t0 => {
                let fraction = ((time - t0) / (t1 - t0)).clamp(0.0, 1.0);
                Some(before + (next - before) * fraction)
            }
            _ => Some(before.clone()),
        }
    }

    /// `[time, value]` for each step up to `time`, thinned for plotting.
    fn curve(&self, time: f64, value: impl Fn(usize, f64, &DVector<f64>) -> f64) -> Vec<[f64; 2]> {
        let shown = self.steps_by(time) + 1;
        let stride = shown.div_ceil(PLOT_POINTS).max(1);
        self.steps
            .iter()
            .enumerate()
            .take(shown)
            .filter(|(index, _)| index % stride == 0 || index + 1 == shown)
            .map(|(index, (t, y))| [*t, value(index, *t, y)])
            .collect()
    }

    /// Length of each step in milliseconds against the time it ended.
    fn step_sizes(&self, time: f64) -> Vec<[f64; 2]> {
        let shown = self.steps_by(time);
        let stride = shown.div_ceil(PLOT_POINTS).max(1);
        self.steps
            .windows(2)
            .take(shown)
            .enumerate()
            .filter(|(index, _)| index % stride == 0)
            .filter_map(|(_, pair)| match pair {
                [(t0, _), (t1, _)] => Some([*t1, (t1 - t0) * 1e3]),
                _ => None,
            })
            .collect()
    }
}

pub(crate) struct StiffTendonLab {
    panel: Panel,
    model: Model,
    /// Distance of the weight from the elbow, in metres.
    reach: f64,
    time: f64,
    explicit: Run,
    implicit: Run,
    /// Why an integration stopped early, if one did.
    failure: Option<String>,
}

fn model_error(error: impl std::fmt::Display) -> LabError {
    LabError::Model(error.to_string())
}

/// The Stage 2 arm holding a weight, and where the weight sits: its distance
/// from the elbow, in metres.
fn arm(tendon_strain: f64) -> Result<(Model, f64), LabError> {
    let person = DE_LEVA_1996_MALE.scaled(STATURE, BODY_MASS);
    let forearm_and_hand = person.forearm_with_hand();
    let reach = person.forearm.length + person.hand.com_from_proximal;
    let fixed = |name: &str, parent: Option<usize>, at: Vector3<f64>, mass: f64| LinkSpec {
        name: name.into(),
        parent,
        joint: Joint::Fixed,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: at,
        mass,
        com: Vector3::zeros(),
        inertia_about_com: Matrix3::zeros(),
    };
    let links = [
        fixed("upper arm", None, Vector3::zeros(), 0.0),
        LinkSpec {
            name: "forearm and hand".into(),
            parent: Some(0),
            // The elbow angle is zero with the arm straight; bending carries the hand toward +x.
            joint: Joint::Revolute { axis: Vector3::z() },
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: Vector3::zeros(),
            mass: forearm_and_hand.mass,
            com: forearm_and_hand.com,
            inertia_about_com: forearm_and_hand.inertia_about_com,
        },
        fixed("weight", Some(1), Vector3::new(0.0, -reach, 0.0), WEIGHT),
    ];
    let skeleton = Multibody::new(&links, Vector3::new(0.0, -GRAVITY, 0.0)).map_err(model_error)?;
    let mut parameters = MuscleParameters::new(MAX_FORCE, OPTIMAL_FIBRE, TENDON_SLACK, 0.0);
    parameters.tendon_strain_at_one_norm_force = tendon_strain;
    let path = MusclePath::new(vec![
        PathPoint {
            link: 0,
            location: Vector3::new(0.0, ORIGIN_ABOVE, 0.0),
        },
        PathPoint {
            link: 1,
            location: Vector3::new(0.0, -INSERTION_BELOW, 0.0),
        },
    ])
    .map_err(model_error)?;
    let muscle = Muscle {
        name: "biceps, long head".into(),
        parameters,
        path,
        activation_time: ACTIVATION_TIME,
        deactivation_time: DEACTIVATION_TIME,
        activation_smoothing: SMOOTHING,
    };
    Ok((Model::new(skeleton, vec![muscle], Tendon::Stretchy), reach))
}

impl StiffTendonLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice(
                "strain",
                "Tendon stretch at the muscle's greatest force",
                &STRAIN_NAMES,
                DEFAULT_STRAIN,
            )
            .choice(
                "tolerance",
                "Error allowed in one step",
                &TOLERANCE_NAMES,
                0,
            );
        let (model, reach) = arm(STRAINS[DEFAULT_STRAIN])?;
        let mut lab = Self {
            panel,
            model,
            reach,
            time: 0.0,
            explicit: Run::default(),
            implicit: Run::default(),
            failure: None,
        };
        lab.reset();
        Ok(lab)
    }

    fn strain(&self) -> f64 {
        let index = self.panel.get("strain") as usize;
        STRAINS
            .get(index)
            .copied()
            .unwrap_or(STRAINS[DEFAULT_STRAIN])
    }

    fn tolerance(&self) -> Tolerance {
        let index = self.panel.get("tolerance") as usize;
        let value = TOLERANCES.get(index).copied().unwrap_or(TOLERANCES[0]);
        Tolerance {
            absolute: value,
            relative: value,
        }
    }

    /// The arm at rest at the starting angle, with fibre and tendon in balance.
    fn start(&self) -> Result<DVector<f64>, ModelError> {
        let q = DVector::from_element(1, START_ANGLE);
        let tendon_forces = self.model.tendon_equilibrium(&q, &[RESTING])?;
        self.model
            .pack(&q, &DVector::zeros(1), &[RESTING], &tendon_forces)
    }

    /// Integrates the whole lift with one rule, recording every accepted step.
    fn integrate(&self, implicit: bool) -> Result<Run, LabError> {
        let start = self.start().map_err(model_error)?;
        let mut evaluations = 0;
        let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
            evaluations += 1;
            Ok(self.model.evaluate(y, &[EXCITATION])?.derivative)
        };
        let mut steps = vec![(0.0, start.clone())];
        let mut observe = |t: f64, y: &DVector<f64>| steps.push((t, y.clone()));
        if implicit {
            tr_bdf2(
                &mut derivative,
                0.0,
                DURATION,
                &start,
                self.tolerance(),
                &mut observe,
            )
            .map_err(model_error)?;
        } else {
            dopri5(
                &mut derivative,
                0.0,
                DURATION,
                &start,
                self.tolerance(),
                &mut observe,
            )
            .map_err(model_error)?;
        }
        Ok(Run { steps, evaluations })
    }

    fn scene(&self, state: &DVector<f64>) -> Result<Vec<Item>, LabError> {
        let skeleton = self.model.skeleton();
        let parts = self.model.unpack(state).map_err(model_error)?;
        let kinematics = skeleton.kinematics(&parts.q).map_err(model_error)?;
        let place = |link: usize, local: Vector3<f64>| -> Result<[f64; 3], LabError> {
            let p = kinematics.point(link, &local).map_err(model_error)?;
            Ok([p.x, p.y, p.z])
        };
        let muscle = self
            .model
            .muscles()
            .first()
            .ok_or_else(|| LabError::Model("the arm has no muscle".into()))?;
        let report = self
            .model
            .evaluate(state, &[EXCITATION])
            .map_err(model_error)?;
        let unit = report
            .muscles
            .first()
            .ok_or_else(|| LabError::Model("the arm has no muscle".into()))?;
        let path = muscle.path.state(skeleton, &parts.q).map_err(model_error)?;
        let (Some(origin), Some(insertion)) = (path.points.first(), path.points.last()) else {
            return Err(LabError::Model("the muscle has no path".into()));
        };
        // Fibres from the origin, then tendon to the insertion.
        let fraction = (unit.state.fiber_length / path.length).clamp(0.0, 1.0);
        let junction = origin + (insertion - origin) * fraction;
        // The muscle is drawn a little in front of the bones, which it runs beside.
        let point = |v: &Vector3<f64>| [v.x, v.y, v.z + IN_FRONT];
        let angle = parts.q[0];
        let hand = place(1, Vector3::new(0.0, -self.reach, 0.0))?;
        let shoulder = [0.0, ORIGIN_ABOVE + 0.03, 0.0];
        let beside = |at: [f64; 3]| [at[0] - 0.14, at[1], at[2]];
        let mut scene = vec![
            Item::Capsule {
                from: shoulder,
                to: [0.0, 0.0, 0.0],
                radius: 0.007,
                role: Role::Bone,
            },
            Item::Capsule {
                from: [0.0, 0.0, 0.0],
                to: hand,
                radius: 0.007,
                role: Role::Bone,
            },
            Item::Sphere {
                center: hand,
                radius: 0.028,
                role: Role::Load,
            },
            Item::Capsule {
                from: point(origin),
                to: point(&junction),
                radius: 0.009,
                role: Role::Muscle,
            },
            Item::Capsule {
                from: point(&junction),
                to: point(insertion),
                radius: 0.004,
                role: Role::Tendon,
            },
            Item::Line {
                points: vec![[0.0, 0.0, 0.0], [0.0, -0.12, 0.0]],
                role: Role::Guide,
            },
            Item::Arc {
                center: [0.0, 0.0, 0.0],
                start: [0.0, -1.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                angle,
                radius: 0.08,
                label: format!("elbow {:.1}°", angle.to_degrees()),
            },
            label(
                beside(point(&((origin + junction) * 0.5))),
                format!("fibres {:.1} mm", unit.state.fiber_length * 1e3),
            ),
            label(
                beside(point(&((junction + insertion) * 0.5))),
                format!("tendon {:.1} mm", unit.state.tendon_length * 1e3),
            ),
            label(
                [hand[0] + 0.05, hand[1] - 0.05, 0.0],
                format!("{WEIGHT:.0} kg"),
            ),
            label([0.1, ORIGIN_ABOVE + 0.03, 0.0], "upper arm, held still"),
            Item::Arrow {
                from: point(insertion),
                to: point(&(insertion + (origin - insertion).normalize() * 0.07)),
                role: Role::Force,
                label: format!("{:.0} N", unit.state.tendon_force),
            },
        ];
        // Heights above the elbow are read off a ruler standing to the left.
        let ruler = Graph {
            origin: [-0.33, 0.0],
            scale: [1.0, 1.0],
        };
        scene.extend(ruler.axis(false, (0.0, 0.4), 0.0, (8, 2), 1, "m"));
        Ok(scene)
    }

    fn try_frame(&self) -> Result<Frame, LabError> {
        let state = self
            .explicit
            .state_at(self.time)
            .or_else(|| self.start().ok())
            .ok_or_else(|| LabError::Model("the arm has no starting state".into()))?;
        let report = self
            .model
            .evaluate(&state, &[EXCITATION])
            .map_err(model_error)?;
        let tendon_force = report.muscles.first().map_or(0.0, |m| m.state.tendon_force);
        let end_difference = match (self.explicit.steps.last(), self.implicit.steps.last()) {
            (Some((_, a)), Some((_, b))) => (b[0] - a[0]).to_degrees(),
            _ => 0.0,
        };
        let angle = |_: usize, _: f64, y: &DVector<f64>| y[0].to_degrees();
        let count = |index: usize, _: f64, _: &DVector<f64>| index as f64;
        let notice = match &self.failure {
            Some(reason) => format!("Stopped: {reason}"),
            None if self.time >= DURATION => {
                "The run ends at 1 s. Press Reset to run it again.".into()
            }
            None => String::new(),
        };
        let both = |a: Vec<[f64; 2]>, b: Vec<[f64; 2]>| {
            vec![
                series("explicit: Dormand–Prince", a, SeriesKind::Model),
                series("implicit: TR-BDF2", b, SeriesKind::Model),
            ]
        };
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout("Elbow angle", state[0].to_degrees(), "°"),
                readout("Tendon force", tendon_force, "N"),
                readout(
                    "Explicit rule: steps so far",
                    self.explicit.steps_by(self.time) as f64,
                    "",
                ),
                readout(
                    "Implicit rule: steps so far",
                    self.implicit.steps_by(self.time) as f64,
                    "",
                ),
                readout(
                    "Explicit rule: steps for the whole second",
                    self.explicit.total() as f64,
                    "",
                ),
                readout(
                    "Implicit rule: steps for the whole second",
                    self.implicit.total() as f64,
                    "",
                ),
                readout(
                    "Explicit rule: evaluations of the equations",
                    self.explicit.evaluations as f64,
                    "",
                ),
                readout(
                    "Implicit rule: evaluations of the equations",
                    self.implicit.evaluations as f64,
                    "",
                ),
                readout("Angle at 1 s: implicit minus explicit", end_difference, "°"),
            ],
            scene: self.scene(&state)?,
            plots: vec![
                PlotData {
                    name: "angle".into(),
                    series: both(
                        self.explicit.curve(self.time, angle),
                        self.implicit.curve(self.time, angle),
                    ),
                    cursor: Some([self.time, state[0].to_degrees()]),
                },
                PlotData {
                    name: "steps".into(),
                    series: both(
                        self.explicit.curve(self.time, count),
                        self.implicit.curve(self.time, count),
                    ),
                    cursor: None,
                },
                PlotData {
                    name: "step-size".into(),
                    series: both(
                        self.explicit.step_sizes(self.time),
                        self.implicit.step_sizes(self.time),
                    ),
                    cursor: None,
                },
            ],
            notice,
        })
    }
}

impl Lab for StiffTendonLab {
    fn describe(&self) -> Description {
        Description {
            name: "stiff-tendon".into(),
            title: "A stiff tendon, an explicit rule and an implicit rule".into(),
            summary: "The arm of Stage 2 with 2 kg in the hand: the forearm is let go at 20° as \
                      the excitation of the biceps is set to 0.5. The same second of motion is \
                      computed twice, by the simulator's explicit rule and by its implicit rule, \
                      each choosing its own steps to keep the error of every step within the \
                      same allowance. As in Stage 2, the muscle path is a straight line between \
                      two points and there is one muscle where an arm has several."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec("angle", "Elbow angle", "time (s)", "angle (°)"),
                plot_spec("steps", "Steps taken so far", "time (s)", "steps"),
                plot_spec("step-size", "Length of each step", "time (s)", "step (ms)"),
            ],
            sources: vec![
                source(
                    "degroote2016",
                    "The muscle–tendon model: activation dynamics, the tendon curve and \
                     tendon force as a state.",
                ),
                source(
                    "holzbaur2005",
                    "Maximum isometric force, optimal fibre length and tendon slack length \
                     of the long head of the biceps (table 1).",
                ),
                source(
                    "deleva1996",
                    "Mass, centre of mass and rotational inertia of the forearm and hand.",
                ),
                source(
                    "dormand-prince-1980",
                    "The explicit rule: the Dormand–Prince pair of orders 5 and 4.",
                ),
                source(
                    "hosea-shampine-1996",
                    "The implicit rule, TR-BDF2, and the error estimate that sets its step.",
                ),
            ],
            camera: Camera {
                target: [0.0, 0.03, 0.0],
                extent: [1.0, 0.82],
                azimuth: 0.0,
                elevation: 0.0,
            },
            // One press of Step (six frames) is 20 ms.
            frame_seconds: 0.02 / 6.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
        self.failure = None;
        self.explicit = Run::default();
        self.implicit = Run::default();
        match arm(self.strain()) {
            Ok((model, reach)) => (self.model, self.reach) = (model, reach),
            Err(error) => {
                self.failure = Some(error.to_string());
                return;
            }
        }
        for implicit in [false, true] {
            match self.integrate(implicit) {
                Ok(run) if implicit => self.implicit = run,
                Ok(run) => self.explicit = run,
                Err(error) => self.failure = Some(error.to_string()),
            }
        }
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time = (self.time + seconds.max(0.0)).min(DURATION);
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.try_frame()
            .unwrap_or_else(|error| failed_frame(self.time, &error))
    }
}
