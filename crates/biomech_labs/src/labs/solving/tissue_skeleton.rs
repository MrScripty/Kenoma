//! A forearm on a hinge, turned by a block of muscle fastened between it and
//! a fixed upper bone: the skeleton and the tissue advanced through time
//! together, one tissue solve per step, with the account of work.
//!
//! Everything that moves is the simulator's: the skeleton is a
//! `biomech::multibody::Multibody`, the block a `biomech::tissue::coupled`
//! body, and each step is `biomech::tissue::motion::Drive::step`. The lab
//! sets the problem up, keeps the account and draws it.

use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::tissue::attached::Attachment;
use biomech::tissue::coupled::{
    CoupledError, CoupledTissue, CouplingSettings, TissueBody, TissueShape,
};
use biomech::tissue::fibre::MuscleFibre;
use biomech::tissue::material::FibreLaw;
use biomech::tissue::motion::{Drive, Motion};
use biomech::tissue::outer_faces::{edges, outer_faces, triangles};
use biomech::tissue::rate::RateMuscleFibre;
use biomech::tissue::solid::{Element, Material, NewtonOptions, Solid};
use nalgebra::{DVector, Matrix3, Vector3};

use super::{failed_frame, label, line, plot_spec, readout, series, source, sphere, Presses};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Readout, Role, SeriesKind};
use crate::{Lab, LabError};

/// Greatest active stress of the fibres, in pascals (source `blemker2005`, Table 2).
const PEAK_STRESS: f64 = 3.0e5;
/// Shear modulus of the ground substance, in pascals: relaxed muscle, as in
/// the part on tissue (source `eby2015`, Table 1, rounded).
const SHEAR_MODULUS: f64 = 5.0e3;
/// Bulk modulus of the tissue, in pascals (source `blemker2005`, Table 2).
const BULK_MODULUS: f64 = 1.0e7;
/// Fibre length in the block's reference shape over optimal length: below
/// 1, so that the fibres stay on the rising side of the force–length curve
/// while the hinge bends.
const REFERENCE_NORM_LENGTH: f64 = 0.95;
const PASSIVE_STRAIN_AT_PEAK: f64 = 0.6;
/// Maximum shortening velocity, in optimal lengths per second (source
/// `thelen2003`, Table 1).
const MAX_VELOCITY: f64 = 10.0;
/// The stiff end layers that stand in for tendon: they spread the pull of
/// the line of nodes that holds each end over the block's cross-section.
const CAP_SHEAR_MODULUS: f64 = 5.0e6;
const CAP_BULK_MODULUS: f64 = 5.0e8;

/// Side of the block's square cross-section, in metres, and its bricks
/// across it along x (in the plane of motion; an even number, so that a line
/// of nodes runs down the middle) and along z.
const SIDE: f64 = 0.012;
const ACROSS: [usize; 2] = [2, 1];
/// The block's axis runs this far in front of the hinge, in metres.
const FORWARD: f64 = 0.03;
/// The block runs from this height on the upper bone down to this depth on
/// the forearm (the forearm hanging straight down), in metres.
const TOP: f64 = 0.20;
const BOTTOM: f64 = -0.04;
/// Thickness of each end layer, and number of bricks in the belly between.
const CAP: f64 = 0.006;
const BELLY_BRICKS: usize = 6;

/// The forearm: mass, distance of its centre of mass from the hinge,
/// rotational inertia about that centre and drawn length.
const MASS: f64 = 1.5;
const CENTRE: f64 = 0.15;
const INERTIA_ABOUT_CENTRE: f64 = 0.005;
const FOREARM_LENGTH: f64 = 0.30;
const UPPER_LENGTH: f64 = 0.26;
const GRAVITY: f64 = 9.81;

/// Activation of the block while it is brought to the starting pose, which
/// keeps it taut (a slack block has no definite shape).
const RESTING: f64 = 0.05;
/// The forearm starts at rest at this angle from hanging straight down, in radians.
const START_ANGLE: f64 = 0.2;
/// Steps of this many seconds bring the block from its reference shape to
/// the starting pose and activation.
const APPROACH_STEPS: usize = 4;
const APPROACH_STEP: f64 = 0.02;
/// Turn between the angles at which the tissue is held still for the
/// torque–angle curve, in radians, and how far the curve reaches each way.
const CURVE_TURN: f64 = 0.1;
const CURVE_BELOW: f64 = 0.2;
const CURVE_ABOVE: f64 = 0.6;
/// Turn, in radians, and time, in seconds, by which the joint's stiffness and
/// damping are measured about the balance.
const PROBE_TURN: f64 = 0.01;
const PROBE_TIME: f64 = 0.1;

/// The time steps on offer, in seconds.
const TIME_STEPS: [f64; 10] = [
    0.001, 0.002, 0.004, 0.008, 0.016, 0.032, 0.064, 0.128, 0.256, 0.32,
];
const TIME_STEP_NAMES: [&str; 10] = [
    "1 ms", "2 ms", "4 ms", "8 ms", "16 ms", "32 ms", "64 ms", "128 ms", "256 ms", "320 ms",
];
const DEFAULT_TIME_STEP: usize = 3;
/// Length of a run, in seconds of simulated time.
const DURATION: f64 = 2.048;
/// A forearm further than this from its starting angle, in radians, has
/// left the swing the lab is about, and the run stops.
const THROWN: f64 = 1.2;
/// Real seconds per press of Step, which takes one time step.
const PRESS_SECONDS: f64 = 0.1;

