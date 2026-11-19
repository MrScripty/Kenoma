//! The moving shoulder girdle: the collar bone and shoulder blade turned by
//! a measured rhythm as the arm is raised, from a resting posture fitted to
//! measured angles, and the capsule's lines that pull only at the ends of
//! the shoulder's range.

use biomech::model::Tendon;
use biomech_arm::girdle::{capsule_lines, isb_angles, isb_rotation};
use biomech_arm::{Arm, Girdle};
use nalgebra::{DVector, Matrix3, Vector3};

use super::figure::Figure;
use super::support::{
    arm_error, callouts, cite, landmark, measured_series, model_series, model_sources, plot_spec,
    readout, sweep, Tag,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, MeshAsset, PlotData};
use crate::{Lab, LabError};

const ABDUCTION: &str = "shoulder_abduction";
const ROTATION: &str = "shoulder_rotation";
const ABDUCTION_RANGE: (f64, f64) = (0.0, 150.0);
const ROTATION_RANGE: (f64, f64) = (-90.0, 55.0);
const SWEEP_PERIOD: f64 = 12.0;
/// Glenohumeral elevation over scapular upward rotation in raising the arm
/// in the plane of the shoulder blade, as measured with bone pins
/// (`ludewig2009`): 2.2 to 1.
const MEASURED_RATIO: f64 = 2.2;
const RHYTHM_SOURCE: &str = "ludewig2009";
/// The view: from in front and a little to the right of the shoulder.
const HOME: Camera = Camera {
    target: [0.0, 1.25, 0.15],
    extent: [0.6, 0.6],
    azimuth: 20.0,
    elevation: 15.0,
};

/// The thorax's ISB axes as columns, made exactly orthonormal as the
/// rhythm makes them.
fn thorax_axes(arm: &Arm) -> Result<Matrix3<f64>, LabError> {
    let girdle = arm
        .definition
        .girdle
        .as_ref()
        .ok_or_else(|| LabError::Model("the arm model has no shoulder girdle".into()))?;
    let column = |k: usize| Vector3::from(girdle.thorax_axes[k]);
    let x = column(0).normalize();
    let z = x.cross(&column(1)).normalize();
    Ok(Matrix3::from_columns(&[x, z.cross(&x), z]))
}

/// The girdle's posture in pose `q`, in degrees, by the names it is
/// measured under: scapular protraction, upward rotation and posterior
/// tilt, clavicle retraction and elevation (ISB angles against the thorax).
pub(crate) fn posture(arm: &Arm, q: &DVector<f64>) -> Result<[f64; 5], LabError> {
    let girdle = arm
        .definition
        .girdle
        .as_ref()
        .ok_or_else(|| LabError::Model("the arm model has no shoulder girdle".into()))?;
    let t = thorax_axes(arm)?;
    let kinematics = arm
        .model
        .skeleton()
        .kinematics(q)
        .map_err(|error| LabError::Model(error.to_string()))?;
    let angles = |name: &str, atlas: &[f64; 3]| -> Result<[f64; 3], LabError> {
        let body = arm
            .body(name)
            .ok_or_else(|| LabError::Model(format!("the arm has no body `{name}`")))?;
        let turned = kinematics
            .rotation(body.link)
            .map_err(|error| LabError::Model(error.to_string()))?;
        Ok(isb_angles(&(t.transpose() * turned * t * isb_rotation(atlas))).map(f64::to_degrees))
    };
    let s = angles("scapula", &girdle.scapula.atlas_angles)?;
    let c = angles("clavicle", &girdle.clavicle.atlas_angles)?;
    Ok([s[0], -s[1], s[2], -c[0], -c[1]])
}

/// The capsule lines' passive torque about the shoulder's rotation in pose
/// `q`, N·m: positive turns the arm inward.
pub(crate) fn capsule_torque(arm: &Arm, q: &DVector<f64>) -> Result<f64, LabError> {
    let girdle = arm
        .definition
        .girdle
        .as_ref()
        .ok_or_else(|| LabError::Model("the arm model has no shoulder girdle".into()))?;
    let index = arm
        .coordinate(ROTATION)
        .ok_or_else(|| LabError::Model("no shoulder rotation".into()))?;
    let mut torque = 0.0;
    for line in capsule_lines(girdle, &arm.bodies).map_err(arm_error)? {
        let state = line
            .path
            .state(arm.model.skeleton(), q)
            .map_err(|error| LabError::Model(error.to_string()))?;
        torque += line.tension(state.length).0 * state.moment_arms[index];
    }
    Ok(torque)
}

