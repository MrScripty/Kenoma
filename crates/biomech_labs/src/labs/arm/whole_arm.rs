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
    arm_error, atlas_arm, callouts, cite, coordinate, coordinate_label, elbow_arc,
    elbow_arc_bounds, line, measured_series, midpoint, model_series, model_sources, muscle_points,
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
/// Share of the view's width kept down the left of the arm, as seen from
/// its own direction, for the column of labels: with the view's margin,
/// room for the longest label, "moves with the arm", in the book's view,
/// some 460 pixels across, in every pose of the chapter and with the arm
/// held out to the side. In a phone's view, some 340 pixels across, the
/// longest labels reach a little over the arm. More would leave the
/// outstretched arm small.
const LABEL_SHARE: f64 = 0.235;
/// Half the length of the wire outline drawn for a wrapping surface, in metres.
const WRAP_HALF_LENGTH: f64 = 0.05;
/// The direction the arm is first seen from: from its outer side and a
/// little in front. The view itself is fitted to the pose (see `view`).
const HOME: Camera = Camera {
    target: [0.21, 1.0, 0.2],
    extent: [0.92, 0.88],
    azimuth: 28.0,
    elevation: 6.0,
};
/// The body of the shoulder blade.
const SHOULDER_BLADE: &str = "scapula";

/// Which muscles are drawn beside the chosen one. The option texts are kept
/// short so that the control fits beside the view; the chapter names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shown {
    All,
    /// Those that cross the shoulder.
    Shoulder,
    /// Those that cross the elbow.
    Elbow,
    /// Those that turn the forearm or move the wrist, but not the fingers.
    ForearmAndWrist,
    /// Those with tendons to the fingers and thumb.
    Hand,
    /// None: only the chosen one.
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
            Self::Shoulder => "shoulder",
            Self::Elbow => "elbow",
            Self::ForearmAndWrist => "forearm and wrist",
            Self::Hand => "fingers and thumb",
            Self::OnlyChosen => "none",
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

/// A wrapping surface where the pose has it.
enum Wrapping {
    /// A cylinder: a point on its axis, the axis (a unit vector) and its
    /// radius.
    Cylinder {
        centre: Vector3<f64>,
        axis: Vector3<f64>,
        radius: f64,
    },
    /// A sphere: its centre and radius.
    Sphere { centre: Vector3<f64>, radius: f64 },
    /// A cylinder of elliptic section, the rib cage under the shoulder
    /// blade: a point on its axis, the axis (a unit vector), and the two
    /// half-widths of its section as vectors.
    Ribs {
        centre: Vector3<f64>,
        axis: Vector3<f64>,
        half_widths: [Vector3<f64>; 2],
    },
}

impl Wrapping {
    /// Points the outline drawn for the surface reaches: for a cylinder,
    /// both rims; for a sphere, its extent along each world axis.
    fn extent(&self) -> Vec<Vector3<f64>> {
        let sides = [Vector3::x(), Vector3::y(), Vector3::z()];
        match *self {
            Self::Cylinder {
                centre,
                axis,
                radius,
            } => [-WRAP_HALF_LENGTH, WRAP_HALF_LENGTH]
                .into_iter()
                .flat_map(|end| {
                    sides.into_iter().flat_map(move |side| {
                        [
                            centre + axis * end + side * radius,
                            centre + axis * end - side * radius,
                        ]
                    })
                })
                .collect(),
            Self::Sphere { centre, radius } => sides
                .into_iter()
                .flat_map(|side| [centre + side * radius, centre - side * radius])
                .collect(),
            Self::Ribs {
                centre,
                axis,
                half_widths: [u, v],
            } => [-WRAP_HALF_LENGTH, WRAP_HALF_LENGTH]
                .into_iter()
                .flat_map(|end| circle(centre + axis * end, u, v, 1.0))
                .collect(),
        }
    }
}

