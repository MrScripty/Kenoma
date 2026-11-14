//! A fully active fibre bundle pulling against a constant load: the speed it
//! moves at is set by the force–velocity curve.

use biomech::muscle::curves::{force_velocity, force_velocity_inverse};
use biomech::muscle::derived::{hill_force_velocity, peak_shortening_power, shortening_power};

use super::support::{
    arrow, biceps, dashed_series, label, line, model_series, plot_spec, readout, ruler, sample,
    source,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role};
use crate::{Lab, LabError};

/// Hill's mean `a/P₀` for frog sartorius at 0 °C (Hill 1938, p. 160).
const HILL_CURVATURE: f64 = 0.25;
/// The run stops once the fibre length has changed by this share of the optimal length.
const TRAVEL: f64 = 0.1;
/// Longest run when the fibre is not moving, in seconds.
const LAST_TIME: f64 = 1.0;
/// Simulated seconds per second of viewing in slow motion.
const SLOW_MOTION: f64 = 0.05;
/// Largest load offered, as a multiple of the maximum isometric force.
const MAX_LOAD: f64 = 1.7;
const PULLEY_X: f64 = 0.185;

pub(crate) struct FibreLoadLab {
    panel: Panel,
    time: f64,
}

impl FibreLoadLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .range(
                "load",
                "Load",
                "N",
                (0.0, MAX_LOAD * biceps::MAX_ISOMETRIC_FORCE, 5.0),
                0.5 * biceps::MAX_ISOMETRIC_FORCE,
                true,
            )
            .choice(
                "playback",
                "Playback",
                &["20 times slower than life", "Life speed"],
                0,
            );
        Self { panel, time: 0.0 }
    }

    /// Fibre lengthening velocity for the current load, in optimal lengths per
    /// second divided by the maximum (negative when shortening).
    fn norm_velocity(&self) -> f64 {
        force_velocity_inverse(self.panel.get("load") / biceps::MAX_ISOMETRIC_FORCE)
    }

    /// Greatest shortening speed of this fibre, in metres per second.
    fn top_speed() -> f64 {
        biceps::MAX_VELOCITY * biceps::OPTIMAL_FIBRE_LENGTH
    }

    /// Time at which the run ends, in seconds.
    fn end_time(&self) -> f64 {
        let speed = (self.norm_velocity() * Self::top_speed()).abs();
        if speed > 1e-9 {
            (TRAVEL * biceps::OPTIMAL_FIBRE_LENGTH / speed).min(LAST_TIME)
        } else {
            LAST_TIME
        }
    }
}

