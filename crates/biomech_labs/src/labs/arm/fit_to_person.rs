//! One man's arm made the size of another person, and its strength set
//! beside that person's measured strength, one person at a time.

use biomech::model::Tendon;
use biomech::muscle::unit::MuscleError;
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

use super::support::{
    arm_error, atlas_arm, bar, cite, label, measured_series, model_series, model_sources,
    muscle_paths, plot_spec, pose, readout, skeleton_error, words,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Readout, Role};
use crate::{Lab, LabError};

/// Registry id of Holzbaur, Delp, Gold & Murray (2007), the strength study.
const HOLZBAUR_2007_STRENGTH: &str = "holzbaur2007mom";
/// Seconds each person is shown for while the lab plays.
const PERSON_SECONDS: f64 = 3.0;
/// The activation of a muscle at rest: the lowest the muscle model accepts.
const RESTING: f64 = 0.01;

/// One person of Holzbaur et al. (2007, Table 1): stature (m), body mass
/// (kg) and the largest isometric moment (N·m) held in each motion, in the
/// order of [`MOTIONS`].
pub(super) struct Person {
    pub(super) name: &'static str,
    pub(super) man: bool,
    pub(super) stature: f64,
    pub(super) body_mass: f64,
    pub(super) moments: [f64; 6],
}

pub(super) const PEOPLE: [Person; 10] = [
    Person {
        name: "M1",
        man: true,
        stature: 1.727,
        body_mass: 72.6,
        moments: [75.1, 81.4, 78.2, 62.3, 22.7, 14.0],
    },
    Person {
        name: "M2",
        man: true,
        stature: 1.753,
        body_mass: 83.9,
        moments: [55.6, 91.1, 68.3, 57.6, 26.6, 12.9],
    },
    Person {
        name: "M3",
        man: true,
        stature: 1.753,
        body_mass: 93.0,
        moments: [79.7, 111.7, 90.8, 52.3, 37.2, 19.3],
    },
    Person {
        name: "M4",
        man: true,
        stature: 1.778,
        body_mass: 72.6,
        moments: [79.3, 88.9, 82.1, 69.1, 22.4, 9.8],
    },
    Person {
        name: "M5",
        man: true,
        stature: 1.88,
        body_mass: 86.2,
        moments: [82.3, 95.6, 78.1, 61.4, 18.9, 13.8],
    },
    Person {
        name: "F1",
        man: false,
        stature: 1.575,
        body_mass: 49.9,
        moments: [31.6, 43.0, 23.5, 23.1, 10.3, 6.7],
    },
    Person {
        name: "F2",
        man: false,
        stature: 1.626,
        body_mass: 49.9,
        moments: [39.2, 48.0, 35.2, 28.4, 7.6, 6.7],
    },
    Person {
        name: "F3",
        man: false,
        stature: 1.626,
        body_mass: 59.0,
        moments: [28.3, 42.8, 38.0, 24.0, 14.4, 6.8],
    },
    Person {
        name: "F4",
        man: false,
        stature: 1.651,
        body_mass: 52.2,
        moments: [41.3, 43.5, 32.4, 23.5, 8.6, 7.0],
    },
    Person {
        name: "F5",
        man: false,
        stature: 1.778,
        body_mass: 72.6,
        moments: [34.4, 33.3, 30.3, 26.2, 12.4, 4.8],
    },
];

/// One measured motion: the coordinate it turns, whether it turns it the
/// positive way, the posture it was measured in (degrees), and its name.
pub(super) struct Motion {
    pub(super) name: &'static str,
    coordinate: &'static str,
    positive: bool,
    posture: &'static [(&'static str, f64)],
}

/// The postures of Holzbaur et al. (2007, Methods): the shoulder at 60° of
/// abduction with the elbow straight and the forearm in neutral rotation;
/// the elbow at 90° with the forearm supinated and the arm at the side; the
/// wrist straight with the forearm pronated and the elbow at 90°. The
/// model's forearm is turned 75° from the thumb-up position for supinated,
/// 70° for pronated, short of the ends of its range.
pub(super) const MOTIONS: [Motion; 6] = [
    Motion {
        name: "Shoulder: raising sideways",
        coordinate: "shoulder_abduction",
        positive: true,
        posture: &[("shoulder_abduction", 60.0)],
    },
    Motion {
        name: "Shoulder: pulling down",
        coordinate: "shoulder_abduction",
        positive: false,
        posture: &[("shoulder_abduction", 60.0)],
    },
    Motion {
        name: "Elbow: bending",
        coordinate: "elbow_flexion",
        positive: true,
        posture: &[("elbow_flexion", 90.0), ("forearm_pronation", -75.0)],
    },
    Motion {
        name: "Elbow: straightening",
        coordinate: "elbow_flexion",
        positive: false,
        posture: &[("elbow_flexion", 90.0), ("forearm_pronation", -75.0)],
    },
    Motion {
        name: "Wrist: bending toward the palm",
        coordinate: "wrist_flexion",
        positive: true,
        posture: &[("elbow_flexion", 90.0), ("forearm_pronation", 70.0)],
    },
    Motion {
        name: "Wrist: bending back",
        coordinate: "wrist_flexion",
        positive: false,
        posture: &[("elbow_flexion", 90.0), ("forearm_pronation", 70.0)],
    },
];

