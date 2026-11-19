//! The wrist as two rows of bones: the proximal carpal row (scaphoid,
//! lunate, triquetrum) turned by the hand's angles in the ratios measured by
//! four-dimensional CT, the pisiform riding on it as its own body (carpus
//! round 2), and the hand with the distal row turning on it.

use biomech::model::Tendon;
use biomech_arm::carpus::{RowCoupling, PISIFORM};
use biomech_arm::Arm;
use nalgebra::DVector;

use super::figure::Figure;
use super::support::{
    arm_error, atlas_arm, callouts, cite, measured_series, model_series, model_sources, plot_spec,
    pose, readout, sweep, Tag,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, MeshAsset, PlotData};
use crate::{Lab, LabError};

const FLEXION: &str = "wrist_flexion";
const DEVIATION: &str = "wrist_deviation";
/// Registry id of the 4-D CT data the coupling was fitted to.
const CT_DATA: &str = "andreassen2026data";
/// Each bone's own coefficients, fitted to that data (R19a): degrees of
/// bone flexion per degree of wrist flexion, and per degree of ulnar
/// deviation.
const SCAPHOID: [f64; 2] = [0.77, -0.71];
const LUNATE: [f64; 2] = [0.45, -0.68];
const FLEXION_RANGE: (f64, f64) = (-60.0, 60.0);
const DEVIATION_RANGE: (f64, f64) = (-20.0, 30.0);
const SWEEP_PERIOD: f64 = 10.0;
const HOME: Camera = Camera {
    target: [0.12, 0.8, 0.25],
    extent: [0.15, 0.15],
    azimuth: 90.0,
    elevation: 10.0,
};

/// The coupling of the row that turns with the hand as one body: the wrist
/// before it had two rows.
const RIGID: RowCoupling = RowCoupling {
    fe_per_fe: 1.0,
    fe_per_rud: 0.0,
    rud_per_fe: 0.0,
    rud_per_rud: 1.0,
};

pub(crate) struct TwoRowWristLab {
    measured: Arm,
    rigid: Arm,
    figure: Figure,
    panel: Panel,
    time: f64,
}

impl TwoRowWristLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let measured = atlas_arm()?;
        let rigid = Arm::assemble(
            measured.definition.clone().with_row_coupling(RIGID),
            Tendon::Rigid,
        )
        .map_err(arm_error)?;
        let figure = Figure::new(&measured, HOME)?;
        let panel = Panel::new()
            .range(
                "flexion",
                "Wrist: bend toward the palm",
                "°",
                (FLEXION_RANGE.0, FLEXION_RANGE.1, 1.0),
                40.0,
                false,
            )
            .range(
                "deviation",
                "Wrist: tilt toward the little finger",
                "°",
                (DEVIATION_RANGE.0, DEVIATION_RANGE.1, 1.0),
                0.0,
                false,
            )
            .choice(
                "row",
                "The proximal row",
                &["turns as measured", "turns with the hand (one rigid wrist)"],
                0,
            );
        Ok(Self {
            measured,
            rigid,
            figure,
            panel,
            time: 0.0,
        })
    }

    fn arm(&self) -> &Arm {
        if self.panel.get("row") > 0.5 {
            &self.rigid
        } else {
            &self.measured
        }
    }

    /// The hand's flexion and deviation now, in degrees.
    pub(crate) fn angles(&self) -> (f64, f64) {
        (
            sweep(
                self.panel.get("flexion"),
                FLEXION_RANGE,
                self.time,
                SWEEP_PERIOD,
            ),
            self.panel.get("deviation"),
        )
    }

    fn coupling(&self) -> Result<RowCoupling, LabError> {
        self.arm()
            .definition
            .carpus
            .as_ref()
            .map(|carpus| carpus.coupling)
            .ok_or_else(|| LabError::Model("the arm model has no proximal carpal row".into()))
    }

    fn posture(&self) -> Result<DVector<f64>, LabError> {
        let (flexion, deviation) = self.angles();
        pose(
            self.arm(),
            &[
                ("elbow_flexion", 90.0),
                (FLEXION, flexion),
                (DEVIATION, deviation),
            ],
        )
    }
}

