//! Stage 1, moving: excitation in, a lifted forearm out, with the energy accounted for.

use biomech::model::Tendon;
use nalgebra::Vector3;

use super::stage_arm::{
    arm_items, arrow, bar, forearm_direction, label, readout, Arm, Run, Show, Snapshot, LIFT_START,
    RESTING_ACTIVATION, TENDON_STRAIN_AT_MAX_FORCE,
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

/// The plotted history of one run.
struct History {
    angle: Trace,
    activation: Trace,
    excitation: Trace,
    active_force: Trace,
    passive_force: Trace,
    work: Trace,
    kinetic: Trace,
    gravitational: Trace,
    passive_energy: Trace,
}

impl History {
    fn new() -> Self {
        let trace = || Trace::new(900);
        Self {
            angle: trace(),
            activation: trace(),
            excitation: trace(),
            active_force: trace(),
            passive_force: trace(),
            work: trace(),
            kinetic: trace(),
            gravitational: trace(),
            passive_energy: trace(),
        }
    }
}

pub(crate) struct MuscleOnBoneLiftLab {
    panel: Panel,
    run: Run,
    history: History,
}

impl MuscleOnBoneLiftLab {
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
            );
        let run = Self::start(panel.get("load"))?;
        let mut lab = Self {
            panel,
            run,
            history: History::new(),
        };
        lab.record()?;
        Ok(lab)
    }

    fn start(load: f64) -> Result<Run, LabError> {
        let arm = Arm::new(Tendon::Rigid, load, TENDON_STRAIN_AT_MAX_FORCE)?;
        Run::new(arm, LIFT_START, false)
    }

    fn now(&self) -> Result<Snapshot, LabError> {
        self.run.snapshot(self.panel.get("excitation"))
    }

    fn record(&mut self) -> Result<(), LabError> {
        let now = self.now()?;
        let (time, start) = (self.run.time(), self.run.start_energy());
        let history = &mut self.history;
        history.angle.push(time, now.angle.to_degrees());
        history.activation.push(time, now.activation);
        history.excitation.push(time, self.panel.get("excitation"));
        history
            .active_force
            .push(time, now.muscle.active_fiber_force);
        history
            .passive_force
            .push(time, now.muscle.passive_fiber_force);
        history.work.push(time, self.run.work());
        history
            .kinetic
            .push(time, now.energy.kinetic - start.kinetic);
        history
            .gravitational
            .push(time, now.energy.gravitational - start.gravitational);
        history
            .passive_energy
            .push(time, now.energy.passive_fibre - start.passive_fibre);
        Ok(())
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

impl Lab for MuscleOnBoneLiftLab {
    fn describe(&self) -> Description {
        let plot = |name: &str, title: &str, y_label: &str| PlotSpec {
            name: name.into(),
            title: title.into(),
            x_label: "time (s)".into(),
            y_label: y_label.into(),
        };
        Description {
            name: "muscle-on-bone-lift".into(),
            title: "One muscle lifts the forearm".into(),
            summary: "The forearm, hand and load are let go at rest at 20° with the muscle at \
                      its resting activation, and from then on nothing but the muscle and \
                      gravity moves them. The muscle's tendon cannot stretch. Shown four times \
                      slower than life. There is no controller: excitation is whatever the \
                      slider says. The other elbow muscles, tendon stretch and joint friction \
                      are left out."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot("angle", "Elbow angle", "angle (°)"),
                plot(
                    "activation",
                    "Excitation and activation",
                    "fraction of full",
                ),
                plot("force", "Fibre force", "force (N)"),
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
                    used_for: "Activation dynamics and its time constants (equations 1–2).".into(),
                },
                Source {
                    id: "degroote2016-supplement".into(),
                    used_for: "The force–length and force–velocity curves of the fibres.".into(),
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
            self.run = Self::start(self.panel.get("load"))?;
            self.history = History::new();
            self.record()?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        if let Ok(run) = Self::start(self.panel.get("load")) {
            self.run = run;
            self.history = History::new();
            // The starting state was evaluated when the run was built.
            let _ = self.record();
        }
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if self.run.stop().is_some() || self.run.ended(LAST_TIME) {
            return Ok(());
        }
        let left = LAST_TIME - self.run.time();
        let mut remaining = (seconds.max(0.0) * SLOW_MOTION).min(left);
        // Record often enough for smooth plots, however long the request.
        while remaining > 0.0 && self.run.stop().is_none() {
            let step = remaining.min(PLOT_INTERVAL);
            self.run.advance(step, self.panel.get("excitation"))?;
            self.record()?;
            remaining -= step;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let time = self.run.time();
        let Ok(now) = self.now() else {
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
        let (kinetic, gravitational, passive) = (
            now.energy.kinetic - start.kinetic,
            now.energy.gravitational - start.gravitational,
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
        // Where the forearm started.
        let reach = arm.forearm_length + arm.hand_length;
        let begun = forearm_direction(LIFT_START) * reach;
        scene.push(bar(Vector3::zeros(), begun, 0.004, Role::Reference));
        scene.push(label(
            begun + forearm_direction(LIFT_START) * 0.045,
            "start 20°",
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
        let history = &self.history;
        Frame {
            time,
            readouts: vec![
                readout("Elbow angle", now.angle.to_degrees(), "°"),
                readout("Angular velocity", now.speed, "rad/s"),
                readout("Angular acceleration", now.acceleration, "rad/s²"),
                readout("Activation", now.activation, ""),
                readout(
                    "Fibre length ÷ optimal fibre length",
                    now.muscle.norm_fiber_length,
                    "",
                ),
                readout("Force–velocity factor", now.velocity_factor, ""),
                readout("Muscle force", now.muscle.tendon_force, "N"),
                readout("Muscle torque", now.muscle_torque, "N·m"),
                readout(
                    "Torque needed to hold forearm, hand and load",
                    now.holding_torque,
                    "N·m",
                ),
                readout("Work done by the active fibres", work, "J"),
                readout("Kinetic energy gained", kinetic, "J"),
                readout("Gravitational energy gained", gravitational, "J"),
                readout("Passive fibre energy gained", passive, "J"),
                readout(
                    "Energy gained minus work done",
                    kinetic + gravitational + passive - work,
                    "J",
                ),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "angle".into(),
                    series: vec![model_series("elbow angle", &history.angle)],
                    cursor: Some([time, now.angle.to_degrees()]),
                },
                PlotData {
                    name: "activation".into(),
                    series: vec![
                        model_series("excitation", &history.excitation),
                        model_series("activation", &history.activation),
                    ],
                    cursor: Some([time, now.activation]),
                },
                PlotData {
                    name: "force".into(),
                    series: vec![
                        model_series("active fibre force", &history.active_force),
                        model_series("passive fibre force", &history.passive_force),
                    ],
                    cursor: Some([time, now.muscle.active_fiber_force]),
                },
                PlotData {
                    name: "energy".into(),
                    series: vec![
                        model_series("work done by the active fibres", &history.work),
                        model_series("kinetic energy gained", &history.kinetic),
                        model_series("gravitational energy gained", &history.gravitational),
                        model_series("passive fibre energy gained", &history.passive_energy),
                    ],
                    cursor: Some([time, work]),
                },
            ],
            notice,
        }
    }
}
