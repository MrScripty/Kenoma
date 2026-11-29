//! A block of relaxed muscle with mass, bound by its base to a carriage:
//! three laboratories on one model.
//!
//! - `tissue-wobble`: the block is released from the shape a sideways weight
//!   gave it and rings; the reader chooses the integrator and the step and
//!   sees how much of the wobble each keeps (chapter "When tissue's own
//!   inertia matters").
//! - `damped-wobble`: the same, with the Kelvin–Voigt viscosity of the
//!   tissue (chapter "Tissue that loses energy").
//! - `energy-ledger`: the carriage moves 20 mm in 60 ms and stops; the
//!   ledger shows where the carriage's work went (chapter "Keeping the books
//!   on energy").
//!
//! The block, its mass, the integrators, the viscous term and the ledger are
//! the simulator's own (`biomech::tissue::coupled`, `dynamics`,
//! `viscosity`); the lab sets up the experiment and reads the results.

use biomech::multibody::{Joint, LinkSpec, Multibody};
use biomech::tissue::attached::Attachment;
use biomech::tissue::coupled::{CoupledTissue, CouplingSettings, EnergyStep, TissueBody};
use biomech::tissue::dynamics::{InertiaOptions, Integrator, MassMatrix, TissueDynamics};
use biomech::tissue::outer_faces::{edges, outer_faces, triangles};
use biomech::tissue::solid::{Material, NewtonOptions, Solid};
use biomech::tissue::viscosity::{damping_ratio, damping_ratio_of_decrement};
use nalgebra::{DVector, Matrix3, Vector3};

use super::{failed_frame, label, line, plot_spec, readout, series, source, sphere, Presses};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Readout, Role, SeriesKind};
use crate::{Lab, LabError};

/// Shear modulus of relaxed muscle, Pa (`eby2015`, as the tissue model
/// uses it). The bulk modulus is a thousand times larger: the penalty that
/// keeps the volume nearly constant.
const SHEAR: f64 = 5230.0;
/// Density of muscle, kg/m³, as the tissue model uses it.
const DENSITY: f64 = 1060.0;
/// Standard gravity, m/s²: the sideways weight that bends the block.
const GRAVITY: f64 = 9.80665;
/// Bricks along each side of the block.
const DIVISIONS: usize = 4;
/// Forearm soft tissue's measured second spectral peak, Hz (`pain2002`).
const MEASURED_HZ: f64 = 13.4;
/// The sudden stop: the carriage travels this far by minimum jerk in this
/// time, then holds.
const TRAVEL: f64 = 0.02;
const TRAVEL_TIME: f64 = 0.06;
/// Real time one press of Step stands for while playing.
const PRESS_SECONDS: f64 = 0.1;
const STEP_NAMES: [&str; 3] = ["2.5 ms", "5 ms", "10 ms"];
const STEPS: [f64; 3] = [0.0025, 0.005, 0.01];

/// Which of the three experiments the lab runs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Experiment {
    Wobble,
    DampedWobble,
    Ledger,
}

/// The integrators offered, in the order of each lab's choice control.
#[derive(Clone, Copy, PartialEq)]
enum Rule {
    BackwardEuler,
    Trapezoidal,
    Bossak(f64),
    /// The tissue without mass: each step is a balance.
    NoInertia,
}

impl Rule {
    fn name(self) -> String {
        match self {
            Self::BackwardEuler => "backward Euler".into(),
            Self::Trapezoidal => "trapezoidal rule".into(),
            Self::Bossak(rho) => format!("Bossak, ρ∞ = {rho}"),
            Self::NoInertia => "no inertia".into(),
        }
    }

    fn integrator(self) -> Option<Integrator> {
        match self {
            Self::BackwardEuler => Some(Integrator::BackwardEuler),
            Self::Trapezoidal => Some(Integrator::TRAPEZOIDAL),
            Self::Bossak(rho) => Some(Integrator::bossak(rho)),
            Self::NoInertia => None,
        }
    }
}

