//! What each muscle does at one joint: its moment arm about that joint's
//! coordinate in the pose the sliders set, and the torque it gives there
//! when fully active, every muscle that crosses the joint in one sorted list.

use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

use super::measured::{peak_moment_arm, MURRAY_2002};
use super::support::{
    atlas_arm, bar, cite, coordinate, coordinate_label, label, line, measured_series,
    model_sources, muscle_paths, plot_spec, readout, skeleton_error, sweep, words, ELBOW,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Readout, Role, Series, SeriesKind};
use crate::{Lab, LabError};

/// Seconds for the chosen joint to go up and down its range once while playing.
const SWEEP_PERIOD: f64 = 12.0;
/// The pose and joint the chapter's worked example uses.
const DEFAULT_ELBOW: f64 = 90.0;
const DEFAULT_JOINT: &str = ELBOW;
/// A path with a smaller moment arm than this, in metres, is counted with
/// the others too small to list rather than given a row of its own.
const LISTED_MOMENT_ARM: f64 = 0.001;
/// The angles over which Murray et al. (2002) report the largest elbow
/// moment arm of each muscle, in degrees.
const PEAK_FROM: u32 = 20;
const PEAK_TO: u32 = 120;
/// The bar chart, in metres of the scene. One millimetre of moment arm is
/// `PER_MM` metres of bar; bars start at the zero line and go right for a
/// positive moment arm and left for a negative one.
const NAME_COLUMN: f64 = 0.0;
const ZERO_LINE: f64 = 0.72;
const PER_MM: f64 = 0.0055;
const VALUE_GAP: f64 = 0.3;
const TOP_ROW: f64 = 0.0;
const ROW_SPACING: f64 = 0.075;
const BAR_HALF_HEIGHT: f64 = 0.018;
/// The numbered ruler above the bars, in millimetres of moment arm.
const RULER_TICKS: [f64; 5] = [-40.0, -20.0, 0.0, 20.0, 40.0];
/// The view of the chart in a view as wide as the book's.
const WIDE_VIEW: Camera = Camera {
    target: [0.57, -0.6, 0.0],
    extent: [2.1, 1.75],
    azimuth: 0.0,
    elevation: 0.0,
};

/// A view narrower than this many pixels, as on a phone, gets the narrow
/// chart: a 3D view there is some 260 to 390 pixels wide, where the wide
/// chart's column of names leaves no room for the bars.
const NARROW_VIEW_PIXELS: f64 = 400.0;
/// The narrow chart's view: a metre wide and two high, as tall as the book
/// lets a phone's view be, so that a metre of the scene is as many pixels
/// as the view is wide. Its top is at height zero.
const NARROW_VIEW: Camera = Camera {
    target: [0.5, -1.0, 0.0],
    extent: [1.0, 2.0],
    azimuth: 0.0,
    elevation: 0.0,
};
/// The narrow chart's bars start at a zero line down the middle of the
/// view, `NARROW_PER_MM` metres to the millimetre: the largest moment arm
/// in the model, some 77 mm (brachioradialis since carpus round 3 placed
/// its origin by measurement; 63 mm before), then reaches 0.43 of the width.
const NARROW_ZERO: f64 = 0.5;
const NARROW_PER_MM: f64 = 0.0056;
const NARROW_RULER_TICKS: [f64; 5] = [-60.0, -30.0, 0.0, 30.0, 60.0];
/// Labels are as many pixels high in a view of any size, so the narrow
/// chart's lines are set in pixels down from the top of the view. A margin
/// of this share of the view's height above the first line and below the
/// last keeps every label inside the view.
const NARROW_MARGIN: f64 = 0.035;
/// From the margin down to the middle of each line above the rows: the two
/// lines of the heading, then the ruler's numbers and the ends of its ticks.
const NARROW_HEADING: [f64; 2] = [0.0, 21.0];
const NARROW_RULER_NUMBERS: f64 = 44.0;
const NARROW_RULER_TICK: [f64; 2] = [55.0, 61.0];
/// From the margin to the middle of the first row's text, and from one
/// row's text to the next. Each row is a line of text with the path's name
/// and moment arm, centred, and its bar just below it.
const NARROW_FIRST_ROW: f64 = 76.0;
const NARROW_ROW_SPACING: f64 = 27.0;
const NARROW_BAR_BELOW_TEXT: f64 = 13.0;
const NARROW_BAR_HALF_HEIGHT: f64 = 2.5;
/// The zero line is drawn between the rows' text, from this far below the
/// middle of a row's text to this far below it: across the bar.
const NARROW_ZERO_LINE: [f64; 2] = [10.0, 17.0];