/// How the model's muscle grows with the person.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Rule {
    /// Every mass, muscle volume among them, in proportion to body mass.
    BodyMass,
    /// Every mass in proportion to stature cubed: the person is given the
    /// atlas man's build at their own stature, whatever they weigh.
    StatureCubed,
}

const RULES: [Rule; 2] = [Rule::BodyMass, Rule::StatureCubed];

/// The largest isometric torque the muscles can hold about a coordinate in
/// pose `q`, both ways, as positive numbers: the muscles that turn it the
/// wanted way fully active, the others at rest, each tendon stretched until
/// it balances its fibres.
fn strength(arm: &Arm, coordinate: &str, q: &DVector<f64>) -> Result<(f64, f64), LabError> {
    let index = arm.coordinate(coordinate).ok_or_else(|| {
        LabError::Model(format!("the arm model has no coordinate `{coordinate}`"))
    })?;
    let kinematics = arm.model.skeleton().kinematics(q).map_err(skeleton_error)?;
    let (mut positive, mut negative) = (0.0, 0.0);
    for (muscle, path) in arm
        .model
        .muscles()
        .iter()
        .zip(muscle_paths(arm, q, &kinematics))
    {
        let path = path.map_err(|reason| {
            LabError::Model(format!("the path of {}: {reason}", words(&muscle.name)))
        })?;
        let lever = path.moment_arms.get(index).copied().unwrap_or(0.0);
        if lever.abs() < 1e-9 {
            continue;
        }
        let pull =
            |activation: f64| match muscle.parameters.equilibrium(path.length, 0.0, activation) {
                Ok(state) => Ok(state.tendon_force),
                // Shorter than its tendon: the muscle hangs slack.
                Err(MuscleError::TooShort { .. }) => Ok(0.0),
                Err(error) => Err(LabError::Model(format!("{}: {error}", words(&muscle.name)))),
            };
        let (active, resting) = (lever * pull(1.0)?, lever * pull(RESTING)?);
        if lever > 0.0 {
            positive += active;
            negative += resting;
        } else {
            negative += active;
            positive += resting;
        }
    }
    Ok((positive, -negative))
}

/// The model's strength in the six motions, in the order of [`MOTIONS`].
fn strengths(arm: &Arm) -> Result<[f64; 6], LabError> {
    let mut found = [0.0; 6];
    for (value, motion) in found.iter_mut().zip(&MOTIONS) {
        let q = pose(arm, motion.posture)?;
        let (positive, negative) = strength(arm, motion.coordinate, &q)?;
        *value = if motion.positive { positive } else { negative };
    }
    Ok(found)
}

/// The size the atlas arm is scaled to for a person under a rule: stature,
/// then the body mass handed to the scaling.
fn scaled_size(atlas: &Arm, rule: Rule, stature: f64, body_mass: f64) -> (f64, f64) {
    let subject = &atlas.definition.subject;
    match rule {
        Rule::BodyMass => (stature, body_mass),
        Rule::StatureCubed => (
            stature,
            subject.body_mass_kg * (stature / subject.stature_m).powi(3),
        ),
    }
}

fn scaled_strengths(atlas: &Arm, stature: f64, mass: f64) -> Result<[f64; 6], LabError> {
    let arm = atlas
        .definition
        .clone()
        .scaled(stature, mass)
        .and_then(|definition| Arm::assemble(definition, Tendon::Rigid))
        .map_err(arm_error)?;
    strengths(&arm)
}

/// The bar chart, in metres of the scene.
const NAME_COLUMN: f64 = 0.0;
const BAR_START: f64 = 0.55;
const PER_NM: f64 = 0.006;
const VALUE_GAP: f64 = 0.22;
const ROW_SPACING: f64 = 0.065;
const BAR_HALF_HEIGHT: f64 = 0.018;
const TOP_ROW: f64 = 0.0;