impl Experiment {
    fn name(self) -> &'static str {
        match self {
            Self::Wobble => "tissue-wobble",
            Self::DampedWobble => "damped-wobble",
            Self::Ledger => "energy-ledger",
        }
    }

    /// The block's side, in metres: P5's 40 mm block (lowest mode near
    /// 10.4 Hz) for the undamped wobble, P9's 32 mm block (near 13 Hz) for
    /// the other two.
    fn side(self) -> f64 {
        match self {
            Self::Wobble => 0.04,
            Self::DampedWobble | Self::Ledger => 0.032,
        }
    }

    fn rules(self) -> Vec<Rule> {
        match self {
            Self::Wobble => vec![
                Rule::BackwardEuler,
                Rule::Trapezoidal,
                Rule::Bossak(0.5),
                Rule::Bossak(0.8),
                Rule::NoInertia,
            ],
            Self::DampedWobble => vec![
                Rule::BackwardEuler,
                Rule::Trapezoidal,
                Rule::Bossak(0.5),
                Rule::Bossak(0.8),
            ],
            Self::Ledger => vec![
                Rule::Trapezoidal,
                Rule::BackwardEuler,
                Rule::Bossak(0.5),
                Rule::Bossak(0.8),
            ],
        }
    }

    /// Defaults: each chapter's worked example.
    fn default_rule(self) -> usize {
        match self {
            Self::Wobble | Self::Ledger => 0,
            Self::DampedWobble => 2,
        }
    }

    fn default_step(self) -> usize {
        match self {
            Self::Wobble | Self::DampedWobble => 1,
            Self::Ledger => 0,
        }
    }

    fn default_viscosity(self) -> f64 {
        match self {
            // The simulator's muscle viscosity (R14c; `biomech_arm`'s
            // `MUSCLE_VISCOSITY`).
            Self::DampedWobble => 20.0,
            Self::Wobble | Self::Ledger => 0.0,
        }
    }

    /// How long a run lasts, in seconds.
    fn duration(self) -> f64 {
        match self {
            Self::Wobble | Self::DampedWobble => 0.4,
            Self::Ledger => 0.25,
        }
    }
}

fn model_error(error: impl std::fmt::Display) -> LabError {
    LabError::Model(error.to_string())
}

fn settings() -> CouplingSettings {
    CouplingSettings::without_contact(
        NewtonOptions {
            force_tolerance: 1e-7,
            max_iterations: 100,
            linear_tolerance: 1e-12,
            max_linear_iterations: 10_000,
        },
        4,
    )
}

fn carriage() -> Result<Multibody, LabError> {
    Multibody::new(
        &[LinkSpec {
            name: "carriage".into(),
            parent: None,
            joint: Joint::Prismatic { axis: Vector3::x() },
            rotation_in_parent: Matrix3::identity(),
            origin_in_parent: Vector3::zeros(),
            mass: 1.0,
            com: Vector3::zeros(),
            inertia_about_com: Matrix3::identity() * 1e-3,
        }],
        Vector3::zeros(),
    )
    .map_err(model_error)
}

/// The block bound at its base `y = 0`, with its density and, above zero,
/// its viscosity.
fn block(side: f64, viscosity: f64) -> Result<CoupledTissue, LabError> {
    let solid = Solid::block(
        Vector3::zeros(),
        Vector3::repeat(side),
        [DIVISIONS; 3],
        Material {
            shear_modulus: SHEAR,
            bulk_modulus: 1000.0 * SHEAR,
            fibre_law: None,
        },
        Vector3::y(),
    )
    .map_err(model_error)?;
    let attachments = solid
        .reference()
        .iter()
        .enumerate()
        .filter(|(_, p)| p.y.abs() < 1e-12)
        .map(|(node, p)| Attachment {
            node,
            link: 0,
            location: *p,
        })
        .collect();
    let start = solid.reference().to_vec();
    let bricks = solid.elements().len();
    let body = TissueBody {
        solid,
        attachments,
        touch: None,
        start,
    };
    let mut tissue =
        CoupledTissue::new(vec![body], Vec::new(), &[], &[], settings()).map_err(model_error)?;
    tissue
        .set_densities(0, &vec![DENSITY; bricks])
        .map_err(model_error)?;
    if viscosity > 0.0 {
        tissue
            .set_viscosities(0, Some(&vec![viscosity; bricks]))
            .map_err(model_error)?;
    }
    Ok(tissue)
}

