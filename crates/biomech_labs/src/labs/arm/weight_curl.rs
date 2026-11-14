//! The arm raises a held weight by bending the elbow. Only its muscles move
//! it: a target motion is turned into excitations at every instant, and the
//! work the active fibres do is set against the energy the arm gains.

use std::cell::{Cell, RefCell};

use biomech::integrate::{rk4_step, tr_bdf2, Tolerance};
use biomech::model::{Energy, Model, ModelError, Tendon};
use biomech::multibody::Kinematics;
use biomech::task::{Target, Tracking};
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

use super::bones::{Bones, Layout};
use super::support::{
    arm_error, atlas_arm, cite, coordinate, elbow_arc, elbow_arc_bounds, exact_series, label,
    label_column, landmark, midpoint, model_series, model_sources, muscle_paths, muscle_points,
    muscles_crossing, plot_spec, readout, region_with_label_column, source, sphere, tube,
    with_muscles, words, Region, Tag, ELBOW,
};
use crate::labs::{Panel, Trace};
use crate::view::{Camera, Description, Frame, Item, MeshAsset, PlotData, Role, Series};
use crate::{Lab, LabError};

/// Seconds the arm is asked to hold still after the move.
const HOLD: f64 = 0.5;
/// Viscous damping of the elbow, in N·m·s/rad.
const ELBOW_DAMPING: f64 = 0.2;
/// How quickly tracking errors are corrected (per second) and how soon each
/// activation should reach its wanted value (seconds).
const TRACKING_RATE: f64 = 20.0;
const ACTIVATION_HORIZON: f64 = 0.02;
/// Step of the fixed-step integrator used with rigid tendons, in seconds.
const RIGID_STEP: f64 = 1.0 / 120.0;
/// Error tolerance of the implicit integrator used with stretching tendons.
const STRETCHY_TOLERANCE: f64 = 1e-5;
/// The run stops when the muscles fall this far short of the torque asked
/// for, in newton metres.
const LARGEST_SHORTFALL: f64 = 0.05;
/// How many muscles' activations are plotted and labelled.
const PLOTTED: usize = 4;
/// A muscle is drawn as active above this activation.
const ACTIVE: f64 = 0.03;
const TRACE_LIMIT: usize = 720;
/// Height kept for half a line of label text below the weight, in metres.
const WEIGHT_LABEL_ROOM: f64 = 0.035;
/// Share of the view's width kept down the left of the arm for labels: a
/// little less than half a label such as "brachioradialis 0.03" in the
/// smallest view the book gives a lab, some 320 pixels across, where the
/// longest labels then reach a few pixels over the arm. More would leave the
/// raised arm small in every larger view.
const LABEL_SHARE: f64 = 0.2;
/// The direction the arm is seen from: from its outer side and a little in
/// front. The view itself is fitted to the pose (see `view`).
const HOME: Camera = Camera {
    target: [0.2, 1.0, 0.2],
    extent: [0.95, 0.9],
    azimuth: 20.0,
    elevation: 5.0,
};

/// One experiment: the arm with only its elbow free, holding the weight.
struct Run {
    model: Model,
    /// For each muscle of `model`, its index among the muscles of the whole arm.
    whole_arm_index: Vec<usize>,
    /// Start and end elbow angle, in radians, and the time the move takes.
    from: f64,
    to: f64,
    duration: f64,
    /// The model's state followed by the work done by the active fibres and
    /// the energy removed by joint damping, both in joules.
    state: DVector<f64>,
    /// Mechanical energy at the start, in joules.
    start_energy: Energy,
    time: f64,
    /// Largest distance from the target so far, in radians.
    largest_error: f64,
    /// Why the run ended before its time, if it did.
    stopped: String,
    /// The muscles of `model` whose activations are plotted, most active first.
    plotted: Vec<usize>,
    /// The same muscles as they are numbered in the whole arm, in the order
    /// their labels are stacked: by the height of the middle of each path at
    /// the start of the move, highest first. The order is kept for the whole
    /// run, so that no label jumps over another as the arm moves.
    labelled: Vec<usize>,
    /// Where the label of the elbow's angle goes among those labels: after
    /// this many of them, by its height at the start of the move.
    elbow_rank: usize,
    angle: Trace,
    activations: Vec<Trace>,
    work: Trace,
    gained: Trace,
    accounted: Trace,
}

