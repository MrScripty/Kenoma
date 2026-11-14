//! The arm of the two "stage" chapters, shared by their labs.
//!
//! The upper arm is fixed upright. The forearm and hand turn about an ideal
//! hinge at the elbow: the angle is zero with the arm straight and grows as
//! the elbow bends. One muscle, the long head of the biceps, runs in a
//! straight line from a point on the fixed part to a point on the forearm.
//! With [`Tendon::Rigid`] its tendon is a cord that cannot stretch (stage 1);
//! with [`Tendon::Stretchy`] the tendon is a spring (stage 2).
//!
//! This module only assembles the model from `biomech` and reads results out
//! of it. It also draws the arm, so that every stage lab shows the same picture.

use biomech::anthropometry::DE_LEVA_1996_MALE;
use biomech::integrate::{dopri5, Tolerance};
use biomech::model::{Energy, Model, ModelError, Muscle, Tendon};
use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::muscle::curves::{active_force_length, force_velocity, passive_force_length};
use biomech::muscle::unit::{MuscleParameters, MuscleState};
use biomech::path::{MusclePath, PathPoint};
use nalgebra::{DVector, Matrix3, Vector3};

use crate::view::{Item, Readout, Role};
use crate::LabError;

/// Stature and body mass of the person, the mean of de Leva's male group.
pub(super) const STATURE: f64 = 1.741;
pub(super) const BODY_MASS: f64 = 73.0;
pub(super) const GRAVITY: f64 = 9.81;
/// Distance from the elbow up to the muscle's origin, in metres. Chosen so
/// that the straight path is as long as the muscle and its tendon together.
pub(super) const ORIGIN_DISTANCE: f64 = 0.37;
/// Distance from the elbow to the muscle's insertion on the forearm, in
/// metres: the peak elbow moment arm of the biceps (Murray et al. 2000).
pub(super) const INSERTION_DISTANCE: f64 = 0.047;
/// Long head of the biceps (Holzbaur et al. 2005, table 1).
pub(super) const MAX_ISOMETRIC_FORCE: f64 = 624.3;
pub(super) const OPTIMAL_FIBER_LENGTH: f64 = 0.116;
pub(super) const TENDON_SLACK_LENGTH: f64 = 0.272;
/// Tendon strain at maximum isometric force (OpenSim 4.6 default).
pub(super) const TENDON_STRAIN_AT_MAX_FORCE: f64 = 0.049;
/// Activation dynamics (De Groote et al. 2016, equations 1–2).
const ACTIVATION_TIME: f64 = 0.015;
const DEACTIVATION_TIME: f64 = 0.060;
const ACTIVATION_SMOOTHING: f64 = 0.1;
/// Lowest excitation and activation (De Groote et al. 2016 bound activation
/// at 0.01; the stretchy-tendon equations are undefined at zero).
pub(super) const RESTING_ACTIVATION: f64 = 0.01;
/// The elbow angles the labs cover, in radians: straight to well bent.
pub(super) const STRAIGHT: f64 = 0.0;
pub(super) const MOST_BENT: f64 = 130.0 * std::f64::consts::PI / 180.0;
/// The angle from which both lifts start, in radians.
pub(super) const LIFT_START: f64 = 20.0 * std::f64::consts::PI / 180.0;

/// Display length of a force arrow, in metres per newton.
const FORCE_SCALE: f64 = 2.5e-4;
/// Tick spacing of the ruler along the muscle, in metres.
const RULER_TICK: f64 = 0.01;
/// The annotations are drawn this far in front of the bones, so they stay visible.
const FRONT: f64 = 0.02;
/// The shortest stretch of time worth handing to the solver, in seconds.
/// Shorter requests are saved up and added to the next one.
const SHORTEST_STEP: f64 = 1e-7;

pub(super) fn model_error(error: impl std::fmt::Display) -> LabError {
    LabError::Model(error.to_string())
}

pub(super) fn readout(label: &str, value: f64, unit: &str) -> Readout {
    Readout {
        label: label.into(),
        value,
        unit: unit.into(),
    }
}