fn at(x: f64) -> DVector<f64> {
    DVector::from_element(1, x)
}

/// The carriage's position at time `t` in the sudden stop: minimum jerk
/// over `TRAVEL_TIME`, then held.
fn carriage_at(t: f64) -> f64 {
    let s = (t / TRAVEL_TIME).clamp(0.0, 1.0);
    TRAVEL * (10.0 * s.powi(3) - 15.0 * s.powi(4) + 6.0 * s.powi(5))
}

/// Mean period from upward zero crossings and the amplitude kept per
/// period, from the extrema of both signs (each half period's ratio,
/// squared), over the first `periods` periods of `series` sampled every
/// `dt` seconds. `None` until a whole period and three extrema are seen.
fn period_and_decay(series: &[f64], dt: f64, periods: f64) -> (Option<f64>, Option<f64>) {
    let mut crossings = Vec::new();
    for (index, pair) in series.windows(2).enumerate() {
        if pair[0] < 0.0 && pair[1] >= 0.0 {
            crossings.push((index as f64 + pair[0] / (pair[0] - pair[1])) * dt);
        }
    }
    let period = match (crossings.first(), crossings.last()) {
        (Some(first), Some(last)) if crossings.len() > 1 => {
            Some((last - first) / (crossings.len() - 1) as f64)
        }
        _ => None,
    };
    let limit = period.map_or(series.len(), |p| (periods * p / dt).ceil() as usize);
    let mut extrema = Vec::new();
    for (index, w) in series.windows(3).enumerate().take(limit) {
        let peak = (w[1] > w[0] && w[1] >= w[2]) || (w[1] < w[0] && w[1] <= w[2]);
        if peak && index > 0 {
            // Parabola through the three samples.
            let curvature = w[0] - 2.0 * w[1] + w[2];
            let value = if curvature.abs() > 0.0 {
                w[1] - 0.125 * (w[2] - w[0]).powi(2) / curvature
            } else {
                w[1]
            };
            extrema.push(value.abs());
        }
    }
    let ratios: Vec<f64> = extrema
        .windows(2)
        .filter(|pair| pair[0] > 0.0)
        .map(|pair| pair[1] / pair[0])
        .collect();
    let kept = if ratios.len() >= 2 {
        let mean_log = ratios.iter().map(|r| r.ln()).sum::<f64>() / ratios.len() as f64;
        Some((2.0 * mean_log).exp())
    } else {
        None
    };
    (period, kept)
}

pub(crate) struct TissueWobbleLab {
    experiment: Experiment,
    panel: Panel,
    presses: Presses,
    skeleton: Multibody,
    tissue: CoupledTissue,
    faces: Vec<[u32; 3]>,
    brick_edges: Vec<[usize; 2]>,
    /// The top middle node, and its x at rest.
    node: usize,
    rest_x: f64,
    /// The top's x displacement from rest after each step, metres.
    displacement: Vec<f64>,
    /// Carriage position after each step (the sudden stop), metres.
    carriage: Vec<f64>,
    /// The ledger lines from the release or the start of the move.
    ledger: Vec<EnergyStep>,
    /// Kinetic plus stored energy when the run starts, joules.
    start_energy: f64,
    /// Newton iterations of the last step.
    iterations: usize,
    failure: Option<String>,
}