impl Run {
    fn end(&self) -> f64 {
        self.duration + HOLD
    }

    fn target(&self, time: f64) -> Target {
        Target::minimum_jerk(
            &DVector::from_element(1, self.from),
            &DVector::from_element(1, self.to),
            self.duration,
            time,
        )
    }

    /// The controller, planning for the end of its activation horizon,
    /// with each tendon reckoned as stretched as it is (which changes
    /// nothing with rigid tendons).
    fn tracking() -> Tracking {
        Tracking::critically_damped(TRACKING_RATE, ACTIVATION_HORIZON).with_tendons_as_stretched()
    }

    fn model_state(&self) -> DVector<f64> {
        self.state.rows(0, self.model.state_len()).into_owned()
    }

    /// Rate of change of the state and of the two energy tallies. The
    /// largest shortfall of muscle torque met on the way is kept in `short`.
    fn derivative(
        &self,
        time: f64,
        y: &DVector<f64>,
        short: &Cell<f64>,
    ) -> Result<DVector<f64>, ModelError> {
        let n = self.model.state_len();
        let mut state = y.rows(0, n).into_owned();
        self.keep_activations_in_range(&mut state);
        let ahead = self.target(time + ACTIVATION_HORIZON);
        let command =
            self.model
                .track_ahead(&state, &self.target(time), &ahead, Self::tracking())?;
        short.set(short.get().max(command.shortfall.amax()));
        let evaluation = self.model.evaluate(&state, &command.excitations)?;
        let mut rate = DVector::zeros(n + 2);
        rate.rows_mut(0, n).copy_from(&evaluation.derivative);
        rate[n] = evaluation.active_power;
        rate[n + 1] = evaluation.damping_power;
        Ok(rate)
    }

    /// Puts every activation in `state` back between 0 and 1.
    ///
    /// A muscle held at full activation sits within a few hundred-millionths
    /// of 1. When the controller then lets it fall, the trial states inside
    /// one time step can carry it a few hundred-thousandths past 1, where the
    /// muscle model has no answer. Nothing physical has happened, so the
    /// activation is read as 1 there.
    fn keep_activations_in_range(&self, state: &mut DVector<f64>) {
        for muscle in 0..self.model.muscles().len() {
            let slot = 2 + muscle;
            if slot < state.len() {
                state[slot] = state[slot].clamp(0.0, 1.0);
            }
        }
    }

    /// Advances the run by `seconds`, or to its end if that comes first.
    fn advance(&mut self, seconds: f64) {
        if !self.stopped.is_empty() {
            return;
        }
        let until = (self.time + seconds.max(0.0)).min(self.end());
        let short = Cell::new(0.0);
        let mut failure = None;
        match self.model.tendon() {
            Tendon::Rigid => {
                while until - self.time > 1e-12 {
                    let step = RIGID_STEP.min(until - self.time);
                    let mut rate = |t: f64, y: &DVector<f64>| self.derivative(t, y, &short);
                    match rk4_step(&mut rate, self.time, &self.state, step) {
                        Ok(mut next) => {
                            self.keep_activations_in_range(&mut next);
                            self.state = next;
                        }
                        Err(error) => {
                            failure = Some(error.to_string());
                            break;
                        }
                    }
                    self.time += step;
                    self.record();
                }
            }
            Tendon::Stretchy => {
                if until - self.time > 1e-12 {
                    // Every step the integrator accepts is kept, so that the
                    // plots and the tracking error do not depend on how the
                    // run is cut into calls.
                    let accepted = RefCell::new(Vec::new());
                    let mut rate = |t: f64, y: &DVector<f64>| self.derivative(t, y, &short);
                    let tolerance = Tolerance {
                        absolute: STRETCHY_TOLERANCE,
                        relative: STRETCHY_TOLERANCE,
                    };
                    let result = tr_bdf2(
                        &mut rate,
                        self.time,
                        until,
                        &self.state,
                        tolerance,
                        &mut |t, y| accepted.borrow_mut().push((t, y.clone())),
                    );
                    for (time, state) in accepted.into_inner() {
                        self.time = time;
                        self.state = state;
                        self.record();
                    }
                    match result {
                        Ok(_) => self.time = until,
                        Err(error) => failure = Some(error.to_string()),
                    }
                }
            }
        }
        // Muscles that cannot supply the torque are the cause of whatever
        // follows, so that reason is given first: an arm that falls behind
        // its target soon leaves the range its muscles are valid in.
        if short.get() > LARGEST_SHORTFALL {
            self.stopped = format!(
                "The run stopped at {:.2} s: the muscles cannot supply the torque this motion \
                 needs. They fall {:.1} N·m short. Try a lighter weight or a slower move.",
                self.time,
                short.get()
            );
        } else if let Some(reason) = failure {
            self.stopped = format!(
                "The run stopped at {:.2} s because the model left its valid range: {reason}.",
                self.time
            );
        }
    }