/// A circle of 36 straight pieces about `centre` in the plane of the unit
/// vectors `u` and `v`, which are at right angles.
fn circle(
    centre: Vector3<f64>,
    u: Vector3<f64>,
    v: Vector3<f64>,
    radius: f64,
) -> Vec<Vector3<f64>> {
    (0..=36)
        .map(|step| {
            let turn = f64::from(step) * std::f64::consts::PI / 18.0;
            centre + (u * turn.cos() + v * turn.sin()) * radius
        })
        .collect()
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

    /// Whether the muscle `index` is drawn: the chosen one, and those of the
    /// group asked for.
    fn drawn(&self, index: usize) -> bool {
        let shown = self.shown();
        index == self.chosen()
            || self
                .reach
                .get(index)
                .is_some_and(|reach| reach.within(shown))
    }

    /// Points that mark out what is drawn in the pose `kinematics`: the
    /// bones, the muscles drawn, the chosen muscle's wrapping surfaces and
    /// the elbow's arc.
    fn outline(&self, kinematics: &Kinematics) -> Option<Vec<Vector3<f64>>> {
        let mut points = self
            .bones
            .outline(&self.arm, kinematics, &Layout::life_size(), None)
            .ok()?;
        points.extend(muscle_points(&self.arm, kinematics, |index| self.drawn(index)).ok()?);
        for surface in self.wrapping_surfaces(kinematics).ok()? {
            points.extend(surface.extent());
        }
        points.extend(elbow_arc_bounds(&self.arm, kinematics)?);
        Some(points)
    }

    /// The space taken by what is drawn in the pose `kinematics`, with a
    /// strip down its left for the labels. It is fitted to the pose of the
    /// moment, also while the lab plays, so that the arm fills the view
    /// whether it is folded or outstretched; the viewers glide from one such
    /// view to the next.
    fn region(&self, kinematics: &Kinematics) -> Option<Region> {
        region_with_label_column(&HOME, &self.outline(kinematics)?, LABEL_SHARE)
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

    /// The surfaces the chosen muscle's path lies on, in the pose
    /// `kinematics`.
    fn wrapping_surfaces(&self, kinematics: &Kinematics) -> Result<Vec<Wrapping>, LabError> {
        let mut surfaces = Vec::new();
        let Some(definition) = self.arm.muscle_definitions.get(self.chosen()) else {
            return Ok(surfaces);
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
            surfaces.push(match &wrap.surface {
                Surface::Cylinder {
                    point: on_axis,
                    axis,
                    radius,
                    ..
                } => Wrapping::Cylinder {
                    centre: carried(on_axis)?,
                    axis: rotation * Vector3::from(*axis).normalize(),
                    radius: *radius,
                },
                Surface::Sphere { centre, radius } => Wrapping::Sphere {
                    centre: carried(centre)?,
                    radius: *radius,
                },
                // Drawn as its head's sphere (shoulder round 6).
                Surface::HeadAndNeck { centre, radius, .. } => Wrapping::Sphere {
                    centre: carried(centre)?,
                    radius: *radius,
                },
                Surface::EllipticCylinder {
                    point: on_axis,
                    axis,
                    major,
                    radii: [wide, narrow],
                } => {
                    let along = Vector3::from(*axis).normalize();
                    let major = Vector3::from(*major).normalize();
                    Wrapping::Ribs {
                        centre: carried(on_axis)?,
                        axis: rotation * along,
                        half_widths: [
                            rotation * major * *wide,
                            rotation * along.cross(&major) * *narrow,
                        ],
                    }
                }
            });
        }
        Ok(surfaces)
    }

    /// Draws each of the chosen muscle's wrapping surfaces as a wire
    /// outline: a cylinder as two rims joined by eight straight lines, a
    /// sphere as three great circles at right angles. Returns a label for
    /// each, with its radius.
    fn draw_wrapping_surfaces(
        &self,
        scene: &mut Vec<Item>,
        kinematics: &Kinematics,
    ) -> Result<Vec<Tag>, LabError> {
        let mut tags = Vec::new();
        for surface in self.wrapping_surfaces(kinematics)? {
            let (centre, size) = match surface {
                Wrapping::Cylinder {
                    centre,
                    axis,
                    radius,
                } => {
                    let helper = if axis.x.abs() < 0.9 {
                        Vector3::x()
                    } else {
                        Vector3::y()
                    };
                    let u = axis.cross(&helper).normalize();
                    let v = axis.cross(&u);
                    // Two rims 10 cm apart, so that they stand clear of the
                    // bone on both sides of the joint, joined by eight
                    // straight lines.
                    let half = axis * WRAP_HALF_LENGTH;
                    for end in [centre - half, centre + half] {
                        scene.push(line(&circle(end, u, v, radius), Role::Guide));
                    }
                    for side in 0..8 {
                        let turn = f64::from(side) * std::f64::consts::FRAC_PI_4;
                        let offset = (u * turn.cos() + v * turn.sin()) * radius;
                        scene.push(line(
                            &[centre - half + offset, centre + half + offset],
                            Role::Guide,
                        ));
                    }
                    (centre, format!("radius {:.1} mm", 1e3 * radius))
                }
                Wrapping::Ribs {
                    centre,
                    axis,
                    half_widths: [u, v],
                } => {
                    let half = axis * WRAP_HALF_LENGTH;
                    for end in [centre - half, centre + half] {
                        scene.push(line(&circle(end, u, v, 1.0), Role::Guide));
                    }
                    (
                        centre,
                        format!(
                            "rib cage, half-widths {:.0} and {:.0} mm",
                            1e3 * u.norm(),
                            1e3 * v.norm()
                        ),
                    )
                }
                Wrapping::Sphere { centre, radius } => {
                    let (x, y, z) = (Vector3::x(), Vector3::y(), Vector3::z());
                    for (u, v) in [(x, y), (y, z), (z, x)] {
                        scene.push(line(&circle(centre, u, v, radius), Role::Guide));
                    }
                    (centre, format!("radius {:.1} mm", 1e3 * radius))
                }
            };
            tags.push(Tag {
                text: size,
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
                 radii of its wrapping surfaces, and the others thin and pale; the plot shows its leverage at the elbow as the \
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
        let kinematics = self
            .arm
            .model
            .skeleton()
            .kinematics(&self.pose(self.elbow_angle()))
            .ok()?;
        self.region(&kinematics).map(|region| region.camera(&HOME))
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
            let mut unsolved = Vec::new();
            let mut tags = Vec::new();
            let mut chosen_path = None;
            for (index, muscle) in self.arm.model.muscles().iter().enumerate() {
                // Only the paths drawn are found: the others cost a search
                // each and show nothing.
                if !self.drawn(index) {
                    continue;
                }
                let path = muscle
                    .path
                    .state_in(self.arm.model.skeleton(), &q, &kinematics)
                    .map_err(|error| error.to_string());
                match &path {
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
                    // The others are background to the chosen one: thinner,
                    // and in the viewers' pale, see-through colour.
                    Ok(path) => tube(&mut scene, &path.points, OTHER_RADIUS, Role::Reference),
                    Err(_) if index != chosen => unsolved.push(words(&muscle.name)),
                    Err(_) => {}
                }
                if index == chosen {
                    chosen_path = Some(path);
                }
            }
            if let Some(path) = &chosen_path {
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
            if let Ok((arc, tag)) = elbow_arc(&self.arm, &kinematics, angle) {
                scene.push(arc);
                tags.push(tag);
            }
            // The shoulder blade, which no slider turns by itself: named at
            // the middle of the space it fills.
            if let Ok(blade) = self.bones.outline(
                &self.arm,
                &kinematics,
                &Layout::life_size(),
                Some(SHOULDER_BLADE),
            ) {
                if !blade.is_empty() {
                    let middle = blade.iter().sum::<Vector3<f64>>() / blade.len() as f64;
                    tags.push(Tag {
                        text: "moves with the arm".into(),
                        names: middle,
                    });
                }
            }
            if let Some(outline) = self.outline(&kinematics) {
                callouts(&mut scene, tags, &outline);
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