impl TissueWobbleLab {
    pub(crate) fn new(experiment: Experiment) -> Result<Self, LabError> {
        let rules: Vec<String> = experiment.rules().iter().map(|r| r.name()).collect();
        let rule_names: Vec<&str> = rules.iter().map(String::as_str).collect();
        let mut panel = Panel::new()
            .choice("rule", "Integrator", &rule_names, experiment.default_rule())
            .choice(
                "step",
                "Time step",
                if experiment == Experiment::Ledger {
                    &STEP_NAMES[..2]
                } else {
                    &STEP_NAMES
                },
                experiment.default_step(),
            );
        if experiment != Experiment::Wobble {
            panel = panel.range(
                "viscosity",
                "Viscosity η",
                "Pa·s",
                (0.0, 50.0, 1.0),
                experiment.default_viscosity(),
                true,
            );
        }
        let tissue = block(experiment.side(), experiment.default_viscosity())?;
        let solid = &tissue
            .body(0)
            .ok_or_else(|| LabError::Model("the block has no body".into()))?
            .solid;
        let bricks: Vec<[usize; 8]> = solid.elements().iter().map(|e| e.nodes).collect();
        let faces = outer_faces(&bricks);
        let side = experiment.side();
        let node = solid
            .reference()
            .iter()
            .position(|p| {
                (p.x - side / 2.0).abs() < 1e-12
                    && (p.z - side / 2.0).abs() < 1e-12
                    && (p.y - side).abs() < 1e-12
            })
            .unwrap_or(0);
        let mut lab = Self {
            experiment,
            panel,
            presses: Presses::every(PRESS_SECONDS),
            skeleton: carriage()?,
            tissue,
            faces: triangles(&faces)
                .into_iter()
                .map(|triangle| triangle.map(|n| n as u32))
                .collect(),
            brick_edges: edges(&faces),
            node,
            rest_x: side / 2.0,
            displacement: Vec::new(),
            carriage: Vec::new(),
            ledger: Vec::new(),
            start_energy: 0.0,
            iterations: 0,
            failure: None,
        };
        lab.restart();
        Ok(lab)
    }

    fn rule(&self) -> Rule {
        let rules = self.experiment.rules();
        let index = (self.panel.get("rule") as usize).min(rules.len() - 1);
        rules[index]
    }

    fn time_step(&self) -> f64 {
        STEPS[(self.panel.get("step") as usize).min(STEPS.len() - 1)]
    }

    fn viscosity(&self) -> f64 {
        match self.experiment {
            Experiment::Wobble => 0.0,
            _ => self.panel.get("viscosity"),
        }
    }

    fn total_steps(&self) -> usize {
        (self.experiment.duration() / self.time_step()).round() as usize
    }

    fn steps_taken(&self) -> usize {
        self.displacement.len().saturating_sub(1)
    }

    fn time(&self) -> f64 {
        self.steps_taken() as f64 * self.time_step()
    }

    fn finished(&self) -> bool {
        self.failure.is_some() || self.steps_taken() >= self.total_steps()
    }

    fn top_x(&self) -> f64 {
        self.tissue.positions(0).get(self.node).map_or(0.0, |p| p.x)
    }

    /// Builds the block again and brings it to the start of the experiment.
    fn restart(&mut self) {
        self.presses.clear();
        self.displacement.clear();
        self.carriage.clear();
        self.ledger.clear();
        self.failure = None;
        self.iterations = 0;
        if let Err(error) = self.prepare() {
            self.failure = Some(error.to_string());
        }
    }

    fn prepare(&mut self) -> Result<(), LabError> {
        self.tissue = block(self.experiment.side(), self.viscosity())?;
        if self.experiment != Experiment::Ledger {
            // Bent by a sideways weight of 1 g, then let go.
            self.tissue.dynamics.gravity = Some(Vector3::new(GRAVITY, 0.0, 0.0));
        }
        self.tissue
            .hold(&self.skeleton, &at(0.0), &[vec![0.0]])
            .map_err(model_error)?;
        self.tissue.dynamics = TissueDynamics {
            gravity: None,
            inertia: self.rule().integrator().map(|integrator| InertiaOptions {
                integrator,
                mass: MassMatrix::Lumped,
            }),
        };
        self.tissue.ledger = Some(Vec::new());
        self.displacement.push(self.top_x() - self.rest_x);
        self.carriage.push(0.0);
        Ok(())
    }

