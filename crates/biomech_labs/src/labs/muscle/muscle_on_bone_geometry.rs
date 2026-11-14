//! Stage 1, held still: how the length, leverage and torque of one straight
//! muscle change with the elbow angle.

use biomech::model::Tendon;

use super::stage_arm::{
    arm_items, readout, Arm, Show, Snapshot, INSERTION_DISTANCE, MOST_BENT, ORIGIN_DISTANCE,
    TENDON_STRAIN_AT_MAX_FORCE,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, PlotData, PlotSpec, Series, SeriesKind, Source};
use crate::{Lab, LabError};

/// How fast Play bends the elbow, in radians per second.
const BEND_RATE: f64 = 20.0 * std::f64::consts::PI / 180.0;
/// Angle between plotted samples, in degrees.
const PLOT_STEP: u32 = 2;
/// Greatest torque bending the elbow, five men pooled, as a fraction of its peak:
/// half the peak at 30° and the peak at 97° (Buchanan 1995, pp. 531–532).
const MEASURED_SHAPE: [[f64; 2]; 2] = [[30.0, 0.5], [97.0, 1.0]];

/// One sample of the curves drawn against elbow angle.
struct Sample {
    degrees: f64,
    length: f64,
    moment_arm: f64,
    torque: f64,
    holding_torque: f64,
    full_torque: f64,
}

pub(crate) struct MuscleOnBoneGeometryLab {
    panel: Panel,
    arm: Arm,
    time: f64,
    samples: Vec<Sample>,
}

impl MuscleOnBoneGeometryLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range("angle", "Elbow angle", "°", (0.0, 130.0, 1.0), 90.0, true)
            .range("activation", "Activation", "", (0.0, 1.0, 0.01), 1.0, false)
            .range(
                "load",
                "Load in the hand",
                "kg",
                (0.0, 10.0, 0.5),
                2.0,
                false,
            );
        let arm = Arm::new(Tendon::Rigid, panel.get("load"), TENDON_STRAIN_AT_MAX_FORCE)?;
        let mut lab = Self {
            panel,
            arm,
            time: 0.0,
            samples: Vec::new(),
        };
        lab.sample()?;
        Ok(lab)
    }

    /// The elbow angle now, in radians: the chosen angle, bent further while playing.
    fn angle(&self) -> f64 {
        (self.panel.get("angle").to_radians() + BEND_RATE * self.time).min(MOST_BENT)
    }

    /// Seconds of bending left before the end of the range.
    fn bending_time(&self) -> f64 {
        (MOST_BENT - self.panel.get("angle").to_radians()).max(0.0) / BEND_RATE
    }

    fn now(&self) -> Result<Snapshot, LabError> {
        self.arm.held(self.angle(), self.panel.get("activation"))
    }

    /// Recomputes the curves against angle for the current activation and load.
    fn sample(&mut self) -> Result<(), LabError> {
        let activation = self.panel.get("activation");
        self.samples.clear();
        for degrees in (0..=130).step_by(PLOT_STEP as usize) {
            let angle = f64::from(degrees).to_radians();
            let at = self.arm.held(angle, activation)?;
            self.samples.push(Sample {
                degrees: f64::from(degrees),
                length: at.length,
                moment_arm: at.moment_arm,
                torque: at.muscle_torque,
                holding_torque: at.holding_torque,
                full_torque: self.arm.held(angle, 1.0)?.muscle_torque,
            });
        }
        Ok(())
    }

    fn curve(&self, value: impl Fn(&Sample) -> f64) -> Vec<[f64; 2]> {
        self.samples
            .iter()
            .map(|sample| [sample.degrees, value(sample)])
            .collect()
    }
}

/// Length of the straight muscle by the law of cosines, in metres.
fn length_by_cosines(angle: f64) -> f64 {
    let (a, b) = (ORIGIN_DISTANCE, INSERTION_DISTANCE);
    (a * a + b * b + 2.0 * a * b * angle.cos()).sqrt()
}

/// Moment arm of the straight muscle from its triangle, in metres.
fn moment_arm_by_triangle(angle: f64) -> f64 {
    ORIGIN_DISTANCE * INSERTION_DISTANCE * angle.sin() / length_by_cosines(angle)
}

fn series(label: &str, points: Vec<[f64; 2]>, kind: SeriesKind) -> Series {
    Series {
        label: label.into(),
        points,
        kind,
        source: None,
    }
}

