//! Holding a weight by friction: the squeeze a handle needs so that it does
//! not slip, the closing moment that squeeze asks of the fingers, and how
//! the long finger flexors share it.

use biomech::model::Tendon;
use biomech_arm::grasp::{GraspDefinition, GRASP};
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

use super::figure::Figure;
use super::strength::strength;
use super::support::{
    arm_error, atlas_arm, cite, coordinate, measured_series, model_series, model_sources,
    plot_spec, pose, readout, words,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, MeshAsset, PlotData, Role};
use crate::{Lab, LabError};

/// Standard gravity, m/s².
const GRAVITY: f64 = 9.80665;
/// Maximal grip of young and middle-aged men and women together (the
/// sexes' split not given) with the wrist where they chose it, about 35° of
/// extension, newtons: mean and standard deviation (O'Driscoll et al. 1992,
/// as quoted by `mcfarland2023`; hand H2m corrected "men").
const MEASURED_GRIP: (f64, f64) = (402.1, 131.4);
const GRIP_SOURCE: &str = "mcfarland2023";
/// The wrist's range in the lab, degrees (negative bends the hand back):
/// nearly the model's whole range of extension.
const WRIST_RANGE: (f64, f64) = (-80.0, 50.0);
const HOME: Camera = Camera {
    target: [0.12, 0.8, 0.3],
    extent: [0.2, 0.2],
    azimuth: 90.0,
    elevation: 10.0,
};

fn handle_of(arm: &Arm) -> Result<&GraspDefinition, LabError> {
    arm.definition
        .grasp
        .as_ref()
        .ok_or_else(|| LabError::Model("the arm model has no grasp".into()))
}

/// The squeeze's moment arm about the knuckles, metres.
fn lever(grasp: &GraspDefinition) -> f64 {
    grasp.squeeze_lever()
}

/// What the fingers do to hold the handle in one posture.
#[derive(Clone, Debug, Default)]
pub(crate) struct Hold {
    /// Squeeze across the handle, N, and the closing moment it needs at the
    /// knuckles, N·m.
    pub(crate) squeeze: f64,
    pub(crate) moment: f64,
    /// Largest squeeze the fingers can make in this posture, N.
    pub(crate) grip: f64,
    /// Tension of FDS (both parts), FDP and the lumped interossei, N.
    pub(crate) superficialis: f64,
    pub(crate) profundus: f64,
    pub(crate) interossei: f64,
}

/// The arm with its wrist at `wrist` degrees, elbow at a right angle and the
/// fingers closed on the handle.
fn posture(arm: &Arm, wrist: f64) -> Result<DVector<f64>, LabError> {
    let mut q = pose(arm, &[("elbow_flexion", 90.0), ("wrist_flexion", wrist)])?;
    q[coordinate(arm, GRASP)?] = handle_of(arm)?.handle.closure;
    Ok(q)
}

/// The hold of a load `across` newtons across the squeeze at friction `mu`,
/// with the squeeze `safety` times what friction needs. The closing moment
/// is shared among the muscles that close the fingers by least squared
/// activation: each takes force in proportion to its strength squared
/// times its moment arm.
pub(crate) fn hold(
    arm: &Arm,
    wrist: f64,
    across: f64,
    mu: f64,
    safety: f64,
) -> Result<Hold, LabError> {
    let grasp = handle_of(arm)?;
    let q = posture(arm, wrist)?;
    let index = coordinate(arm, GRASP)?;
    let squeeze = safety * across / (2.0 * mu);
    let moment = squeeze * lever(grasp);
    let kinematics = arm
        .model
        .skeleton()
        .kinematics(&q)
        .map_err(|error| LabError::Model(error.to_string()))?;
    let mut closers = Vec::new();
    for muscle in arm.model.muscles() {
        let path = muscle
            .path
            .state_in(arm.model.skeleton(), &q, &kinematics)
            .map_err(|error| LabError::Model(format!("{}: {error}", words(&muscle.name))))?;
        let r = path.moment_arms[index];
        if r > 0.0 {
            closers.push((
                muscle.name.clone(),
                muscle.parameters.max_isometric_force,
                r,
            ));
        }
    }
    let total: f64 = closers.iter().map(|(_, f, r)| (f * r).powi(2)).sum();
    let mut found = Hold {
        squeeze,
        moment,
        grip: strength(arm, index, &q)?.positive / lever(grasp),
        ..Hold::default()
    };
    for (name, strongest, r) in &closers {
        let force = moment * strongest * strongest * r / total.max(1e-12);
        if name.starts_with("flexor_digitorum_superficialis") {
            found.superficialis += force;
        } else if name == "flexor_digitorum_profundus" {
            found.profundus += force;
        } else if name == "interossei" {
            found.interossei += force;
        }
    }
    Ok(found)
}

pub(crate) struct GraspLab {
    arm: Arm,
    figure: Figure,
    panel: Panel,
    grip_curve: Vec<[f64; 2]>,
    /// Nothing moves; the clock only counts time held.
    time: f64,
}

