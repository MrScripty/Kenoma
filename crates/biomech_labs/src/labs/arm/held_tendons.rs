//! A wrist tendon held down by its retinaculum, and the same tendon with the
//! retinaculum cut: how far the tendon lies from the wrist's axis, and so
//! its leverage, as the wrist bends.

use biomech::model::Tendon;
use biomech_arm::definition::Surface;
use biomech_arm::Arm;
use nalgebra::DVector;

use super::figure::Figure;
use super::support::{
    arm_error, atlas_arm, callouts, cite, coordinate, exact_series, model_series, model_sources,
    plot_spec, pose, readout, source, sweep, words, Tag,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, MeshAsset, PlotData, Role};
use crate::{Lab, LabError};

/// The coordinate the lab bends: positive bends the hand toward the palm.
const WRIST: &str = "wrist_flexion";
/// The wrist angles the lab covers, in degrees: the model's range, less a
/// little at each end.
const FIRST_ANGLE: f64 = -60.0;
const LAST_ANGLE: f64 = 60.0;
const ANGLE_STEP: f64 = 5.0;
/// Seconds for the wrist to go up and down its range once while playing.
const SWEEP_PERIOD: f64 = 10.0;
/// The tendons the lab offers: each is held at the wrist in the model.
const TENDONS: [&str; 5] = [
    "extensor_carpi_radialis_brevis",
    "extensor_carpi_radialis_longus",
    "extensor_digitorum",
    "flexor_carpi_radialis",
    "flexor_digitorum_superficialis",
];
/// The posture the wrist is bent in: elbow at a right angle, forearm with
/// the thumb up.
const ELBOW_ANGLE: f64 = 90.0;
/// The view: from in front and a little to the thumb's side of the wrist.
const HOME: Camera = Camera {
    target: [0.1, 0.8, 0.25],
    extent: [0.25, 0.25],
    azimuth: 70.0,
    elevation: 10.0,
};

/// The model's definition with every wrap that holds a tendon set free, as
/// if the retinacula and tunnels were cut. Slack lengths are kept.
fn with_retinacula_cut(arm: &Arm) -> Result<Arm, LabError> {
    let mut definition = arm.definition.clone();
    for muscle in &mut definition.muscles {
        for wrap in &mut muscle.wraps {
            if let Surface::Cylinder { held, cam, .. } = &mut wrap.surface {
                *held = false;
                // Hand H2r: a cam shapes a held tendon's measured levers;
                // cut free, the tendon has none.
                *cam = None;
            }
        }
    }
    Arm::assemble(definition, Tendon::Rigid).map_err(arm_error)
}

/// Radius of the curve `muscle` is held on at `angle` degrees, in metres,
/// or zero if it has no held wrap. For most tendons it is the held
/// cylinder's radius at every angle; since hand H2r FDS's curve is a cam
/// that gives it its measured levers, longer in flexion than in extension
/// (`Arm::held_radius`).
fn held_radius(arm: &Arm, muscle: &str, angle: f64) -> Result<f64, LabError> {
    let q = posture(arm, angle)?;
    let index = coordinate(arm, WRIST)?;
    Ok(arm
        .held_radius(muscle, index, &q)
        .map_err(|error| LabError::Model(format!("the curve of {}: {error}", words(muscle))))?
        .unwrap_or(0.0))
}

/// Moment arm of `muscle` about the wrist's bend at `angle` degrees, in
/// metres; positive bends the hand toward the palm.
fn moment_arm(arm: &Arm, muscle: &str, angle: f64) -> Result<f64, LabError> {
    let q = posture(arm, angle)?;
    let index = coordinate(arm, WRIST)?;
    let found = arm
        .muscle(muscle)
        .ok_or_else(|| LabError::Model(format!("the arm has no muscle `{muscle}`")))?;
    let path = arm.model.muscles()[found]
        .path
        .state(arm.model.skeleton(), &q)
        .map_err(|error| LabError::Model(format!("the path of {}: {error}", words(muscle))))?;
    Ok(path.moment_arms[index])
}