/// How the chart is laid out: for a view as wide as the book's, with a
/// column of names beside the bars, or for a view this many pixels wide,
/// with each bar's name and moment arm above it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Chart {
    Wide,
    Narrow(f64),
}

/// One muscle path's leverage about the chosen coordinate in one pose.
#[derive(Clone, Debug, PartialEq)]
struct Lever {
    name: String,
    /// Moment arm, in metres; positive turns the joint the way the
    /// coordinate's name says.
    moment_arm: f64,
    /// Tension when fully active and held still with the tendon at its
    /// slack length, in newtons; zero when the path is shorter than the
    /// tendon and the fibres are slack.
    force: f64,
}

impl Lever {
    fn torque(&self) -> f64 {
        self.force * self.moment_arm
    }
}

/// Every muscle path with a moment arm about coordinate `index` in pose
/// `q`, the largest positive first and the largest negative last.
fn levers(arm: &Arm, index: usize, q: &DVector<f64>) -> Result<Vec<Lever>, LabError> {
    let kinematics = arm.model.skeleton().kinematics(q).map_err(skeleton_error)?;
    let mut found = Vec::new();
    for (muscle, path) in arm
        .model
        .muscles()
        .iter()
        .zip(muscle_paths(arm, q, &kinematics))
    {
        let path = path.map_err(|reason| {
            LabError::Model(format!("the path of {}: {reason}", words(&muscle.name)))
        })?;
        let moment_arm = path.moment_arms.get(index).copied().unwrap_or(0.0);
        if moment_arm.abs() < 1e-9 {
            continue;
        }
        // A path shorter than its tendon leaves the fibres slack: no pull.
        let force = muscle
            .parameters
            .rigid_tendon(path.length, 0.0, 1.0)
            .map_or(0.0, |state| state.tendon_force);
        found.push(Lever {
            name: muscle.name.clone(),
            moment_arm,
            force,
        });
    }
    found.sort_by(|a, b| b.moment_arm.total_cmp(&a.moment_arm));
    Ok(found)
}

/// The largest elbow moment arm of a muscle between 20° and 120° of elbow
/// flexion, the forearm in its thumb-up position and every other joint at
/// zero, as Murray et al. (2002) measured it; in millimetres.
fn peak_elbow_moment_arm(arm: &Arm, muscle: usize, elbow: usize) -> Option<f64> {
    let found = arm.model.muscles().get(muscle)?;
    let mut peak: f64 = 0.0;
    for degrees in PEAK_FROM..=PEAK_TO {
        let mut q = DVector::zeros(arm.coordinates.len());
        q[elbow] = f64::from(degrees).to_radians();
        let value = found.path.state(arm.model.skeleton(), &q).ok()?.moment_arms[elbow];
        if value.abs() > peak.abs() {
            peak = value;
        }
    }
    Some(1e3 * peak)
}

/// A slider's whole-degree limits for a coordinate's range in radians.
fn slider_limits(range: [f64; 2]) -> (f64, f64) {
    let (low, high) = (range[0].to_degrees().ceil(), range[1].to_degrees().floor());
    (low, high.max(low + 1.0))
}

/// One elbow muscle as the model and the cadaver arms give it: model
/// peak, measured mean and the smallest and largest measured peak, in
/// millimetres.
#[derive(Clone, Debug)]
struct ElbowComparison {
    name: String,
    model: f64,
    mean: f64,
    range: [f64; 2],
}

pub(crate) struct JointLeversLab {
    arm: Arm,
    panel: Panel,
    elbow: usize,
    /// The elbow muscles that Murray et al. (2002) measured.
    elbow_comparisons: Vec<ElbowComparison>,
    time: f64,
    chart: Chart,
}