/// The forearm's rotational inertia about the hinge, in kg·m².
fn inertia_about_hinge() -> f64 {
    INERTIA_ABOUT_CENTRE + MASS * CENTRE * CENTRE
}

/// The moment of the forearm's weight about the hinge at angle `angle`, in
/// N·m: negative, back toward hanging straight down.
fn weight_moment(angle: f64) -> f64 {
    -MASS * GRAVITY * CENTRE * angle.sin()
}

fn model_error(error: impl std::fmt::Display) -> LabError {
    LabError::Model(error.to_string())
}

fn pose(angle: f64) -> DVector<f64> {
    DVector::from_element(1, angle)
}

/// A fixed upper bone, and a forearm on a hinge about z through the origin
/// that hangs straight down (along −y) at angle zero.
fn skeleton() -> Result<Multibody, LabError> {
    let link = |name: &str, parent, joint| LinkSpec {
        name: name.into(),
        parent,
        joint,
        rotation_in_parent: Matrix3::identity(),
        origin_in_parent: Vector3::zeros(),
        mass: MASS,
        com: Vector3::new(0.0, -CENTRE, 0.0),
        inertia_about_com: Matrix3::identity() * INERTIA_ABOUT_CENTRE,
    };
    Multibody::new(
        &[
            link("upper", None, Joint::Fixed),
            link("forearm", Some(0), Joint::Revolute { axis: Vector3::z() }),
        ],
        Vector3::new(0.0, -GRAVITY, 0.0),
    )
    .map_err(model_error)
}

/// Heights of the block's layers of nodes, from the bottom up.
fn layer_heights() -> Vec<f64> {
    let belly = (TOP - CAP) - (BOTTOM + CAP);
    let mut heights = vec![BOTTOM];
    for brick in 0..=BELLY_BRICKS {
        heights.push(BOTTOM + CAP + belly * brick as f64 / BELLY_BRICKS as f64);
    }
    heights.push(TOP);
    heights
}

/// The fibres of the belly: the one-dimensional muscle's curves, with the
/// force–velocity factor of each point's own stretch rate.
fn fibre_law() -> RateMuscleFibre {
    RateMuscleFibre {
        fibre: MuscleFibre {
            peak_stress: PEAK_STRESS,
            reference_norm_length: REFERENCE_NORM_LENGTH,
            passive_strain_at_peak: PASSIVE_STRAIN_AT_PEAK,
            velocity_multiplier: 1.0,
        },
        max_shortening_velocity: MAX_VELOCITY,
    }
}

/// The block and how it is fastened. Each end is bound along one line of
/// nodes parallel to the hinge axis, so that it is pinned to its bone and
/// can turn about the pin.
struct BlockBody {
    body: TissueBody,
    /// Corner nodes of each brick.
    bricks: Vec<[usize; 8]>,
    /// Whether each brick is muscle (not an end layer).
    muscle: Vec<bool>,
    /// Reference volume that each sample point of a belly brick stands for,
    /// in cubic metres: an eighth of the brick, for the two-point rule on a
    /// rectangular brick.
    point_volume: f64,
}

fn block() -> Result<BlockBody, LabError> {
    let heights = layer_heights();
    let layers = heights.len();
    let [nx, nz] = ACROSS;
    let node = |i: usize, j: usize, k: usize| i + (nx + 1) * (j + layers * k);
    let mut reference = Vec::with_capacity((nx + 1) * layers * (nz + 1));
    let across = |index: usize, count: usize| SIDE * (index as f64 / count as f64 - 0.5);
    for k in 0..=nz {
        for &y in &heights {
            for i in 0..=nx {
                reference.push(Vector3::new(FORWARD + across(i, nx), y, across(k, nz)));
            }
        }
    }
    let mut elements = Vec::new();
    let mut muscle = Vec::new();
    for k in 0..nz {
        for j in 0..layers - 1 {
            for i in 0..nx {
                let mut nodes = [0; 8];
                for (corner, slot) in nodes.iter_mut().enumerate() {
                    *slot = node(
                        i + (corner & 1),
                        j + ((corner >> 1) & 1),
                        k + ((corner >> 2) & 1),
                    );
                }
                let end = j == 0 || j == layers - 2;
                elements.push(Element {
                    nodes,
                    material: usize::from(end),
                    fibre: Vector3::y(),
                    activation_group: 0,
                    fill: 1.0,
                });
                muscle.push(!end);
            }
        }
    }
    let bricks = elements.iter().map(|element| element.nodes).collect();
    let materials = vec![
        Material {
            shear_modulus: SHEAR_MODULUS,
            bulk_modulus: BULK_MODULUS,
            fibre_law: Some(Box::new(fibre_law())),
        },
        Material {
            shear_modulus: CAP_SHEAR_MODULUS,
            bulk_modulus: CAP_BULK_MODULUS,
            fibre_law: None,
        },
    ];
    let solid = Solid::new(reference.clone(), elements, materials).map_err(model_error)?;
    // Both link frames coincide with the world when the forearm hangs straight.
    let mut attachments = Vec::new();
    for k in 0..=nz {
        for (j, link) in [(0, 1), (layers - 1, 0)] {
            let index = node(nx / 2, j, k);
            attachments.push(Attachment {
                node: index,
                link,
                location: reference[index],
            });
        }
    }
    let brick_height = heights[2] - heights[1];
    let point_volume = SIDE * SIDE / (nx * nz) as f64 * brick_height / 8.0;
    Ok(BlockBody {
        body: TissueBody {
            solid,
            attachments,
            touch: None,
            start: reference,
        },
        bricks,
        muscle,
        point_volume,
    })
}

