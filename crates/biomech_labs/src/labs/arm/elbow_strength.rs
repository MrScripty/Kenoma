//! How strongly the arm can bend and straighten the elbow at each angle,
//! which muscles supply that strength, and how it compares with measurement
//! once the arm is scaled to the size of the people measured.

use biomech::model::Tendon;
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

use super::bones::{Bones, Layout};
use super::measured::{
    TorqueAtAngle, EXTENSION_TORQUE, FLEXION_TORQUE, FREY_LAW_2012, MEASURED_BODY_MASS,
    MEASURED_FOREARM_PRONATION, MEASURED_SHOULDER_FLEXION, MEASURED_STATURE,
};
use super::strength::{strength, Lever, Strength};
use super::support::{
    arm_error, atlas_arm, bar, cite, coordinate, label, landmark, measured_series, model_series,
    model_sources, muscle_paths, plot_spec, pose, readout, sweep, tube, words, ELBOW,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, MeshAsset, PlotData, Readout, Role};
use crate::{Lab, LabError};

/// The elbow angles the lab covers, in degrees: the range that was measured.
const FIRST_ANGLE: f64 = 15.0;
const LAST_ANGLE: f64 = 110.0;
const ANGLE_STEP: f64 = 5.0;
/// Seconds for the elbow to go up and down that range once while playing.
const SWEEP_PERIOD: f64 = 12.0;
/// A muscle is given its own bar when it supplies at least this share of the
/// strength in its direction; smaller ones are added together.
const OWN_BAR_SHARE: f64 = 0.02;
/// The most muscles given their own bar in one direction, so that the chart
/// keeps its size however many muscles the model has.
const MOST_BARS: usize = 4;
/// The bar chart, in metres of the scene. It is laid out to be read in the
/// book's view, about 460 pixels wide, where a metre of this scene is some
/// 277 pixels: a column 195 pixels wide for the longest muscle name, bars up
/// to 115 pixels long, room for a value after the longest bar, and rows 21
/// pixels apart, a little more than a label is high.
const NAME_COLUMN: f64 = 0.375;
const BAR_START: f64 = 0.78;
const LONGEST_BAR: f64 = 0.42;
const VALUE_GAP: f64 = 0.2;
const HEADING_COLUMN: f64 = 0.8;
const TOP_ROW: f64 = 0.0;
const ROW_SPACING: f64 = 0.075;
const BAR_HALF_HEIGHT: f64 = 0.016;
/// The arm is drawn small above the chart to show the posture: this fraction
/// of life size, with its shoulder at this point of the scene.
const FIGURE_SIZE: f64 = 0.6;
const FIGURE_SHOULDER: [f64; 3] = [0.16, 0.45, 0.0];
/// The two lines that say what the figure shows, centred here, one row apart.
const POSTURE_TEXT: [f64; 2] = [1.08, 0.3];
/// The view of the chart in a view as wide as the book's.
const WIDE_VIEW: Camera = Camera {
    target: [0.8, -0.2, 0.0],
    extent: [1.66, 1.5],
    azimuth: 0.0,
    elevation: 0.0,
};

/// A view narrower than this many pixels, as on a phone, gets the narrow
/// chart: a 3D view there is some 260 to 390 pixels wide, where the wide
/// chart's rows would be closer together than its labels are high.
const NARROW_VIEW_PIXELS: f64 = 400.0;
/// The narrow chart, in metres of the scene. Its view is a metre wide and
/// about twice as high, as tall as the book lets a phone's view be: in the
/// narrowest view, 266 by 532 pixels, a metre is some 256 pixels. The
/// figure of the arm is at the top, with what it shows below it. Each bar
/// has a line of text just above it with its muscle's name and what it
/// supplies, centred on the chart; the bars start at the left, 27 pixels
/// apart.
const NARROW_MIDDLE: f64 = 0.5;
const NARROW_BAR_START: f64 = 0.05;
const NARROW_LONGEST_BAR: f64 = 0.9;
const NARROW_BAR_HALF_HEIGHT: f64 = 0.01;
/// From the middle of a bar up to the middle of its line of text.
const NARROW_TEXT_ABOVE_BAR: f64 = 0.052;
/// From one bar to the next.
const NARROW_ROW_SPACING: f64 = 0.104;
/// From a heading down to the first line of text below it.
const NARROW_HEADING_SPACING: f64 = 0.1;
/// The figure's shoulder, and the first line of what the figure shows,
/// below the lowest the hand reaches at the largest stature.
const NARROW_FIGURE_SHOULDER: [f64; 3] = [0.38, -0.12, 0.0];
const NARROW_POSTURE_TEXT: [f64; 2] = [NARROW_MIDDLE, -0.6];
/// From one line of text to the next, where a line has no bar below it.
const NARROW_LINE_SPACING: f64 = 0.085;
const NARROW_TOP_ROW: f64 = -0.78;
const NARROW_VIEW: Camera = Camera {
    target: [NARROW_MIDDLE, -1.05, 0.0],
    extent: [1.0, 2.08],
    azimuth: 0.0,
    elevation: 0.0,
};