    fn step_once(&mut self) -> Result<(), LabError> {
        let dt = self.time_step();
        let t = (self.steps_taken() + 1) as f64 * dt;
        let q = match self.experiment {
            Experiment::Ledger => carriage_at(t),
            _ => 0.0,
        };
        let load = self
            .tissue
            .step(&self.skeleton, &at(q), &[vec![0.0]], dt)
            .map_err(model_error)?;
        self.iterations = load.bodies.first().map_or(0, |body| body.solve.iterations);
        if let Some(lines) = self.tissue.ledger.as_mut() {
            self.ledger.append(lines);
        }
        if self.ledger.len() == 1 {
            self.start_energy = self
                .ledger
                .first()
                .map_or(0.0, |l| l.kinetic + l.elastic - l.d_kinetic - l.d_elastic);
        }
        self.displacement.push(self.top_x() - self.rest_x - q);
        self.carriage.push(q);
        Ok(())
    }

    fn total(&self) -> EnergyStep {
        EnergyStep::total(&self.ledger)
    }

    /// Period and amplitude kept per period of the top's motion so far.
    fn measured(&self) -> (Option<f64>, Option<f64>) {
        let from = match self.experiment {
            // After the stop only.
            Experiment::Ledger => (TRAVEL_TIME / self.time_step()).ceil() as usize,
            _ => 0,
        };
        if self.rule() == Rule::NoInertia {
            // A massless block does not ring: it is in balance at every step.
            return (None, None);
        }
        let series = self.displacement.get(from..).unwrap_or(&[]);
        period_and_decay(series, self.time_step(), 3.5)
    }

    fn scene(&self) -> Vec<Item> {
        let side = self.experiment.side();
        let q = self.carriage.last().copied().unwrap_or(0.0);
        let point = |v: &Vector3<f64>| [v.x, v.y, v.z];
        let x = self.tissue.positions(0);
        let mut scene = vec![
            Item::Mesh {
                vertices: x.iter().map(point).collect(),
                triangles: self.faces.clone(),
                role: Role::Muscle,
            },
            Item::Box {
                center: [q + 0.5 * side, -0.003, 0.5 * side],
                half_extents: [0.6 * side, 0.003, 0.6 * side],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                role: Role::Bone,
            },
        ];
        for &[a, b] in &self.brick_edges {
            if let (Some(a), Some(b)) = (x.get(a), x.get(b)) {
                scene.push(line(vec![point(a), point(b)], Role::Guide));
            }
        }
        let top = x.get(self.node).map_or([0.0; 3], point);
        scene.push(sphere(top, 0.0012, Role::Accent));
        let moved = self.displacement.last().copied().unwrap_or(0.0);
        match self.experiment {
            Experiment::Ledger => {
                // A level ruler of the carriage's travel above the block,
                // at true size, with a marker where the carriage is.
                let height = side + 0.016;
                scene.push(Item::Ruler {
                    from: [0.0, height, 0.0],
                    to: [0.04, height, 0.0],
                    ticks: 4,
                    major: 2,
                    value_from: 0.0,
                    value_to: 40.0,
                    unit: "mm".into(),
                });
                scene.push(sphere([q, height, 0.0], 0.0012, Role::Bone));
                scene.push(label(
                    [0.02, height + 0.008, 0.0],
                    format!("carriage at {:.1} mm", q * 1e3),
                ));
                let (size, place) = if moved <= 0.0 {
                    (-moved, "behind")
                } else {
                    (moved, "ahead of")
                };
                scene.push(label(
                    [top[0], side + 0.008, 0.0],
                    format!("top {:.1} mm {place} the carriage", size * 1e3),
                ));
            }
            _ => {
                // The top's sideways movement, magnified ten times: a level
                // ruler of ±3 mm (±2.4 mm for the 32 mm block) drawn ten
                // times its size above the block.
                let reach = 0.003 * side / 0.04;
                let (half, height) = (10.0 * reach, side + 0.012);
                let centre = 0.5 * side;
                scene.push(Item::Ruler {
                    from: [centre - half, height, 0.0],
                    to: [centre + half, height, 0.0],
                    ticks: 6,
                    major: 3,
                    value_from: -reach * 1e3,
                    value_to: reach * 1e3,
                    unit: "mm".into(),
                });
                let magnified = centre + moved * 10.0;
                scene.push(sphere([magnified, height, 0.0], 0.0014, Role::Accent));
                scene.push(line(
                    vec![[magnified, height, 0.0], [top[0], top[1], top[2]]],
                    Role::Reference,
                ));
                scene.push(label(
                    [centre, height + 0.008, 0.0],
                    format!("top's sideways movement, ×10: {:.2} mm", moved * 1e3),
                ));
            }
        }
        if self.experiment != Experiment::Ledger {
            scene.push(label(
                [0.5 * side, -0.016, 0.0],
                format!(
                    "{:.0} mm block of relaxed muscle, bound to the carriage",
                    side * 1e3
                ),
            ));
        }
        scene
    }

