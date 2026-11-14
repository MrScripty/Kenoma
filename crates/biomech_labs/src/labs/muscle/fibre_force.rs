//! The three factors of the fibre force model, multiplied and added in front of the reader.

use biomech::muscle::curves::{active_force_length, force_velocity, passive_force_length};
use biomech::muscle::unit::{MuscleError, MuscleParameters, MuscleState};

use super::support::{
    arrow, bar, biceps, label, line, model_series, plot_spec, readout, ruler, sample, source,
};
use crate::labs::{Panel, Trace};
use crate::view::{Camera, Description, Frame, Item, PlotData, Role};
use crate::{Lab, LabError};

const SHORTEST: f64 = 0.4;
const LONGEST: f64 = 1.8;
const LAST_TIME: f64 = 1.0;
/// Simulated seconds per second of viewing in slow motion.
const SLOW_MOTION: f64 = 0.05;
/// Scene metres per unit of a dimensionless factor.
const FACTOR_SCALE: f64 = 0.1;
const PASSIVE_PLOT_LIMIT: f64 = 1.5;

pub(crate) struct FibreForceLab {
    panel: Panel,
    muscle: MuscleParameters,
    time: f64,
    /// Fibre length divided by optimal length.
    length: f64,
    force: Trace,
}

fn model_error(error: MuscleError) -> LabError {
    LabError::Model(error.to_string())
}

impl FibreForceLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range("activation", "Activation", "", (0.0, 1.0, 0.05), 0.5, false)
            .range(
                "length",
                "Fibre length at the start ÷ optimal length",
                "",
                (SHORTEST, LONGEST, 0.05),
                0.9,
                true,
            )
            .range(
                "speed",
                "Speed ÷ greatest shortening speed (negative: shortening)",
                "",
                (-1.0, 1.0, 0.05),
                -0.1,
                false,
            )
            .choice(
                "playback",
                "Playback",
                &["20 times slower than life", "Life speed"],
                0,
            );
        // No pennation, and a tendon that does not stretch: the unit's force is the fibre force.
        let muscle = MuscleParameters::new(
            biceps::MAX_ISOMETRIC_FORCE,
            biceps::OPTIMAL_FIBRE_LENGTH,
            biceps::TENDON_SLACK_LENGTH,
            0.0,
        );
        let mut lab = Self {
            panel,
            muscle,
            time: 0.0,
            length: 0.9,
            force: Trace::new(600),
        };
        lab.reset();
        lab.state().map_err(model_error)?;
        Ok(lab)
    }

    fn state(&self) -> Result<MuscleState, MuscleError> {
        let l0 = biceps::OPTIMAL_FIBRE_LENGTH;
        self.muscle.rigid_tendon(
            biceps::TENDON_SLACK_LENGTH + self.length * l0,
            self.panel.get("speed") * biceps::MAX_VELOCITY * l0,
            self.panel.get("activation"),
        )
    }

    fn record(&mut self) {
        if let Ok(state) = self.state() {
            self.force.push(1e3 * self.time, state.tendon_force);
        }
    }

    fn at_limit(&self) -> bool {
        let speed = self.panel.get("speed");
        (speed < 0.0 && self.length <= SHORTEST) || (speed > 0.0 && self.length >= LONGEST)
    }
}

impl Lab for FibreForceLab {
    fn describe(&self) -> Description {
        Description {
            name: "fibre-force".into(),
            title: "Three factors and a passive part".into(),
            summary: "The fibres of the long head of the biceps as a force generator: the \
                      force for a given activation, length and speed. Play moves the fibres at \
                      the chosen speed, as a motor-driven test rig would. The tendon, the angle \
                      of the fibres and any effect of what the fibres did a moment ago are left out."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "length",
                    "Length factor and passive factor",
                    "fibre length ÷ optimal length",
                    "factor",
                ),
                plot_spec(
                    "speed",
                    "Speed factor",
                    "speed ÷ greatest shortening speed (negative: shortening)",
                    "factor",
                ),
                plot_spec("force", "Fibre force", "time (ms)", "force (N)"),
            ],
            sources: vec![
                source(
                    "degroote2016-paper",
                    "Fibre force = maximum force × (activation × length factor × speed factor + passive factor).",
                ),
                source(
                    "degroote2016-supplement",
                    "The three curves, in the corrected form of OpenSim 4.6.",
                ),
                source(
                    "murray2000",
                    "Optimal fascicle length and cross-section of the long head of the biceps.",
                ),
                source(
                    "holzbaur2005",
                    "Specific tension of 140 N/cm² used with those cross-sections.",
                ),
            ],
            camera: Camera {
                target: [0.065, 0.027, 0.0],
                extent: [0.43, 0.37],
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
        self.length = self.panel.get("length");
        self.force.clear();
        self.record();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if self.time >= LAST_TIME || self.at_limit() {
            return Ok(());
        }
        let scale = if self.panel.get("playback") < 0.5 {
            SLOW_MOTION
        } else {
            1.0
        };
        let step = (scale * seconds.max(0.0)).min(LAST_TIME - self.time);
        let rate = self.panel.get("speed") * biceps::MAX_VELOCITY;
        self.length = (self.length + rate * step).clamp(SHORTEST, LONGEST);
        self.time += step;
        self.state().map_err(model_error)?;
        self.record();
        Ok(())
    }