fn posture(arm: &Arm, angle: f64) -> Result<DVector<f64>, LabError> {
    pose(arm, &[("elbow_flexion", ELBOW_ANGLE), (WRIST, angle)])
}

/// The size of the moment arm over the wrist's range, in millimetres.
fn curve(arm: &Arm, muscle: &str) -> Result<Vec<[f64; 2]>, LabError> {
    let mut points = Vec::new();
    let mut angle = FIRST_ANGLE;
    while angle <= LAST_ANGLE + 1e-9 {
        points.push([angle, 1e3 * moment_arm(arm, muscle, angle)?.abs()]);
        angle += ANGLE_STEP;
    }
    Ok(points)
}

/// The radius of the curve the tendon is held on over the wrist's range, in
/// millimetres.
fn radius_curve(arm: &Arm, muscle: &str) -> Result<Vec<[f64; 2]>, LabError> {
    let mut points = Vec::new();
    let mut angle = FIRST_ANGLE;
    while angle <= LAST_ANGLE + 1e-9 {
        points.push([angle, 1e3 * held_radius(arm, muscle, angle)?]);
        angle += ANGLE_STEP;
    }
    Ok(points)
}

pub(crate) struct HeldTendonsLab {
    held: Arm,
    cut: Arm,
    figure: Figure,
    panel: Panel,
    time: f64,
}

impl HeldTendonsLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let held = atlas_arm()?;
        let cut = with_retinacula_cut(&held)?;
        let figure = Figure::new(&held, HOME)?;
        let names: Vec<String> = TENDONS.iter().map(|name| words(name)).collect();
        let options: Vec<&str> = names.iter().map(String::as_str).collect();
        let panel = Panel::new()
            .choice("tendon", "Tendon", &options, 0)
            .choice(
                "retinaculum",
                "What holds it at the wrist",
                &["its retinaculum or tunnel", "nothing: cut"],
                0,
            )
            .range(
                "wrist",
                "Wrist: bend toward the palm",
                "°",
                (FIRST_ANGLE, LAST_ANGLE, 1.0),
                -45.0,
                false,
            );
        Ok(Self {
            held,
            cut,
            figure,
            panel,
            time: 0.0,
        })
    }

    fn tendon(&self) -> &'static str {
        let index = self.panel.get("tendon").round().max(0.0) as usize;
        TENDONS.get(index).copied().unwrap_or(TENDONS[0])
    }

    fn is_cut(&self) -> bool {
        self.panel.get("retinaculum") > 0.5
    }

    fn angle(&self) -> f64 {
        sweep(
            self.panel.get("wrist"),
            (FIRST_ANGLE, LAST_ANGLE),
            self.time,
            SWEEP_PERIOD,
        )
    }

    /// Moment arms with the retinaculum in place and cut, and the held
    /// wrap's radius, all in metres, at `angle` degrees.
    pub(crate) fn levers(&self, angle: f64) -> Result<(f64, f64, f64), LabError> {
        let tendon = self.tendon();
        Ok((
            moment_arm(&self.held, tendon, angle)?,
            moment_arm(&self.cut, tendon, angle)?,
            held_radius(&self.held, tendon, angle)?,
        ))
    }
}