    fn readouts(&self) -> Vec<Readout> {
        let milli = 1e3;
        let mut list = vec![readout("Time", self.time() * milli, "ms")];
        let total = self.total();
        let (period, kept) = self.measured();
        // The measured period and decay appear once the motion shows them.
        let wobble = |list: &mut Vec<Readout>| {
            list.push(readout(
                "Top's movement from rest",
                self.displacement.last().copied().unwrap_or(0.0) * milli,
                "mm",
            ));
            if let Some(p) = period {
                list.push(readout("Period", p * milli, "ms"));
                list.push(readout("Frequency", 1.0 / p, "Hz"));
            }
            if let Some(k) = kept {
                list.push(readout("Amplitude kept per period", k, ""));
            }
        };
        match self.experiment {
            Experiment::Wobble => {
                wobble(&mut list);
                let energy = self.start_energy.max(f64::MIN_POSITIVE);
                list.push(readout(
                    "Energy left, share of the start",
                    if self.ledger.is_empty() {
                        1.0
                    } else {
                        (total.kinetic + total.elastic) / energy
                    },
                    "",
                ));
                list.push(readout(
                    "Lost by the integrator",
                    total.numerical * milli,
                    "mJ",
                ));
                list.push(readout(
                    "Measured on the forearm (Pain and Challis 2002)",
                    MEASURED_HZ,
                    "Hz",
                ));
            }
            Experiment::DampedWobble => {
                wobble(&mut list);
                if let (Some(p), Some(k)) = (period, kept) {
                    let zeta = damping_ratio_of_decrement(-k.ln());
                    list.push(readout("Damping ratio ζ, measured", zeta, ""));
                    // The law's ζ at the undamped frequency, ω = ω_d / √(1 − ζ²).
                    let undamped = 1.0 / p / (1.0 - zeta * zeta).max(f64::MIN_POSITIVE).sqrt();
                    list.push(readout(
                        "Damping ratio ζ, the law's ηω/2μ",
                        damping_ratio(self.viscosity(), SHEAR, undamped),
                        "",
                    ));
                }
                list.push(readout(
                    "Dissipated by the viscosity",
                    total.viscous * milli,
                    "mJ",
                ));
                list.push(readout(
                    "Lost by the integrator",
                    total.numerical * milli,
                    "mJ",
                ));
            }
            Experiment::Ledger => {
                list.push(readout(
                    "Carriage position",
                    self.carriage.last().copied().unwrap_or(0.0) * milli,
                    "mm",
                ));
                list.push(readout(
                    "Work done by the carriage",
                    total.bone_work_bound * milli,
                    "mJ",
                ));
                list.push(readout("Kinetic energy now", total.kinetic * milli, "mJ"));
                list.push(readout("Stored energy now", total.elastic * milli, "mJ"));
                list.push(readout(
                    "Dissipated by the viscosity",
                    total.viscous * milli,
                    "mJ",
                ));
                list.push(readout(
                    "Lost by the integrator",
                    total.numerical * milli,
                    "mJ",
                ));
                list.push(readout(
                    "Unaccounted (residual)",
                    total.residual * milli,
                    "mJ",
                ));
            }
        }
        list.push(readout(
            "Newton iterations, last step",
            self.iterations as f64,
            "",
        ));
        list
    }