/// The arm with its muscle.
pub(super) struct Arm {
    model: Model,
    /// Elbow to wrist, in metres.
    pub(super) forearm_length: f64,
    /// Wrist to the knuckle of the middle finger, in metres.
    pub(super) hand_length: f64,
    /// Elbow to the hand's centre of mass, where a held load sits, in metres.
    pub(super) load_distance: f64,
    /// Mass of forearm and hand together, in kilograms.
    pub(super) forearm_mass: f64,
    /// Mass held in the hand, in kilograms.
    pub(super) load: f64,
}

/// Everything the labs read from the model in one state.
pub(super) struct Snapshot {
    /// Elbow angle, in radians.
    pub(super) angle: f64,
    /// Elbow angular velocity, in radians per second.
    pub(super) speed: f64,
    pub(super) activation: f64,
    /// Length of the muscle path from origin to insertion, in metres.
    pub(super) length: f64,
    /// Moment arm about the elbow from the model's path, in metres.
    pub(super) moment_arm: f64,
    pub(super) muscle: MuscleState,
    /// Active and passive force–length multipliers at the current fibre length.
    pub(super) active_factor: f64,
    pub(super) passive_factor: f64,
    /// Force–velocity multiplier at the current fibre velocity.
    pub(super) velocity_factor: f64,
    /// Fibre velocity divided by the maximum shortening velocity.
    pub(super) norm_fiber_velocity: f64,
    /// Torque of the muscle about the elbow, in newton-metres.
    pub(super) muscle_torque: f64,
    /// Torque that would hold forearm, hand and load still against gravity.
    pub(super) holding_torque: f64,
    /// Angular acceleration of the free elbow, in radians per second squared.
    pub(super) acceleration: f64,
    pub(super) energy: Energy,
    /// World positions of the origin and insertion.
    pub(super) origin: Vector3<f64>,
    pub(super) insertion: Vector3<f64>,
}

impl Snapshot {
    /// Perpendicular distance from the elbow to the muscle's line, in metres.
    /// This is plain geometry on the two attachment points, worked out
    /// without the model's moment arm so that the two can be compared.
    pub(super) fn perpendicular_distance(&self) -> f64 {
        let along = self.insertion - self.origin;
        self.origin.cross(&self.insertion).norm() / along.norm().max(f64::MIN_POSITIVE)
    }
}

impl Arm {
    pub(super) fn new(tendon: Tendon, load: f64, tendon_strain: f64) -> Result<Self, LabError> {
        let person = DE_LEVA_1996_MALE.scaled(STATURE, BODY_MASS);
        let forearm_and_hand = person.forearm_with_hand();
        let load_distance = person.forearm.length + person.hand.com_from_proximal;
        let fixed = |name: &str, parent, at: Vector3<f64>, mass: f64| LinkSpec {
            name: name.into(),
            parent,
            joint: Joint::Fixed,
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: at,
            mass,
            com: Vector3::zeros(),
            inertia_about_com: Matrix3::zeros(),
        };
        let mut links = vec![
            fixed("upper arm", None, Vector3::zeros(), 0.0),
            LinkSpec {
                name: "forearm and hand".into(),
                parent: Some(0),
                joint: Joint::Revolute { axis: Vector3::z() },
                rotation_in_parent: Matrix3::identity(),
                origin_in_parent: Vector3::zeros(),
                mass: forearm_and_hand.mass,
                com: forearm_and_hand.com,
                inertia_about_com: forearm_and_hand.inertia_about_com,
            },
        ];
        if load > 0.0 {
            let at = Vector3::new(0.0, -load_distance, 0.0);
            links.push(fixed("load", Some(1), at, load));
        }
        let skeleton =
            Multibody::new(&links, Vector3::new(0.0, -GRAVITY, 0.0)).map_err(model_error)?;
        let mut parameters = MuscleParameters::new(
            MAX_ISOMETRIC_FORCE,
            OPTIMAL_FIBER_LENGTH,
            TENDON_SLACK_LENGTH,
            0.0,
        );
        parameters.tendon_strain_at_one_norm_force = tendon_strain;
        let path = MusclePath::new(vec![
            PathPoint {
                link: 0,
                location: Vector3::new(0.0, ORIGIN_DISTANCE, 0.0),
            },
            PathPoint {
                link: 1,
                location: Vector3::new(0.0, -INSERTION_DISTANCE, 0.0),
            },
        ])
        .map_err(model_error)?;
        let muscle = Muscle {
            name: "biceps, long head".into(),
            parameters,
            path,
            activation_time: ACTIVATION_TIME,
            deactivation_time: DEACTIVATION_TIME,
            activation_smoothing: ACTIVATION_SMOOTHING,
        };
        Ok(Self {
            model: Model::new(skeleton, vec![muscle], tendon),
            forearm_length: person.forearm.length,
            hand_length: person.hand.length,
            load_distance,
            forearm_mass: forearm_and_hand.mass,
            load,
        })
    }