/// The atlas's resting pose with the arm raised sideways `abduction`
/// degrees and, if given, turned inward `rotation` degrees.
fn raised(arm: &Arm, abduction: f64, rotation: Option<f64>) -> Result<DVector<f64>, LabError> {
    let mut q = arm.reference_pose();
    let index = |name: &str| {
        arm.coordinate(name)
            .ok_or_else(|| LabError::Model(format!("the arm model has no coordinate `{name}`")))
    };
    q[index(ABDUCTION)?] = abduction.to_radians();
    if let Some(rotation) = rotation {
        q[index(ROTATION)?] = rotation.to_radians();
    }
    Ok(q)
}

pub(crate) struct ShoulderGirdleLab {
    arm: Arm,
    figure: Figure,
    panel: Panel,
    rhythm: Vec<[f64; 2]>,
    rest: [f64; 5],
    time: f64,
}

impl ShoulderGirdleLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let arm = Arm::atlas_with(Tendon::Rigid, Girdle::Rhythm).map_err(arm_error)?;
        let figure = Figure::new(&arm, HOME)?;
        let rest = posture(&arm, &arm.reference_pose())?;
        let mut rhythm = Vec::new();
        let mut angle = ABDUCTION_RANGE.0;
        while angle <= ABDUCTION_RANGE.1 + 1e-9 {
            rhythm.push([angle, posture(&arm, &raised(&arm, angle, None)?)?[1]]);
            angle += 10.0;
        }
        let panel = Panel::new()
            .range(
                "abduction",
                "Shoulder: raise sideways",
                "°",
                (ABDUCTION_RANGE.0, ABDUCTION_RANGE.1, 1.0),
                90.0,
                false,
            )
            .range(
                "rotation",
                "Shoulder: turn inward",
                "°",
                (ROTATION_RANGE.0, ROTATION_RANGE.1, 1.0),
                0.0,
                false,
            );
        Ok(Self {
            arm,
            figure,
            panel,
            rhythm,
            rest,
            time: 0.0,
        })
    }

    fn abduction(&self) -> f64 {
        sweep(
            self.panel.get("abduction"),
            ABDUCTION_RANGE,
            self.time,
            SWEEP_PERIOD,
        )
    }

    fn q(&self, rotation: f64) -> Result<DVector<f64>, LabError> {
        raised(&self.arm, self.abduction(), Some(rotation))
    }
}

