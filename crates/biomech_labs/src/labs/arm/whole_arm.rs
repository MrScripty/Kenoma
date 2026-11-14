//! The whole arm model in any pose: bones, muscle paths, and the length and
//! leverage of one chosen muscle.

use biomech::multibody::Kinematics;
use biomech::path::PathState;
use biomech_arm::definition::Surface;
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

use super::bones::{Bones, Layout};
use super::measured::{peak_moment_arm, MURRAY_2002};
use super::support::{
    arm_error, atlas_arm, cite, coordinate, coordinate_label, elbow_arc, highest_first,
    label_column, line, measured_series, midpoint, model_series, model_sources, muscle_paths,
    muscles_crossing, plot_spec, readout, region_with_label_column, skeleton_error, sweep, tube,
    words, Region, Tag, ELBOW,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, MeshAsset, PlotData, Readout, Role};
use crate::{Lab, LabError};

/// Seconds for the elbow to go up and down its range once while playing.
const SWEEP_PERIOD: f64 = 12.0;
/// Step between plotted elbow angles, in degrees.
const CURVE_STEP: usize = 2;
/// Radius of a muscle's drawn line, in metres: the chosen one and the rest.
const CHOSEN_RADIUS: f64 = 0.005;
const OTHER_RADIUS: f64 = 0.002;
/// Width of the strip kept down the left of the arm for labels, in metres.
const LABEL_STRIP: f64 = 0.16;
/// The direction the arm is first seen from: from its outer side and a
/// little in front. The view itself is fitted to the pose (see `view`).
const HOME: Camera = Camera {
    target: [0.21, 1.0, 0.2],
    extent: [0.92, 0.88],
    azimuth: 28.0,
    elevation: 6.0,
};
/// The body that carries the shoulder blade and collar bone.
const TRUNK: &str = "thorax";

/// Which muscles are drawn beside the chosen one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
    All,
    Shoulder,
    Elbow,
    ForearmAndWrist,
    Hand,
    OnlyChosen,
}

impl Shown {
    const ALL: [Self; 6] = [
        Self::All,
        Self::Shoulder,
        Self::Elbow,
        Self::ForearmAndWrist,
        Self::Hand,
        Self::OnlyChosen,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Shoulder => "those that cross the shoulder",
            Self::Elbow => "those that cross the elbow",
            Self::ForearmAndWrist => "those that turn the forearm or move the wrist",
            Self::Hand => "those with tendons to the fingers and thumb",
            Self::OnlyChosen => "none: only the chosen one",
        }
    }
}

/// What a muscle acts on, found from the model: the joints at which its
/// length changes, and whether its tendon runs on to a finger or the thumb.
#[derive(Clone, Copy, Debug, Default)]
struct Reach {
    shoulder: bool,
    elbow: bool,
    forearm_or_wrist: bool,
    hand: bool,
}

impl Reach {
    fn within(self, shown: Shown) -> bool {
        match shown {
            Shown::All => true,
            Shown::Shoulder => self.shoulder,
            Shown::Elbow => self.elbow,
            // The muscles of the fingers and thumb cross the wrist too; they
            // have a group of their own.
            Shown::ForearmAndWrist => self.forearm_or_wrist && !self.hand,
            Shown::Hand => self.hand,
            Shown::OnlyChosen => false,
        }
    }
}

/// Whether a muscle's name says its tendon runs to a finger or the thumb:
/// the anatomical names of those muscles all hold one of these words.
fn moves_fingers(name: &str) -> bool {
    ["digitorum", "digiti", "indicis", "pollicis"]
        .iter()
        .any(|word| name.contains(word))
}
/// The default elbow angle and muscle, which the chapter's example uses.
const DEFAULT_ELBOW: f64 = 90.0;
const DEFAULT_MUSCLE: &str = "biceps_long";