/// How the chart is laid out: for a view as wide as the book's, with a
/// column of names beside the bars, or for a narrow view, with each bar's
/// name and value above it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Chart {
    Wide,
    Narrow,
}

impl Chart {
    fn camera(self) -> Camera {
        match self {
            Self::Wide => WIDE_VIEW,
            Self::Narrow => NARROW_VIEW,
        }
    }

    /// Where the figure's shoulder is drawn.
    fn figure_shoulder(self) -> Vector3<f64> {
        Vector3::from(match self {
            Self::Wide => FIGURE_SHOULDER,
            Self::Narrow => NARROW_FIGURE_SHOULDER,
        })
    }

    /// The middle of the first line that says what the figure shows.
    fn posture_text(self) -> [f64; 2] {
        match self {
            Self::Wide => POSTURE_TEXT,
            Self::Narrow => NARROW_POSTURE_TEXT,
        }
    }

    /// From one line of text to the next, where a line has no bar below it.
    fn line_spacing(self) -> f64 {
        match self {
            Self::Wide => ROW_SPACING,
            Self::Narrow => NARROW_LINE_SPACING,
        }
    }

    /// The height of the first group's heading.
    fn top_row(self) -> f64 {
        match self {
            Self::Wide => TOP_ROW,
            Self::Narrow => NARROW_TOP_ROW,
        }
    }

    /// The length of the bar of the largest torque any one muscle supplies.
    fn longest_bar(self) -> f64 {
        match self {
            Self::Wide => LONGEST_BAR,
            Self::Narrow => NARROW_LONGEST_BAR,
        }
    }
}

/// Largest isometric elbow torque in pose `q`: bending is the positive way.
fn elbow_strength(arm: &Arm, q: &DVector<f64>) -> Result<Strength, LabError> {
    strength(arm, coordinate(arm, ELBOW)?, q)
}

/// The posture the measured men sat in, with the elbow at `angle` degrees.
fn measured_pose(arm: &Arm, angle: f64) -> Result<DVector<f64>, LabError> {
    pose(
        arm,
        &[
            ("shoulder_flexion", MEASURED_SHOULDER_FLEXION),
            ("forearm_pronation", MEASURED_FOREARM_PRONATION),
            (ELBOW, angle),
        ],
    )
}

/// Strength against elbow angle over the measured range.
#[derive(Clone, Debug, Default)]
struct Curves {
    flexion: Vec<[f64; 2]>,
    extension: Vec<[f64; 2]>,
    /// The largest torque any one muscle supplies at any angle, for the bar scale.
    largest_share: f64,
}

fn curves(arm: &Arm) -> Result<Curves, LabError> {
    let mut found = Curves::default();
    let mut angle = FIRST_ANGLE;
    while angle <= LAST_ANGLE + 1e-9 {
        let at = elbow_strength(arm, &measured_pose(arm, angle)?)?;
        found.flexion.push([angle, at.positive]);
        found.extension.push([angle, at.negative]);
        for lever in &at.levers {
            found.largest_share = found.largest_share.max(lever.active.abs());
        }
        angle += ANGLE_STEP;
    }
    Ok(found)
}