impl GraspLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let atlas = atlas_arm()?;
        let definition = atlas.definition.clone().with_grasp().map_err(arm_error)?;
        let arm = Arm::assemble(definition, Tendon::Rigid).map_err(arm_error)?;
        let figure = Figure::new(&arm, HOME)?;
        let mu = handle_of(&arm)?.handle.friction;
        let panel = Panel::new()
            .range("mass", "Weight held", "kg", (0.0, 10.0, 0.1), 2.0, false)
            .range(
                "friction",
                "Friction of skin on the handle",
                "",
                (0.2, 1.0, 0.01),
                mu,
                false,
            )
            .range(
                "safety",
                "Squeeze ÷ the least that holds",
                "",
                (1.0, 2.0, 0.01),
                1.0,
                false,
            )
            .range(
                "wrist",
                "Wrist: bend toward the palm",
                "°",
                (WRIST_RANGE.0, WRIST_RANGE.1, 1.0),
                0.0,
                false,
            );
        let mut grip_curve = Vec::new();
        let mut wrist = WRIST_RANGE.0;
        while wrist <= WRIST_RANGE.1 + 1e-9 {
            grip_curve.push([wrist, hold(&arm, wrist, 0.0, mu, 1.0)?.grip]);
            wrist += 5.0;
        }
        Ok(Self {
            arm,
            figure,
            panel,
            grip_curve,
            time: 0.0,
        })
    }

    pub(crate) fn now(&self) -> Result<Hold, LabError> {
        hold(
            &self.arm,
            self.panel.get("wrist"),
            self.panel.get("mass") * GRAVITY,
            self.panel.get("friction"),
            self.panel.get("safety"),
        )
    }

    fn draw(&self, scene: &mut Vec<Item>, found: &Hold) -> Result<(), LabError> {
        let q = posture(&self.arm, self.panel.get("wrist"))?;
        let kinematics = self
            .arm
            .model
            .skeleton()
            .kinematics(&q)
            .map_err(|error| LabError::Model(error.to_string()))?;
        self.figure.bones(scene, &self.arm, &kinematics)?;
        Figure::muscles(
            scene,
            &self.arm,
            &q,
            &kinematics,
            &[
                ("flexor_digitorum_superficialis", Role::Muscle),
                ("flexor_digitorum_profundus", Role::Muscle),
                ("extensor_digitorum", Role::Reference),
            ],
        );
        let grasp = handle_of(&self.arm)?;
        let carried = |body: &str, at: &Vector3<f64>| -> Result<Vector3<f64>, LabError> {
            let found = self
                .arm
                .body(body)
                .ok_or_else(|| LabError::Model(format!("the arm has no body `{body}`")))?;
            self.arm.carried(found, at, &kinematics).map_err(arm_error)
        };
        let centre = carried("hand", &Vector3::from(grasp.handle.centre))?;
        let palm = carried("hand", &grasp.palm_contact())?;
        let fingers = carried("fingers", &grasp.finger_contact())?;
        let axis = (fingers - palm).cross(&Vector3::y()).normalize() * 0.05;
        let p = |v: Vector3<f64>| [v.x, v.y, v.z];
        scene.push(Item::Capsule {
            from: p(centre - axis),
            to: p(centre + axis),
            radius: grasp.handle.radius,
            role: Role::Reference,
        });
        let push = 0.0004 * found.squeeze.min(150.0);
        let inward = (fingers - palm).normalize();
        scene.push(Item::Arrow {
            from: p(palm - inward * push),
            to: p(palm),
            role: Role::Force,
            label: format!("palm {:.0} N", found.squeeze),
        });
        scene.push(Item::Arrow {
            from: p(fingers + inward * push),
            to: p(fingers),
            role: Role::Force,
            label: format!("fingers {:.0} N", found.squeeze),
        });
        let weight = self.panel.get("mass") * GRAVITY;
        scene.push(Item::Arrow {
            from: p(centre),
            to: p(centre - Vector3::y() * 0.0015 * weight.min(100.0)),
            role: Role::Load,
            label: format!("weight {weight:.1} N"),
        });
        Ok(())
    }
}