pub(crate) struct WholeArmLab {
    arm: Arm,
    bones: Bones,
    panel: Panel,
    /// Index of the elbow among the joint coordinates.
    elbow: usize,
    /// What each muscle acts on, in model order.
    reach: Vec<Reach>,
    /// Moment arm of the chosen muscle about the elbow (millimetres) against
    /// elbow angle (degrees), the other joints being as the sliders set them.
    curve: Vec<[f64; 2]>,
    time: f64,
}

/// A slider's whole-degree limits for a coordinate's range in radians.
fn slider_limits(range: [f64; 2]) -> (f64, f64) {
    let (low, high) = (range[0].to_degrees().ceil(), range[1].to_degrees().floor());
    (low, high.max(low + 1.0))
}

impl WholeArmLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let arm = atlas_arm()?;
        let bones = Bones::load(&arm)?;
        let elbow = coordinate(&arm, ELBOW)?;
        let mut panel = Panel::new();
        for found in &arm.coordinates {
            let (low, high) = slider_limits(found.range);
            let wanted = if found.name == ELBOW {
                DEFAULT_ELBOW
            } else {
                0.0
            };
            panel = panel.range(
                &found.name,
                &coordinate_label(&found.name),
                "°",
                (low, high, 1.0),
                wanted.clamp(low, high),
                false,
            );
        }
        let names: Vec<String> = arm
            .model
            .muscles()
            .iter()
            .map(|muscle| words(&muscle.name))
            .collect();
        let options: Vec<&str> = names.iter().map(String::as_str).collect();
        let chosen = arm.muscle(DEFAULT_MUSCLE).unwrap_or(0);
        panel = panel.choice("muscle", "Muscle to read", &options, chosen);
        let groups: Vec<&str> = Shown::ALL.iter().map(|shown| shown.label()).collect();
        panel = panel.choice("shown", "Other muscles drawn", &groups, 0);

        // The joints at which each muscle's length changes, the others being
        // at zero.
        let mut reach = vec![Reach::default(); arm.model.muscles().len()];
        let rest = DVector::zeros(arm.coordinates.len());
        for (index, found) in arm.coordinates.iter().enumerate() {
            let crossing = muscles_crossing(&arm, index, &rest);
            for (reach, crosses) in reach.iter_mut().zip(crossing) {
                if !crosses {
                    continue;
                }
                if found.name.starts_with("shoulder") {
                    reach.shoulder = true;
                } else if found.name == ELBOW {
                    reach.elbow = true;
                } else {
                    reach.forearm_or_wrist = true;
                }
            }
        }
        for (reach, muscle) in reach.iter_mut().zip(arm.model.muscles()) {
            reach.hand = moves_fingers(&muscle.name);
        }
        let mut lab = Self {
            arm,
            bones,
            panel,
            elbow,
            reach,
            curve: Vec::new(),
            time: 0.0,
        };
        lab.curve = lab.moment_arm_curve();
        Ok(lab)
    }

    fn chosen(&self) -> usize {
        self.panel.get("muscle") as usize
    }

    fn shown(&self) -> Shown {
        Shown::ALL
            .get(self.panel.get("shown") as usize)
            .copied()
            .unwrap_or(Shown::All)
    }

    /// The space the arm fills, with a strip down its left for labels. While
    /// the lab plays, that is the space the arm sweeps through as the elbow
    /// goes up and down its range, so that the view holds still.
    fn region(&self) -> Option<Region> {
        let (low, high) = self.elbow_limits();
        let angles: Vec<f64> = if self.time > 0.0 {
            (0..=4)
                .map(|step| low + (high - low) * f64::from(step) / 4.0)
                .collect()
        } else {
            vec![self.elbow_angle()]
        };
        let mut points = Vec::new();
        for angle in angles {
            let kinematics = self
                .arm
                .model
                .skeleton()
                .kinematics(&self.pose(angle))
                .ok()?;
            points.extend(
                self.bones
                    .outline(&self.arm, &kinematics, &Layout::life_size(), None)
                    .ok()?,
            );
        }
        region_with_label_column(&HOME, &points, LABEL_STRIP)
    }

    /// The elbow slider's limits, in degrees.
    fn elbow_limits(&self) -> (f64, f64) {
        self.arm
            .coordinates
            .get(self.elbow)
            .map_or((0.0, 1.0), |found| slider_limits(found.range))
    }

    /// The elbow angle now, in degrees: the slider's value, swept up and
    /// down the joint's range while the lab plays.
    fn elbow_angle(&self) -> f64 {
        sweep(
            self.panel.get(ELBOW),
            self.elbow_limits(),
            self.time,
            SWEEP_PERIOD,
        )
    }

    /// The joint coordinates the sliders set, with the elbow at `elbow` degrees.
    fn pose(&self, elbow: f64) -> DVector<f64> {
        let mut q = DVector::from_iterator(
            self.arm.coordinates.len(),
            self.arm
                .coordinates
                .iter()
                .map(|found| self.panel.get(&found.name).to_radians()),
        );
        q[self.elbow] = elbow.to_radians();
        q
    }

    fn moment_arm_curve(&self) -> Vec<[f64; 2]> {
        let (low, high) = self.elbow_limits();
        let Some(muscle) = self.arm.model.muscles().get(self.chosen()) else {
            return Vec::new();
        };
        let mut angles: Vec<f64> = (low as i64..=high as i64)
            .step_by(CURVE_STEP)
            .map(|angle| angle as f64)
            .collect();
        if angles.last().is_some_and(|last| *last < high) {
            angles.push(high);
        }
        angles
            .into_iter()
            .filter_map(|angle| {
                let state = muscle
                    .path
                    .state(self.arm.model.skeleton(), &self.pose(angle))
                    .ok()?;
                Some([angle, 1e3 * state.moment_arms[self.elbow]])
            })
            .collect()
    }

    /// The surfaces the chosen muscle's path lies on, each drawn as a wire
    /// outline. Returns a label for each, with its radius.
    fn draw_wrapping_surfaces(
        &self,
        scene: &mut Vec<Item>,
        kinematics: &Kinematics,
    ) -> Result<Vec<Tag>, LabError> {
        let mut tags = Vec::new();
        let Some(definition) = self.arm.definition.muscles.get(self.chosen()) else {
            return Ok(tags);
        };
        for wrap in &definition.wraps {
            let body = self.arm.body(&wrap.body).ok_or_else(|| {
                LabError::Model(format!(
                    "a wrapping surface is on the unknown body `{}`",
                    wrap.body
                ))
            })?;
            let rotation = kinematics.rotation(body.link).map_err(skeleton_error)?;
            let carried = |at: &[f64; 3]| {
                self.arm
                    .carried(body, &Vector3::from(*at), kinematics)
                    .map_err(arm_error)
            };
            let (centre, axis, radius) = match &wrap.surface {
                Surface::Cylinder {
                    point: on_axis,
                    axis,
                    radius,
                    ..
                } => (
                    carried(on_axis)?,
                    rotation * Vector3::from(*axis).normalize(),
                    *radius,
                ),
                Surface::Sphere { centre, radius } => (carried(centre)?, Vector3::z(), *radius),
            };
            let helper = if axis.x.abs() < 0.9 {
                Vector3::x()
            } else {
                Vector3::y()
            };
            let u = axis.cross(&helper).normalize();
            let v = axis.cross(&u);
            let rim = |turn: f64| (u * turn.cos() + v * turn.sin()) * radius;
            // Two rims 10 cm apart, so that they stand clear of the bone on
            // both sides of the joint, joined by eight straight lines.
            let half = axis * 0.05;
            for end in [centre - half, centre + half] {
                let circle: Vec<Vector3<f64>> = (0..=36)
                    .map(|step| end + rim(f64::from(step) * std::f64::consts::PI / 18.0))
                    .collect();
                scene.push(line(&circle, Role::Guide));
            }
            for side in 0..8 {
                let offset = rim(f64::from(side) * std::f64::consts::FRAC_PI_4);
                scene.push(line(
                    &[centre - half + offset, centre + half + offset],
                    Role::Guide,
                ));
            }
            tags.push(Tag {
                text: format!("radius {:.1} mm", 1e3 * radius),
                names: centre,
            });
        }
        Ok(tags)
    }

    /// Readouts for the chosen muscle and, when its fibres would be slack or
    /// its path cannot be found, the reason.
    fn muscle_readouts(&self, path: &Result<PathState, String>) -> (Vec<Readout>, String) {
        let Some(muscle) = self.arm.model.muscles().get(self.chosen()) else {
            return (Vec::new(), String::new());
        };
        let name = words(&muscle.name);
        let path = match path {
            Ok(path) => path,
            Err(reason) => {
                return (
                    Vec::new(),
                    format!("In this pose the path of {name} has no solution: {reason}."),
                )
            }
        };
        // The muscle's own numbers from the model file, then what the pose
        // makes of them with the tendon at its slack length and the muscle
        // fully active and held still.
        let parameters = &muscle.parameters;
        let mut readouts = vec![
            readout("Path length", 1e3 * path.length, "mm"),
            readout(
                "Tendon slack length",
                1e3 * parameters.tendon_slack_length,
                "mm",
            ),
            readout(
                "Optimal fibre length",
                1e3 * parameters.optimal_fiber_length,
                "mm",
            ),
        ];
        let mut notice = String::new();
        match parameters.rigid_tendon(path.length, 0.0, 1.0) {
            Ok(state) => {
                readouts.push(readout(
                    "Fibre length ÷ optimal length",
                    state.norm_fiber_length,
                    "",
                ));
                readouts.push(readout(
                    "Maximum isometric force",
                    parameters.max_isometric_force,
                    "N",
                ));
                readouts.push(readout(
                    "Force when fully active, held still",
                    state.tendon_force,
                    "N",
                ));
                readouts.push(readout(
                    "Its torque about the elbow",
                    state.tendon_force * path.moment_arms[self.elbow],
                    "N·m",
                ));
            }
            Err(_) => {
                notice = format!(
                    "In this pose the path of {name} is shorter than its tendon, so its fibres \
                     are slack and have no length to report."
                );
            }
        }
        for (index, found) in self.arm.coordinates.iter().enumerate() {
            readouts.push(readout(
                format!("Moment arm: {}", words(&found.name)),
                1e3 * path.moment_arms[index],
                "mm",
            ));
        }
        (readouts, notice)
    }
}