pub(crate) struct FitToPersonLab {
    atlas: Arm,
    panel: Panel,
    /// The model's strength at its own size.
    own: [f64; 6],
    /// The model's strength scaled to each person, under each rule (in the
    /// order of [`RULES`], then of [`PEOPLE`]).
    scaled: Vec<Vec<[f64; 6]>>,
    time: f64,
}

impl FitToPersonLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let atlas = atlas_arm()?;
        let own = strengths(&atlas)?;
        let mut scaled = Vec::new();
        for rule in RULES {
            let mut for_rule = Vec::new();
            for person in &PEOPLE {
                let (stature, mass) = scaled_size(&atlas, rule, person.stature, person.body_mass);
                for_rule.push(scaled_strengths(&atlas, stature, mass)?);
            }
            scaled.push(for_rule);
        }
        let names: Vec<String> = PEOPLE
            .iter()
            .map(|person| {
                format!(
                    "{}: {}, {} m, {} kg",
                    person.name,
                    if person.man { "man" } else { "woman" },
                    person.stature,
                    person.body_mass
                )
            })
            .collect();
        let options: Vec<&str> = names.iter().map(String::as_str).collect();
        let panel = Panel::new()
            .choice("person", "Person measured", &options, 0)
            .choice(
                "rule",
                "Muscle volume grows with",
                &["body mass", "stature cubed"],
                0,
            );
        Ok(Self {
            atlas,
            panel,
            own,
            scaled,
            time: 0.0,
        })
    }

    /// The person shown: the one chosen, and while the lab plays each of
    /// the others in turn, `PERSON_SECONDS` apiece.
    fn person(&self) -> usize {
        let chosen = (self.panel.get("person") as usize).min(PEOPLE.len() - 1);
        let turns = (self.time / PERSON_SECONDS).floor() as usize;
        (chosen + turns) % PEOPLE.len()
    }

    fn rule(&self) -> usize {
        (self.panel.get("rule") as usize).min(RULES.len() - 1)
    }

    fn model_for(&self, person: usize) -> [f64; 6] {
        self.scaled
            .get(self.rule())
            .and_then(|for_rule| for_rule.get(person))
            .copied()
            .unwrap_or([0.0; 6])
    }

    fn draw(&self, scene: &mut Vec<Item>, model: &[f64; 6], measured: &[f64; 6]) {
        let mut row = TOP_ROW;
        scene.push(label(
            &Vector3::new(BAR_START, row + ROW_SPACING, 0.0),
            "Largest torque held: model (upper bar) and person measured (lower bar)",
        ));
        for ((motion, model), measured) in MOTIONS.iter().zip(model).zip(measured) {
            scene.push(label(&Vector3::new(NAME_COLUMN, row, 0.0), motion.name));
            for (value, role, what) in [
                (*model, Role::Muscle, "model"),
                (*measured, Role::Reference, "measured"),
            ] {
                let end = BAR_START + PER_NM * value;
                scene.push(bar(BAR_START, end, row, 0.0, BAR_HALF_HEIGHT, role));
                scene.push(label(
                    &Vector3::new(end + VALUE_GAP, row, 0.0),
                    format!("{what} {value:.1} N·m"),
                ));
                row -= ROW_SPACING;
            }
            scene.push(label(
                &Vector3::new(NAME_COLUMN, row + 0.5 * ROW_SPACING, 0.0),
                format!("model ÷ measured {:.2}", model / measured),
            ));
            row -= 0.6 * ROW_SPACING;
        }
        // The ruler under the bars, in newton metres.
        for tick in [0.0, 25.0, 50.0, 75.0, 100.0] {
            let x = BAR_START + PER_NM * tick;
            let text = if tick == 0.0 {
                "0 N·m".to_string()
            } else {
                format!("{tick:.0}")
            };
            scene.push(label(&Vector3::new(x, row, 0.0), text));
        }
    }

    /// Elbow torque against body mass: the model scaled to each person, and
    /// each person measured.
    fn plot(&self, name: &str, motion: usize) -> PlotData {
        let mut model: Vec<[f64; 2]> = (0..PEOPLE.len())
            .filter_map(|index| {
                let person = PEOPLE.get(index)?;
                Some([person.body_mass, *self.model_for(index).get(motion)?])
            })
            .collect();
        model.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let measured = |man: bool| -> Vec<[f64; 2]> {
            PEOPLE
                .iter()
                .filter(|person| person.man == man)
                .filter_map(|person| Some([person.body_mass, *person.moments.get(motion)?]))
                .collect()
        };
        let cursor = PEOPLE.get(self.person()).and_then(|person| {
            Some([
                person.body_mass,
                *self.model_for(self.person()).get(motion)?,
            ])
        });
        PlotData {
            name: name.into(),
            series: vec![
                model_series("model scaled to each person", model),
                measured_series("five men measured", measured(true), HOLZBAUR_2007_STRENGTH),
                measured_series(
                    "five women measured",
                    measured(false),
                    HOLZBAUR_2007_STRENGTH,
                ),
            ],
            cursor,
        }
    }
}