impl JointLeversLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let arm = atlas_arm()?;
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
        let joints: Vec<String> = arm
            .coordinates
            .iter()
            .map(|found| coordinate_label(&found.name))
            .collect();
        let options: Vec<&str> = joints.iter().map(String::as_str).collect();
        let chosen = coordinate(&arm, DEFAULT_JOINT)?;
        panel = panel.choice("joint", "Joint to read", &options, chosen);
        let elbow_comparisons = arm
            .model
            .muscles()
            .iter()
            .enumerate()
            .filter_map(|(index, muscle)| {
                let measured = peak_moment_arm(&muscle.name)?;
                Some(ElbowComparison {
                    name: muscle.name.clone(),
                    model: peak_elbow_moment_arm(&arm, index, elbow)?,
                    mean: measured.mean,
                    range: measured.range,
                })
            })
            .collect();
        Ok(Self {
            arm,
            panel,
            elbow,
            elbow_comparisons,
            time: 0.0,
            chart: Chart::Wide,
        })
    }

    /// Index of the coordinate being read.
    fn joint(&self) -> usize {
        (self.panel.get("joint") as usize).min(self.arm.coordinates.len().saturating_sub(1))
    }

    fn joint_name(&self) -> String {
        self.arm
            .coordinates
            .get(self.joint())
            .map_or_else(String::new, |found| found.name.clone())
    }

    /// The pose now: the sliders' angles, the chosen joint swept up and
    /// down its range while the lab plays. Returns the pose and the chosen
    /// joint's angle in degrees.
    fn pose(&self) -> (DVector<f64>, f64) {
        let mut q = DVector::from_iterator(
            self.arm.coordinates.len(),
            self.arm
                .coordinates
                .iter()
                .map(|found| self.panel.get(&found.name).to_radians()),
        );
        let joint = self.joint();
        let name = self.joint_name();
        let limits = self
            .arm
            .coordinates
            .get(joint)
            .map_or((0.0, 1.0), |found| slider_limits(found.range));
        let angle = sweep(self.panel.get(&name), limits, self.time, SWEEP_PERIOD);
        if let Some(value) = q.get_mut(joint) {
            *value = angle.to_radians();
        }
        (q, angle)
    }

    /// The measured peak of an elbow muscle, when the joint read is the
    /// elbow and the muscle was measured.
    fn comparison(&self, name: &str) -> Option<&ElbowComparison> {
        if self.joint() != self.elbow {
            return None;
        }
        self.elbow_comparisons
            .iter()
            .find(|found| found.name == name)
    }

    fn draw(&self, scene: &mut Vec<Item>, levers: &[Lever], angle: f64) {
        match self.chart {
            Chart::Wide => self.draw_wide(scene, levers, angle),
            Chart::Narrow(pixels) => self.draw_narrow(scene, levers, angle, pixels),
        }
    }

    /// The chart for a view as wide as the book's: the names in a column on
    /// the left, the bars against a ruler, and each bar's moment arm and
    /// torque after it.
    fn draw_wide(&self, scene: &mut Vec<Item>, levers: &[Lever], angle: f64) {
        let joint = coordinate_label(&self.joint_name());
        scene.push(label(
            &Vector3::new(ZERO_LINE, TOP_ROW + 2.6 * ROW_SPACING, 0.0),
            format!("{joint} at {angle:.0}°: moment arm of each muscle (mm)"),
        ));
        // The ruler: numbered ticks along the top, and the zero line down
        // through every row.
        let ruler_row = TOP_ROW + 1.3 * ROW_SPACING;
        let bottom = TOP_ROW - ROW_SPACING * (levers.len() as f64 + 0.5);
        for tick in RULER_TICKS {
            let x = ZERO_LINE + PER_MM * tick;
            scene.push(label(
                &Vector3::new(x, ruler_row, 0.0),
                format!("{tick:.0}"),
            ));
            let reach = if tick == 0.0 {
                bottom
            } else {
                ruler_row - 0.5 * ROW_SPACING
            };
            scene.push(line(
                &[
                    Vector3::new(x, ruler_row - 0.3 * ROW_SPACING, 0.0),
                    Vector3::new(x, reach, 0.0),
                ],
                Role::Guide,
            ));
        }
        let mut row = TOP_ROW;
        let mut small = 0;
        for lever in levers {
            if lever.moment_arm.abs() < LISTED_MOMENT_ARM {
                small += 1;
                continue;
            }
            let millimetres = 1e3 * lever.moment_arm;
            let end = ZERO_LINE + PER_MM * millimetres;
            let role = if lever.moment_arm > 0.0 {
                Role::Muscle
            } else {
                Role::Load
            };
            scene.push(bar(ZERO_LINE, end, row, 0.0, BAR_HALF_HEIGHT, role));
            scene.push(label(
                &Vector3::new(NAME_COLUMN, row, 0.0),
                words(&lever.name),
            ));
            let text = format!("{millimetres:.1} mm, {:.2} N·m", lever.torque());
            let at = ZERO_LINE.max(end) + VALUE_GAP;
            scene.push(label(&Vector3::new(at, row, 0.0), text));
            row -= ROW_SPACING;
        }
        if small > 0 {
            scene.push(label(
                &Vector3::new(ZERO_LINE, row, 0.0),
                format!("and {small} more with less than 1 mm"),
            ));
        }
    }

    /// The chart for a view `pixels` wide, as on a phone: the joint and its
    /// angle in two lines, the ruler, then for each path a line of text with
    /// its name and moment arm in millimetres and its bar just below. The
    /// torques are in the readouts. When the view has room for fewer rows
    /// than there are paths, the paths with the smallest moment arms are
    /// counted in the last line instead, with those under a millimetre.
    fn draw_narrow(&self, scene: &mut Vec<Item>, levers: &[Lever], angle: f64, pixels: f64) {
        // Metres of the scene to the pixel, the view's height in pixels and
        // the margin above the first line and below the last.
        let pixel = 1.0 / pixels;
        let margin = NARROW_MARGIN * 2.0 * pixels;
        let room = 2.0 * pixels - 2.0 * margin;
        // The height in the scene of a line `down` pixels below the margin.
        let at = |across: f64, down: f64| Vector3::new(across, -(margin + down) * pixel, 0.0);
        scene.push(label(
            &at(NARROW_ZERO, NARROW_HEADING[0]),
            coordinate_label(&self.joint_name()),
        ));
        scene.push(label(
            &at(NARROW_ZERO, NARROW_HEADING[1]),
            format!("at {angle:.0}°: moment arm of each muscle (mm)"),
        ));
        for tick in NARROW_RULER_TICKS {
            let x = NARROW_ZERO + NARROW_PER_MM * tick;
            scene.push(label(&at(x, NARROW_RULER_NUMBERS), format!("{tick:.0}")));
            scene.push(line(
                &[at(x, NARROW_RULER_TICK[0]), at(x, NARROW_RULER_TICK[1])],
                Role::Guide,
            ));
        }
        let listed: Vec<&Lever> = levers
            .iter()
            .filter(|lever| lever.moment_arm.abs() >= LISTED_MOMENT_ARM)
            .collect();
        let small = levers.len() - listed.len();
        // Rows that fit with nothing below them, and with a line below them.
        let alone = ((room - NARROW_FIRST_ROW - NARROW_ZERO_LINE[1]) / NARROW_ROW_SPACING).floor()
            as usize
            + 1;
        let above_a_line = ((room - NARROW_FIRST_ROW) / NARROW_ROW_SPACING).floor() as usize;
        let rows = if small == 0 && listed.len() <= alone {
            listed.len()
        } else {
            listed.len().min(above_a_line)
        };
        // The rows kept are those with the largest moment arms, in the
        // order of the list.
        let mut by_size: Vec<usize> = (0..listed.len()).collect();
        by_size.sort_by(|a, b| {
            listed[*b]
                .moment_arm
                .abs()
                .total_cmp(&listed[*a].moment_arm.abs())
        });
        let mut kept = vec![false; listed.len()];
        for index in by_size.iter().take(rows) {
            kept[*index] = true;
        }
        let mut down = NARROW_FIRST_ROW;
        let mut left_out: f64 = 0.0;
        for (lever, kept) in listed.iter().zip(kept) {
            let millimetres = 1e3 * lever.moment_arm;
            if !kept {
                left_out = left_out.max(millimetres.abs());
                continue;
            }
            let role = if lever.moment_arm > 0.0 {
                Role::Muscle
            } else {
                Role::Load
            };
            let end = NARROW_ZERO + NARROW_PER_MM * millimetres;
            let middle = at(0.0, down + NARROW_BAR_BELOW_TEXT).y;
            scene.push(bar(
                NARROW_ZERO,
                end,
                middle,
                0.0,
                NARROW_BAR_HALF_HEIGHT * pixel,
                role,
            ));
            scene.push(label(
                &at(NARROW_ZERO, down),
                format!("{} {millimetres:.1}", words(&lever.name)),
            ));
            scene.push(line(
                &[
                    at(NARROW_ZERO, down + NARROW_ZERO_LINE[0]),
                    at(NARROW_ZERO, down + NARROW_ZERO_LINE[1]),
                ],
                Role::Guide,
            ));
            down += NARROW_ROW_SPACING;
        }
        let more = small + listed.len() - rows;
        if more > 0 {
            // A bound above every path left out: the largest of them cut
            // to a tenth of a millimetre, and a tenth more.
            let under = if rows < listed.len() {
                format!("{:.1}", (10.0 * left_out).floor() / 10.0 + 0.1)
            } else {
                "1".into()
            };
            scene.push(label(
                &at(NARROW_ZERO, down),
                format!("and {more} more with less than {under} mm"),
            ));
        }
    }

    fn plot(&self) -> PlotData {
        let reach = self
            .elbow_comparisons
            .iter()
            .flat_map(|found| {
                [
                    found.model.abs(),
                    found.range[0].abs(),
                    found.range[1].abs(),
                ]
            })
            .fold(0.0, f64::max);
        let edge = 10.0 * (reach / 10.0).ceil();
        PlotData {
            name: "elbow-peaks".into(),
            series: vec![
                Series {
                    label: "model equals measurement".into(),
                    points: vec![[-edge * 0.5, -edge * 0.5], [edge, edge]],
                    kind: SeriesKind::Exact,
                    source: None,
                },
                measured_series(
                    "each muscle: measured mean across, model's largest up",
                    self.elbow_comparisons
                        .iter()
                        .map(|found| [found.mean, found.model])
                        .collect(),
                    MURRAY_2002,
                ),
                measured_series(
                    "smallest and largest measured, at the model's value",
                    self.elbow_comparisons
                        .iter()
                        .flat_map(|found| {
                            [[found.range[0], found.model], [found.range[1], found.model]]
                        })
                        .collect(),
                    MURRAY_2002,
                ),
            ],
            cursor: None,
        }
    }
}