pub(crate) struct ElbowStrengthLab {
    /// The arm as the model file gives it.
    atlas: Arm,
    atlas_curves: Curves,
    bones: Bones,
    /// The arm scaled to the stature and body mass the sliders set.
    arm: Arm,
    curves: Curves,
    panel: Panel,
    /// Why the scaled arm's strength could not be worked out, if it could not.
    problem: String,
    time: f64,
    chart: Chart,
}

impl ElbowStrengthLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let atlas = atlas_arm()?;
        let bones = Bones::load(&atlas)?;
        let panel = Panel::new()
            .range(
                "elbow",
                "Elbow: bend",
                "°",
                (FIRST_ANGLE, LAST_ANGLE, ANGLE_STEP),
                90.0,
                false,
            )
            .range(
                "stature",
                "Stature of the person",
                "m",
                (1.5, 2.0, 0.001),
                MEASURED_STATURE,
                false,
            )
            .range(
                "mass",
                "Body mass of the person",
                "kg",
                (45.0, 110.0, 0.5),
                MEASURED_BODY_MASS,
                false,
            );
        let atlas_curves = curves(&atlas)?;
        let mut lab = Self {
            arm: atlas.clone(),
            curves: atlas_curves.clone(),
            atlas,
            atlas_curves,
            bones,
            panel,
            problem: String::new(),
            time: 0.0,
            chart: Chart::Wide,
        };
        lab.rescale();
        Ok(lab)
    }

    /// Rebuilds the arm at the size the sliders set and its strength curves.
    fn rescale(&mut self) {
        let built = self
            .atlas
            .definition
            .clone()
            .scaled(self.panel.get("stature"), self.panel.get("mass"))
            .and_then(|definition| Arm::assemble(definition, Tendon::Rigid))
            .map_err(arm_error)
            .and_then(|arm| curves(&arm).map(|curves| (arm, curves)));
        match built {
            Ok((arm, curves)) => {
                self.arm = arm;
                self.curves = curves;
                self.problem.clear();
            }
            Err(error) => self.problem = error.to_string(),
        }
    }

    /// The elbow angle now, in degrees: the slider's value, swept up and
    /// down the measured range while the lab plays.
    fn elbow_angle(&self) -> f64 {
        sweep(
            self.panel.get("elbow"),
            (FIRST_ANGLE, LAST_ANGLE),
            self.time,
            SWEEP_PERIOD,
        )
    }

    /// Size of the scaled arm relative to the atlas subject: lengths, then masses.
    fn scale(&self) -> (f64, f64) {
        let subject = &self.atlas.definition.subject;
        (
            self.panel.get("stature") / subject.stature_m,
            self.panel.get("mass") / subject.body_mass_kg,
        )
    }

    /// One group of bars: the muscles that turn the elbow one way, at the
    /// voluntary ceiling, the largest first and the small ones together. Returns the
    /// next free row.
    fn bars(&self, scene: &mut Vec<Item>, strength: &Strength, bending: bool, mut row: f64) -> f64 {
        let sign = if bending { 1.0 } else { -1.0 };
        // What these muscles supply together, before the pull of the resting
        // muscles on the other side is taken off.
        let total: f64 = strength
            .levers
            .iter()
            .filter(|lever| (lever.moment_arm > 0.0) == bending)
            .map(|lever| sign * lever.active)
            .sum();
        let role = if bending { Role::Muscle } else { Role::Load };
        let chart = self.chart;
        let per_metre = self.curves.largest_share.max(1e-9) / chart.longest_bar();
        match chart {
            Chart::Wide => {
                scene.push(label(
                    &Vector3::new(HEADING_COLUMN, row, 0.0),
                    format!(
                        "{} supply {total:.1} N·m",
                        if bending {
                            "Muscles that bend the elbow"
                        } else {
                            "Muscles that straighten the elbow"
                        }
                    ),
                ));
                row -= ROW_SPACING;
            }
            Chart::Narrow => {
                scene.push(label(
                    &Vector3::new(NARROW_MIDDLE, row, 0.0),
                    format!(
                        "{} {total:.1} N·m",
                        if bending {
                            "Bending the elbow:"
                        } else {
                            "Straightening it:"
                        }
                    ),
                ));
                row -= NARROW_HEADING_SPACING + NARROW_TEXT_ABOVE_BAR;
            }
        }
        let mut draw = |scene: &mut Vec<Item>, name: String, torque: f64, role: Role| {
            let share = if total.abs() > 1e-9 {
                100.0 * torque / total
            } else {
                0.0
            };
            let value = format!("{torque:.1} N·m, {share:.0} %");
            match chart {
                Chart::Wide => {
                    let end = BAR_START + torque.abs() / per_metre;
                    scene.push(bar(BAR_START, end, row, 0.0, BAR_HALF_HEIGHT, role));
                    scene.push(label(&Vector3::new(NAME_COLUMN, row, 0.0), name));
                    scene.push(label(&Vector3::new(end + VALUE_GAP, row, 0.0), value));
                    row -= ROW_SPACING;
                }
                Chart::Narrow => {
                    let end = NARROW_BAR_START + torque.abs() / per_metre;
                    scene.push(bar(
                        NARROW_BAR_START,
                        end,
                        row,
                        0.0,
                        NARROW_BAR_HALF_HEIGHT,
                        role,
                    ));
                    scene.push(label(
                        &Vector3::new(NARROW_MIDDLE, row + NARROW_TEXT_ABOVE_BAR, 0.0),
                        format!("{name} {value}"),
                    ));
                    row -= NARROW_ROW_SPACING;
                }
            }
        };
        let mut movers: Vec<(&Lever, f64)> = strength
            .levers
            .iter()
            .filter(|lever| (lever.moment_arm > 0.0) == bending)
            .map(|lever| (lever, sign * lever.active))
            .collect();
        movers.sort_by(|a, b| b.1.total_cmp(&a.1));
        let (mut small, mut small_count) = (0.0, 0);
        for (rank, (lever, torque)) in movers.into_iter().enumerate() {
            if rank < MOST_BARS && torque >= OWN_BAR_SHARE * total.abs() {
                draw(scene, words(&lever.name), torque, role);
            } else {
                small += torque;
                small_count += 1;
            }
        }
        if small_count == 1 {
            draw(scene, "1 smaller muscle".into(), small, role);
        } else if small_count > 1 {
            let together = match chart {
                Chart::Wide => " together",
                Chart::Narrow => "",
            };
            draw(
                scene,
                format!("{small_count} smaller muscles{together}"),
                small,
                role,
            );
        }
        match chart {
            Chart::Wide => row - 0.5 * ROW_SPACING,
            Chart::Narrow => row + NARROW_TEXT_ABOVE_BAR - 0.5 * NARROW_ROW_SPACING,
        }
    }

    /// The torque by which the resting muscles on the other side reduce the
    /// strength in one direction, in newton metres: stretched, they still
    /// pull a little.
    fn held_back(strength: &Strength, bending: bool) -> f64 {
        let sign = if bending { 1.0 } else { -1.0 };
        -strength
            .levers
            .iter()
            .filter(|lever| (lever.moment_arm > 0.0) != bending)
            .map(|lever| sign * lever.resting)
            .sum::<f64>()
    }

    /// The measured mean and standard deviation at `angle`, when that angle
    /// was one of those measured.
    fn measured_at(table: &[TorqueAtAngle], angle: f64) -> Option<(f64, f64)> {
        table
            .iter()
            .find(|(measured, _, _)| (measured - angle).abs() < 1e-6)
            .map(|(_, mean, deviation)| (*mean, *deviation))
    }

    fn plot(&self, name: &str, bending: bool, cursor: Option<[f64; 2]>) -> PlotData {
        let subject = &self.atlas.definition.subject;
        let (table, scaled, atlas) = if bending {
            (
                &FLEXION_TORQUE,
                &self.curves.flexion,
                &self.atlas_curves.flexion,
            )
        } else {
            (
                &EXTENSION_TORQUE,
                &self.curves.extension,
                &self.atlas_curves.extension,
            )
        };
        let band = table
            .iter()
            .flat_map(|(angle, mean, deviation)| {
                [[*angle, mean - deviation], [*angle, mean + deviation]]
            })
            .collect();
        PlotData {
            name: name.into(),
            series: vec![
                model_series(
                    format!(
                        "Model at {:.3} m, {:.1} kg",
                        self.panel.get("stature"),
                        self.panel.get("mass")
                    ),
                    scaled.clone(),
                ),
                model_series(
                    format!(
                        "Model at its own size, {} m, {} kg",
                        subject.stature_m, subject.body_mass_kg
                    ),
                    atlas.clone(),
                ),
                measured_series(
                    format!(
                        "Measured mean, 30 men of {MEASURED_STATURE} m, {MEASURED_BODY_MASS} kg"
                    ),
                    table
                        .iter()
                        .map(|(angle, mean, _)| [*angle, *mean])
                        .collect(),
                    FREY_LAW_2012,
                ),
                measured_series("Measured mean − 1 SD and + 1 SD", band, FREY_LAW_2012),
            ],
            cursor,
        }
    }
}