impl Lab for FitToPersonLab {
    fn describe(&self) -> Description {
        let subject = &self.atlas.definition.subject;
        let mut sources = model_sources(&self.atlas);
        cite(
            &mut sources,
            HOLZBAUR_2007_STRENGTH,
            "Stature, body mass and largest isometric moments of ten people.",
        );
        cite(
            &mut sources,
            "deleva1996",
            "Proportional scaling of body segments to another stature and body mass.",
        );
        Description {
            name: "fit-to-person".into(),
            title: "One man's arm made another person's size".into(),
            summary: format!(
                "The arm model is of one man, {} m and {} kg. Choose a person whose strength was \
                 measured: the model is scaled in proportion to that person's stature, with its \
                 muscle volume grown either with body mass or with stature cubed, and the \
                 largest torque it can hold in six motions is set beside the person's. Playing \
                 the lab shows each of the ten people in turn. Scaling keeps the atlas man's shape: no person's own bones, muscles or attachments \
                 enter.",
                subject.stature_m, subject.body_mass_kg
            ),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "elbow-bending",
                    "Elbow bending at 90°: torque against body mass",
                    "body mass (kg)",
                    "torque (N·m)",
                ),
                plot_spec(
                    "elbow-straightening",
                    "Elbow straightening at 90°: torque against body mass",
                    "body mass (kg)",
                    "torque (N·m)",
                ),
            ],
            sources,
            camera: Camera {
                target: [0.6, -0.42, 0.0],
                extent: [1.9, 1.25],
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
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time += seconds.max(0.0);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let index = self.person();
        let mut scene = Vec::new();
        let mut readouts: Vec<Readout> = Vec::new();
        let Some(person) = PEOPLE.get(index) else {
            return Frame {
                time: self.time,
                readouts,
                scene,
                plots: Vec::new(),
                notice: "No such person.".into(),
            };
        };
        let subject = &self.atlas.definition.subject;
        let rule = RULES.get(self.rule()).copied().unwrap_or(Rule::BodyMass);
        let (stature, mass) = scaled_size(&self.atlas, rule, person.stature, person.body_mass);
        let (length, volume) = (stature / subject.stature_m, mass / subject.body_mass_kg);
        readouts.push(readout("Stature", person.stature, "m"));
        readouts.push(readout("Body mass", person.body_mass, "kg"));
        readouts.push(readout("Every length ×", length, ""));
        readouts.push(readout("Every muscle volume ×", volume, ""));
        readouts.push(readout(
            "Every maximum isometric force ×",
            volume / length,
            "",
        ));
        let model = self.model_for(index);
        for (((motion, model), measured), own) in MOTIONS
            .iter()
            .zip(&model)
            .zip(&person.moments)
            .zip(&self.own)
        {
            readouts.push(readout(format!("{}: model", motion.name), *model, "N·m"));
            readouts.push(readout(
                format!("{}: measured", motion.name),
                *measured,
                "N·m",
            ));
            readouts.push(readout(
                format!("{}: model ÷ measured", motion.name),
                model / measured,
                "",
            ));
            readouts.push(readout(
                format!("{}: model at its own size", motion.name),
                *own,
                "N·m",
            ));
        }
        // The mean ratio over the five men, for the rule chosen.
        for (motion_index, motion) in MOTIONS.iter().enumerate() {
            let ratios: Vec<f64> = PEOPLE
                .iter()
                .enumerate()
                .filter(|(_, person)| person.man)
                .filter_map(|(at, person)| {
                    Some(self.model_for(at).get(motion_index)? / person.moments.get(motion_index)?)
                })
                .collect();
            let mean = ratios.iter().sum::<f64>() / ratios.len().max(1) as f64;
            readouts.push(readout(
                format!("{}: five men, mean of model ÷ measured", motion.name),
                mean,
                "",
            ));
        }
        scene.push(label(
            &Vector3::new(NAME_COLUMN, TOP_ROW + 2.0 * ROW_SPACING, 0.0),
            format!(
                "{}: {}, {} m, {} kg",
                person.name,
                if person.man { "man" } else { "woman" },
                person.stature,
                person.body_mass
            ),
        ));
        self.draw(&mut scene, &model, &person.moments);
        Frame {
            time: self.time,
            readouts,
            scene,
            plots: vec![
                self.plot("elbow-bending", 2),
                self.plot("elbow-straightening", 3),
            ],
            notice: String::new(),
        }
    }
}