impl Lab for GraspLab {
    fn describe(&self) -> Description {
        let mut sources = model_sources(&self.arm);
        super::strength::cite_voluntary(&mut sources);
        // The grasp's provenance labels its own choices "derived ..." or
        // "chosen ..."; those are not sources.
        sources
            .retain(|found| !(found.id.starts_with("derived") || found.id.starts_with("chosen")));
        cite(&mut sources, "bodyparts3d-2009", "Shapes of the bones.");
        cite(
            &mut sources,
            GRIP_SOURCE,
            "Friction of skin on the handle, the handle's size, and the grip strength of men \
             and women together (O'Driscoll et al. 1992) as that review quotes it.",
        );
        cite(
            &mut sources,
            "lee2015-finger",
            "Moment arms of the finger tendons at the knuckles.",
        );
        cite(
            &mut sources,
            "hiramatsu2015",
            "How far above the slip limit people keep their grip.",
        );
        Description {
            name: "grasp".into(),
            title: "Holding a weight by friction".into(),
            summary: "The arm's hand holds a handle with its four fingers turning together at \
                      the knuckles. The weight hangs from the handle by friction at the palm and \
                      at the fingers, so the squeeze must be at least the weight over twice the \
                      friction coefficient. The fingers' muscles hold the closing moment of that \
                      squeeze, shared by least squared activation. The four fingers are one body \
                      with one joint, the thumb takes no part, and the squeeze is held constant."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "grip",
                    "Strongest squeeze the fingers can make",
                    "wrist bent toward the palm (°)",
                    "squeeze (N)",
                ),
                plot_spec(
                    "flexors",
                    "Long finger flexors' tension against the weight held",
                    "weight held (kg)",
                    "FDS + FDP tension (N)",
                ),
            ],
            sources,
            camera: HOME,
            frame_seconds: 1.0 / 30.0,
        }
    }

    fn assets(&self) -> Vec<MeshAsset> {
        self.figure.assets()
    }

    fn view(&self) -> Option<Camera> {
        let q = posture(&self.arm, self.panel.get("wrist")).ok()?;
        let kinematics = self.arm.model.skeleton().kinematics(&q).ok()?;
        self.figure
            .view_of(&self.arm, &kinematics, &["hand", "fingers"], &[])
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        self.panel.set(control, value)?;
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
        let mut scene = Vec::new();
        let mut notice = String::new();
        let mut readouts = Vec::new();
        let mut plots = Vec::new();
        let weight = self.panel.get("mass") * GRAVITY;
        let (mu, safety) = (self.panel.get("friction"), self.panel.get("safety"));
        match self.now() {
            Ok(found) => {
                if let Err(error) = self.draw(&mut scene, &found) {
                    notice = error.to_string();
                }
                let flexors = found.superficialis + found.profundus;
                readouts.push(readout("Weight held", weight, "N"));
                readouts.push(readout(
                    "Least squeeze that holds it",
                    weight / (2.0 * mu),
                    "N",
                ));
                readouts.push(readout("Squeeze", found.squeeze, "N"));
                readouts.push(readout(
                    "Friction available ÷ friction needed",
                    if weight > 0.0 {
                        2.0 * mu * found.squeeze / weight
                    } else {
                        0.0
                    },
                    "",
                ));
                readouts.push(readout(
                    "Closing moment at the knuckles",
                    found.moment,
                    "N·m",
                ));
                readouts.push(readout("FDS (both parts)", found.superficialis, "N"));
                readouts.push(readout("FDP", found.profundus, "N"));
                readouts.push(readout("Interossei (lumped)", found.interossei, "N"));
                readouts.push(readout(
                    "FDS + FDP per newton held",
                    if weight > 0.0 { flexors / weight } else { 0.0 },
                    "",
                ));
                readouts.push(readout(
                    "Strongest squeeze in this posture",
                    found.grip,
                    "N",
                ));
                readouts.push(readout(
                    "Share of the strongest squeeze used",
                    found.squeeze / found.grip.max(1e-9),
                    "",
                ));
                if found.squeeze > found.grip {
                    notice = "The fingers cannot squeeze this hard in this posture: the weight \
                              would slip."
                        .into();
                }
                let per_kg = if weight > 0.0 {
                    flexors / self.panel.get("mass")
                } else {
                    hold(&self.arm, self.panel.get("wrist"), GRAVITY, mu, safety)
                        .map(|one| one.superficialis + one.profundus)
                        .unwrap_or(0.0)
                };
                plots.push(PlotData {
                    name: "grip".into(),
                    series: vec![
                        model_series("Model", self.grip_curve.clone()),
                        measured_series(
                            "Men and women, wrist where they chose it: mean",
                            vec![
                                [WRIST_RANGE.0, MEASURED_GRIP.0],
                                [WRIST_RANGE.1, MEASURED_GRIP.0],
                            ],
                            GRIP_SOURCE,
                        ),
                        measured_series(
                            "Mean − 1 SD",
                            vec![
                                [WRIST_RANGE.0, MEASURED_GRIP.0 - MEASURED_GRIP.1],
                                [WRIST_RANGE.1, MEASURED_GRIP.0 - MEASURED_GRIP.1],
                            ],
                            GRIP_SOURCE,
                        ),
                    ],
                    cursor: Some([self.panel.get("wrist"), found.grip]),
                });
                plots.push(PlotData {
                    name: "flexors".into(),
                    series: vec![model_series(
                        format!("Friction {mu:.2}, squeeze {safety:.2} × the least"),
                        vec![[0.0, 0.0], [10.0, 10.0 * per_kg]],
                    )],
                    cursor: Some([self.panel.get("mass"), flexors]),
                });
            }
            Err(error) => notice = error.to_string(),
        }
        Frame {
            time: self.time,
            readouts,
            scene,
            plots,
            notice,
        }
    }
}