    pub(super) fn stretchy(&self) -> bool {
        self.model.tendon() == Tendon::Stretchy
    }

    fn parameters(&self) -> Result<&MuscleParameters, LabError> {
        self.model
            .muscles()
            .first()
            .map(|muscle| &muscle.parameters)
            .ok_or_else(|| model_error("the arm has no muscle"))
    }

    /// The state with the elbow at `angle`, turning at `speed`, the muscle at
    /// `activation` and, when the tendon stretches, fibre and tendon in
    /// balance as if the arm were held still.
    pub(super) fn state(
        &self,
        angle: f64,
        speed: f64,
        activation: f64,
    ) -> Result<DVector<f64>, LabError> {
        let q = DVector::from_element(1, angle);
        let tendon_forces = if self.stretchy() {
            self.model
                .tendon_equilibrium(&q, &[activation])
                .map_err(model_error)?
        } else {
            Vec::new()
        };
        self.model
            .pack(
                &q,
                &DVector::from_element(1, speed),
                &[activation],
                &tendon_forces,
            )
            .map_err(model_error)
    }

    /// Reads the model in `state` while the muscle receives `excitation`.
    pub(super) fn snapshot(
        &self,
        state: &DVector<f64>,
        excitation: f64,
    ) -> Result<Snapshot, LabError> {
        let missing = || model_error("the model returned an incomplete state");
        let evaluation = self
            .model
            .evaluate(state, &[excitation])
            .map_err(model_error)?;
        let parts = self.model.unpack(state).map_err(model_error)?;
        let report = evaluation.muscles.first().ok_or_else(missing)?;
        let angle = *parts.q.get(0).ok_or_else(missing)?;
        let skeleton = self.model.skeleton();
        let zero = DVector::zeros(1);
        let holding = skeleton
            .inverse_dynamics(&parts.q, &zero, &zero, &[])
            .map_err(model_error)?;
        let path = self
            .model
            .muscles()
            .first()
            .ok_or_else(missing)?
            .path
            .state(skeleton, &parts.q)
            .map_err(model_error)?;
        let parameters = self.parameters()?;
        let norm_velocity = report.state.fiber_velocity
            / (parameters.max_contraction_velocity * parameters.optimal_fiber_length);
        Ok(Snapshot {
            angle,
            speed: *parts.qd.get(0).ok_or_else(missing)?,
            activation: *parts.activations.first().ok_or_else(missing)?,
            length: report.length,
            moment_arm: *report.moment_arms.get(0).ok_or_else(missing)?,
            muscle: report.state,
            active_factor: active_force_length(report.state.norm_fiber_length).0,
            passive_factor: passive_force_length(
                report.state.norm_fiber_length,
                parameters.passive_strain_at_one_norm_force,
            )
            .0,
            velocity_factor: force_velocity(norm_velocity).0,
            norm_fiber_velocity: norm_velocity,
            muscle_torque: *evaluation.muscle_joint_forces.get(0).ok_or_else(missing)?,
            holding_torque: *holding.get(0).ok_or_else(missing)?,
            acceleration: *evaluation.derivative.get(1).ok_or_else(missing)?,
            energy: self.model.energy(state).map_err(model_error)?,
            origin: *path.points.first().ok_or_else(missing)?,
            insertion: *path.points.last().ok_or_else(missing)?,
        })
    }