impl Lab for MuscleOnBoneGeometryLab {
    fn describe(&self) -> Description {
        let plot = |name: &str, title: &str, y_label: &str| PlotSpec {
            name: name.into(),
            title: title.into(),
            x_label: "elbow angle (°)".into(),
            y_label: y_label.into(),
        };
        Description {
            name: "muscle-on-bone-geometry".into(),
            title: "One muscle across a hinge, held still".into(),
            summary: "The long head of the biceps as one straight line from above the shoulder \
                      to the forearm, crossing an ideal hinge at the elbow. Its tendon cannot \
                      stretch and is drawn half at each end of the fibres. The arm is held \
                      still at each angle. Press Play and the elbow bends steadily to 130°. The \
                      other elbow muscles, tendon stretch and the bending of the muscle's path \
                      around bone are left out."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot("length", "Muscle length", "length (cm)"),
                plot("moment-arm", "Moment arm", "moment arm (cm)"),
                plot("torque", "Torque about the elbow", "torque (N·m)"),
                plot(
                    "shape",
                    "Torque at full activation, as a fraction of its peak",
                    "fraction of peak",
                ),
            ],
            sources: vec![
                Source {
                    id: "holzbaur2005".into(),
                    used_for: "Maximum isometric force, optimal fibre length and tendon slack \
                               length of the long head of the biceps (table 1)."
                        .into(),
                },
                Source {
                    id: "murray2000".into(),
                    used_for: "Peak elbow moment arm of the biceps, used as the distance from \
                               the elbow to the insertion (table 2)."
                        .into(),
                },
                Source {
                    id: "deleva1996".into(),
                    used_for: "Mass and centre of mass of the forearm and hand (table 4).".into(),
                },
                Source {
                    id: "degroote2016-supplement".into(),
                    used_for: "The force–length curves of the fibres.".into(),
                },
                Source {
                    id: "buchanan1995".into(),
                    used_for: "Measured greatest torque bending the elbow against angle: its \
                               peak and its value at 30°."
                        .into(),
                },
            ],
            camera: Camera {
                target: [0.05, 0.02, 0.0],
                extent: [0.78, 0.9],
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
        if control == "load" {
            self.arm = Arm::new(
                Tendon::Rigid,
                self.panel.get("load"),
                TENDON_STRAIN_AT_MAX_FORCE,
            )?;
        }
        if control != "angle" {
            self.sample()?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time = (self.time + seconds.max(0.0)).min(self.bending_time());
        Ok(())
    }

    fn frame(&self) -> Frame {
        let Ok(now) = self.now() else {
            return Frame {
                time: self.time,
                readouts: Vec::new(),
                scene: Vec::new(),
                plots: Vec::new(),
                notice: "The model could not be evaluated at this angle.".into(),
            };
        };
        let degrees = now.angle.to_degrees();
        let peak = self
            .samples
            .iter()
            .map(|sample| sample.full_torque)
            .fold(f64::MIN_POSITIVE, f64::max);
        let full_torque = self
            .arm
            .held(now.angle, 1.0)
            .map_or(f64::NAN, |full| full.muscle_torque);
        let notice = if self.time > 0.0 && self.time >= self.bending_time() {
            "The elbow has reached 130°, the end of the range this model covers. Press Reset \
             to bend it again."
                .to_string()
        } else {
            String::new()
        };
        let exact =
            |value: fn(f64) -> f64| self.curve(|sample| 100.0 * value(sample.degrees.to_radians()));
        Frame {
            time: self.time,
            readouts: vec![
                readout("Muscle length", 100.0 * now.length, "cm"),
                readout("Fibre length", 100.0 * now.muscle.fiber_length, "cm"),
                readout(
                    "Fibre length ÷ optimal fibre length",
                    now.muscle.norm_fiber_length,
                    "",
                ),
                readout("Active force–length factor", now.active_factor, ""),
                readout("Passive force–length factor", now.passive_factor, ""),
                readout("Muscle force", now.muscle.tendon_force, "N"),
                readout(
                    "Moment arm: perpendicular distance",
                    100.0 * now.perpendicular_distance(),
                    "cm",
                ),
                readout(
                    "Moment arm: shortening per radian",
                    100.0 * now.moment_arm,
                    "cm",
                ),
                readout("Muscle torque", now.muscle_torque, "N·m"),
                readout(
                    "Torque needed to hold forearm, hand and load",
                    now.holding_torque,
                    "N·m",
                ),
                readout(
                    "Activation needed to hold still",
                    self.arm.activation_to_hold(&now),
                    "",
                ),
            ],
            scene: arm_items(
                &self.arm,
                &now,
                Show {
                    measures: true,
                    load: true,
                },
            ),
            plots: vec![
                PlotData {
                    name: "length".into(),
                    series: vec![
                        // The dashed exact curve is drawn last, on top of the model's.
                        series(
                            "model: origin to insertion",
                            self.curve(|sample| 100.0 * sample.length),
                            SeriesKind::Model,
                        ),
                        series(
                            "law of cosines",
                            exact(length_by_cosines),
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: Some([degrees, 100.0 * now.length]),
                },
                PlotData {
                    name: "moment-arm".into(),
                    series: vec![
                        series(
                            "model: shortening per radian",
                            self.curve(|sample| 100.0 * sample.moment_arm),
                            SeriesKind::Model,
                        ),
                        series(
                            "perpendicular distance",
                            exact(moment_arm_by_triangle),
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: Some([degrees, 100.0 * now.moment_arm]),
                },
                PlotData {
                    name: "torque".into(),
                    series: vec![
                        series(
                            "muscle, at this activation",
                            self.curve(|sample| sample.torque),
                            SeriesKind::Model,
                        ),
                        series(
                            "needed to hold forearm, hand and load",
                            self.curve(|sample| sample.holding_torque),
                            SeriesKind::Model,
                        ),
                    ],
                    cursor: Some([degrees, now.muscle_torque]),
                },
                PlotData {
                    name: "shape".into(),
                    series: vec![
                        series(
                            "model: this one muscle",
                            self.curve(|sample| sample.full_torque / peak),
                            SeriesKind::Model,
                        ),
                        Series {
                            label: "measured: all the muscles that bend the elbow".into(),
                            points: MEASURED_SHAPE.to_vec(),
                            kind: SeriesKind::Measured,
                            source: Some("buchanan1995".into()),
                        },
                    ],
                    cursor: Some([degrees, full_torque / peak]),
                },
            ],
            notice,
        }
    }
}