impl Lab for JointLeversLab {
    fn describe(&self) -> Description {
        let mut sources = model_sources(&self.arm);
        cite(
            &mut sources,
            MURRAY_2002,
            "Largest elbow moment arms measured in ten cadaver arms.",
        );
        Description {
            name: "joint-levers".into(),
            title: "What each muscle does at one joint".into(),
            summary: format!(
                "Every muscle path of the arm model that crosses the chosen joint, with its \
                 moment arm about that joint in the pose the sliders set, the force it gives \
                 fully active and held still with its tendon at slack length, and the torque \
                 that makes. A positive moment arm turns the joint the way the joint's name \
                 says. The plot sets the largest elbow moment arm of each measured muscle \
                 beside cadaver measurements. The model has {} paths, each one line; a broad \
                 muscle's fibres do not all have one moment arm, and the shoulder blade does \
                 not move.",
                self.arm.model.muscles().len()
            ),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "elbow-peaks",
                "Largest elbow moment arm, 20° to 120°: model against measurement",
                "measured (mm)",
                "model (mm)",
            )],
            sources,
            camera: WIDE_VIEW,
            frame_seconds: 1.0 / 60.0,
        }
    }

    /// The chart's own view: as wide as the book's, or narrow.
    fn view(&self) -> Option<Camera> {
        Some(match self.chart {
            Chart::Wide => WIDE_VIEW,
            Chart::Narrow(_) => NARROW_VIEW,
        })
    }

    fn set_view_width(&mut self, pixels: f64) {
        self.chart = if pixels < NARROW_VIEW_PIXELS {
            Chart::Narrow(pixels.max(1.0))
        } else {
            Chart::Wide
        };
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
        let (q, angle) = self.pose();
        let joint = self.joint();
        let mut scene = Vec::new();
        let mut notice = String::new();
        let mut readouts: Vec<Readout> = vec![readout("Angle of the joint read", angle, "°")];
        match levers(&self.arm, joint, &q) {
            Ok(found) => {
                self.draw(&mut scene, &found, angle);
                let (positive, negative): (Vec<&Lever>, Vec<&Lever>) =
                    found.iter().partition(|lever| lever.moment_arm > 0.0);
                readouts.push(readout("Paths crossing the joint", found.len() as f64, ""));
                readouts.push(readout(
                    "Positive side: torque of all, fully active",
                    positive.iter().map(|lever| lever.torque()).sum(),
                    "N·m",
                ));
                readouts.push(readout(
                    "Negative side: torque of all, fully active",
                    negative.iter().map(|lever| lever.torque()).sum(),
                    "N·m",
                ));
                for lever in &found {
                    let name = words(&lever.name);
                    readouts.push(readout(
                        format!("{name}: moment arm"),
                        1e3 * lever.moment_arm,
                        "mm",
                    ));
                    readouts.push(readout(format!("{name}: force"), lever.force, "N"));
                    readouts.push(readout(format!("{name}: torque"), lever.torque(), "N·m"));
                    if let Some(found) = self.comparison(&lever.name) {
                        readouts.push(readout(
                            format!("{name}: largest, 20° to 120°"),
                            found.model,
                            "mm",
                        ));
                        readouts.push(readout(
                            format!("{name}: measured largest, mean"),
                            found.mean,
                            "mm",
                        ));
                    }
                }
                if found.iter().any(|lever| lever.force == 0.0) {
                    notice = "In this pose at least one path is shorter than its tendon; its \
                              fibres are slack and it is listed with no force."
                        .into();
                }
            }
            Err(error) => notice = error.to_string(),
        }
        Frame {
            time: self.time,
            readouts,
            scene,
            plots: vec![self.plot()],
            notice,
        }
    }
}