    /// The arm held still at `angle` with the muscle steadily at `activation`.
    pub(super) fn held(&self, angle: f64, activation: f64) -> Result<Snapshot, LabError> {
        self.snapshot(&self.state(angle, 0.0, activation)?, activation)
    }

    /// The activation at which the muscle would just hold the arm still at
    /// the snapshot's angle, if its fibres kept their present length. Above 1
    /// the muscle is too weak; where gravity has no leverage it is zero.
    pub(super) fn activation_to_hold(&self, snapshot: &Snapshot) -> f64 {
        const TOO_WEAK: f64 = 10.0;
        if snapshot.holding_torque <= 1e-9 {
            return 0.0;
        }
        if snapshot.moment_arm <= 1e-9 || snapshot.active_factor <= 1e-9 {
            return TOO_WEAK;
        }
        let force = snapshot.holding_torque / snapshot.moment_arm;
        ((force / MAX_ISOMETRIC_FORCE - snapshot.passive_factor) / snapshot.active_factor)
            .clamp(0.0, TOO_WEAK)
    }
}

/// Why a run cannot continue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stop {
    Straight,
    MostBent,
    /// The fibres would have to move faster than the force–velocity curve covers.
    TooFast,
}

impl Stop {
    pub(super) fn sentence(self) -> &'static str {
        match self {
            Stop::Straight => {
                "The elbow is straight. The muscle's line now passes through the hinge, so its \
                 moment arm is zero and it cannot bend the elbow from here. Press Reset to start again."
            }
            Stop::MostBent => {
                "The forearm has reached 130°, the end of the range this model covers. \
                 Press Reset to start again."
            }
            Stop::TooFast => {
                "The fibres are moving faster than their maximum shortening speed, where the \
                 force–velocity curve ends. Press Reset to start again."
            }
        }
    }
}

/// The arm moving through time: its state, its clock and the work its active
/// fibres have done since the start.
pub(super) struct Run {
    pub(super) arm: Arm,
    state: DVector<f64>,
    start: Energy,
    work: f64,
    time: f64,
    /// Requested time not yet handed to the solver, in seconds.
    pending: f64,
    locked: bool,
    stop: Option<Stop>,
}

impl Run {
    /// Starts at rest at `angle` with the muscle at its resting activation.
    /// A locked elbow keeps its angle whatever the muscle does.
    pub(super) fn new(arm: Arm, angle: f64, locked: bool) -> Result<Self, LabError> {
        let state = arm.state(angle, 0.0, RESTING_ACTIVATION)?;
        let start = arm.snapshot(&state, RESTING_ACTIVATION)?.energy;
        Ok(Self {
            arm,
            state,
            start,
            work: 0.0,
            time: 0.0,
            pending: 0.0,
            locked,
            stop: None,
        })
    }

    pub(super) fn time(&self) -> f64 {
        self.time
    }

    /// True once the clock has reached `last`, to within the shortest step.
    pub(super) fn ended(&self, last: f64) -> bool {
        last - self.time <= 2.0 * SHORTEST_STEP
    }

    /// Work done by the active fibres since the start, in joules.
    pub(super) fn work(&self) -> f64 {
        self.work
    }

    pub(super) fn stop(&self) -> Option<Stop> {
        self.stop
    }

    /// Energy the model held at the start.
    pub(super) fn start_energy(&self) -> Energy {
        self.start
    }

    pub(super) fn snapshot(&self, excitation: f64) -> Result<Snapshot, LabError> {
        self.arm.snapshot(&self.state, excitation)
    }