impl Lab for WholeArmLab {
    fn describe(&self) -> Description {
        let muscles = self.arm.model.muscles().len();
        let mut sources = model_sources(&self.arm);
        cite(&mut sources, "bodyparts3d-2009", "Shapes of the bones.");
        cite(
            &mut sources,
            MURRAY_2002,
            "Peak elbow moment arms measured in ten cadaver arms.",
        );
        Description {
            name: "whole-arm".into(),
            title: "The whole arm: bones, muscle paths and leverage".into(),
            summary: format!(
                "The right arm of one man, built from an anatomy atlas: {} joint angles and \
                 {muscles} muscle paths, each one line held off the joints by wrapping surfaces. \
                 The chosen muscle is drawn thick, with its length and the wire outlines and \
                 radii of its wrapping surfaces; the plot shows its leverage at the elbow as the \
                 elbow bends, and playing the lab bends and straightens it. The shoulder blade \
                 is fixed, the elbow is an ideal hinge, the hand is one rigid piece and a muscle \
                 has no thickness.",
                self.arm.coordinates.len()
            ),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "moment-arm",
                "Leverage of the chosen muscle at the elbow",
                "elbow angle (°)",
                "moment arm (mm)",
            )],
            sources,
            camera: HOME,
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn assets(&self) -> Vec<MeshAsset> {
        self.bones.assets()
    }