impl Lab for TwoRowWristLab {
    fn describe(&self) -> Description {
        let mut sources = model_sources(&self.measured);
        cite(&mut sources, "bodyparts3d-2009", "Shapes of the bones.");
        cite(
            &mut sources,
            CT_DATA,
            "Four-dimensional CT of three living wrists: how far the scaphoid and lunate turn as \
             the hand turns.",
        );
        cite(
            &mut sources,
            "rainbow2012",
            "Where the measured axes of the wrist's bones lie.",
        );
        Description {
            name: "two-row-wrist".into(),
            title: "The wrist as two rows of bones".into(),
            summary: "The hand bends and tilts on the forearm, and the three bones of the \
                      proximal carpal row turn by fixed fractions of the hand's angles, fitted \
                      to four-dimensional CT of living wrists: 0.61 of the bend, 0.32 of the \
                      tilt, and an extra extension of 0.70° per degree of tilt toward the \
                      little finger. The pisiform, a sesamoid in the tendon of flexor carpi \
                      ulnaris, is its own body and rides on the triquetrum with the row. The row \
                      has no freedom and no muscle of its own; the eight bones' own contacts and \
                      ligaments are not modelled."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "flexion",
                    "Proximal row's bend as the hand bends (no tilt)",
                    "hand bent toward the palm (°)",
                    "bone bent toward the palm (°)",
                ),
                plot_spec(
                    "deviation",
                    "Proximal row's bend as the hand tilts (no bend)",
                    "hand tilted toward the little finger (°)",
                    "bone bent toward the palm (°)",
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
        let q = self.posture().ok()?;
        let kinematics = self.arm().model.skeleton().kinematics(&q).ok()?;
        self.figure.view_of(
            self.arm(),
            &kinematics,
            &["proximal_row", PISIFORM, "hand"],
            &[],
        )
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
        let (flexion, deviation) = self.angles();
        let mut scene = Vec::new();
        let mut notice = String::new();
        let mut readouts = vec![
            readout("Hand bent toward the palm", flexion, "°"),
            readout("Hand tilted toward the little finger", deviation, "°"),
        ];
        let drawn = self.posture().and_then(|q| {
            let kinematics = self
                .arm()
                .model
                .skeleton()
                .kinematics(&q)
                .map_err(|error| LabError::Model(error.to_string()))?;
            self.figure.bones(&mut scene, self.arm(), &kinematics)?;
            let mut tags = Vec::new();
            for (body, text) in [
                ("proximal_row", "proximal row: scaphoid, lunate, triquetrum"),
                (PISIFORM, "pisiform, in the tendon of flexor carpi ulnaris"),
                ("hand", "hand, with the distal row"),
            ] {
                if let Some(names) = self.figure.centre(self.arm(), &kinematics, body) {
                    tags.push(Tag {
                        text: text.into(),
                        names,
                    });
                }
            }
            let clear: Vec<_> = tags.iter().map(|tag| tag.names).collect();
            callouts(&mut scene, tags, &clear);
            Ok(())
        });
        if let Err(error) = drawn {
            notice = error.to_string();
        }
        let mut plots = Vec::new();
        match self.coupling() {
            Ok(coupling) => {
                let [row_flexion, row_deviation] =
                    coupling.row(flexion.to_radians(), deviation.to_radians());
                let (row_flexion, row_deviation) =
                    (row_flexion.to_degrees(), row_deviation.to_degrees());
                readouts.push(readout(
                    "Proximal row: bent toward the palm",
                    row_flexion,
                    "°",
                ));
                readouts.push(readout(
                    "Proximal row: tilted toward the little finger",
                    row_deviation,
                    "°",
                ));
                readouts.push(readout(
                    "Hand on the row (the midcarpal joint): bend",
                    flexion - row_flexion,
                    "°",
                ));
                readouts.push(readout(
                    "Hand on the row (the midcarpal joint): tilt",
                    deviation - row_deviation,
                    "°",
                ));
                let line = |per: [f64; 2], along_flexion: bool| -> Vec<[f64; 2]> {
                    let (low, high) = if along_flexion {
                        FLEXION_RANGE
                    } else {
                        DEVIATION_RANGE
                    };
                    [low, high]
                        .iter()
                        .map(|x| {
                            [
                                *x,
                                if along_flexion {
                                    per[0] * x
                                } else {
                                    per[1] * x
                                },
                            ]
                        })
                        .collect()
                };
                let model = [coupling.fe_per_fe, coupling.fe_per_rud];
                plots.push(PlotData {
                    name: "flexion".into(),
                    series: vec![
                        model_series("Proximal row (model)", line(model, true)),
                        measured_series(
                            "Scaphoid, fitted to 4-D CT",
                            line(SCAPHOID, true),
                            CT_DATA,
                        ),
                        measured_series("Lunate, fitted to 4-D CT", line(LUNATE, true), CT_DATA),
                    ],
                    cursor: Some([flexion, coupling.fe_per_fe * flexion]),
                });
                plots.push(PlotData {
                    name: "deviation".into(),
                    series: vec![
                        model_series("Proximal row (model)", line(model, false)),
                        measured_series(
                            "Scaphoid, fitted to 4-D CT",
                            line(SCAPHOID, false),
                            CT_DATA,
                        ),
                        measured_series("Lunate, fitted to 4-D CT", line(LUNATE, false), CT_DATA),
                    ],
                    cursor: Some([deviation, coupling.fe_per_rud * deviation]),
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