    /// Mechanical energy gained since the start, in joules.
    fn gained(&self) -> f64 {
        let [height, motion, stretch] = self.gained_parts();
        height + motion + stretch
    }

    /// The energy gained since the start, in joules, as height, as motion
    /// and as stretch of fibres and tendons.
    fn gained_parts(&self) -> [f64; 3] {
        let start = &self.start_energy;
        self.model
            .energy(&self.model_state())
            .map_or([f64::NAN; 3], |now| {
                [
                    now.gravitational - start.gravitational,
                    now.kinetic - start.kinetic,
                    (now.passive_fibre + now.tendon) - (start.passive_fibre + start.tendon),
                ]
            })
    }

    fn work(&self) -> f64 {
        self.state[self.model.state_len()]
    }

    fn lost(&self) -> f64 {
        self.state[self.model.state_len() + 1]
    }

    fn angle(&self) -> f64 {
        self.state[0]
    }

    fn activation(&self, muscle: usize) -> f64 {
        self.state[2 + muscle]
    }

    fn record(&mut self) {
        let (time, gained) = (self.time, self.gained());
        self.largest_error = self
            .largest_error
            .max((self.angle() - self.target(time).q[0]).abs());
        self.angle.push(time, self.angle().to_degrees());
        let values: Vec<f64> = self
            .plotted
            .iter()
            .map(|muscle| self.activation(*muscle))
            .collect();
        for (trace, value) in self.activations.iter_mut().zip(values) {
            trace.push(time, value);
        }
        self.work.push(time, self.work());
        self.gained.push(time, gained);
        self.accounted.push(time, gained + self.lost());
    }
}

pub(crate) struct WeightCurlLab {
    /// The whole arm, for drawing every bone and muscle.
    arm: Arm,
    bones: Bones,
    panel: Panel,
    /// The running experiment, or why it could not be set up.
    run: Result<Run, String>,
}

