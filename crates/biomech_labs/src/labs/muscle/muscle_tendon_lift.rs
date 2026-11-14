//! Stage 2, moving: the lift of stage 1 with a tendon that stretches, stores
//! energy and gives it back.

use biomech::model::Tendon;
use nalgebra::Vector3;

use super::stage_arm::{
    arm_items, arrow, bar, forearm_direction, label, readout, Arm, Run, Show, Snapshot, LIFT_START,
    OPTIMAL_FIBER_LENGTH, RESTING_ACTIVATION, TENDON_SLACK_LENGTH, TENDON_STRAIN_AT_MAX_FORCE,
};
use crate::labs::{Panel, Trace};
use crate::view::{
    Camera, Description, Frame, PlotData, PlotSpec, Role, Series, SeriesKind, Source,
};
use crate::{Lab, LabError};

/// Simulated seconds per second of watching: the lift is shown four times slower than life.
const SLOW_MOTION: f64 = 0.25;
/// The run ends after this many simulated seconds.
const LAST_TIME: f64 = 4.0;
/// Longest simulated time between two plotted points, in seconds.
const PLOT_INTERVAL: f64 = 0.005;
/// Display length of the hand's velocity arrow, in metres per (metre per second).
const VELOCITY_SCALE: f64 = 0.05;

struct History {
    angle: Trace,
    rigid_angle: Trace,
    force: Trace,
    rigid_force: Trace,
    unit_change: Trace,
    fibre_change: Trace,
    tendon_change: Trace,
    work: Trace,
    moving: Trace,
    tendon_energy: Trace,
    passive_energy: Trace,
}

impl History {
    fn new() -> Self {
        let trace = || Trace::new(900);
        Self {
            angle: trace(),
            rigid_angle: trace(),
            force: trace(),
            rigid_force: trace(),
            unit_change: trace(),
            fibre_change: trace(),
            tendon_change: trace(),
            work: trace(),
            moving: trace(),
            tendon_energy: trace(),
            passive_energy: trace(),
        }
    }
}

pub(crate) struct MuscleTendonLiftLab {
    panel: Panel,
    run: Run,
    /// The same lift with a tendon that cannot stretch, for comparison.
    rigid: Run,
    /// Muscle, fibre and tendon lengths at the start, in metres.
    rest: [f64; 3],
    history: History,
}

impl MuscleTendonLiftLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "excitation",
                "Excitation",
                "",
                (RESTING_ACTIVATION, 1.0, 0.01),
                1.0,
                false,
            )
            .range(
                "load",
                "Load in the hand",
                "kg",
                (0.0, 10.0, 0.5),
                2.0,
                true,
            )
            .range(
                "strain",
                "Tendon strain at maximum isometric force",
                "%",
                (1.0, 10.0, 0.1),
                100.0 * TENDON_STRAIN_AT_MAX_FORCE,
                true,
            );
        let (run, rigid) = Self::start(&panel)?;
        let rest = Self::lengths(&run.snapshot(RESTING_ACTIVATION)?);
        let mut lab = Self {
            panel,
            run,
            rigid,
            rest,
            history: History::new(),
        };
        lab.record()?;
        Ok(lab)
    }

    fn start(panel: &Panel) -> Result<(Run, Run), LabError> {
        let (load, strain) = (panel.get("load"), 0.01 * panel.get("strain"));
        Ok((
            Run::new(Arm::new(Tendon::Stretchy, load, strain)?, LIFT_START, false)?,
            Run::new(Arm::new(Tendon::Rigid, load, strain)?, LIFT_START, false)?,
        ))
    }

    fn lengths(now: &Snapshot) -> [f64; 3] {
        [
            now.length,
            now.muscle.fiber_length,
            now.muscle.tendon_length,
        ]
    }

    fn now(&self) -> Result<(Snapshot, Snapshot), LabError> {
        let excitation = self.panel.get("excitation");
        Ok((
            self.run.snapshot(excitation)?,
            self.rigid.snapshot(excitation)?,
        ))
    }

    fn record(&mut self) -> Result<(), LabError> {
        let (now, rigid) = self.now()?;
        let (time, start) = (self.run.time(), self.run.start_energy());
        let [unit, fibre, tendon] = Self::lengths(&now);
        let [rest_unit, rest_fibre, rest_tendon] = self.rest;
        let history = &mut self.history;
        history.angle.push(time, now.angle.to_degrees());
        history
            .rigid_angle
            .push(self.rigid.time(), rigid.angle.to_degrees());
        history.force.push(time, now.muscle.tendon_force);
        history
            .rigid_force
            .push(self.rigid.time(), rigid.muscle.tendon_force);
        history.unit_change.push(time, 1000.0 * (unit - rest_unit));
        history
            .fibre_change
            .push(time, 1000.0 * (fibre - rest_fibre));
        history
            .tendon_change
            .push(time, 1000.0 * (tendon - rest_tendon));
        history.work.push(time, self.run.work());
        history.moving.push(
            time,
            now.energy.kinetic + now.energy.gravitational - start.kinetic - start.gravitational,
        );
        history
            .tendon_energy
            .push(time, now.energy.tendon - start.tendon);
        history
            .passive_energy
            .push(time, now.energy.passive_fibre - start.passive_fibre);
        Ok(())
    }

    fn restart(&mut self) -> Result<(), LabError> {
        let (run, rigid) = Self::start(&self.panel)?;
        self.rest = Self::lengths(&run.snapshot(RESTING_ACTIVATION)?);
        self.run = run;
        self.rigid = rigid;
        self.history = History::new();
        self.record()
    }
}

