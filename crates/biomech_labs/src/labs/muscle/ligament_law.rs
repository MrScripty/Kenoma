//! One ligament pulled lengthways: slack, then a curved toe, then a straight line.

use biomech::ligament::{LigamentLaw, LigamentState};
use nalgebra::Vector3;

use super::leverage_kit::{
    arrow, capsule, cord, label, line, measured, panel as flat, plot, readout, series, trimmed,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

/// Seconds Play takes to let the ligament go slack and pull it out again.
const CYCLE: f64 = 8.0;
/// The lengths the lab covers, in millimetres.
const SHORTEST: f64 = 18.0;
const LONGEST: f64 = 26.0;
/// Spacing of the plotted samples, in millimetres.
const PLOT_STEP: f64 = 0.05;
/// Distance between the middles of the origin and insertion of the anterior
/// bundle of the elbow's medial collateral ligament at 0°, 30°, 60° and 90° of
/// flexion, in millimetres: means of ten elbows (Camp et al. 2018, Table 3).
const MEASURED_LENGTHS: [f64; 4] = [20.3, 21.3, 22.3, 22.6];
/// Display length of the tension arrow, in metres per newton, and its longest length.
const ARROW_SCALE: f64 = 6e-5;
const LONGEST_ARROW: f64 = 0.014;
/// Height of the ligament and the ruler in the scene, in metres.
const BAND_HEIGHT: f64 = 0.004;
const RULER_HEIGHT: f64 = -0.004;

pub(crate) struct LigamentLawLab {
    panel: Panel,
    time: f64,
}

impl LigamentLawLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .range(
                "length",
                "Length between the attachments",
                "mm",
                (SHORTEST, LONGEST, 0.1),
                22.0,
                true,
            )
            .range("slack", "Slack length", "mm", (19.0, 23.0, 0.1), 20.0, true)
            .range(
                "stiffness",
                "Stiffness of the straight part",
                "N/mm",
                (10.0, 100.0, 0.1),
                72.3,
                true,
            )
            .range("toe", "Toe strain", "%", (0.5, 5.0, 0.5), 3.0, true);
        Self { panel, time: 0.0 }
    }

    /// The law for a slack length `shift` millimetres longer than the control says.
    fn law(&self, shift: f64) -> LigamentLaw {
        LigamentLaw::from_linear_stiffness(
            (self.panel.get("slack") + shift) / 1000.0,
            self.panel.get("stiffness") * 1000.0,
            self.panel.get("toe") / 100.0,
        )
    }

    /// The length now, in millimetres. Play lets the ligament shorten to
    /// 1 mm below its slack length and then draws it out again.
    fn length(&self) -> f64 {
        let chosen = self.panel.get("length");
        let low = (self.panel.get("slack") - 1.0).min(chosen);
        let phase = (self.time / CYCLE).clamp(0.0, 1.0);
        let down = 1.0 - (2.0 * phase - 1.0).abs();
        chosen + (low - chosen) * down
    }

    fn scene(&self, length: f64, state: &LigamentState) -> Vec<Item> {
        let (reach, slack) = (length / 1000.0, self.panel.get("slack") / 1000.0);
        let toe_end = slack * (1.0 + 2.0 * self.panel.get("toe") / 100.0);
        let band = |x: f64| Vector3::new(x, BAND_HEIGHT, 0.0);
        let mut scene = vec![
            flat((-0.006, 0.0015), (0.0, 0.0065), -0.001, Role::Bone),
            flat((reach, 0.0015), (reach + 0.006, 0.0065), -0.001, Role::Bone),
            label(&Vector3::new(-0.003, 0.0004, 0.0), "bone"),
            label(&Vector3::new(reach + 0.003, 0.0004, 0.0), "bone"),
            Item::Ruler {
                from: [0.0, RULER_HEIGHT, 0.0],
                to: [0.03, RULER_HEIGHT, 0.0],
                ticks: 30,
                major: 10,
                value_from: 0.0,
                value_to: 30.0,
                unit: "mm".into(),
            },
            line(
                &[
                    Vector3::new(slack, RULER_HEIGHT, 0.0),
                    Vector3::new(slack, 0.0105, 0.0),
                ],
                Role::Guide,
            ),
            label(
                &Vector3::new(slack, 0.0118, 0.0),
                format!("slack length {} mm", trimmed(1000.0 * slack, 1)),
            ),
            line(
                &[
                    Vector3::new(toe_end, RULER_HEIGHT, 0.0),
                    Vector3::new(toe_end, 0.013, 0.0),
                ],
                Role::Guide,
            ),
            label(
                &Vector3::new(toe_end, 0.0143, 0.0),
                format!("straight part from {} mm", trimmed(1000.0 * toe_end, 1)),
            ),
        ];
        if state.force > 0.0 {
            scene.push(capsule(&band(0.0), &band(reach), 0.0007, Role::Ligament));
            let tip = (ARROW_SCALE * state.force).min(LONGEST_ARROW);
            scene.push(arrow(
                &band(reach + 0.006),
                &band(reach + 0.006 + tip),
                Role::Force,
                format!("tension {} N", trimmed(state.force, 1)),
            ));
        } else {
            // A slack ligament hangs in a curve as long as its slack length.
            let sag = (3.0 * reach * (slack - reach).max(0.0) / 8.0).sqrt();
            let curve: Vec<Vector3<f64>> = (0..=16)
                .map(|i| {
                    let u = f64::from(i) / 16.0;
                    Vector3::new(reach * u, BAND_HEIGHT - 4.0 * sag * u * (1.0 - u), 0.0)
                })
                .collect();
            scene.extend(cord(&curve, 0.0007, Role::Ligament));
            scene.push(label(
                &Vector3::new(reach + 0.012, BAND_HEIGHT, 0.0),
                "slack: no tension",
            ));
        }
        scene
    }
}