impl Lab for ElbowStrengthLab {
    fn describe(&self) -> Description {
        let subject = &self.atlas.definition.subject;
        let mut sources = model_sources(&self.atlas);
        super::strength::cite_voluntary(&mut sources);
        cite(&mut sources, "bodyparts3d-2009", "Shapes of the bones.");
        cite(
            &mut sources,
            FREY_LAW_2012,
            "Peak isometric elbow torque of 30 men at five angles, and their stature and body mass.",
        );
        cite(
            &mut sources,
            "deleva1996",
            "Proportional scaling of body segments to another stature and body mass.",
        );
        cite(
            &mut sources,
            "son2024",
            "Fibre length does not follow body size, so scaling leaves it unchanged.",
        );
        Description {
            name: "elbow-strength".into(),
            title: "How strong is the elbow at each angle?".into(),
            summary: format!(
                "The largest torque the arm model can hold at the elbow, bending and \
                 straightening, with the muscles on one side at the voluntary ceiling (0.96: a person \
                 cannot drive a muscle fully by will) and the others at \
                 rest; the bars show what each active muscle supplies. The model is of a man of {} m \
                 and {} kg. The sliders scale it to another size (bones and muscle paths with \
                 stature, masses and muscle force with body mass, fibre lengths unchanged), and start at \
                 the mean size of the 30 men whose measured strength is plotted beside it (SD \
                 is the standard deviation). Nothing moves, so speed plays no part, and the \
                 muscles on one side are taken to be at that ceiling together.",
                subject.stature_m, subject.body_mass_kg
            ),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "flexion",
                    "Bending the elbow: largest torque held",
                    "elbow angle (°)",
                    "torque (N·m)",
                ),
                plot_spec(
                    "extension",
                    "Straightening the elbow: largest torque held",
                    "elbow angle (°)",
                    "torque (N·m)",
                ),
            ],
            sources,
            camera: WIDE_VIEW,
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn assets(&self) -> Vec<MeshAsset> {
        self.bones.assets()
    }

