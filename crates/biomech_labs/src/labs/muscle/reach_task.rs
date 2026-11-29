//! An arm that lifts a held load along a smooth target motion using only the
//! excitations of its six muscles, with every joule accounted for.

use biomech::integrate::{dopri5, Tolerance};
use biomech::model::{Model, ModelError};
use biomech::task::{Target, Tracking};
use nalgebra::{DVector, Vector3};

use super::arm26::{loaded_arm, FOREARM, GRAVITY, HUMERUS, MUSCLES, REACH};
use super::leverage_kit::{
    capsule, cord, label, line, model_error, plot, readout, series, sphere, stopped, trimmed,
    Upright,
};
use crate::labs::{Panel, Trace};
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

/// Elbow angle at the start of the lift, in degrees.
const START_ANGLE: f64 = 20.0;
/// Time the arm holds the load after the move ends, in seconds.
const HOLD: f64 = 0.5;
/// Viscous damping of the elbow, in N·m·s/rad: a small, plainly chosen value.
const DAMPING: f64 = 0.2;
/// Rate at which tracking errors are made to die away, per second, and the
/// time allowed for an activation to reach its wanted value, in seconds.
const ERROR_RATE: f64 = 25.0;
const ACTIVATION_HORIZON: f64 = 0.02;
/// Activation of every muscle before the controller is first asked.
const RESTING: f64 = 0.02;
/// The elbow angles between which the model is trusted, in degrees. It has
/// nothing to stop the joint at either end.
const VALID_ANGLES: (f64, f64) = (-5.0, 150.0);
/// Number of model states: one angle, one speed and six activations.
const STATES: usize = 2 + MUSCLES.len();
/// Indices of the muscles in the model: three heads of triceps, two of
/// biceps, and brachialis.
const TRICEPS: [usize; 3] = [0, 1, 2];
const FLEXORS: [(usize, &str); 3] = [
    (3, "biceps, long head"),
    (4, "biceps, short head"),
    (5, "brachialis"),
];

struct Traces {
    angle: Trace,
    activations: [Trace; 4],
    work: Trace,
    gained: Trace,
    lost: Trace,
}

pub(crate) struct ReachTaskLab {
    panel: Panel,
    arm: Model,
    time: f64,
    /// The model's state followed by the work done so far by the active
    /// fibres and the energy lost so far to joint damping, in joules.
    state: DVector<f64>,
    start_energy: f64,
    start_height: f64,
    largest_error: f64,
    largest_shortfall: f64,
    /// Why the run ended early; empty while it is running normally.
    ended: String,
    traces: Traces,
}

fn tracking() -> Tracking {
    Tracking::critically_damped(ERROR_RATE, ACTIVATION_HORIZON)
}

/// A difference smaller than a millionth of a joule or of a newton-metre is
/// the rounding of the time stepping and of the load-sharing solver, and is
/// reported as zero.
fn settled(value: f64) -> f64 {
    if value.abs() < 1e-6 {
        0.0
    } else {
        value
    }
}

fn at(values: &DVector<f64>, index: usize) -> f64 {
    values.get(index).copied().unwrap_or(0.0)
}

