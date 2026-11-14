//! The moment arm of a muscle path over a hinge, found two ways: as joint
//! torque per unit of tension, and as the rate at which the path shortens.

use biomech::multibody::Multibody;
use biomech::path::{MusclePath, PathPoint, PathState};
use nalgebra::{DVector, Vector3};

use super::leverage_kit::{
    arrow, capsule, cord, hinge, label, line, measured, model_error, plot, readout, series, sphere,
    stopped, trimmed, FIXED, MOVING,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

/// How fast Play flexes the elbow, in radians per second.
const FLEX_RATE: f64 = 20.0 * std::f64::consts::PI / 180.0;
/// The largest elbow angle the lab reaches, in degrees.
const LAST_ANGLE: f64 = 140.0;
/// The via point, fixed to the upper arm: 3 cm in front of the bone and 5 cm
/// above the elbow. A plain choice that keeps the path in front of the joint.
const VIA: [f64; 3] = [0.03, 0.05, 0.0];
/// Tension used for the torque readout, in newtons.
const TENSION: f64 = 100.0;
/// Length of the drawn bones, in metres.
const UPPER_ARM: f64 = 0.32;
const FOREARM: f64 = 0.27;
/// Where the length ruler starts and how high it sits in the scene.
const RULER_START: f64 = -0.19;
const RULER_HEIGHT: f64 = -0.37;
/// Spacing of the plotted samples, in degrees.
const PLOT_STEP: f64 = 2.0;
/// Spacing of the samples searched for the peak, in degrees.
const PEAK_STEP: f64 = 0.25;
/// Mean peak moment arms of three elbow flexors and the elbow angles at which
/// they occurred, in ten arms (Murray et al. 2002, Table 3): brachialis,
/// biceps, brachioradialis. Degrees and centimetres.
const MEASURED_PEAKS: [[f64; 2]; 3] = [[88.0, 2.6], [88.0, 4.7], [108.0, 7.7]];

pub(crate) struct PathMomentArmLab {
    panel: Panel,
    time: f64,
}

struct Model {
    skeleton: Multibody,
    path: MusclePath,
}

impl Model {
    fn state(&self, angle: f64) -> Result<PathState, LabError> {
        self.path
            .state(&self.skeleton, &DVector::from_element(1, angle))
            .map_err(model_error)
    }

    fn length(&self, angle: f64) -> Result<f64, LabError> {
        Ok(self.state(angle)?.length)
    }

    /// Joint torque per unit of tension, in metres.
    fn moment_arm(&self, angle: f64) -> Result<f64, LabError> {
        Ok(self
            .state(angle)?
            .moment_arms
            .get(0)
            .copied()
            .unwrap_or(0.0))
    }
}

impl PathMomentArmLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .range(
                "angle",
                "Elbow angle θ",
                "°",
                (0.0, LAST_ANGLE, 1.0),
                90.0,
                true,
            )
            .range(
                "origin",
                "Origin: distance above the elbow",
                "cm",
                (5.0, 32.0, 0.1),
                20.0,
                true,
            )
            .range(
                "insertion",
                "Insertion: distance below the elbow",
                "cm",
                (2.0, 25.0, 0.1),
                4.5,
                true,
            )
            .choice(
                "path",
                "Path",
                &[
                    "straight from origin to insertion",
                    "through a via point in front of the elbow",
                ],
                0,
            )
            .range(
                "step",
                "Step Δθ for the slope estimate",
                "°",
                (1.0, 90.0, 1.0),
                10.0,
                true,
            );
        Self { panel, time: 0.0 }
    }

    fn has_via_point(&self) -> bool {
        self.panel.get("path") >= 0.5
    }

    /// The elbow angle now, in radians: the slider value, raised by Play.
    fn angle(&self) -> f64 {
        (self.panel.get("angle").to_radians() + FLEX_RATE * self.time).min(LAST_ANGLE.to_radians())
    }

    fn model(&self) -> Result<Model, LabError> {
        let mut points = vec![PathPoint {
            link: FIXED,
            location: Vector3::new(0.0, self.panel.get("origin") / 100.0, 0.0),
        }];
        if self.has_via_point() {
            points.push(PathPoint {
                link: FIXED,
                location: Vector3::from(VIA),
            });
        }
        points.push(PathPoint {
            link: MOVING,
            location: Vector3::new(0.0, -self.panel.get("insertion") / 100.0, 0.0),
        });
        Ok(Model {
            skeleton: hinge(Vector3::z())?,
            path: MusclePath::new(points).map_err(model_error)?,
        })
    }

    fn build(&self) -> Result<Frame, LabError> {
        let model = self.model()?;
        let angle = self.angle();
        let step = self.panel.get("step").to_radians();
        let state = model.state(angle)?;
        let moment_arm = state.moment_arms.get(0).copied().unwrap_or(0.0);
        let (before, after) = (angle - 0.5 * step, angle + 0.5 * step);
        let (length_before, length_after) = (model.length(before)?, model.length(after)?);
        let slope = (length_before - length_after) / step;
        let straight_length = model.length(0.0)?;
        let average = (model.length(20.0_f64.to_radians())?
            - model.length(120.0_f64.to_radians())?)
            / 100.0_f64.to_radians();

        // The largest moment arm over the range, and where it occurs.
        let mut peak = (0.0, f64::NEG_INFINITY);
        let count = (LAST_ANGLE / PEAK_STEP).round() as u32;
        for i in 0..=count {
            let degrees = PEAK_STEP * f64::from(i);
            let value = model.moment_arm(degrees.to_radians())?;
            if value > peak.1 {
                peak = (degrees, value);
            }
        }

        // Curves against elbow angle, in degrees and centimetres.
        let samples = (LAST_ANGLE / PLOT_STEP).round() as u32;
        let (mut lengths, mut exact, mut estimated) = (Vec::new(), Vec::new(), Vec::new());
        for i in 0..=samples {
            let degrees = PLOT_STEP * f64::from(i);
            let at = degrees.to_radians();
            lengths.push([degrees, 100.0 * model.length(at)?]);
            exact.push([degrees, 100.0 * model.moment_arm(at)?]);
            let rise = model.length(at - 0.5 * step)? - model.length(at + 0.5 * step)?;
            estimated.push([degrees, 100.0 * rise / step]);
        }

        let degrees = angle.to_degrees();
        let notice = if self.time > 0.0 && degrees >= LAST_ANGLE {
            "The elbow has reached 140°, the end of its range in this lab. Press Reset to \
             return to the chosen angle."
                .to_string()
        } else {
            String::new()
        };
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout("Elbow angle", degrees, "°"),
                readout("Path length", 100.0 * state.length, "cm"),
                readout(
                    "Moment arm: torque per unit of tension",
                    100.0 * moment_arm,
                    "cm",
                ),
                readout("Moment arm: shortening ÷ angle turned", 100.0 * slope, "cm"),
                readout("Torque from 100 N of tension", TENSION * moment_arm, "N·m"),
                readout(
                    "Shortening since the straight elbow",
                    100.0 * (straight_length - state.length),
                    "cm",
                ),
                readout("Largest moment arm, 0° to 140°", 100.0 * peak.1, "cm"),
                readout("Elbow angle of the largest moment arm", peak.0, "°"),
                readout("Average moment arm, 20° to 120°", 100.0 * average, "cm"),
            ],
            scene: self.scene(&state, angle, moment_arm),
            plots: vec![
                PlotData {
                    name: "length".into(),
                    series: vec![
                        series("path length", lengths, SeriesKind::Model),
                        series(
                            "chord across the step Δθ",
                            vec![
                                [before.to_degrees(), 100.0 * length_before],
                                [after.to_degrees(), 100.0 * length_after],
                            ],
                            SeriesKind::Model,
                        ),
                    ],
                    cursor: Some([degrees, 100.0 * state.length]),
                },
                PlotData {
                    name: "moment-arm".into(),
                    series: vec![
                        series(
                            "shortening ÷ angle turned, over the step Δθ",
                            estimated,
                            SeriesKind::Model,
                        ),
                        series(
                            "torque per unit of tension (virtual work)",
                            exact,
                            SeriesKind::Exact,
                        ),
                        measured(
                            "measured peaks: brachialis, biceps, brachioradialis",
                            MEASURED_PEAKS.to_vec(),
                            "murray2002",
                        ),
                    ],
                    cursor: Some([degrees, 100.0 * moment_arm]),
                },
            ],
            notice,
        })
    }

    fn scene(&self, state: &PathState, angle: f64, moment_arm: f64) -> Vec<Item> {
        let elbow = Vector3::zeros();
        let along = Vector3::new(angle.sin(), -angle.cos(), 0.0);
        let shoulder = Vector3::new(0.0, UPPER_ARM, 0.0);
        let mut scene = vec![
            capsule(&shoulder, &elbow, 0.011, Role::Bone),
            capsule(&elbow, &(along * FOREARM), 0.011, Role::Bone),
            sphere(&elbow, 0.013, Role::Cartilage),
            label(&Vector3::new(-0.075, UPPER_ARM - 0.015, 0.0), "upper arm"),
            label(&(along * (FOREARM + 0.035)), "forearm"),
            // The direction of the forearm when the elbow is straight.
            line(&[elbow, Vector3::new(0.0, -FOREARM, 0.0)], Role::Guide),
        ];
        if angle > 1e-6 {
            scene.push(Item::Arc {
                center: [0.0; 3],
                start: [0.0, -1.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                angle,
                radius: 0.075,
                label: format!("θ = {}°", trimmed(angle.to_degrees(), 1)),
            });
        }
        // The muscle, in front of the bones.
        let lifted: Vec<Vector3<f64>> = state
            .points
            .iter()
            .map(|p| p + Vector3::new(0.0, 0.0, 0.015))
            .collect();
        scene.extend(cord(&lifted, 0.0045, Role::Muscle));
        let names: &[&str] = if self.has_via_point() {
            &["origin", "via point", "insertion"]
        } else {
            &["origin", "insertion"]
        };
        // Labels sit clear of the muscle: the insertion's on the far side of the forearm.
        let outside = Vector3::new(-angle.cos(), -angle.sin(), 0.0);
        for (at, name) in lifted.iter().zip(names) {
            scene.push(sphere(at, 0.008, Role::Tendon));
            let offset = match *name {
                "via point" => Vector3::new(0.055, 0.012, 0.0),
                "insertion" => outside * 0.045,
                _ => Vector3::new(-0.05, 0.012, 0.0),
            };
            scene.push(label(&(at + offset), *name));
        }

        // The moment arm is the distance from the hinge to the line of the
        // span that crosses the joint, measured square to that line.
        if let [.., from, to] = state.points.as_slice() {
            if let Some(direction) = (to - from).try_normalize(1e-12) {
                let foot = from + direction * (-from).dot(&direction);
                if foot.norm() > 1e-6 {
                    let depth = Vector3::new(0.0, 0.0, 0.03);
                    scene.push(line(&[*from, foot, *to], Role::Guide));
                    scene.push(arrow(
                        &(elbow + depth),
                        &(foot + depth),
                        Role::Accent,
                        format!("moment arm {} cm", trimmed(100.0 * moment_arm, 2)),
                    ));
                }
            }
        }

        // The whole path laid out straight against a ruler.
        let start = Vector3::new(RULER_START, RULER_HEIGHT, 0.0);
        let bar = start + Vector3::new(0.0, 0.022, 0.0);
        scene.push(Item::Ruler {
            from: [RULER_START, RULER_HEIGHT, 0.0],
            to: [RULER_START + 0.60, RULER_HEIGHT, 0.0],
            ticks: 60,
            major: 10,
            value_from: 0.0,
            value_to: 60.0,
            unit: "cm".into(),
        });
        scene.push(capsule(
            &bar,
            &(bar + Vector3::new(state.length, 0.0, 0.0)),
            0.006,
            Role::Muscle,
        ));
        scene.push(label(
            &(bar + Vector3::new(0.5 * state.length, 0.03, 0.0)),
            format!(
                "path laid out straight: {} cm",
                trimmed(100.0 * state.length, 2)
            ),
        ));
        scene
    }
}