    /// The chart's own view: as wide as the book's, or narrow.
    fn view(&self) -> Option<Camera> {
        Some(self.chart.camera())
    }

    fn set_view_width(&mut self, pixels: f64) {
        self.chart = if pixels < NARROW_VIEW_PIXELS {
            Chart::Narrow
        } else {
            Chart::Wide
        };
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.reset();
        }
        if control != "elbow" {
            self.rescale();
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
        let angle = self.elbow_angle();
        let (length_scale, mass_scale) = self.scale();
        let mut scene = Vec::new();
        let mut notice = self.problem.clone();
        let mut readouts: Vec<Readout> = vec![readout("Elbow angle", angle, "°")];
        let now = measured_pose(&self.arm, angle).and_then(|q| {
            let found = elbow_strength(&self.arm, &q)?;
            Ok((q, found))
        });
        let own = measured_pose(&self.atlas, angle).and_then(|q| elbow_strength(&self.atlas, &q));
        let mut cursors = (None, None);
        match now {
            Ok((q, found)) => {
                if let Ok(kinematics) = self.arm.model.skeleton().kinematics(&q) {
                    // A small figure of the arm in the measured posture, its
                    // shoulder at a fixed point above the chart. It grows and
                    // shrinks with the stature slider.
                    let layout = Layout {
                        scale: length_scale,
                        zoom: FIGURE_SIZE,
                        pivot: landmark(&self.arm, "shoulder_centre", &kinematics)
                            .unwrap_or_else(|_| Vector3::zeros()),
                        at: self.chart.figure_shoulder(),
                    };
                    if let Err(error) =
                        self.bones
                            .place(&mut scene, &self.arm, &kinematics, &layout, Role::Bone)
                    {
                        notice = error.to_string();
                    }
                    // Muscles that bend the elbow in one colour, those that
                    // straighten it in another, the rest faint.
                    let elbow = self.arm.coordinate(ELBOW).unwrap_or(0);
                    for path in muscle_paths(&self.arm, &q, &kinematics)
                        .into_iter()
                        .flatten()
                    {
                        let lever = path.moment_arms[elbow];
                        let role = if lever > 1e-9 {
                            Role::Muscle
                        } else if lever < -1e-9 {
                            Role::Load
                        } else {
                            Role::Reference
                        };
                        let points: Vec<Vector3<f64>> =
                            path.points.iter().map(|at| layout.point(at)).collect();
                        tube(
                            &mut scene,
                            &points,
                            0.004 * length_scale * FIGURE_SIZE,
                            role,
                        );
                    }
                }
                let [across, up] = self.chart.posture_text();
                let posture = match self.chart {
                    Chart::Wide => format!(
                        "posture: elbow {angle:.0}°, shoulder raised \
                         {MEASURED_SHOULDER_FLEXION:.0}°, palm up"
                    ),
                    Chart::Narrow => format!(
                        "elbow {angle:.0}°, shoulder {MEASURED_SHOULDER_FLEXION:.0}°, palm up"
                    ),
                };
                scene.push(label(&Vector3::new(across, up, 0.0), posture));
                scene.push(label(
                    &Vector3::new(across, up - self.chart.line_spacing(), 0.0),
                    format!("arm drawn at {:.0} % of its size", 100.0 * FIGURE_SIZE),
                ));
                let next = self.bars(&mut scene, &found, true, self.chart.top_row());
                self.bars(&mut scene, &found, false, next);
                readouts.push(readout("Bending: largest torque", found.positive, "N·m"));
                readouts.push(readout(
                    "Bending: lost to resting muscles",
                    Self::held_back(&found, true),
                    "N·m",
                ));
                readouts.push(readout(
                    "Straightening: largest torque",
                    found.negative,
                    "N·m",
                ));
                readouts.push(readout(
                    "Straightening: lost to resting muscles",
                    Self::held_back(&found, false),
                    "N·m",
                ));
                cursors = (Some([angle, found.positive]), Some([angle, found.negative]));
                for (name, table, model) in [
                    ("Bending", &FLEXION_TORQUE, found.positive),
                    ("Straightening", &EXTENSION_TORQUE, found.negative),
                ] {
                    if let Some((mean, deviation)) = Self::measured_at(table, angle) {
                        readouts.push(readout(format!("{name}: measured mean"), mean, "N·m"));
                        readouts.push(readout(format!("{name}: measured SD"), deviation, "N·m"));
                        readouts.push(readout(
                            format!("{name}: model above the mean by"),
                            (model - mean) / deviation,
                            "SD",
                        ));
                    }
                }
            }
            Err(error) => notice = error.to_string(),
        }
        if let Ok(own) = own {
            readouts.push(readout(
                "Bending: at the model's own size",
                own.positive,
                "N·m",
            ));
            readouts.push(readout(
                "Straightening: at the model's own size",
                own.negative,
                "N·m",
            ));
        }
        readouts.push(readout("Stature ÷ the model's own", length_scale, ""));
        readouts.push(readout("Body mass ÷ the model's own", mass_scale, ""));
        Frame {
            time: self.time,
            readouts,
            scene,
            plots: vec![
                self.plot("flexion", true, cursors.0),
                self.plot("extension", false, cursors.1),
            ],
            notice,
        }
    }
}