impl ReachTaskLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range("load", "Load held", "kg", (0.0, 12.0, 0.5), 2.0, true)
            .range(
                "duration",
                "Time allowed for the lift",
                "s",
                (0.4, 2.0, 0.1),
                1.0,
                true,
            )
            .range(
                "final",
                "Elbow angle at the end",
                "°",
                (40.0, 130.0, 5.0),
                100.0,
                true,
            );
        let trace = || Trace::new(600);
        let mut lab = Self {
            arm: loaded_arm(panel.get("load"), DAMPING)?,
            panel,
            time: 0.0,
            state: DVector::zeros(STATES + 2),
            start_energy: 0.0,
            start_height: 0.0,
            largest_error: 0.0,
            largest_shortfall: 0.0,
            ended: String::new(),
            traces: Traces {
                angle: trace(),
                activations: [trace(), trace(), trace(), trace()],
                work: trace(),
                gained: trace(),
                lost: trace(),
            },
        };
        lab.restart()?;
        Ok(lab)
    }

    fn from(&self) -> DVector<f64> {
        DVector::from_element(1, START_ANGLE.to_radians())
    }

    fn to(&self) -> DVector<f64> {
        DVector::from_element(1, self.panel.get("final").to_radians())
    }

    fn last_time(&self) -> f64 {
        self.panel.get("duration") + HOLD
    }

    fn target(&self, time: f64) -> Target {
        Target::minimum_jerk(&self.from(), &self.to(), self.panel.get("duration"), time)
    }

    /// The target angle over the whole run, in seconds and degrees.
    fn target_curve(&self) -> Vec<[f64; 2]> {
        let last = self.last_time();
        (0..=120)
            .map(|i| {
                let time = last * f64::from(i) / 120.0;
                [time, at(&self.target(time).q, 0).to_degrees()]
            })
            .collect()
    }

    fn model_state(&self) -> DVector<f64> {
        self.state.rows(0, STATES).into_owned()
    }

    /// Height of the load above the world origin, in metres.
    fn load_height(&self, q: &DVector<f64>) -> Result<f64, LabError> {
        let kinematics = self.arm.skeleton().kinematics(q).map_err(model_error)?;
        Ok(kinematics
            .point(FOREARM, &Vector3::new(0.0, -REACH, 0.0))
            .map_err(model_error)?
            .y)
    }

    /// Puts the arm at rest at the starting angle, holding the load there
    /// with the activations the controller itself asks for.
    fn restart(&mut self) -> Result<(), LabError> {
        self.arm = loaded_arm(self.panel.get("load"), DAMPING)?;
        let from = self.from();
        let still = DVector::zeros(1);
        let resting = self
            .arm
            .pack(&from, &still, &[RESTING; MUSCLES.len()], &[])
            .map_err(model_error)?;
        let held = Target::hold(from.clone());
        let holding = self
            .arm
            .track_ahead(&resting, &held, &held, tracking())
            .map_err(model_error)?
            .wanted_activations;
        let start = self
            .arm
            .pack(&from, &still, &holding, &[])
            .map_err(model_error)?;
        self.start_energy = self.arm.energy(&start).map_err(model_error)?.total();
        self.start_height = self.load_height(&from)?;
        self.state = DVector::zeros(STATES + 2);
        self.state.rows_mut(0, STATES).copy_from(&start);
        self.time = 0.0;
        self.largest_error = 0.0;
        self.largest_shortfall = 0.0;
        self.ended.clear();
        let traces = &mut self.traces;
        for trace in [
            &mut traces.angle,
            &mut traces.work,
            &mut traces.gained,
            &mut traces.lost,
        ]
        .into_iter()
        .chain(traces.activations.iter_mut())
        {
            trace.clear();
        }
        self.record()
    }

    fn gained(&self) -> Result<f64, LabError> {
        Ok(self
            .arm
            .energy(&self.model_state())
            .map_err(model_error)?
            .total()
            - self.start_energy)
    }

    /// The activations plotted: the three flexors, then the most active head of triceps.
    fn plotted_activations(&self) -> [f64; 4] {
        let activation = |muscle: usize| at(&self.state, 2 + muscle);
        let triceps = TRICEPS.iter().map(|&m| activation(m)).fold(0.0, f64::max);
        let [a, b, c] = FLEXORS.map(|(muscle, _)| activation(muscle));
        [a, b, c, triceps]
    }

    fn record(&mut self) -> Result<(), LabError> {
        let time = self.time;
        let angle = at(&self.state, 0).to_degrees();
        let target = at(&self.target(time).q, 0).to_degrees();
        self.largest_error = self.largest_error.max((angle - target).abs());
        let gained = self.gained()?;
        let activations = self.plotted_activations();
        let traces = &mut self.traces;
        traces.angle.push(time, angle);
        for (trace, value) in traces.activations.iter_mut().zip(activations) {
            trace.push(time, value);
        }
        traces.work.push(time, at(&self.state, STATES));
        traces.gained.push(time, gained);
        traces.lost.push(time, at(&self.state, STATES + 1));
        Ok(())
    }

    fn build(&self) -> Result<Frame, LabError> {
        let state = self.model_state();
        let q = state.rows(0, 1).into_owned();
        let angle = at(&q, 0).to_degrees();
        let target = self.target(self.time);
        let (work, lost) = (at(&self.state, STATES), at(&self.state, STATES + 1));
        let gained = self.gained()?;
        let raised = self.load_height(&q)? - self.start_height;
        let line_of =
            |label: &str, trace: &Trace, kind: SeriesKind| series(label, trace.points(), kind);
        let traces = &self.traces;
        let names = FLEXORS
            .map(|(_, name)| name)
            .into_iter()
            .chain(["triceps, most active head"]);
        let notice = if !self.ended.is_empty() {
            self.ended.clone()
        } else if self.time >= self.last_time() - 1e-9 {
            let away = (angle - at(&target.q, 0).to_degrees()).abs();
            if away > 1.0 {
                format!(
                    "The time is up and the arm is {}° from its target: the muscles were not \
                     strong enough for this lift. Press Reset to run it again.",
                    trimmed(away, 1)
                )
            } else {
                "The lift is complete and the arm is holding the load. Press Reset to run it \
                 again."
                    .to_string()
            }
        } else {
            String::new()
        };
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout("Target elbow angle", at(&target.q, 0).to_degrees(), "°"),
                readout("Elbow angle", angle, "°"),
                readout(
                    "Largest distance from the target so far",
                    self.largest_error,
                    "°",
                ),
                readout("Height gained by the load", raised, "m"),
                readout(
                    "Energy the load gained with that height",
                    self.panel.get("load") * GRAVITY * raised,
                    "J",
                ),
                readout("Work done by the active fibres", work, "J"),
                readout(
                    "Energy gained by arm, load and stretched fibres",
                    gained,
                    "J",
                ),
                readout("Energy lost to damping at the joint", lost, "J"),
                readout(
                    "Work − energy gained − energy lost",
                    settled(work - gained - lost),
                    "J",
                ),
                readout(
                    "Largest torque the muscles fell short by",
                    settled(self.largest_shortfall),
                    "N·m",
                ),
            ],
            scene: self.scene(&state, &target, raised)?,
            plots: vec![
                PlotData {
                    name: "angle".into(),
                    series: vec![
                        line_of("elbow angle of the arm", &traces.angle, SeriesKind::Model),
                        series(
                            "target: the smoothest move",
                            self.target_curve(),
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: Some([self.time, angle]),
                },
                PlotData {
                    name: "activation".into(),
                    series: traces
                        .activations
                        .iter()
                        .zip(names)
                        .map(|(trace, name)| line_of(name, trace, SeriesKind::Model))
                        .collect(),
                    cursor: None,
                },
                PlotData {
                    name: "energy".into(),
                    series: vec![
                        line_of(
                            "work done by the active fibres",
                            &traces.work,
                            SeriesKind::Model,
                        ),
                        line_of("energy gained", &traces.gained, SeriesKind::Model),
                        line_of(
                            "energy lost to joint damping",
                            &traces.lost,
                            SeriesKind::Model,
                        ),
                    ],
                    cursor: Some([self.time, work]),
                },
            ],
            notice,
        })
    }

    fn scene(
        &self,
        state: &DVector<f64>,
        target: &Target,
        raised: f64,
    ) -> Result<Vec<Item>, LabError> {
        let skeleton = self.arm.skeleton();
        let q = state.rows(0, 1).into_owned();
        let pose = skeleton.kinematics(&q).map_err(model_error)?;
        let hand_at = |q: &DVector<f64>| -> Result<Vector3<f64>, LabError> {
            skeleton
                .kinematics(q)
                .map_err(model_error)?
                .point(FOREARM, &Vector3::new(0.0, -REACH, 0.0))
                .map_err(model_error)
        };
        // The arm is drawn in the plane z = 0, whatever its place in the model's world.
        let depth = pose.origin(FOREARM).map_err(model_error)?.z;
        let show = |p: Vector3<f64>| Vector3::new(p.x, p.y, p.z - depth);
        let shoulder = show(*pose.origin(HUMERUS).map_err(model_error)?);
        let elbow = show(*pose.origin(FOREARM).map_err(model_error)?);
        let hand = show(hand_at(&q)?);
        let straight = show(hand_at(&DVector::zeros(1))?);
        let wanted = show(hand_at(&target.q)?);
        let start = show(hand_at(&self.from())?);
        let load = self.panel.get("load");
        let mut scene = vec![
            capsule(&shoulder, &elbow, 0.012, Role::Bone),
            capsule(&elbow, &hand, 0.011, Role::Bone),
            sphere(&elbow, 0.016, Role::Cartilage),
            label(
                &(shoulder + Vector3::new(-0.09, 0.0, 0.0)),
                "shoulder, held still",
            ),
            // Where the target motion wants the hand at this moment.
            line(&[elbow, wanted], Role::Reference),
            sphere(&wanted, 0.012, Role::Reference),
            label(&(wanted + Vector3::new(0.05, 0.035, 0.0)), "target"),
        ];
        if load > 0.0 {
            scene.push(sphere(&hand, 0.02 * load.cbrt(), Role::Load));
        }
        scene.push(label(
            &(hand + Vector3::new(0.0, -0.05, 0.0)),
            format!("load {} kg", trimmed(load, 1)),
        ));
        let axis = skeleton
            .joint_axis(&pose, FOREARM)
            .map_err(model_error)?
            .unwrap_or_else(Vector3::z);
        let angle = at(&q, 0);
        if angle.abs() > 1e-6 {
            let along = straight - elbow;
            scene.push(Item::Arc {
                center: [elbow.x, elbow.y, elbow.z],
                start: [along.x, along.y, along.z],
                axis: [axis.x, axis.y, axis.z],
                angle,
                radius: 0.1,
                label: format!("elbow {}°", trimmed(angle.to_degrees(), 1)),
            });
        }

        // Each muscle is drawn thicker the more active it is.
        let report = self
            .arm
            .evaluate(state, &[0.0; MUSCLES.len()])
            .map_err(model_error)?;
        let (mut flexing, mut extending) = (0.0, 0.0);
        for (index, muscle) in self.arm.muscles().iter().enumerate() {
            let path = muscle
                .path
                .state_in(skeleton, &q, &pose)
                .map_err(model_error)?;
            let activation = at(state, 2 + index);
            let points: Vec<Vector3<f64>> = path.points.iter().map(|p| show(*p)).collect();
            scene.extend(cord(&points, 0.002 + 0.005 * activation, Role::Muscle));
            let pull = report
                .muscles
                .get(index)
                .map_or(0.0, |muscle| muscle.state.tendon_force);
            if TRICEPS.contains(&index) {
                extending += pull;
            } else {
                flexing += pull;
            }
        }
        scene.push(label(
            &(shoulder + Vector3::new(0.2, 0.05, 0.0)),
            format!("flexors pull {} N", trimmed(flexing, 0)),
        ));
        scene.push(label(
            &(shoulder + Vector3::new(0.2, 0.01, 0.0)),
            format!("triceps pulls {} N", trimmed(extending, 0)),
        ));

        // The height the load has gained, against an upright ruler.
        let ruler = (elbow.x + 0.45, start.y);
        scene.extend(
            Upright {
                at: ruler,
                height: 0.5,
                ticks: 10,
                major: 2,
                value_from: 0.0,
                value_to: 0.5,
                unit: "m",
                number_gap: 0.05,
            }
            .items(),
        );
        scene.push(label(
            &Vector3::new(ruler.0, start.y - 0.04, 0.0),
            "height gained",
        ));
        scene.push(line(
            &[
                Vector3::new(hand.x, hand.y, 0.0),
                Vector3::new(ruler.0, start.y + raised, 0.0),
            ],
            Role::Guide,
        ));
        Ok(scene)
    }
}