    fn frame(&self) -> Frame {
        let f0 = biceps::MAX_ISOMETRIC_FORCE;
        let l0 = biceps::OPTIMAL_FIBRE_LENGTH;
        let (activation, speed) = (self.panel.get("activation"), self.panel.get("speed"));
        let length_factor = active_force_length(self.length).0;
        let speed_factor = force_velocity(speed).0;
        let passive_factor =
            passive_force_length(self.length, self.muscle.passive_strain_at_one_norm_force).0;
        let active_part = activation * length_factor * speed_factor;
        let (active_force, passive_force, force) =
            self.state()
                .map_or((f64::NAN, f64::NAN, f64::NAN), |state| {
                    (
                        state.active_fiber_force,
                        state.passive_fiber_force,
                        state.tendon_force,
                    )
                });
        let fibre_end = self.length * l0;
        let speed_metres = speed * biceps::MAX_VELOCITY * l0;

        let mut scene: Vec<Item> = vec![
            ruler(0.0, 0.24, 0.105, (24, 6), (0.0, 240.0), "mm"),
            Item::Capsule {
                from: [0.0, 0.13, 0.0],
                to: [fibre_end, 0.13, 0.0],
                radius: 0.007,
                role: Role::Muscle,
            },
            line(vec![[l0, 0.105, 0.0], [l0, 0.145, 0.0]], Role::Guide),
            label(
                [-0.07, 0.13, 0.0],
                format!("fibres {:.1} mm", 1e3 * fibre_end),
            ),
            ruler(0.0, 2.0 * FACTOR_SCALE, -0.115, (20, 5), (0.0, 2.0), ""),
        ];
        if force > 0.5 {
            scene.push(arrow(
                [fibre_end, 0.15, 0.0],
                [fibre_end - 0.05 * (force / f0).min(2.0), 0.15, 0.0],
                Role::Force,
                format!("fibre force {force:.1} N"),
            ));
        }
        if speed != 0.0 {
            scene.push(arrow(
                [fibre_end, 0.174, 0.0],
                [fibre_end + 0.05 * speed, 0.174, 0.0],
                Role::Velocity,
                format!(
                    "{} {:.3} m/s",
                    if speed < 0.0 {
                        "shortening"
                    } else {
                        "lengthening"
                    },
                    speed_metres.abs()
                ),
            ));
        }
        let rows = [
            (
                0.055,
                activation,
                Role::Accent,
                format!("activation {activation:.2}"),
            ),
            (
                0.02,
                length_factor,
                Role::Load,
                format!("length factor {length_factor:.3}"),
            ),
            (
                -0.015,
                speed_factor,
                Role::Velocity,
                format!("speed factor {speed_factor:.3}"),
            ),
            (
                -0.05,
                active_part,
                Role::Muscle,
                format!("product {active_part:.3}"),
            ),
        ];
        for (y, value, role, text) in rows {
            scene.push(bar(0.0, FACTOR_SCALE * value, y, 0.0, [0.009, 0.009], role));
            scene.push(label([-0.07, y, 0.0], text));
        }
        let total = active_part + passive_factor;
        scene.push(bar(
            0.0,
            FACTOR_SCALE * active_part,
            -0.085,
            0.0,
            [0.009, 0.009],
            Role::Muscle,
        ));
        scene.push(bar(
            FACTOR_SCALE * active_part,
            FACTOR_SCALE * total.min(2.4),
            -0.085,
            0.0,
            [0.009, 0.009],
            Role::Tendon,
        ));
        scene.push(label(
            [-0.07, -0.085, 0.0],
            format!("+ passive {passive_factor:.3}"),
        ));
        scene.push(label(
            [FACTOR_SCALE * total.min(2.4) + 0.09, -0.085, 0.0],
            format!("= {total:.3}, × {f0:.0} N = {force:.1} N"),
        ));

        let notice = if self.at_limit() {
            "The fibres have reached the end of the range of lengths the model covers \
             (0.4 to 1.8 optimal lengths)."
                .to_string()
        } else if self.time >= LAST_TIME {
            "The run ends after one second. Press Reset to run it again.".to_string()
        } else {
            String::new()
        };
        let passive_points: Vec<[f64; 2]> = sample(SHORTEST, LONGEST, 140, |l| {
            passive_force_length(l, self.muscle.passive_strain_at_one_norm_force).0
        })
        .into_iter()
        .filter(|point| point[1] <= PASSIVE_PLOT_LIMIT)
        .collect();
        Frame {
            time: self.time,
            readouts: vec![
                readout("Fibre length ÷ optimal length", self.length, ""),
                readout("Fibre speed", speed_metres, "m/s"),
                readout("Length factor", length_factor, ""),
                readout("Speed factor", speed_factor, ""),
                readout("Activation × length factor × speed factor", active_part, ""),
                readout("Passive factor", passive_factor, ""),
                readout("Active force", active_force, "N"),
                readout("Passive force", passive_force, "N"),
                readout("Fibre force", force, "N"),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "length".into(),
                    series: vec![
                        model_series(
                            "length factor (active)",
                            sample(SHORTEST, LONGEST, 140, |l| active_force_length(l).0),
                        ),
                        model_series("passive factor (shown up to 1.5)", passive_points),
                    ],
                    cursor: Some([self.length, length_factor]),
                },
                PlotData {
                    name: "speed".into(),
                    series: vec![model_series(
                        "speed factor",
                        sample(-1.0, 1.0, 160, |v| force_velocity(v).0),
                    )],
                    cursor: Some([speed, speed_factor]),
                },
                PlotData {
                    name: "force".into(),
                    series: vec![model_series("fibre force", self.force.points())],
                    cursor: Some([1e3 * self.time, force]),
                },
            ],
            notice,
        }
    }
}