impl Lab for LigamentLawLab {
    fn describe(&self) -> Description {
        Description {
            name: "ligament-law".into(),
            title: "Tension in a ligament as it is stretched".into(),
            summary: "A ligament joins two bones. Below its slack length it carries nothing. \
                      Beyond it the tension rises along a curve, the toe, and then along a \
                      straight line. Press Play to let the ligament go slack and draw it out \
                      again. The tension depends on length alone: the law takes no account \
                      of speed or time and has no breaking point."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "tension",
                    "Tension against length",
                    "length (mm)",
                    "tension (N)",
                ),
                plot(
                    "stiffness",
                    "Stiffness against length",
                    "length (mm)",
                    "stiffness (N/mm)",
                ),
            ],
            sources: vec![
                Source {
                    id: "rahman2018msk".into(),
                    used_for: "The force law with its toe region (equations 1 and 2) and the \
                               toe strain of 0.03."
                        .into(),
                },
                Source {
                    id: "miguel2017".into(),
                    used_for: "The stiffness given to the anterior part of the medial \
                               collateral ligament in an elbow model, 72.3 N/mm."
                        .into(),
                },
                Source {
                    id: "camp2018".into(),
                    used_for: "Measured distance between the attachments of the anterior \
                               bundle at four elbow angles (Table 3)."
                        .into(),
                },
            ],
            camera: Camera {
                target: [0.018, 0.004, 0.0],
                extent: [0.06, 0.027],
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
        self.time = (self.time + seconds.max(0.0)).min(CYCLE);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let length = self.length();
        let law = self.law(0.0);
        let state = law.state(length / 1000.0);
        let (slack, toe) = (self.panel.get("slack"), self.panel.get("toe") / 100.0);
        let stiffness = self.panel.get("stiffness");

        let count = ((LONGEST - SHORTEST) / PLOT_STEP).round() as u32;
        let lengths = (0..=count).map(|i| SHORTEST + PLOT_STEP * f64::from(i));
        let tension_of = |law: LigamentLaw| -> Vec<[f64; 2]> {
            lengths
                .clone()
                .map(|l| [l, law.state(l / 1000.0).force])
                .collect()
        };
        // The straight part, drawn back to where it would meet zero tension.
        let foot = slack * (1.0 + toe);
        let straight = vec![[foot, 0.0], [LONGEST, stiffness * (LONGEST - foot)]];
        let notice = if self.time >= CYCLE {
            "The ligament has been let slack and drawn out again. Press Reset to repeat."
                .to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Length", length, "mm"),
                readout("Strain", 100.0 * state.strain, "%"),
                readout("Tension", state.force, "N"),
                readout("Stiffness at this length", state.stiffness / 1000.0, "N/mm"),
                readout("Energy stored", 1000.0 * state.energy, "mJ"),
                readout(
                    "Length at which the straight part begins",
                    slack * (1.0 + 2.0 * toe),
                    "mm",
                ),
                readout(
                    "Tension if the slack length were 1 mm longer",
                    self.law(1.0).state(length / 1000.0).force,
                    "N",
                ),
                readout(
                    "Tension if the slack length were 1 mm shorter",
                    self.law(-1.0).state(length / 1000.0).force,
                    "N",
                ),
            ],
            scene: self.scene(length, &state),
            plots: vec![
                PlotData {
                    name: "tension".into(),
                    series: vec![
                        series("this ligament", tension_of(law), SeriesKind::Model),
                        series(
                            "slack length 1 mm longer",
                            tension_of(self.law(1.0)),
                            SeriesKind::Model,
                        ),
                        series(
                            "the straight part, continued down to zero",
                            straight,
                            SeriesKind::Exact,
                        ),
                        measured(
                            "anterior bundle: measured length at 0°, 30°, 60°, 90° of flexion",
                            MEASURED_LENGTHS.map(|l| [l, 0.0]).to_vec(),
                            "camp2018",
                        ),
                    ],
                    cursor: Some([length, state.force]),
                },
                PlotData {
                    name: "stiffness".into(),
                    series: vec![series(
                        "this ligament",
                        lengths
                            .clone()
                            .map(|l| [l, law.state(l / 1000.0).stiffness / 1000.0])
                            .collect(),
                        SeriesKind::Model,
                    )],
                    cursor: Some([length, state.stiffness / 1000.0]),
                },
            ],
            notice,
        }
    }
}