    /// The state and accumulated fibre work after `seconds` more, without
    /// committing to them.
    fn ahead(&self, seconds: f64, excitation: f64) -> Result<DVector<f64>, LabError> {
        let n = self.state.len();
        let mut start = DVector::zeros(n + 1);
        start.rows_mut(0, n).copy_from(&self.state);
        if let Some(slot) = start.get_mut(n) {
            *slot = self.work;
        }
        if seconds < SHORTEST_STEP {
            return Ok(start);
        }
        let model = &self.arm.model;
        let locked = self.locked;
        let mut derivative = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, ModelError> {
            let mut state = y.rows(0, n).into_owned();
            // A trial point of the solver may step a hair outside 0–1.
            if let Some(activation) = state.get_mut(2) {
                *activation = activation.clamp(0.1 * RESTING_ACTIVATION, 1.0);
            }
            let evaluation = model.evaluate(&state, &[excitation])?;
            let mut rate = DVector::zeros(n + 1);
            rate.rows_mut(0, n).copy_from(&evaluation.derivative);
            if locked {
                for index in 0..2 {
                    if let Some(slot) = rate.get_mut(index) {
                        *slot = 0.0;
                    }
                }
            }
            if let Some(slot) = rate.get_mut(n) {
                *slot = evaluation.active_power;
            }
            Ok(rate)
        };
        let tolerance = Tolerance {
            absolute: 1e-9,
            relative: 1e-9,
        };
        // Nothing in the model depends on the clock itself, so each stretch
        // of time is integrated from zero.
        dopri5(
            &mut derivative,
            0.0,
            seconds,
            &start,
            tolerance,
            &mut |_, _| {},
        )
        .map_err(model_error)
    }

    fn outside(angle: f64) -> Option<Stop> {
        if angle <= STRAIGHT {
            Some(Stop::Straight)
        } else if angle >= MOST_BENT {
            Some(Stop::MostBent)
        } else {
            None
        }
    }

    /// Advances by `seconds`, or up to the moment the elbow reaches either
    /// end of its range, where the run stops. Returns the time by which the
    /// clock moved.
    pub(super) fn advance(&mut self, seconds: f64, excitation: f64) -> Result<f64, LabError> {
        if self.stop.is_some() || seconds <= 0.0 {
            return Ok(0.0);
        }
        self.pending += seconds;
        if self.pending < SHORTEST_STEP {
            return Ok(0.0);
        }
        let seconds = std::mem::take(&mut self.pending);
        let angle_of = |y: &DVector<f64>| y.get(0).copied().unwrap_or(f64::NAN);
        let mut end = self.ahead(seconds, excitation)?;
        let mut taken = seconds;
        // A locked elbow stays where it was put, wherever that is.
        let arrived = if self.locked {
            None
        } else {
            Self::outside(angle_of(&end))
        };
        if let Some(stop) = arrived {
            // Find the moment of arrival by halving the interval.
            let (mut inside, mut outside) = (0.0, seconds);
            for _ in 0..50 {
                let middle = 0.5 * (inside + outside);
                let trial = self.ahead(middle, excitation)?;
                if Self::outside(angle_of(&trial)).is_some() {
                    outside = middle;
                    end = trial;
                } else {
                    inside = middle;
                }
            }
            taken = outside;
            self.stop = Some(stop);
        }
        let n = self.state.len();
        self.state.copy_from(&end.rows(0, n));
        self.work = end.get(n).copied().unwrap_or(f64::NAN);
        self.time += taken;
        if self.snapshot(excitation)?.norm_fiber_velocity.abs() > 1.0 {
            self.stop = Some(Stop::TooFast);
        }
        Ok(taken)
    }
}

fn point(v: &Vector3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}

pub(super) fn label(at: Vector3<f64>, text: impl Into<String>) -> Item {
    Item::Label {
        at: point(&at),
        text: text.into(),
    }
}

pub(super) fn line(points: &[Vector3<f64>], role: Role) -> Item {
    Item::Line {
        points: points.iter().map(point).collect(),
        role,
    }
}

pub(super) fn bar(from: Vector3<f64>, to: Vector3<f64>, radius: f64, role: Role) -> Item {
    Item::Capsule {
        from: point(&from),
        to: point(&to),
        radius,
        role,
    }
}