fn settings() -> CouplingSettings {
    CouplingSettings {
        newton: NewtonOptions {
            force_tolerance: 1e-5,
            max_iterations: 200,
            linear_tolerance: 1e-10,
            max_linear_iterations: 20_000,
        },
        // Nothing here touches anything.
        obstacle_stiffness: 0.0,
        body_stiffness: 0.0,
        tie_stiffness: 0.0,
        max_halvings: 4,
    }
}

/// Fibre stretch at every sample point of every brick, and the active part
/// of the fibre stress there (zero in the end layers), in pascals.
#[derive(Clone)]
struct Fibres {
    stretches: Vec<[f64; 8]>,
    active: Vec<[f64; 8]>,
}

/// The running account of work, in joules, from the start of the run.
#[derive(Clone, Copy, Default)]
struct Account {
    /// Work of the tissue's moment on the forearm.
    on_forearm: f64,
    /// Work delivered by the active fibres.
    fibres: f64,
    /// Gain in the forearm's kinetic and gravitational energy.
    forearm_gain: f64,
    /// Gain in the energy stored in the tissue's passive structures.
    stored_gain: f64,
}

/// One instant of a run, kept for the plots.
#[derive(Clone, Copy)]
struct Sample {
    time: f64,
    angle: f64,
    moment: f64,
    account: Account,
}

/// The joint about the angle at which the tissue held still balances the weight.
#[derive(Clone, Copy)]
struct Balance {
    /// The angle, in radians.
    angle: f64,
    /// Fall of the moment on the forearm, weight and tissue held still
    /// together, for each radian it turns beyond the balance, in N·m/rad.
    stiffness: f64,
    /// Fall of the tissue's moment for each radian per second at which the
    /// joint turns, in N·m·s/rad.
    damping: f64,
}

impl Balance {
    /// Angle at time `time` of a forearm let go from rest at `from` if the
    /// moment on it were exactly the stiffness and damping about the
    /// balance: the swing of a spring and damper, `I q̈ + c q̇ + k (q − q_b) = 0`.
    fn swing(&self, from: f64, time: f64) -> f64 {
        let inertia = inertia_about_hinge();
        let decay = self.damping / (2.0 * inertia);
        let frequency = (self.stiffness / inertia - decay * decay).max(0.0).sqrt();
        if frequency == 0.0 {
            return self.angle;
        }
        let (sin, cos) = (frequency * time).sin_cos();
        self.angle + (from - self.angle) * (-decay * time).exp() * (cos + decay / frequency * sin)
    }
}

/// The state a run starts from, kept so that a new time step can start the
/// same run again without bringing the block to the pose a second time.
#[derive(Clone)]
struct Start {
    shape: TissueShape,
    motion: Motion,
    fibres: Fibres,
    forearm_energy: f64,
    stored_energy: f64,
    /// The tissue held still at a range of angles: angle and moment.
    held_still: Vec<[f64; 2]>,
    /// Where the moment of the tissue held still equals the weight's.
    balance: Option<Balance>,
    activation: f64,
}

pub(crate) struct TissueSkeletonLab {
    panel: Panel,
    presses: Presses,
    skeleton: Multibody,
    tissue: CoupledTissue,
    muscle: Vec<bool>,
    faces: Vec<[u32; 3]>,
    brick_edges: Vec<[usize; 2]>,
    point_volume: f64,
    law: RateMuscleFibre,
    start: Option<Start>,
    motion: Option<Motion>,
    fibres: Option<Fibres>,
    account: Account,
    /// Newton steps of the last tissue solve and of the whole run.
    last_iterations: usize,
    iterations: usize,
    samples: Vec<Sample>,
    failure: Option<String>,
}