impl Lab for FibreLoadLab {
    fn describe(&self) -> Description {
        Description {
            name: "fibre-load".into(),
            title: "A fibre bundle moving a load".into(),
            summary: "The fibres of the long head of the biceps, fully switched on and pulling \
                      against a constant load. The bundle stays within a tenth of its optimal \
                      length, so its length factor is taken as 1; passive force, the tendon \
                      and the time needed to switch on are left out."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "force-velocity",
                    "Force against speed",
                    "shortening speed ÷ greatest speed",
                    "force ÷ greatest isometric force",
                ),
                plot_spec(
                    "power",
                    "Power against speed",
                    "shortening speed ÷ greatest speed",
                    "power delivered to the load (W)",
                ),
            ],
            sources: vec![
                source(
                    "degroote2016-supplement",
                    "Force–velocity curve of the model (an inverse hyperbolic sine).",
                ),
                source(
                    "hill1938-paper",
                    "Hill's hyperbola and its constant a/P₀ = 0.25 for frog muscle at 0 °C.",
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
                target: [0.1, -0.02, 0.0],
                extent: [0.27, 0.15],
                azimuth: 0.0,
                elevation: 6.0,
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
        let scale = if self.panel.get("playback") < 0.5 {
            SLOW_MOTION
        } else {
            1.0
        };
        self.time = (self.time + scale * seconds.max(0.0)).min(self.end_time());
        Ok(())
    }

    fn frame(&self) -> Frame {
        let f0 = biceps::MAX_ISOMETRIC_FORCE;
        let l0 = biceps::OPTIMAL_FIBRE_LENGTH;
        let load = self.panel.get("load");
        let norm_velocity = self.norm_velocity();
        let shortening_speed = -norm_velocity * Self::top_speed();
        let length = l0 - shortening_speed * self.time;
        let power = load * shortening_speed;
        let ended = self.time >= self.end_time();

        let end = [length, 0.0, 0.0];
        let weight_y = -0.045 + (l0 - length);
        let mut scene: Vec<Item> = vec![
            ruler(0.0, 0.16, -0.012, (16, 4), (0.0, 160.0), "mm"),
            Item::Box {
                center: [-0.004, 0.0, 0.0],
                half_extents: [0.004, 0.02, 0.015],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                role: Role::Bone,
            },
            Item::Capsule {
                from: [0.0, 0.0, 0.0],
                to: end,
                radius: 0.006,
                role: Role::Muscle,
            },
            line(
                vec![end, [PULLEY_X, 0.0, 0.0], [PULLEY_X, weight_y + 0.008, 0.0]],
                Role::Guide,
            ),
            Item::Sphere {
                center: [PULLEY_X, 0.0, 0.0],
                radius: 0.004,
                role: Role::Guide,
            },
            Item::Box {
                center: [PULLEY_X, weight_y, 0.0],
                half_extents: [0.009, 0.008, 0.009],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                role: Role::Load,
            },
            label(
                [PULLEY_X + 0.012, weight_y - 0.016, 0.0],
                format!("load {load:.0} N"),
            ),
            line(vec![[l0, -0.036, 0.0], [l0, 0.01, 0.0]], Role::Guide),
            label([l0, -0.043, 0.0], "optimal length 128 mm"),
            label(
                [0.045, -0.034, 0.0],
                format!("fibres {:.1} mm", 1000.0 * length),
            ),
            label([PULLEY_X, 0.012, 0.0], "pulley"),
        ];
        if load > 0.0 {
            scene.push(arrow(
                [length, 0.014, 0.0],
                [length - 0.04 * load / f0, 0.014, 0.0],
                Role::Force,
                format!("fibre force {load:.0} N"),
            ));
        }
        if shortening_speed.abs() > 1e-6 {
            scene.push(arrow(
                [length, 0.034, 0.0],
                [
                    length - 0.035 * shortening_speed / Self::top_speed(),
                    0.034,
                    0.0,
                ],
                Role::Velocity,
                format!(
                    "{} {:.3} m/s",
                    if shortening_speed > 0.0 {
                        "shortening"
                    } else {
                        "being stretched"
                    },
                    shortening_speed.abs()
                ),
            ));
        }

        let notice = if !ended {
            String::new()
        } else if shortening_speed.abs() <= 1e-6 {
            "The load equals the greatest isometric force, so the fibres hold it without moving."
                .to_string()
        } else {
            format!(
                "The run ends once the fibres have {} by a tenth of their optimal length. \
                 Beyond that their length would start to change the force.",
                if shortening_speed > 0.0 {
                    "shortened"
                } else {
                    "been stretched"
                }
            )
        };
        let watts = f0 * Self::top_speed();
        let peak = peak_shortening_power();
        Frame {
            time: self.time,
            readouts: vec![
                readout("Time", 1000.0 * self.time, "ms"),
                readout("Load ÷ greatest isometric force", load / f0, ""),
                readout("Shortening speed", shortening_speed, "m/s"),
                readout("Shortening speed ÷ greatest speed", -norm_velocity, ""),
                readout("Power delivered to the load", power, "W"),
                readout("Fibre length", 1000.0 * length, "mm"),
                readout("Greatest power this fibre can deliver", peak.2 * watts, "W"),
                readout("Load at which power is greatest", peak.1 * f0, "N"),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "force-velocity".into(),
                    series: vec![
                        model_series(
                            "model (inverse hyperbolic sine)",
                            sample(-0.75, 1.0, 140, |s| force_velocity(-s).0),
                        ),
                        dashed_series(
                            "Hill's hyperbola, a/P₀ = 0.25",
                            sample(-HILL_CURVATURE / 6.0, 1.0, 100, |s| {
                                hill_force_velocity(-s, HILL_CURVATURE)
                            }),
                            Some("hill1938-paper"),
                        ),
                    ],
                    cursor: Some([-norm_velocity, load / f0]),
                },
                PlotData {
                    name: "power".into(),
                    series: vec![
                        model_series(
                            "model",
                            sample(0.0, 1.0, 100, |s| watts * shortening_power(-s)),
                        ),
                        dashed_series(
                            "Hill's hyperbola, a/P₀ = 0.25",
                            sample(0.0, 1.0, 100, |s| {
                                watts * s * hill_force_velocity(-s, HILL_CURVATURE)
                            }),
                            Some("hill1938-paper"),
                        ),
                    ],
                    cursor: (norm_velocity <= 0.0).then_some([-norm_velocity, power]),
                },
            ],
            notice,
        }
    }
}