pub(super) fn ball(center: Vector3<f64>, radius: f64, role: Role) -> Item {
    Item::Sphere {
        center: point(&center),
        radius,
        role,
    }
}

pub(super) fn arrow(
    from: Vector3<f64>,
    to: Vector3<f64>,
    role: Role,
    text: impl Into<String>,
) -> Item {
    Item::Arrow {
        from: point(&from),
        to: point(&to),
        role,
        label: text.into(),
    }
}

/// A length in centimetres for a scene label.
pub(super) fn centimetres(metres: f64) -> String {
    format!("{:.2} cm", 100.0 * metres)
}

/// A ruler from `from` along the unit direction `along`, with a tick every
/// centimetre and a number every `major` ticks, counting from zero at `from`.
/// Ticks and numbers are on the side `across` points to. The viewers' own
/// ruler ([`crate::view::Item::Ruler`]) numbers a slanted ruler on its lower
/// side; this one lets the lab keep the numbers clear of the arm.
pub(super) fn centimetre_ruler(
    from: Vector3<f64>,
    along: Vector3<f64>,
    across: Vector3<f64>,
    ticks: u32,
    major: u32,
) -> Vec<Item> {
    let mut comb = Vec::new();
    let mut items = Vec::new();
    for index in 0..=ticks {
        let at = from + along * (RULER_TICK * f64::from(index));
        let numbered = major > 0 && index % major == 0;
        let reach = across * if numbered { 0.012 } else { 0.006 };
        comb.extend([at, at + reach, at]);
        if numbered {
            items.push(label(at + across * 0.034, format!("{index} cm")));
        }
    }
    items.insert(0, line(&comb, Role::Guide));
    items
}

/// Which annotations [`arm_items`] adds to the bones and the muscle.
#[derive(Clone, Copy)]
pub(super) struct Show {
    /// The ruler along the muscle and the moment arm with its right angle.
    pub(super) measures: bool,
    /// The held load, when there is one.
    pub(super) load: bool,
}

/// Direction of the forearm, from elbow to hand, at an elbow angle.
pub(super) fn forearm_direction(angle: f64) -> Vector3<f64> {
    Vector3::new(angle.sin(), -angle.cos(), 0.0)
}

/// Where to centre a label of half-width `half_width` (in scene metres) so
/// that it sits on the underside of the forearm, clear of the point `at`
/// on the forearm by `gap`. The forearm never sweeps through its underside,
/// so labels placed there do not cross the muscle.
pub(super) fn under_forearm(
    angle: f64,
    at: Vector3<f64>,
    gap: f64,
    half_width: f64,
) -> Vector3<f64> {
    let under = Vector3::new(-angle.cos(), -angle.sin(), 0.0);
    at + under * (gap + half_width * under.x.abs())
}