impl Lab for HeldTendonsLab {
    fn describe(&self) -> Description {
        let mut sources = model_sources(&self.held);
        cite(&mut sources, "bodyparts3d-2009", "Shapes of the bones.");
        cite(
            &mut sources,
            "azad2022",
            "Where the extensor retinaculum lies over the wrist.",
        );
        cite(
            &mut sources,
            "kline1992",
            "Bowstringing of the finger flexors once the flexor retinaculum is cut.",
        );
        sources.push(source(
            "brody2015",
            "Bowstringing of the wrist extensors once the extensor retinaculum is removed.",
        ));
        Description {
            name: "held-tendons".into(),
            title: "What a retinaculum does for a tendon's leverage".into(),
            summary: "One wrist tendon of the arm model as the wrist bends: held against the \
                      bones by its retinaculum or tunnel, it keeps the same distance from the \
                      wrist's axis, the radius of the curve it is held on; cut free, it runs \
                      straight across the inside of the bend and its leverage grows. The tendon \
                      is a line with no friction and no thickness, and the hand is one rigid \
                      piece."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "lever",
                "Moment arm about the wrist's bend",
                "wrist bent toward the palm (°)",
                "moment arm (mm)",
            )],
            sources,
            camera: HOME,
            frame_seconds: 1.0 / 30.0,
        }
    }

    fn assets(&self) -> Vec<MeshAsset> {
        self.figure.assets()
    }

    fn view(&self) -> Option<Camera> {
        let arm = if self.is_cut() { &self.cut } else { &self.held };
        let q = posture(arm, self.angle()).ok()?;
        let kinematics = arm.model.skeleton().kinematics(&q).ok()?;
        self.figure.view_of(arm, &kinematics, &["hand"], &[])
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
        let angle = self.angle();
        let tendon = self.tendon();
        let (shown, ghost) = if self.is_cut() {
            (&self.cut, &self.held)
        } else {
            (&self.held, &self.cut)
        };
        let mut scene = Vec::new();
        let mut notice = String::new();
        let mut readouts = vec![readout("Wrist bent toward the palm", angle, "°")];
        let drawn = posture(shown, angle).and_then(|q| {
            let kinematics = shown
                .model
                .skeleton()
                .kinematics(&q)
                .map_err(|error| LabError::Model(error.to_string()))?;
            self.figure.bones(&mut scene, shown, &kinematics)?;
            let points = Figure::muscles(
                &mut scene,
                shown,
                &q,
                &kinematics,
                &[(tendon, Role::Tendon)],
            );
            if let Some(names) = points.last() {
                callouts(
                    &mut scene,
                    vec![Tag {
                        text: format!(
                            "{}: {}",
                            words(tendon),
                            if self.is_cut() { "cut free" } else { "held" }
                        ),
                        names: *names,
                    }],
                    &points,
                );
            }
            // The other case, faint, for comparison: the bones are the same.
            let q_ghost = posture(ghost, angle)?;
            let k_ghost = ghost
                .model
                .skeleton()
                .kinematics(&q_ghost)
                .map_err(|error| LabError::Model(error.to_string()))?;
            Figure::muscles(
                &mut scene,
                ghost,
                &q_ghost,
                &k_ghost,
                &[(tendon, Role::Reference)],
            );
            Ok(())
        });
        if let Err(error) = drawn {
            notice = error.to_string();
        }
        let mut plots = Vec::new();
        match (self.levers(angle), self.levers(0.0)) {
            (Ok((held, cut, radius)), Ok((held0, cut0, _))) => {
                readouts.push(readout("Moment arm, held", 1e3 * held.abs(), "mm"));
                readouts.push(readout("Moment arm, cut free", 1e3 * cut.abs(), "mm"));
                readouts.push(readout(
                    "Radius of the curve it is held on",
                    1e3 * radius,
                    "mm",
                ));
                readouts.push(readout(
                    "Held: moment arm ÷ moment arm with the wrist straight",
                    held.abs() / held0.abs().max(1e-12),
                    "",
                ));
                readouts.push(readout(
                    "Cut: moment arm ÷ moment arm with the wrist straight",
                    cut.abs() / cut0.abs().max(1e-12),
                    "",
                ));
                let cursor = Some([angle, 1e3 * if self.is_cut() { cut } else { held }.abs()]);
                let series = curve(&self.held, tendon).and_then(|held_curve| {
                    Ok(vec![
                        model_series("Held by its retinaculum", held_curve),
                        model_series("Retinaculum cut", curve(&self.cut, tendon)?),
                        exact_series(
                            "A pulley: the radius of the curve",
                            radius_curve(&self.held, tendon)?,
                        ),
                    ])
                });
                match series {
                    Ok(series) => plots.push(PlotData {
                        name: "lever".into(),
                        series,
                        cursor,
                    }),
                    Err(error) => notice = error.to_string(),
                }
            }
            (Err(error), _) | (_, Err(error)) => notice = error.to_string(),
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