impl Lab for ReachTaskLab {
    fn describe(&self) -> Description {
        Description {
            name: "reach-task".into(),
            title: "Lifting a load along a target motion".into(),
            summary: "The Arm26 elbow, with its shoulder held still, raises a load held 0.35 m \
                      from the elbow. The target is the smoothest move from 20° to the final \
                      angle. At every instant the wanted acceleration is turned into a joint \
                      torque, the torque is shared among six muscles with least effort, and \
                      each muscle is excited towards its share. Tendons do not stretch and \
                      muscle paths are straight lines between fixed points; nothing limits the \
                      joint's range."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "angle",
                    "Elbow angle: target and arm",
                    "time (s)",
                    "elbow angle (°)",
                ),
                plot("activation", "Muscle activations", "time (s)", "activation"),
                plot("energy", "Energy account", "time (s)", "energy (J)"),
            ],
            sources: vec![
                Source {
                    id: "thelen-cmc-2003".into(),
                    used_for: "The four stages of the controller: wanted accelerations with \
                               feedback, least-effort activations, excitations, and stepping \
                               the model forward."
                        .into(),
                },
                Source {
                    id: "flash-hogan-1985".into(),
                    used_for: "The smoothest move between two rests, 10s³ − 15s⁴ + 6s⁵ of the \
                               way at fraction s of its duration (equation 4)."
                        .into(),
                },
                Source {
                    id: "arm26-osim".into(),
                    used_for: "The bones, muscle attachment points and muscle strengths of the \
                               arm."
                        .into(),
                },
                Source {
                    id: "anderson2001".into(),
                    used_for: "Sharing the joint torque by minimising the sum of squared \
                               activations."
                        .into(),
                },
            ],
            camera: Camera {
                target: [0.19, 0.47, 0.0],
                extent: [0.78, 0.80],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        if let Err(error) = self.restart() {
            self.ended = format!("The model could not be set up: {error}");
        }
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let end = (self.time + seconds.max(0.0)).min(self.last_time());
        if !self.ended.is_empty() || end <= self.time {
            return Ok(());
        }
        if end - self.time < 1e-9 {
            // Nothing is left of the run but rounding.
            self.time = end;
            return Ok(());
        }
        let arm = &self.arm;
        let (from, to, duration) = (self.from(), self.to(), self.panel.get("duration"));
        let mut shortfall = self.largest_shortfall;
        let mut derivative = |t: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
            let state = y.rows(0, STATES).into_owned();
            let target = Target::minimum_jerk(&from, &to, duration, t);
            let ahead = Target::minimum_jerk(&from, &to, duration, t + ACTIVATION_HORIZON);
            let command = arm.track_ahead(&state, &target, &ahead, tracking())?;
            shortfall = shortfall.max(command.shortfall.amax());
            let evaluation = arm.evaluate(&state, &command.excitations)?;
            let mut rate = DVector::zeros(STATES + 2);
            rate.rows_mut(0, STATES).copy_from(&evaluation.derivative);
            if let Some(slot) = rate.get_mut(STATES) {
                *slot = evaluation.active_power;
            }
            if let Some(slot) = rate.get_mut(STATES + 1) {
                *slot = evaluation.damping_power;
            }
            Ok(rate)
        };
        let tolerance = Tolerance {
            absolute: 1e-9,
            relative: 1e-9,
        };
        self.state = dopri5(
            &mut derivative,
            self.time,
            end,
            &self.state,
            tolerance,
            &mut |_, _| {},
        )
        .map_err(model_error)?;
        self.largest_shortfall = shortfall;
        self.time = end;
        self.record()?;
        let angle = at(&self.state, 0).to_degrees();
        if angle < VALID_ANGLES.0 || angle > VALID_ANGLES.1 {
            self.ended = format!(
                "The elbow has reached {}°, outside the range this model covers. Nothing in \
                 it stops the joint there, so the run ends. Press Reset to start again.",
                trimmed(angle, 0)
            );
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.build()
            .unwrap_or_else(|error| stopped(self.time, &error))
    }
}