    fn plots(&self) -> Vec<PlotData> {
        let dt = self.time_step();
        let ms = |index: usize| index as f64 * dt * 1e3;
        let motion: Vec<[f64; 2]> = self
            .displacement
            .iter()
            .enumerate()
            .map(|(i, d)| [ms(i), d * 1e3])
            .collect();
        let cursor = motion.last().copied();
        let mut plots = vec![PlotData {
            name: "motion".into(),
            series: vec![series(&self.rule().name(), motion, SeriesKind::Model)],
            cursor,
        }];
        if self.experiment == Experiment::Wobble {
            // The measured frequency's period, for comparison of the timing.
            let period = 1e3 / MEASURED_HZ;
            let mut marks = Vec::new();
            let mut t = 0.0;
            while t <= self.experiment.duration() * 1e3 {
                marks.push([t, 0.0]);
                t += period;
            }
            let mut measured = series(
                "a period of the forearm's measured 13.4 Hz, marked on the axis",
                marks,
                SeriesKind::Measured,
            );
            measured.source = Some("pain2002".into());
            if let Some(plot) = plots.first_mut() {
                plot.series.push(measured);
            }
        }
        // The ledger's running totals.
        let mut running = EnergyStep::default();
        let (mut work, mut held, mut viscous, mut numerical) = (vec![], vec![], vec![], vec![]);
        let start = self.start_energy;
        for (index, step) in self.ledger.iter().enumerate() {
            running.bone_work_bound += step.bone_work_bound;
            running.viscous += step.viscous;
            running.numerical += step.numerical;
            let t = ms(index + 1);
            work.push([t, (start + running.bone_work_bound) * 1e3]);
            held.push([t, (step.kinetic + step.elastic) * 1e3]);
            viscous.push([t, running.viscous * 1e3]);
            numerical.push([t, running.numerical * 1e3]);
        }
        let first = if self.experiment == Experiment::Ledger {
            "work done by the carriage"
        } else {
            "energy at the release"
        };
        plots.push(PlotData {
            name: "energy".into(),
            series: vec![
                series(first, work, SeriesKind::Model),
                series("kinetic + stored", held, SeriesKind::Model),
                series("dissipated by the viscosity", viscous, SeriesKind::Model),
                series("lost by the integrator", numerical, SeriesKind::Model),
            ],
            cursor: None,
        });
        plots
    }

    fn notice(&self) -> String {
        if let Some(failure) = &self.failure {
            format!("Stopped: {failure}.")
        } else if self.finished() {
            format!(
                "The run ends after {:.0} ms. Press Reset to run it again.",
                self.experiment.duration() * 1e3
            )
        } else {
            String::new()
        }
    }
}