impl Lab for PathMomentArmLab {
    fn describe(&self) -> Description {
        Description {
            name: "path-moment-arm".into(),
            title: "Moment arm of a muscle path, found two ways".into(),
            summary: "A muscle runs from a point on the upper arm to a point on the forearm, \
                      straight or through a via point, across an elbow that is a plain hinge. \
                      Its moment arm is computed as the joint torque per unit of tension, and \
                      again as the shortening of the path divided by the angle turned over the \
                      step Δθ. Press Play to flex the elbow. The bones have no thickness here, \
                      so the path can pass through the joint."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "length",
                    "Path length against elbow angle",
                    "elbow angle (°)",
                    "path length (cm)",
                ),
                plot(
                    "moment-arm",
                    "Moment arm against elbow angle",
                    "elbow angle (°)",
                    "moment arm (cm)",
                ),
            ],
            sources: vec![
                Source {
                    id: "murray2002".into(),
                    used_for: "The moment arm as the rate of change of tendon displacement with \
                               joint angle (equation 1), and the measured peak moment arms of \
                               brachialis, biceps and brachioradialis with their elbow angles \
                               (Table 3)."
                        .into(),
                },
                Source {
                    id: "an1984-moment-arms".into(),
                    used_for: "The tendon and joint displacement method of finding a moment arm."
                        .into(),
                },
            ],
            camera: Camera {
                target: [0.11, -0.035, 0.0],
                extent: [0.68, 0.80],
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
        let remaining = (LAST_ANGLE - self.panel.get("angle")).to_radians() / FLEX_RATE;
        // Time always moves on a little, so that Step is seen to act even at the last angle.
        self.time = (self.time + seconds.max(0.0)).min(remaining.max(0.1));
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.build()
            .unwrap_or_else(|error| stopped(self.time, &error))
    }
}