impl Lab for ShoulderGirdleLab {
    fn describe(&self) -> Description {
        let mut sources = model_sources(&self.arm);
        cite(&mut sources, "bodyparts3d-2009", "Shapes of the bones.");
        cite(
            &mut sources,
            RHYTHM_SOURCE,
            "The shoulder rhythm measured with bone pins: 2.2 degrees at the shoulder joint for \
             each degree the shoulder blade turns upward.",
        );
        cite(
            &mut sources,
            "matsumura2020",
            "The resting posture of the collar bone and shoulder blade of standing people.",
        );
        cite(
            &mut sources,
            "kolz2020",
            "How the frame a shoulder blade's angles are read in changes them.",
        );
        cite(
            &mut sources,
            "moore2010",
            "The torque the shoulder's capsule holds at the end of outward rotation.",
        );
        cite(
            &mut sources,
            "wu-isb-upper-limb-2005",
            "The angles of the collar bone and shoulder blade.",
        );
        Description {
            name: "shoulder-girdle".into(),
            title: "The moving shoulder girdle".into(),
            summary: "The arm model with its collar bone and shoulder blade moving: as the arm \
                      is raised they turn by fixed amounts per degree of the arm's elevation, \
                      from a resting posture fitted to measured angles, and the humerus's head \
                      rides with the shoulder blade. The capsule is six lines that pull only near \
                      the ends of the range. One rhythm serves every direction of raising, the \
                      shoulder blade does not slide on the ribs, and the load the arm carries \
                      does not change the rhythm."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "rhythm",
                    "Shoulder blade's upward rotation as the arm is raised",
                    "arm raised sideways (°)",
                    "upward rotation (°)",
                ),
                plot_spec(
                    "capsule",
                    "Capsule's torque as the arm turns",
                    "arm turned inward (°)",
                    "torque, positive turning inward (N·m)",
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
        let q = self.q(self.panel.get("rotation")).ok()?;
        let kinematics = self.arm.model.skeleton().kinematics(&q).ok()?;
        self.figure.view_of(
            &self.arm,
            &kinematics,
            // The whole arm, so that the raised forearm and hand stay
            // inside the view rather than running off its edge.
            &["scapula", "clavicle", "humerus", "ulna", "radius", "hand"],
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
        let abduction = self.abduction();
        let rotation = self.panel.get("rotation");
        let mut scene = Vec::new();
        let mut notice = String::new();
        let mut readouts = vec![
            readout("Arm raised sideways", abduction, "°"),
            readout("Arm turned inward", rotation, "°"),
        ];
        let mut plots = Vec::new();
        let result = self.q(rotation).and_then(|q| {
            let kinematics = self
                .arm
                .model
                .skeleton()
                .kinematics(&q)
                .map_err(|error| LabError::Model(error.to_string()))?;
            self.figure.bones(&mut scene, &self.arm, &kinematics)?;
            let mut tags = Vec::new();
            for (body, text) in [
                ("clavicle", "collar bone (clavicle)"),
                ("scapula", "shoulder blade (scapula)"),
                ("humerus", "humerus"),
            ] {
                if let Some(names) = self.figure.centre(&self.arm, &kinematics, body) {
                    tags.push(Tag {
                        text: text.into(),
                        names,
                    });
                }
            }
            let clear: Vec<_> = tags.iter().map(|tag| tag.names).collect();
            callouts(&mut scene, tags, &clear);
            let [protraction, upward, tilt, retraction, elevation] = posture(&self.arm, &q)?;
            readouts.push(readout("Shoulder blade: protraction", protraction, "°"));
            readouts.push(readout("Shoulder blade: upward rotation", upward, "°"));
            readouts.push(readout("Shoulder blade: posterior tilt", tilt, "°"));
            readouts.push(readout("Collar bone: retraction", retraction, "°"));
            readouts.push(readout("Collar bone: elevation", elevation, "°"));
            let head = landmark(&self.arm, "shoulder_centre", &kinematics)?;
            let rest_q = self.arm.reference_pose();
            let rest_kinematics = self
                .arm
                .model
                .skeleton()
                .kinematics(&rest_q)
                .map_err(|error| LabError::Model(error.to_string()))?;
            let rest_head = landmark(&self.arm, "shoulder_centre", &rest_kinematics)?;
            readouts.push(readout(
                "Head of the humerus moved from rest",
                1e3 * (head - rest_head).norm(),
                "mm",
            ));
            let torque = capsule_torque(&self.arm, &q)?;
            readouts.push(readout("Capsule's torque about the turn", torque, "N·m"));
            let measured: Vec<[f64; 2]> = [ABDUCTION_RANGE.0, ABDUCTION_RANGE.1]
                .iter()
                .map(|e| [*e, self.rest[1] + e / (1.0 + MEASURED_RATIO)])
                .collect();
            plots.push(PlotData {
                name: "rhythm".into(),
                series: vec![
                    model_series("Model", self.rhythm.clone()),
                    measured_series(
                        "Measured ratio 2.2 : 1, drawn from the model's resting angle",
                        measured,
                        RHYTHM_SOURCE,
                    ),
                ],
                cursor: Some([abduction, upward]),
            });
            let mut curve = Vec::new();
            let mut turn = ROTATION_RANGE.0;
            while turn <= ROTATION_RANGE.1 + 1e-9 {
                curve.push([turn, capsule_torque(&self.arm, &self.q(turn)?)?]);
                turn += 5.0;
            }
            plots.push(PlotData {
                name: "capsule".into(),
                series: vec![model_series(format!("Arm raised {abduction:.0}°"), curve)],
                cursor: Some([rotation, torque]),
            });
            Ok(())
        });
        if let Err(error) = result {
            notice = error.to_string();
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