impl TissueSkeletonLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice("step", "Time step", &TIME_STEP_NAMES, DEFAULT_TIME_STEP)
            .range("activation", "Activation", "", (0.3, 0.8, 0.1), 0.5, true);
        let built = block()?;
        let faces: Vec<[usize; 4]> = outer_faces(&built.bricks);
        let mut lab = Self {
            panel,
            presses: Presses::every(PRESS_SECONDS),
            skeleton: skeleton()?,
            tissue: CoupledTissue::new(vec![built.body], Vec::new(), &[], &[], settings())
                .map_err(model_error)?,
            muscle: built.muscle,
            faces: triangles(&faces)
                .into_iter()
                .map(|triangle| triangle.map(|node| node as u32))
                .collect(),
            brick_edges: edges(&faces),
            point_volume: built.point_volume,
            law: fibre_law(),
            start: None,
            motion: None,
            fibres: None,
            account: Account::default(),
            last_iterations: 0,
            iterations: 0,
            samples: Vec::new(),
            failure: None,
        };
        lab.restart();
        match lab.failure.take() {
            Some(reason) => Err(LabError::Model(reason)),
            None => Ok(lab),
        }
    }

    fn time_step(&self) -> f64 {
        let index = self.panel.get("step") as usize;
        TIME_STEPS
            .get(index)
            .copied()
            .unwrap_or(TIME_STEPS[DEFAULT_TIME_STEP])
    }

    fn activation(&self) -> f64 {
        self.panel.get("activation")
    }

    fn drive<'a>(skeleton: &'a Multibody, damping: &'a DVector<f64>) -> Drive<'a> {
        Drive { skeleton, damping }
    }

    /// The fibres' stretches in the tissue's present shape, and their active
    /// stress: held still when `over` is `None`, otherwise at the end of a
    /// step of the given length from the stretches `over` holds.
    fn fibres(&self, over: Option<(&Fibres, f64)>) -> Result<Fibres, LabError> {
        let body = self
            .tissue
            .body(0)
            .ok_or_else(|| LabError::Model("the block is missing".into()))?;
        // The step length only labels the record; the stretches are those of
        // the present shape.
        let history = body
            .solid
            .fibre_history(self.tissue.positions(0), 1.0)
            .map_err(model_error)?;
        let stretches = history.stretches().to_vec();
        let activation = self.activation();
        let active = stretches
            .iter()
            .enumerate()
            .map(|(brick, points)| {
                let mut stress = [0.0; 8];
                if !self.muscle.get(brick).copied().unwrap_or(false) {
                    return stress;
                }
                for (point, value) in stress.iter_mut().enumerate() {
                    let stretch = points[point];
                    let at = |activation: f64| match over {
                        Some((earlier, step)) => {
                            self.law
                                .response_over_step(
                                    stretch,
                                    activation,
                                    earlier.stretches[brick][point],
                                    step,
                                )
                                .stress
                        }
                        None => self.law.response(stretch, activation).stress,
                    };
                    *value = at(activation) - at(0.0);
                }
                stress
            })
            .collect();
        Ok(Fibres { stretches, active })
    }

    /// Work the active fibres delivered between `before` and `now`, in
    /// joules: at every sample point, the mean active stress over the step
    /// times the shortening, times the volume the point stands for.
    fn fibre_work(&self, before: &Fibres, now: &Fibres) -> f64 {
        let mut work = 0.0;
        for (brick, (was, is)) in before.stretches.iter().zip(&now.stretches).enumerate() {
            for point in 0..8 {
                let stress = 0.5 * (before.active[brick][point] + now.active[brick][point]);
                work += stress * (was[point] - is[point]) * self.point_volume;
            }
        }
        work
    }

    fn forearm_energy(&self, motion: &Motion) -> Result<f64, LabError> {
        let kinetic = self
            .skeleton
            .kinetic_energy(&motion.q, &motion.qd)
            .map_err(model_error)?;
        let potential = self
            .skeleton
            .potential_energy(&motion.q)
            .map_err(model_error)?;
        Ok(kinetic + potential)
    }

    fn stored_energy(&self, angle: f64) -> Result<f64, LabError> {
        self.tissue
            .passive_energy(&self.skeleton, &pose(angle))
            .map_err(model_error)
    }

    /// Brings the block from its reference shape to the starting pose at the
    /// chosen activation, holds it still there, and measures the moment of
    /// the tissue held still at angles round the start.
    fn prepare(&mut self) -> Result<Start, LabError> {
        let activation = self.activation();
        let mut tissue = CoupledTissue::new(vec![block()?.body], Vec::new(), &[], &[], settings())
            .map_err(model_error)?;
        for step in 1..=APPROACH_STEPS {
            let share = step as f64 / APPROACH_STEPS as f64;
            tissue
                .step(
                    &self.skeleton,
                    &pose(START_ANGLE * share),
                    &[vec![RESTING + (activation - RESTING) * share]],
                    APPROACH_STEP,
                )
                .map_err(model_error)?;
        }
        // The same activation for a few more steps, so that the fibres come
        // to rest before they are held still.
        for _ in 0..2 {
            tissue
                .step(
                    &self.skeleton,
                    &pose(START_ANGLE),
                    &[vec![activation]],
                    APPROACH_STEP,
                )
                .map_err(model_error)?;
        }
        let damping = DVector::zeros(1);
        let motion = Self::drive(&self.skeleton, &damping)
            .begin(
                &mut tissue,
                pose(START_ANGLE),
                DVector::zeros(1),
                &[vec![activation]],
            )
            .map_err(model_error)?;
        let shape = tissue.shape();
        self.tissue = tissue;

        // The tissue held still, a little at a time, below and above the start.
        let mut held_still = vec![[START_ANGLE, motion.load.joint_forces[0]]];
        let mut shapes = vec![(START_ANGLE, shape.clone())];
        let turns = |reach: f64| (reach / CURVE_TURN).round() as usize;
        for (direction, count) in [(-1.0, turns(CURVE_BELOW)), (1.0, turns(CURVE_ABOVE))] {
            self.tissue.set_shape(&shape).map_err(model_error)?;
            for turn in 1..=count {
                let angle = START_ANGLE + direction * CURVE_TURN * turn as f64;
                let load = self
                    .tissue
                    .hold(&self.skeleton, &pose(angle), &[vec![activation]])
                    .map_err(model_error)?;
                held_still.push([angle, load.joint_forces[0]]);
                shapes.push((angle, self.tissue.shape()));
            }
        }
        held_still.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let balance = self.balance(&held_still, &shapes, activation)?;
        self.tissue.set_shape(&shape).map_err(model_error)?;

        let fibres = self.fibres(None)?;
        let forearm_energy = self.forearm_energy(&motion)?;
        let stored_energy = self.stored_energy(START_ANGLE)?;
        Ok(Start {
            shape,
            motion,
            fibres,
            forearm_energy,
            stored_energy,
            held_still,
            balance,
            activation,
        })
    }

    /// Where the tissue held still balances the weight, and how the joint
    /// behaves about that angle: its stiffness with the fibres held still,
    /// and the damping the fibres' speed adds. `None` when the tissue held
    /// still and the weight do not balance within the curve.
    fn balance(
        &mut self,
        held_still: &[[f64; 2]],
        shapes: &[(f64, TissueShape)],
        activation: f64,
    ) -> Result<Option<Balance>, LabError> {
        let surplus = |[angle, moment]: [f64; 2]| moment + weight_moment(angle);
        let Some(first_guess) = held_still.windows(2).find_map(|pair| {
            let (low, high) = (surplus(pair[0]), surplus(pair[1]));
            (low.signum() != high.signum())
                .then(|| pair[0][0] + (pair[1][0] - pair[0][0]) * low / (low - high))
        }) else {
            return Ok(None);
        };
        let nearest = shapes
            .iter()
            .min_by(|a, b| {
                (a.0 - first_guess)
                    .abs()
                    .total_cmp(&(b.0 - first_guess).abs())
            })
            .map(|(_, shape)| shape.clone())
            .ok_or_else(|| LabError::Model("no held shape to start from".into()))?;
        let activations = [vec![activation]];
        let hold_at = |lab: &mut Self, from: &TissueShape, angle: f64| -> Result<f64, LabError> {
            lab.tissue.set_shape(from).map_err(model_error)?;
            let load = lab
                .tissue
                .hold(&lab.skeleton, &pose(angle), &activations)
                .map_err(model_error)?;
            Ok(load.joint_forces[0])
        };
        let at_guess = hold_at(self, &nearest, first_guess)?;
        let there = self.tissue.shape();
        let above = hold_at(self, &there, first_guess + PROBE_TURN)?;
        let below = hold_at(self, &there, first_guess - PROBE_TURN)?;
        let slope = (above - below) / (2.0 * PROBE_TURN);
        let stiffness = MASS * GRAVITY * CENTRE * first_guess.cos() - slope;
        // One Newton step from the first guess, with the slope just found.
        let angle = first_guess + surplus([first_guess, at_guess]) / stiffness;
        // The same turn, taken in a time step instead of held still: the
        // moment falls short by the damping times the speed.
        self.tissue.set_shape(&there).map_err(model_error)?;
        let moving = self
            .tissue
            .step(
                &self.skeleton,
                &pose(first_guess + PROBE_TURN),
                &activations,
                PROBE_TIME,
            )
            .map_err(model_error)?
            .joint_forces[0];
        let damping = (above - moving) * PROBE_TIME / PROBE_TURN;
        Ok(Some(Balance {
            angle,
            stiffness,
            damping,
        }))
    }

    /// Starts the run again from the starting state, preparing that state
    /// first when the activation has changed.
    fn restart(&mut self) {
        self.presses.clear();
        self.failure = None;
        self.samples.clear();
        self.account = Account::default();
        self.last_iterations = 0;
        self.iterations = 0;
        let needed = self
            .start
            .as_ref()
            .is_none_or(|start| start.activation != self.activation());
        if needed {
            match self.prepare() {
                Ok(start) => self.start = Some(start),
                Err(error) => {
                    self.start = None;
                    self.motion = None;
                    self.failure = Some(error.to_string());
                    return;
                }
            }
        }
        let Some(start) = self.start.clone() else {
            return;
        };
        if let Err(error) = self.tissue.set_shape(&start.shape) {
            self.failure = Some(error.to_string());
            return;
        }
        self.samples.push(Sample {
            time: 0.0,
            angle: start.motion.q[0],
            moment: start.motion.load.joint_forces[0],
            account: self.account,
        });
        self.motion = Some(start.motion);
        self.fibres = Some(start.fibres);
    }

    fn steps_taken(&self) -> usize {
        self.samples.len().saturating_sub(1)
    }

    fn total_steps(&self) -> usize {
        (DURATION / self.time_step()).round() as usize
    }

    fn finished(&self) -> bool {
        self.failure.is_some() || self.steps_taken() >= self.total_steps()
    }

    /// One step of skeleton and tissue together, and the account brought up to date.
    fn step_once(&mut self) -> Result<(), LabError> {
        let time_step = self.time_step();
        let (Some(mut motion), Some(before), Some(start)) = (
            self.motion.clone(),
            self.fibres.clone(),
            self.start.as_ref(),
        ) else {
            return Err(LabError::Model("the run has no starting state".into()));
        };
        let (start_forearm, start_stored) = (start.forearm_energy, start.stored_energy);
        let damping = DVector::zeros(1);
        let activations = [vec![self.activation()]];
        let work = Self::drive(&self.skeleton, &damping)
            .step(&mut self.tissue, &mut motion, &activations, time_step)
            .map_err(|error: CoupledError| model_error(error))?;
        let now = self.fibres(Some((&before, time_step)))?;
        self.account.on_forearm += work.tissue;
        self.account.fibres += self.fibre_work(&before, &now);
        self.account.forearm_gain = self.forearm_energy(&motion)? - start_forearm;
        self.account.stored_gain = self.stored_energy(motion.q[0])? - start_stored;
        self.last_iterations = motion
            .load
            .bodies
            .first()
            .map_or(0, |body| body.solve.iterations);
        self.iterations += self.last_iterations;
        self.samples.push(Sample {
            time: motion.time,
            angle: motion.q[0],
            moment: motion.load.joint_forces[0],
            account: self.account,
        });
        if !motion.q[0].is_finite() || (motion.q[0] - START_ANGLE).abs() > THROWN {
            self.failure = Some(format!(
                "the forearm has been thrown more than {THROWN} rad from where it started"
            ));
        }
        self.motion = Some(motion);
        self.fibres = Some(now);
        Ok(())
    }

    /// Where the tissue pulls on the forearm: the middle of the line of
    /// nodes that holds its lower end.
    fn insertion(&self) -> Vector3<f64> {
        let x = self.tissue.positions(0);
        let pins: Vec<Vector3<f64>> = self
            .tissue
            .body(0)
            .map(|body| {
                body.attachments
                    .iter()
                    .filter(|attachment| attachment.link == 1)
                    .filter_map(|attachment| x.get(attachment.node).copied())
                    .collect()
            })
            .unwrap_or_default();
        pins.iter().sum::<Vector3<f64>>() / pins.len().max(1) as f64
    }

    fn scene(&self, motion: &Motion) -> Vec<Item> {
        let angle = motion.q[0];
        let (sin, cos) = angle.sin_cos();
        let along_forearm = |distance: f64| [distance * sin, -distance * cos, 0.0];
        let x = self.tissue.positions(0);
        let point = |v: &Vector3<f64>| [v.x, v.y, v.z];
        let front = 0.5 * SIDE + 0.0015;
        let mut scene = vec![
            Item::Capsule {
                from: [0.0, 0.0, 0.0],
                to: [0.0, UPPER_LENGTH, 0.0],
                radius: 0.009,
                role: Role::Bone,
            },
            Item::Capsule {
                from: [0.0, 0.0, 0.0],
                to: along_forearm(FOREARM_LENGTH),
                radius: 0.009,
                role: Role::Bone,
            },
            sphere([0.0, 0.0, 0.0], 0.013, Role::Cartilage),
            Item::Mesh {
                vertices: x.iter().map(point).collect(),
                triangles: self.faces.clone(),
                role: Role::Muscle,
            },
        ];
        for &[a, b] in &self.brick_edges {
            if let (Some(a), Some(b)) = (x.get(a), x.get(b)) {
                scene.push(line(vec![point(a), point(b)], Role::Guide));
            }
        }
        // The two pins that fasten the block, and the centre of mass.
        let top = Vector3::new(FORWARD, TOP, 0.0);
        let insertion = self.insertion();
        for pin in [top, insertion] {
            scene.push(sphere(point(&pin), 0.004, Role::Tendon));
        }
        scene.push(line(vec![[0.0, TOP, 0.0], point(&top)], Role::Bone));
        let insertion_on_bone = along_forearm(-BOTTOM);
        scene.push(line(vec![insertion_on_bone, point(&insertion)], Role::Bone));
        let centre = along_forearm(CENTRE);
        scene.push(sphere(centre, 0.008, Role::Load));
        // The weight, and the tissue's pull on the forearm.
        let weight = MASS * GRAVITY;
        let scale = 0.004;
        scene.push(Item::Arrow {
            from: centre,
            to: [centre[0], centre[1] - scale * weight, 0.0],
            role: Role::Force,
            label: format!("weight {weight:.1} N"),
        });
        if let Some(pull) = motion
            .load
            .bodies
            .first()
            .and_then(|body| body.attachments.iter().find(|entry| entry.link == 1))
        {
            // Drawn beside the block, which lies along the pull.
            let beside = insertion + Vector3::new(0.022, 0.0, 0.0);
            let tip = beside + pull.force * scale;
            scene.push(Item::Arrow {
                from: [beside.x, beside.y, front],
                to: [tip.x, tip.y, front],
                role: Role::Force,
                label: format!("tissue pulls {:.1} N", pull.force.norm()),
            });
        }
        scene.push(Item::Arc {
            center: [0.0, 0.0, 0.0],
            start: [0.0, -1.0, 0.0],
            axis: [0.0, 0.0, 1.0],
            angle,
            radius: 0.07,
            label: format!("{angle:.3} rad"),
        });
        scene.push(line(
            vec![[0.0, 0.0, 0.0], [0.0, -0.11, 0.0]],
            Role::Reference,
        ));
        // An upright ruler of heights from the hinge: a tick every 50 mm,
        // numbered every 100 mm, with each number level with its tick.
        let ruler_x = -0.11;
        scene.push(line(
            vec![[ruler_x, -0.30, 0.0], [ruler_x, 0.25, 0.0]],
            Role::Guide,
        ));
        for tick in -6_i32..=5 {
            let height = 0.05 * f64::from(tick);
            let numbered = tick % 2 == 0;
            let half = if numbered { 0.008 } else { 0.004 };
            scene.push(line(
                vec![[ruler_x - half, height, 0.0], [ruler_x + half, height, 0.0]],
                Role::Guide,
            ));
            if numbered {
                scene.push(label(
                    [ruler_x - 0.035, height, 0.0],
                    format!("{:.0} mm", 1e3 * height),
                ));
            }
        }
        scene.push(label([-0.045, 0.0, 0.0], "hinge"));
        scene.push(label([FORWARD + 0.03, TOP, 0.0], "pin on the upper bone"));
        scene.push(label(
            [insertion.x + 0.03, insertion.y - 0.01, 0.0],
            "pin on the forearm",
        ));
        scene.push(label(
            [FORWARD + 0.045, 0.5 * TOP, 0.0],
            format!("muscle, activation {:.1}", self.activation()),
        ));
        scene.push(label([0.0, UPPER_LENGTH + 0.02, 0.0], "upper bone, fixed"));
        scene.push(label(
            [
                along_forearm(FOREARM_LENGTH)[0] + 0.03,
                along_forearm(FOREARM_LENGTH)[1],
                0.0,
            ],
            format!("forearm, {MASS} kg"),
        ));
        scene
    }

    fn readouts(&self, motion: &Motion, start: &Start) -> Vec<Readout> {
        let account = self.account;
        let angle = motion.q[0];
        // Energies are shown in millijoules.
        let milli = 1e3;
        let mut readouts = vec![
            readout("Time step", 1e3 * self.time_step(), "ms"),
            readout("Steps taken", self.steps_taken() as f64, ""),
            readout("Angle", angle, "rad"),
            readout("Angular velocity", motion.qd[0], "rad/s"),
            readout("Angular acceleration", motion.qdd[0], "rad/s²"),
            readout(
                "Torque of the tissue on the forearm",
                motion.load.joint_forces[0],
                "N·m",
            ),
            readout("Torque of the weight", weight_moment(angle), "N·m"),
            readout(
                "Newton steps in the last tissue solve",
                self.last_iterations as f64,
                "",
            ),
            readout("Newton steps in the run", self.iterations as f64, ""),
            readout(
                "Work of the tissue on the forearm",
                milli * account.on_forearm,
                "mJ",
            ),
            readout(
                "Gain in the forearm's kinetic and potential energy",
                milli * account.forearm_gain,
                "mJ",
            ),
            readout(
                "Gain less work: not accounted for",
                milli * (account.forearm_gain - account.on_forearm),
                "mJ",
            ),
            readout("Work delivered by the fibres", milli * account.fibres, "mJ"),
            readout(
                "Gain in the energy stored in the tissue",
                milli * account.stored_gain,
                "mJ",
            ),
            readout(
                "Fibres' work less work on the forearm and energy stored",
                milli * (account.fibres - account.on_forearm - account.stored_gain),
                "mJ",
            ),
        ];
        if let Some(balance) = start.balance {
            let inertia = inertia_about_hinge();
            readouts.extend([
                readout(
                    "Angle where the tissue held still balances the weight",
                    balance.angle,
                    "rad",
                ),
                readout(
                    "Stiffness of the joint about that angle",
                    balance.stiffness,
                    "N·m/rad",
                ),
                readout(
                    "Longest stable step for that stiffness, 2√(I/k)",
                    1e3 * 2.0 * (inertia / balance.stiffness).sqrt(),
                    "ms",
                ),
                readout(
                    "Damping of the joint by the fibres' speed",
                    balance.damping,
                    "N·m·s/rad",
                ),
                readout(
                    "Longest stable step for that damping, 2I/c",
                    2.0 * inertia / balance.damping,
                    "s",
                ),
            ]);
        }
        readouts
    }

    fn try_frame(&self) -> Result<Frame, LabError> {
        let (Some(motion), Some(start)) = (self.motion.as_ref(), self.start.as_ref()) else {
            return Err(LabError::Model(
                self.failure
                    .clone()
                    .unwrap_or_else(|| "the run has not started".into()),
            ));
        };
        let angle = motion.q[0];
        let moment = motion.load.joint_forces[0];
        let plot = |value: &dyn Fn(&Sample) -> f64| -> Vec<[f64; 2]> {
            self.samples
                .iter()
                .map(|sample| [sample.time, value(sample)])
                .collect()
        };
        let mut angle_series = vec![series(
            "the forearm",
            plot(&|sample| sample.angle),
            SeriesKind::Model,
        )];
        if let Some(balance) = start.balance {
            angle_series.push(series(
                "where the tissue held still balances the weight",
                vec![[0.0, balance.angle], [DURATION, balance.angle]],
                SeriesKind::Exact,
            ));
            angle_series.push(series(
                "a spring and damper with the joint's stiffness and damping",
                (0..=200)
                    .map(|index| {
                        let time = DURATION * f64::from(index) / 200.0;
                        [time, balance.swing(START_ANGLE, time)]
                    })
                    .collect(),
                SeriesKind::Exact,
            ));
        }
        let (low, high) = (
            start.held_still.first().map_or(0.0, |p| p[0]),
            start.held_still.last().map_or(1.0, |p| p[0]),
        );
        let weight_curve: Vec<[f64; 2]> = (0..=40)
            .map(|index| {
                let angle = low + (high - low) * f64::from(index) / 40.0;
                [angle, -weight_moment(angle)]
            })
            .collect();
        let notice = match &self.failure {
            Some(reason) => format!("Stopped: {reason}."),
            None if self.finished() => {
                format!("The run has reached {DURATION} s. Press Reset to run it again.")
            }
            None => String::new(),
        };
        Ok(Frame {
            time: motion.time,
            readouts: self.readouts(motion, start),
            scene: self.scene(motion),
            plots: vec![
                PlotData {
                    name: "angle".into(),
                    series: angle_series,
                    cursor: Some([motion.time, angle]),
                },
                PlotData {
                    name: "account".into(),
                    series: vec![
                        series(
                            "work of the tissue on the forearm",
                            plot(&|sample| sample.account.on_forearm),
                            SeriesKind::Model,
                        ),
                        series(
                            "gain in the forearm's energy",
                            plot(&|sample| sample.account.forearm_gain),
                            SeriesKind::Exact,
                        ),
                        series(
                            "work delivered by the fibres",
                            plot(&|sample| sample.account.fibres),
                            SeriesKind::Model,
                        ),
                        series(
                            "work on the forearm plus energy stored",
                            plot(&|sample| sample.account.on_forearm + sample.account.stored_gain),
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: None,
                },
                PlotData {
                    name: "torque".into(),
                    series: vec![
                        series(
                            "the tissue held still",
                            start.held_still.clone(),
                            SeriesKind::Model,
                        ),
                        series(
                            "the torque that holds the weight up",
                            weight_curve,
                            SeriesKind::Exact,
                        ),
                        series(
                            "this run",
                            self.samples
                                .iter()
                                .map(|sample| [sample.angle, sample.moment])
                                .collect(),
                            SeriesKind::Model,
                        ),
                    ],
                    cursor: Some([angle, moment]),
                },
            ],
            notice,
        })
    }
}

impl Lab for TissueSkeletonLab {
    fn describe(&self) -> Description {
        Description {
            name: "tissue-skeleton".into(),
            title: "Tissue and skeleton stepped together".into(),
            summary: "A forearm of 1.5 kg on a hinge, hanging under its weight from a fixed \
                      upper bone, and a block of muscle 240 mm long and 12 mm square pinned \
                      between the two. The block is switched on and the forearm let go from \
                      rest. Each press of Step is one time step: the forearm's angle is moved \
                      on first, the block is solved once at that angle, and its torque then \
                      finishes the forearm's step. The block has no mass of its own; nothing \
                      else touches it, and the hinge has no friction."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec("angle", "Angle of the forearm", "time (s)", "angle (rad)"),
                plot_spec("account", "The account of work", "time (s)", "energy (J)"),
                plot_spec(
                    "torque",
                    "Torque on the forearm against angle",
                    "angle (rad)",
                    "torque (N·m)",
                ),
            ],
            sources: vec![
                source(
                    "hairer-lubich-wanner-2003",
                    "The Störmer–Verlet method in its velocity form, and its second order.",
                ),
                source(
                    "dourmashkin-oscillations",
                    "The swing of a spring and damper (section 23.5), drawn with the joint's \
                     measured stiffness and damping.",
                ),
                source(
                    "blemker2005",
                    "Greatest active fibre stress, 300 kPa, and bulk modulus of muscle, 10 MPa \
                     (Table 2).",
                ),
                source(
                    "eby2015",
                    "Shear modulus of relaxed biceps muscle, 5.2 kPa (Table 1), rounded to 5 kPa.",
                ),
                source(
                    "thelen2003",
                    "Maximum shortening velocity of 10 optimal lengths per second (Table 1).",
                ),
                source(
                    "degroote2016-supplement",
                    "Active and passive force–length curves and the force–velocity curve of \
                     the fibres.",
                ),
            ],
            camera: Camera {
                target: [0.02, -0.03, 0.0],
                extent: [0.42, 0.6],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: self.presses.frame_seconds(),
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.restart();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.restart();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let room = if self.finished() {
            0
        } else {
            (self.total_steps() - self.steps_taken()) as u32
        };
        for _ in 0..self.presses.take(seconds, room) {
            if self.finished() {
                break;
            }
            if let Err(error) = self.step_once() {
                self.failure = Some(error.to_string());
            }
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.try_frame()
            .unwrap_or_else(|error| failed_frame(self.presses.time(), &error))
    }
}