impl Lab for TissueWobbleLab {
    fn describe(&self) -> Description {
        let side = self.experiment.side() * 1e3;
        let (title, summary) = match self.experiment {
            Experiment::Wobble => (
                "A block of muscle that wobbles",
                format!(
                    "A {side:.0} mm cube of relaxed muscle, with its mass, bound by its base to a \
                     carriage that stays still. It starts bent by a sideways weight of 1 g and is \
                     let go. Each press of Step takes one time step with the chosen integrator. \
                     The block has no damping of its own: any decay is the integrator's. Left \
                     out: the tissue's viscosity, its neighbours, and fibres."
                ),
            ),
            Experiment::DampedWobble => (
                "A block of muscle that loses energy",
                format!(
                    "The {side:.0} mm cube of relaxed muscle let go after a sideways weight of \
                     1 g, now with the Kelvin–Voigt viscosity η on the shape-changing part of \
                     its strain. The damping ratio the law predicts is ζ = ηω/(2μ). Left out: a \
                     loss that does not grow with frequency, fibres, and neighbours."
                ),
            ),
            Experiment::Ledger => (
                "Where the carriage's work goes",
                format!(
                    "The {side:.0} mm cube of relaxed muscle on a carriage that moves 20 mm in \
                     60 ms and stops. The energy ledger books every joule the carriage puts in: \
                     kinetic, stored, dissipated by the viscosity, lost by the integrator, and \
                     what is left unaccounted. Left out: contact, gravity and fibres."
                ),
            ),
        };
        Description {
            name: self.experiment.name().into(),
            title: title.into(),
            summary,
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "motion",
                    if self.experiment == Experiment::Ledger {
                        "The top's lag behind the carriage"
                    } else {
                        "The top's sideways movement"
                    },
                    "time (ms)",
                    "movement (mm)",
                ),
                plot_spec("energy", "The energy ledger", "time (ms)", "energy (mJ)"),
            ],
            sources: vec![
                source(
                    "eby2015",
                    "The shear modulus of relaxed muscle, 5.23 kPa (shear-wave elastography).",
                ),
                source(
                    "pain2002",
                    "The forearm soft tissue's measured vibration, 13.4 ± 2.2 Hz, for \
                     comparison with the block's frequency.",
                ),
                source(
                    "gast2015-optimization-integrator",
                    "Each step with inertia taken as the minimum of an incremental potential.",
                ),
            ],
            camera: Camera {
                target: [
                    0.5 * self.experiment.side()
                        + if self.experiment == Experiment::Ledger {
                            0.01
                        } else {
                            0.0
                        },
                    0.6 * self.experiment.side(),
                    0.0,
                ],
                extent: if self.experiment == Experiment::Ledger {
                    [0.1, 0.08]
                } else {
                    [0.1, 0.1]
                },
                azimuth: 20.0,
                elevation: 15.0,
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
        if self.displacement.is_empty() {
            let error = LabError::Model(
                self.failure
                    .clone()
                    .unwrap_or_else(|| "the block was not prepared".into()),
            );
            return failed_frame(0.0, &error);
        }
        Frame {
            time: self.time(),
            readouts: self.readouts(),
            scene: self.scene(),
            plots: self.plots(),
            notice: self.notice(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sampled_decaying_cosine_gives_its_period_and_decay() {
        let (dt, period, kept) = (0.001, 0.08, 0.3_f64);
        let sigma = -kept.ln() / period;
        let series: Vec<f64> = (0..400)
            .map(|i| {
                let t = i as f64 * dt;
                (-sigma * t).exp() * (2.0 * std::f64::consts::PI * t / period).cos()
            })
            .collect();
        let (found_period, found_kept) = period_and_decay(&series, dt, 3.5);
        assert!((found_period.unwrap_or(0.0) - period).abs() < 1e-4);
        assert!((found_kept.unwrap_or(0.0) - kept).abs() < 0.01);
    }

    #[test]
    fn the_carriage_travels_its_distance_and_stops() {
        assert_eq!(carriage_at(0.0), 0.0);
        assert!((carriage_at(TRAVEL_TIME) - TRAVEL).abs() < 1e-15);
        assert!((carriage_at(1.0) - TRAVEL).abs() < 1e-15);
    }
}