impl WeightCurlLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let arm = atlas_arm()?;
        let bones = Bones::load(&arm)?;
        let panel = Panel::new()
            .range(
                "weight",
                "Weight in the hand",
                "kg",
                (0.0, 10.0, 0.5),
                2.0,
                true,
            )
            .range(
                "from",
                "Elbow angle at the start",
                "°",
                (5.0, 60.0, 5.0),
                20.0,
                true,
            )
            .range(
                "to",
                "Elbow angle at the end",
                "°",
                (65.0, 130.0, 5.0),
                110.0,
                true,
            )
            .range(
                "duration",
                "Time for the move",
                "s",
                (0.5, 3.0, 0.1),
                1.0,
                true,
            )
            .choice("tendon", "Tendons", &["rigid", "stretching"], 0);
        let mut lab = Self {
            arm,
            bones,
            panel,
            run: Err(String::new()),
        };
        lab.run = lab.start().map_err(|error| match error {
            LabError::Model(reason) => reason,
            other => other.to_string(),
        });
        Ok(lab)
    }

    /// Builds the experiment the controls describe, at rest at its start.
    fn start(&self) -> Result<Run, LabError> {
        let model_error = |error: ModelError| LabError::Model(error.to_string());
        let tendon = if self.panel.get("tendon") < 0.5 {
            Tendon::Rigid
        } else {
            Tendon::Stretchy
        };
        // Every joint but the elbow is held where the atlas has it, and only
        // the muscles whose length the elbow changes are kept: with the other
        // joints held, the rest can neither move the arm nor be moved by it.
        let elbow = coordinate(&self.arm, ELBOW)?;
        let crossing = muscles_crossing(&self.arm, elbow, &self.arm.reference_pose());
        let held: Vec<&str> = self
            .arm
            .coordinates
            .iter()
            .map(|found| found.name.as_str())
            .filter(|name| *name != ELBOW)
            .collect();
        let mut definition = with_muscles(self.arm.definition.clone(), &crossing).holding(&held);
        let weight = self.panel.get("weight");
        if weight > 0.0 {
            definition = definition.carrying("grip", weight).map_err(arm_error)?;
        }
        let model = Arm::assemble(definition, tendon)
            .map_err(arm_error)?
            .model
            .with_damping(DVector::from_element(1, ELBOW_DAMPING))
            .map_err(model_error)?;
        let whole_arm_index: Vec<usize> = crossing
            .iter()
            .enumerate()
            .filter(|(_, crosses)| **crosses)
            .map(|(index, _)| index)
            .collect();
        let count = model.muscles().len();

        // At rest at the start, holding the weight: the activations the
        // controller asks for there, with every tendon in balance.
        let (from, to) = (
            self.panel.get("from").to_radians(),
            self.panel.get("to").to_radians(),
        );
        let duration = self.panel.get("duration");
        let at = |angle: f64| DVector::from_element(1, angle);
        let balanced = |q: &DVector<f64>, activations: &[f64]| -> Result<Vec<f64>, ModelError> {
            if tendon == Tendon::Stretchy {
                model.tendon_equilibrium(q, activations)
            } else {
                Ok(Vec::new())
            }
        };
        let still = DVector::zeros(1);
        let pack = |q: &DVector<f64>, qd: &DVector<f64>, activations: &[f64]| {
            model.pack(q, qd, activations, &balanced(q, activations)?)
        };
        let resting = vec![0.02; count];
        let guess = pack(&at(from), &still, &resting).map_err(model_error)?;
        let held = Target::hold(at(from));
        let holding = model
            .track_ahead(&guess, &held, &held, Run::tracking())
            .map_err(model_error)?
            .wanted_activations;
        let start = pack(&at(from), &still, &holding).map_err(model_error)?;
        let start_energy = model.energy(&start).map_err(model_error)?;

        // The muscles to plot: those the move asks most of, judged by what
        // the controller wants at five instants along the target motion.
        let mut most = vec![0.0_f64; count];
        for step in 0..=4 {
            let time = duration * f64::from(step) / 4.0;
            let target = Target::minimum_jerk(&at(from), &at(to), duration, time);
            let ahead =
                Target::minimum_jerk(&at(from), &at(to), duration, time + ACTIVATION_HORIZON);
            let Ok(state) = pack(&target.q, &target.qd, &resting) else {
                continue;
            };
            if let Ok(command) = model.track_ahead(&state, &target, &ahead, Run::tracking()) {
                for (largest, wanted) in most.iter_mut().zip(&command.wanted_activations) {
                    *largest = largest.max(*wanted);
                }
            }
        }
        let mut order: Vec<usize> = (0..count).collect();
        order.sort_by(|a, b| {
            let (a, b) = (most.get(*a).copied(), most.get(*b).copied());
            b.unwrap_or(0.0).total_cmp(&a.unwrap_or(0.0))
        });
        order.truncate(PLOTTED);

        let mut labelled: Vec<(usize, f64)> = Vec::new();
        let pose = self.whole_arm_pose(from);
        if let Ok(kinematics) = self.arm.model.skeleton().kinematics(&pose) {
            let paths = muscle_paths(&self.arm, &pose, &kinematics);
            for muscle in &order {
                let Some(index) = whole_arm_index.get(*muscle) else {
                    continue;
                };
                let height = paths
                    .get(*index)
                    .and_then(|path| path.as_ref().ok())
                    .and_then(|path| midpoint(&path.points))
                    .map_or(0.0, |middle| middle.y);
                labelled.push((*index, height));
            }
        }
        labelled.sort_by(|a, b| b.1.total_cmp(&a.1));
        let elbow_height = self
            .arm
            .model
            .skeleton()
            .kinematics(&pose)
            .ok()
            .and_then(|kinematics| elbow_arc(&self.arm, &kinematics, from.to_degrees()).ok())
            .map_or(0.0, |(_, tag)| tag.names.y);
        let elbow_rank = labelled
            .iter()
            .filter(|(_, height)| *height > elbow_height)
            .count();

        let n = start.len();
        let mut state = DVector::zeros(n + 2);
        state.rows_mut(0, n).copy_from(&start);
        let mut run = Run {
            model,
            whole_arm_index,
            from,
            to,
            duration,
            state,
            start_energy,
            time: 0.0,
            largest_error: 0.0,
            stopped: String::new(),
            activations: order.iter().map(|_| Trace::new(TRACE_LIMIT)).collect(),
            plotted: order,
            labelled: labelled.into_iter().map(|(index, _)| index).collect(),
            elbow_rank,
            angle: Trace::new(TRACE_LIMIT),
            work: Trace::new(TRACE_LIMIT),
            gained: Trace::new(TRACE_LIMIT),
            accounted: Trace::new(TRACE_LIMIT),
        };
        run.record();
        Ok(run)
    }

    /// The whole arm's joint angles with the elbow at `angle` radians and
    /// every other joint where the atlas has it.
    fn whole_arm_pose(&self, angle: f64) -> DVector<f64> {
        let mut q = self.arm.reference_pose();
        if let Some(elbow) = self.arm.coordinate(ELBOW) {
            q[elbow] = angle;
        }
        q
    }

    /// The radius of the ball drawn for the held weight, in metres. A ball
    /// of the density of iron would be smaller; this one is sized to be seen:
    /// 3 cm at 2 kg, growing with the cube root of the mass.
    fn weight_radius(&self) -> f64 {
        0.03 * (self.panel.get("weight") / 2.0).cbrt()
    }

    /// The space taken by what is drawn in the pose `kinematics` of the run
    /// `run`, with a strip down its left for labels: the bones, the muscles
    /// that take part, the weight with its label, and the elbow's arc. The
    /// view is fitted to the pose of the moment, so that the arm fills it at
    /// the end of the move as at the start; the viewers glide from one such
    /// view to the next.
    fn region(&self, run: &Run, kinematics: &Kinematics) -> Option<Region> {
        let mut points = self
            .bones
            .outline(&self.arm, kinematics, &Layout::life_size(), None)
            .ok()?;
        points.extend(
            muscle_points(&self.arm, kinematics, |index| {
                run.whole_arm_index.contains(&index)
            })
            .ok()?,
        );
        let grip = landmark(&self.arm, "grip", kinematics).ok()?;
        let radius = self.weight_radius();
        points.push(grip + Vector3::new(0.0, radius, 0.0));
        points.push(self.weight_label_at(&grip) - Vector3::new(0.0, WEIGHT_LABEL_ROOM, 0.0));
        points.extend(elbow_arc_bounds(&self.arm, kinematics)?);
        region_with_label_column(&HOME, &points, LABEL_SHARE)
    }

    /// Where the label of the weight held at `grip` goes: beneath it.
    fn weight_label_at(&self, grip: &Vector3<f64>) -> Vector3<f64> {
        grip - Vector3::new(0.0, self.weight_radius() + WEIGHT_LABEL_ROOM, 0.0)
    }

    /// Height of the held weight above the floor with the elbow at `angle`.
    fn grip_height(&self, angle: f64) -> Option<f64> {
        let kinematics = self
            .arm
            .model
            .skeleton()
            .kinematics(&self.whole_arm_pose(angle))
            .ok()?;
        landmark(&self.arm, "grip", &kinematics)
            .ok()
            .map(|grip| grip.y)
    }

    /// The activation of each muscle of the whole arm: that of the running
    /// model for the muscles in it, the resting floor for the others.
    fn whole_arm_activations(&self, run: &Run) -> Vec<f64> {
        let mut activations =
            vec![Run::tracking().minimum_activation; self.arm.model.muscles().len()];
        for (muscle, index) in run.whole_arm_index.iter().enumerate() {
            if let Some(slot) = activations.get_mut(*index) {
                *slot = run.activation(muscle);
            }
        }
        activations
    }

    fn draw(&self, run: &Run, scene: &mut Vec<Item>) -> Result<(), LabError> {
        let q = self.whole_arm_pose(run.angle());
        let kinematics = self
            .arm
            .model
            .skeleton()
            .kinematics(&q)
            .map_err(|error| LabError::Model(error.to_string()))?;
        self.bones.place(
            scene,
            &self.arm,
            &kinematics,
            &Layout::life_size(),
            Role::Bone,
        )?;
        let activations = self.whole_arm_activations(run);
        let paths = muscle_paths(&self.arm, &q, &kinematics);
        // A label for each plotted muscle, naming the middle of its path,
        // each with its place in the column: the muscle ranked `n` is at
        // `2n + 1`, so that the elbow's label can go between two of them.
        let mut tags: Vec<(usize, Tag)> = Vec::new();
        for (index, (path, muscle)) in paths.iter().zip(self.arm.model.muscles()).enumerate() {
            // Only the muscles that cross the elbow take part in the curl.
            // The others neither move nor pull here, and drawing all of them
            // hides the bones.
            if !run.whole_arm_index.contains(&index) {
                continue;
            }
            let Ok(path) = path else { continue };
            let activation = activations.get(index).copied().unwrap_or(0.0);
            let role = if activation > ACTIVE {
                Role::Muscle
            } else {
                Role::Reference
            };
            tube(scene, &path.points, 0.002 + 0.007 * activation, role);
            if let Some(rank) = run.labelled.iter().position(|found| *found == index) {
                if let Some(middle) = midpoint(&path.points) {
                    tags.push((
                        2 * rank + 1,
                        Tag {
                            text: format!("{} {:.2}", words(&muscle.name), activation),
                            names: middle,
                        },
                    ));
                }
            }
        }
        // The elbow's angle, its label among the muscles' by the order of
        // their heights at the start.
        if let Ok((arc, tag)) = elbow_arc(&self.arm, &kinematics, run.angle().to_degrees()) {
            scene.push(arc);
            tags.push((2 * run.elbow_rank, tag));
        }
        if let Some(region) = self.region(run, &kinematics) {
            tags.sort_by_key(|(place, _)| *place);
            label_column(
                scene,
                &region,
                tags.into_iter().map(|(_, tag)| tag).collect(),
            );
        }
        let grip = landmark(&self.arm, "grip", &kinematics)?;
        let weight = self.panel.get("weight");
        if weight > 0.0 {
            let radius = self.weight_radius();
            scene.push(sphere(&grip, radius, Role::Load));
            scene.push(label(&self.weight_label_at(&grip), format!("{weight} kg")));
        }
        Ok(())
    }

    fn plots(&self, run: &Run) -> Vec<PlotData> {
        let end = run.end();
        let target = (0..=120)
            .map(|step| {
                let time = end * f64::from(step) / 120.0;
                [time, run.target(time).q[0].to_degrees()]
            })
            .collect();
        let activations: Vec<Series> = run
            .plotted
            .iter()
            .zip(&run.activations)
            .filter_map(|(muscle, trace)| {
                let name = &run.model.muscles().get(*muscle)?.name;
                Some(model_series(words(name), trace.points()))
            })
            .collect();
        vec![
            PlotData {
                name: "angle".into(),
                series: vec![
                    model_series("elbow angle of the model", run.angle.points()),
                    exact_series("target: the smoothest move", target),
                ],
                cursor: Some([run.time, run.angle().to_degrees()]),
            },
            PlotData {
                name: "activation".into(),
                series: activations,
                cursor: None,
            },
            PlotData {
                name: "energy".into(),
                series: vec![
                    model_series("work done by the active fibres", run.work.points()),
                    model_series(
                        "energy gained by the arm and the weight",
                        run.gained.points(),
                    ),
                    model_series(
                        "energy gained plus energy lost to joint damping",
                        run.accounted.points(),
                    ),
                ],
                cursor: Some([run.time, run.work()]),
            },
        ]
    }
}