    fn view(&self) -> Option<Camera> {
        self.region().map(|region| region.camera(&HOME))
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.reset();
        }
        self.curve = self.moment_arm_curve();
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
        let angle = self.elbow_angle();
        let q = self.pose(angle);
        let chosen = self.chosen();
        let mut scene = Vec::new();
        let mut readouts = vec![readout("Elbow angle", angle, "°")];
        let mut notice = String::new();
        let mut cursor = None;
        if let Ok(kinematics) = self.arm.model.skeleton().kinematics(&q) {
            if let Err(error) = self.bones.place(
                &mut scene,
                &self.arm,
                &kinematics,
                &Layout::life_size(),
                Role::Bone,
            ) {
                notice = error.to_string();
            }
            let paths = muscle_paths(&self.arm, &q, &kinematics);
            let shown = self.shown();
            let mut unsolved = Vec::new();
            let mut tags = Vec::new();
            for (index, (path, muscle)) in paths.iter().zip(self.arm.model.muscles()).enumerate() {
                let drawn = index == chosen
                    || self
                        .reach
                        .get(index)
                        .is_some_and(|reach| reach.within(shown));
                match path {
                    Ok(path) if index == chosen => {
                        tube(&mut scene, &path.points, CHOSEN_RADIUS, Role::Accent);
                        if let Some(middle) = midpoint(&path.points) {
                            tags.push(Tag {
                                text: format!("path {:.1} mm", 1e3 * path.length),
                                names: middle,
                            });
                        }
                        cursor = Some([angle, 1e3 * path.moment_arms[self.elbow]]);
                    }
                    Ok(path) if drawn => {
                        tube(&mut scene, &path.points, OTHER_RADIUS, Role::Muscle);
                    }
                    Ok(_) => {}
                    Err(_) if drawn => unsolved.push(words(&muscle.name)),
                    Err(_) => {}
                }
            }
            if let Some(path) = paths.get(chosen) {
                let (found, why) = self.muscle_readouts(path);
                readouts.extend(found);
                notice = why;
            }
            if notice.is_empty() && !unsolved.is_empty() {
                notice = format!(
                    "In this pose no path was found for: {}. They are not drawn.",
                    unsolved.join(", ")
                );
            }
            match self.draw_wrapping_surfaces(&mut scene, &kinematics) {
                Ok(found) => tags.extend(found),
                Err(error) => notice = error.to_string(),
            }
            if let Ok(arc) = elbow_arc(&self.arm, &kinematics, angle) {
                scene.push(arc);
            }
            // The shoulder blade and collar bone, which do not move: named at
            // the middle of the space they fill.
            if let Ok(fixed) =
                self.bones
                    .outline(&self.arm, &kinematics, &Layout::life_size(), Some(TRUNK))
            {
                if !fixed.is_empty() {
                    let middle = fixed.iter().sum::<Vector3<f64>>() / fixed.len() as f64;
                    tags.push(Tag {
                        text: "fixed to the trunk".into(),
                        names: middle,
                    });
                }
            }
            if let Some(region) = self.region() {
                highest_first(&region, &mut tags);
                label_column(&mut scene, &region, tags);
            }
        }

        let mut series = vec![model_series(
            format!(
                "{}: model",
                self.arm
                    .model
                    .muscles()
                    .get(chosen)
                    .map_or_else(String::new, |muscle| words(&muscle.name))
            ),
            self.curve.clone(),
        )];
        if let Some(peak) = self
            .arm
            .model
            .muscles()
            .get(chosen)
            .and_then(|muscle| peak_moment_arm(&muscle.name))
        {
            series.push(measured_series(
                format!(
                    "{}: mean measured peak, {} arms",
                    peak.muscle, peak.specimens
                ),
                vec![[peak.angle_mean, peak.mean]],
                MURRAY_2002,
            ));
            let [first, last] = peak.angle_range;
            let [smallest, largest] = peak.range;
            series.push(measured_series(
                "smallest and largest measured peak, earliest and latest angle",
                vec![
                    [first, smallest],
                    [first, largest],
                    [last, smallest],
                    [last, largest],
                ],
                MURRAY_2002,
            ));
        }
        Frame {
            time: self.time,
            readouts,
            scene,
            plots: vec![PlotData {
                name: "moment-arm".into(),
                series,
                cursor,
            }],
            notice,
        }
    }
}