/// The arm in one state: bones, hinge, muscle with its fibres and tendon,
/// the elbow angle, the muscle's pull and, if asked for, its measurements.
/// Labels of the muscle's parts stand in a column to the left, each at the
/// height of the part it names.
pub(super) fn arm_items(arm: &Arm, snapshot: &Snapshot, show: Show) -> Vec<Item> {
    let elbow = Vector3::zeros();
    let forearm = forearm_direction(snapshot.angle);
    let hand_end = forearm * (arm.forearm_length + arm.hand_length);
    let (origin, insertion) = (snapshot.origin, snapshot.insertion);
    let along = (insertion - origin) / snapshot.length.max(f64::MIN_POSITIVE);
    // Perpendicular to the muscle, pointing away from the forearm's side.
    let behind = Vector3::new(along.y, -along.x, 0.0);
    let front = Vector3::new(0.0, 0.0, FRONT);
    // The ruler stands this far behind the muscle, clear of the upper arm.
    let ruler_gap = 0.07;
    let column = if show.measures { -0.29 } else { -0.15 };
    let beside = |height: f64| Vector3::new(column, height, 0.0);

    let mut items = vec![
        bar(elbow, origin, 0.011, Role::Bone),
        bar(elbow, hand_end, 0.010, Role::Bone),
        ball(elbow, 0.016, Role::Cartilage),
        label(origin + Vector3::new(0.0, 0.035, 0.0), "upper arm (fixed)"),
        label(
            under_forearm(snapshot.angle, forearm * 0.26, 0.03, 0.17),
            format!("forearm and hand {:.2} kg", arm.forearm_mass),
        ),
        // The straight-arm line the elbow angle is measured from.
        line(&[elbow, Vector3::new(0.0, -0.13, 0.0)], Role::Guide),
        Item::Arc {
            center: [0.0; 3],
            start: [0.0, -1.0, 0.0],
            axis: [0.0, 0.0, 1.0],
            angle: snapshot.angle,
            radius: 0.075,
            label: format!("{:.0}°", snapshot.angle.to_degrees()),
        },
    ];

    // Fibres in the middle, half of the tendon at each end.
    let half_tendon = 0.5 * snapshot.muscle.tendon_length;
    let upper = origin + along * half_tendon;
    let lower = insertion - along * half_tendon;
    items.push(bar(origin, upper, 0.0045, Role::Tendon));
    items.push(bar(upper, lower, 0.013, Role::Muscle));
    items.push(bar(lower, insertion, 0.0045, Role::Tendon));
    items.push(label(
        beside(0.5 * (origin.y + upper.y)),
        format!("tendon {}", centimetres(snapshot.muscle.tendon_length)),
    ));
    items.push(label(
        beside(0.5 * (upper.y + lower.y)),
        format!("fibres {}", centimetres(snapshot.muscle.fiber_length)),
    ));

    let pull = snapshot.muscle.tendon_force;
    if pull > 0.5 {
        let from = insertion - behind * 0.016 + front;
        items.push(arrow(
            from,
            from - along * (FORCE_SCALE * pull),
            Role::Force,
            "",
        ));
    }
    items.push(label(
        beside(insertion.y + 0.055),
        format!("muscle pull {pull:.0} N"),
    ));

    if show.load && arm.load > 0.0 {
        let at = forearm * arm.load_distance;
        let radius = 0.022 * arm.load.cbrt();
        items.push(ball(at, radius, Role::Load));
        items.push(label(
            under_forearm(snapshot.angle, at, radius + 0.055, 0.08),
            format!("load {:.1} kg", arm.load),
        ));
    }

    if show.measures {
        // Ruler behind the muscle, zero at the origin.
        let gap = behind * ruler_gap;
        items.extend(centimetre_ruler(origin + gap, along, behind, 42, 10));
        items.push(line(
            &[insertion, insertion + gap + behind * 0.012],
            Role::Accent,
        ));
        items.push(label(
            beside(insertion.y),
            format!("muscle {}", centimetres(snapshot.length)),
        ));
        // The moment arm: from the elbow square onto the muscle's line.
        let foot = origin + along * (elbow - origin).dot(&along);
        let reach = (foot - elbow).norm();
        if reach > 1e-6 {
            let across = (foot - elbow) / reach;
            items.push(bar(elbow + front, foot + front, 0.0022, Role::Accent));
            if (foot - origin).dot(&along) > snapshot.length {
                // The foot lies past the insertion, on the line continued.
                items.push(line(&[insertion + front, foot + front], Role::Guide));
            }
            let corner = 0.008_f64.min(0.4 * reach);
            items.push(line(
                &[
                    foot - across * corner + front,
                    foot - across * corner - along * corner + front,
                    foot - along * corner + front,
                ],
                Role::Accent,
            ));
            let mut comb = Vec::new();
            for index in 0..=(reach / RULER_TICK).floor() as u32 {
                let at = elbow + across * (RULER_TICK * f64::from(index)) + front;
                comb.extend([at, at + along * 0.005, at]);
            }
            items.push(line(&comb, Role::Accent));
        }
        items.push(label(
            beside(insertion.y - 0.05),
            format!(
                "moment arm {}",
                centimetres(snapshot.perpendicular_distance())
            ),
        ));
    }
    items
}