fn model_series(label: &str, trace: &Trace) -> Series {
    Series {
        label: label.into(),
        points: trace.points(),
        kind: SeriesKind::Model,
        source: None,
    }
}

impl Lab for MuscleTendonLiftLab {
    fn describe(&self) -> Description {
        let plot = |name: &str, title: &str, y_label: &str| PlotSpec {
            name: name.into(),
            title: title.into(),
            x_label: "time (s)".into(),
            y_label: y_label.into(),
        };
        Description {
            name: "muscle-tendon-lift".into(),
            title: "The lift with a tendon that stretches".into(),
            summary: "The lift of stage 1 again: forearm, hand and load are let go at rest at \
                      20° with the muscle at its resting activation. The tendon is now a spring. \
                      The pale forearm is the same lift with a tendon that cannot stretch. Shown \
                      four times slower than life. Energy lost inside the tendon, the other \
                      elbow muscles and joint friction are left out."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot("angle", "Elbow angle", "angle (°)"),
                plot("force", "Force on the bones", "force (N)"),
                plot("lengths", "Change of length since the start", "change (mm)"),
                plot("energy", "Energy account", "energy (J)"),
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
                    used_for: "Mass, centre of mass and rotational inertia of the forearm and \
                               hand (table 4)."
                        .into(),
                },
                Source {
                    id: "degroote2016-paper".into(),
                    used_for: "Activation dynamics, and the tendon force as the extra state of \
                               the muscle (equations 1–7)."
                        .into(),
                },
                Source {
                    id: "degroote2016-supplement".into(),
                    used_for: "The tendon force curve and the fibre curves.".into(),
                },
                Source {
                    id: "opensim-degrootefregly2016muscle".into(),
                    used_for: "The tendon strain of 4.9 % at maximum isometric force, and the \
                               corrected form of the curves."
                        .into(),
                },
            ],
            camera: Camera {
                target: [0.1, 0.02, 0.0],
                extent: [0.78, 0.9],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.restart()?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        // Restarting rebuilds a model that was built once already with these values.
        let _ = self.restart();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if self.run.stop().is_some() || self.run.ended(LAST_TIME) {
            return Ok(());
        }
        let left = LAST_TIME - self.run.time();
        let mut remaining = (seconds.max(0.0) * SLOW_MOTION).min(left);
        let excitation = self.panel.get("excitation");
        // Record often enough for smooth plots, however long the request.
        while remaining > 0.0 && self.run.stop().is_none() {
            let step = remaining.min(PLOT_INTERVAL);
            let taken = self.run.advance(step, excitation)?;
            self.rigid.advance(taken, excitation)?;
            self.record()?;
            remaining -= step;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let time = self.run.time();
        let Ok((now, rigid)) = self.now() else {
            return Frame {
                time,
                readouts: Vec::new(),
                scene: Vec::new(),
                plots: Vec::new(),
                notice: "The model could not be evaluated in this state.".into(),
            };
        };
        let arm = &self.run.arm;
        let start = self.run.start_energy();
        let (kinetic, gravitational, tendon, passive) = (
            now.energy.kinetic - start.kinetic,
            now.energy.gravitational - start.gravitational,
            now.energy.tendon - start.tendon,
            now.energy.passive_fibre - start.passive_fibre,
        );
        let work = self.run.work();

        let mut scene = arm_items(
            arm,
            &now,
            Show {
                measures: false,
                load: true,
            },
        );
        let reach = arm.forearm_length + arm.hand_length;
        let pale = forearm_direction(rigid.angle) * reach;
        scene.push(bar(Vector3::zeros(), pale, 0.004, Role::Reference));
        scene.push(label(
            pale + forearm_direction(rigid.angle) * 0.09,
            "cannot stretch",
        ));
        let hand = forearm_direction(now.angle) * arm.load_distance;
        let hand_speed = now.speed * arm.load_distance;
        if hand_speed.abs() > 0.02 {
            let tangent = Vector3::new(now.angle.cos(), now.angle.sin(), 0.0);
            scene.push(arrow(
                hand,
                hand + tangent * (VELOCITY_SCALE * hand_speed),
                Role::Velocity,
                format!("hand {:.2} m/s", hand_speed.abs()),
            ));
        }

        let notice = match self.run.stop() {
            Some(stop) => stop.sentence().to_string(),
            None if self.run.ended(LAST_TIME) => {
                "The run ends at 4 s. Press Reset to run it again.".to_string()
            }
            None => String::new(),
        };
        let strain_at_max = 0.01 * self.panel.get("strain");
        let [_, rest_fibre, _] = self.rest;
        let history = &self.history;
        Frame {
            time,
            readouts: vec![
                readout("Elbow angle", now.angle.to_degrees(), "°"),
                readout(
                    "Elbow angle with a tendon that cannot stretch",
                    rigid.angle.to_degrees(),
                    "°",
                ),
                readout("Angular velocity", now.speed, "rad/s"),
                readout("Activation", now.activation, ""),
                readout("Force on the bones", now.muscle.tendon_force, "N"),
                readout(
                    "Fibre length ÷ optimal fibre length",
                    now.muscle.norm_fiber_length,
                    "",
                ),
                readout("Tendon strain", 100.0 * now.muscle.tendon_strain, "%"),
                readout(
                    "Tendon stretch at maximum force ÷ optimal fibre length",
                    strain_at_max * TENDON_SLACK_LENGTH / OPTIMAL_FIBER_LENGTH,
                    "",
                ),
                readout("Work done by the active fibres", work, "J"),
                readout("Kinetic energy gained", kinetic, "J"),
                readout("Gravitational energy gained", gravitational, "J"),
                readout("Tendon energy gained", tendon, "J"),
                readout("Passive fibre energy gained", passive, "J"),
                readout(
                    "Energy gained minus work done",
                    kinetic + gravitational + tendon + passive - work,
                    "J",
                ),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "angle".into(),
                    series: vec![
                        model_series("tendon that stretches", &history.angle),
                        model_series("tendon that cannot stretch", &history.rigid_angle),
                    ],
                    cursor: Some([time, now.angle.to_degrees()]),
                },
                PlotData {
                    name: "force".into(),
                    series: vec![
                        model_series("tendon that stretches", &history.force),
                        model_series("tendon that cannot stretch", &history.rigid_force),
                    ],
                    cursor: Some([time, now.muscle.tendon_force]),
                },
                PlotData {
                    name: "lengths".into(),
                    series: vec![
                        model_series("muscle, origin to insertion", &history.unit_change),
                        model_series("fibres", &history.fibre_change),
                        model_series("tendon", &history.tendon_change),
                    ],
                    cursor: Some([time, 1000.0 * (now.muscle.fiber_length - rest_fibre)]),
                },
                PlotData {
                    name: "energy".into(),
                    series: vec![
                        model_series("work done by the active fibres", &history.work),
                        model_series("kinetic and gravitational energy gained", &history.moving),
                        model_series("tendon energy gained", &history.tendon_energy),
                        model_series("passive fibre energy gained", &history.passive_energy),
                    ],
                    cursor: Some([time, work]),
                },
            ],
            notice,
        }
    }
}