impl Lab for WeightCurlLab {
    fn describe(&self) -> Description {
        let mut sources = model_sources(&self.arm);
        cite(&mut sources, "bodyparts3d-2009", "Shapes of the bones.");
        cite(
            &mut sources,
            &self.arm.definition.activation.source,
            "How fast a muscle's activation follows its excitation.",
        );
        sources.push(source(
            "thelen-cmc-2003",
            "The method that turns a target motion into muscle excitations at every instant.",
        ));
        sources.push(source(
            "flash-hogan-1985",
            "The target motion: the smoothest move between two positions.",
        ));
        Description {
            name: "weight-curl".into(),
            title: "Raising a weight with muscles alone".into(),
            summary: "The arm model raises a held weight by bending its elbow, moved only by the \
                      tension of its muscles: at every instant a controller works out the torque \
                      the target motion needs, shares it among the muscles with the least total \
                      effort and sets their excitations. Thicker, coloured lines are more active \
                      muscles; the last plot sets the work of the active fibres against the \
                      energy gained and the energy lost to damping. Every other joint is held \
                      still, the hand grips rigidly, and the controller is a calculation, not a \
                      model of the nervous system."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec("angle", "Elbow angle", "time (s)", "elbow angle (°)"),
                plot_spec(
                    "activation",
                    "Activation of the most active muscles",
                    "time (s)",
                    "activation (0 to 1)",
                ),
                plot_spec("energy", "Energy account", "time (s)", "energy (J)"),
            ],
            sources,
            camera: HOME,
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn assets(&self) -> Vec<MeshAsset> {
        self.bones.assets()
    }

    fn view(&self) -> Option<Camera> {
        let run = self.run.as_ref().ok()?;
        let kinematics = self
            .arm
            .model
            .skeleton()
            .kinematics(&self.whole_arm_pose(run.angle()))
            .ok()?;
        self.region(run, &kinematics)
            .map(|region| region.camera(&HOME))
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.run = self.start().map_err(|error| match error {
            LabError::Model(reason) => reason,
            other => other.to_string(),
        });
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if let Ok(run) = &mut self.run {
            run.advance(seconds);
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let run = match &self.run {
            Ok(run) => run,
            Err(reason) => {
                return Frame {
                    time: 0.0,
                    readouts: Vec::new(),
                    scene: Vec::new(),
                    plots: ["angle", "activation", "energy"]
                        .map(|name| PlotData {
                            name: name.into(),
                            series: Vec::new(),
                            cursor: None,
                        })
                        .into(),
                    notice: format!("This experiment cannot be set up: {reason}."),
                }
            }
        };
        let mut scene = Vec::new();
        let mut notice = run.stopped.clone();
        if let Err(error) = self.draw(run, &mut scene) {
            notice = match error {
                LabError::Model(reason) => reason,
                other => other.to_string(),
            };
        }
        if notice.is_empty() && run.time >= run.end() - 1e-9 {
            notice = "The move and the hold after it are over. Press Reset to run it again.".into();
        }
        let target = run.target(run.time).q[0];
        let [height, motion, stretch] = run.gained_parts();
        let (work, gained, lost) = (run.work(), height + motion + stretch, run.lost());
        let raised = match (self.grip_height(run.angle()), self.grip_height(run.from)) {
            (Some(now), Some(start)) => now - start,
            _ => f64::NAN,
        };
        let most_active = (0..run.model.muscles().len())
            .map(|muscle| run.activation(muscle))
            .fold(0.0, f64::max);
        Frame {
            time: run.time,
            readouts: vec![
                readout("Elbow angle", run.angle().to_degrees(), "°"),
                readout("Target angle", target.to_degrees(), "°"),
                readout(
                    "Largest distance from the target so far",
                    run.largest_error.to_degrees(),
                    "°",
                ),
                readout("Weight raised by", raised, "m"),
                readout("Largest activation now", most_active, ""),
                readout("Work done by the active fibres", work, "J"),
                readout("Energy gained by the arm and the weight", gained, "J"),
                readout("Gained as height", height, "J"),
                readout("Gained as motion", motion, "J"),
                readout("Gained as stretch of fibres and tendons", stretch, "J"),
                readout("Energy lost to joint damping", lost, "J"),
                readout(
                    "Work − energy gained − energy lost",
                    work - gained - lost,
                    "J",
                ),
            ],
            scene,
            plots: self.plots(run),
            notice,
        }
    }
}
