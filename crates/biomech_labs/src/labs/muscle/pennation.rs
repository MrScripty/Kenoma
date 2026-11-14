//! A pennate muscle belly shortening: the fibres swing to a steeper angle and
//! less of their force acts along the tendon.

use biomech::muscle::unit::{MuscleError, MuscleParameters, MuscleState};

use super::support::{
    arrow, label, line, measured_series, model_series, plot_spec, readout, ruler, source,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role};
use crate::{Lab, LabError};

/// Pronator teres (Murray, Buchanan & Delp 2000, Table 2): optimal fascicle length, in metres.
const OPTIMAL_FIBRE_LENGTH: f64 = 0.055;
/// Its cross-section of 2.8 cm² at 140 N/cm² (Holzbaur, Murray & Delp 2005), in newtons.
const MAX_ISOMETRIC_FORCE: f64 = 392.0;
/// Tendon length used to place the belly; the tendon does not stretch in this lab.
const TENDON_LENGTH: f64 = 0.12;
/// Greatest belly shortening offered, in millimetres.
const MOST_SHORTENING: f64 = 30.0;
/// Belly shortening rate while playing, in millimetres per second.
const RATE: f64 = 2.0;
const FIBRES: u32 = 7;
const FIBRE_SPACING: f64 = 0.008;
/// Scene metres of arrow per newton.
const FORCE_SCALE: f64 = 0.06 / MAX_ISOMETRIC_FORCE;
/// Pennation at optimal length of arm muscles, in degrees (Murray et al. 2000, Table 2).
const MEASURED_ANGLES: [f64; 5] = [13.0, 10.0, 8.0, 1.0, 0.0];

pub(crate) struct PennationLab {
    panel: Panel,
    time: f64,
}

fn model_error(error: MuscleError) -> LabError {
    LabError::Model(error.to_string())
}

impl PennationLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "angle",
                "Pennation angle at optimal fibre length",
                "°",
                (0.0, 30.0, 1.0),
                13.0,
                true,
            )
            .range(
                "shortening",
                "Belly shortening at the start",
                "mm",
                (-10.0, MOST_SHORTENING, 1.0),
                0.0,
                true,
            );
        let lab = Self { panel, time: 0.0 };
        lab.state(lab.shortening()).map_err(model_error)?;
        Ok(lab)
    }

    fn muscle(&self) -> MuscleParameters {
        MuscleParameters::new(
            MAX_ISOMETRIC_FORCE,
            OPTIMAL_FIBRE_LENGTH,
            TENDON_LENGTH,
            self.panel.get("angle").to_radians(),
        )
    }

    /// Belly shortening from the optimal-length position, in millimetres.
    fn shortening(&self) -> f64 {
        (self.panel.get("shortening") + RATE * self.time).min(MOST_SHORTENING)
    }

    /// Belly length along the tendon, in metres, for a given shortening.
    fn belly_length(&self, shortening: f64) -> f64 {
        OPTIMAL_FIBRE_LENGTH * self.panel.get("angle").to_radians().cos() - 1e-3 * shortening
    }

    /// The fully active muscle held still with its belly shortened by `shortening` millimetres.
    fn state(&self, shortening: f64) -> Result<MuscleState, MuscleError> {
        self.muscle()
            .rigid_tendon(TENDON_LENGTH + self.belly_length(shortening), 0.0, 1.0)
    }
}

impl Lab for PennationLab {
    fn describe(&self) -> Description {
        Description {
            name: "pennation".into(),
            title: "Fibres at an angle to the tendon".into(),
            summary: "The belly of the pronator teres, fully switched on and held still at \
                      each length while it is shortened slowly. The belly keeps a constant \
                      thickness, as the simulator assumes; real bellies thicken as they \
                      contract. The tendon does not stretch here and speed is left out."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "angle",
                    "Pennation angle against fibre length",
                    "fibre length ÷ optimal length",
                    "pennation angle (°)",
                ),
                plot_spec(
                    "force",
                    "Force against fibre length",
                    "fibre length ÷ optimal length",
                    "force (N)",
                ),
            ],
            sources: vec![
                source(
                    "degroote2016-paper",
                    "Constant-thickness pennation: fibre length × sin(angle) stays fixed.",
                ),
                source(
                    "murray2000",
                    "Fascicle length, cross-section and pennation angles of elbow muscles.",
                ),
                source(
                    "holzbaur2005",
                    "Specific tension of 140 N/cm² used with those cross-sections.",
                ),
                source(
                    "herbert-gandevia-1995",
                    "Living brachialis thickens as it contracts, and its fibres rotate more than this model predicts.",
                ),
            ],
            camera: Camera {
                target: [0.0675, 0.017, 0.0],
                extent: [0.235, 0.128],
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
        if self.shortening() < MOST_SHORTENING {
            self.time += seconds.max(0.0);
            self.state(self.shortening()).map_err(model_error)?;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let shortening = self.shortening();
        let belly = self.belly_length(shortening);
        let thickness = OPTIMAL_FIBRE_LENGTH * self.panel.get("angle").to_radians().sin();
        let state = self.state(shortening).ok();
        let value = |pick: fn(&MuscleState) -> f64| state.as_ref().map_or(f64::NAN, pick);
        let angle = value(|s| s.pennation_angle);
        let fibre_force = value(|s| s.active_fiber_force + s.passive_fiber_force);
        let tendon_force = value(|s| s.tendon_force);
        let norm_length = value(|s| s.norm_fiber_length);

        let last_base = FIBRE_SPACING * f64::from(FIBRES - 1);
        let tendon_end = last_base + belly + 0.02;
        let mut scene: Vec<Item> = vec![
            ruler(0.0, 0.12, -0.014, (12, 4), (0.0, 120.0), "mm"),
            Item::Box {
                center: [-0.014, 0.0, 0.0],
                half_extents: [0.003, 0.012, 0.01],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                role: Role::Bone,
            },
            Item::Capsule {
                from: [-0.011, 0.0, 0.0],
                to: [last_base + 0.002, 0.0, 0.0],
                radius: 0.0018,
                role: Role::Tendon,
            },
            Item::Capsule {
                from: [belly - 0.002, thickness, 0.0],
                to: [tendon_end, thickness, 0.0],
                radius: 0.0018,
                role: Role::Tendon,
            },
            label([tendon_end - 0.006, thickness - 0.008, 0.0], "tendon"),
            line(
                vec![[belly, thickness, 0.0], [belly, -0.014, 0.0]],
                Role::Guide,
            ),
            label(
                [0.03, -0.037, 0.0],
                format!("belly length {:.1} mm", 1e3 * belly),
            ),
            line(
                vec![[-0.006, 0.0, 0.0], [-0.006, thickness, 0.0]],
                Role::Guide,
            ),
            label(
                [-0.012, thickness + 0.01, 0.0],
                format!("thickness {:.1} mm", 1e3 * thickness),
            ),
            Item::Arc {
                center: [3.0 * FIBRE_SPACING, 0.0, 0.0],
                start: [1.0, 0.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                angle,
                radius: 0.014,
                label: format!("{:.1}°", angle.to_degrees()),
            },
        ];
        for index in 0..FIBRES {
            let base = FIBRE_SPACING * f64::from(index);
            scene.push(Item::Capsule {
                from: [base, 0.0, 0.0],
                to: [base + belly, thickness, 0.0],
                radius: 0.002,
                role: Role::Muscle,
            });
        }
        // The fibre force and its part along the tendon, drawn from one point
        // above the belly: the slanted arrow is parallel to the fibres.
        let origin = [0.17, 0.062, 0.0];
        let along = [origin[0] - FORCE_SCALE * tendon_force, origin[1], 0.0];
        let middle = 0.5 * (origin[0] + along[0]);
        scene.push(arrow(origin, along, Role::Force, String::new()));
        if angle.to_degrees() < 3.0 {
            scene.push(label(
                [middle, origin[1] + 0.009, 0.0],
                format!("fibre force = force along the tendon {tendon_force:.0} N"),
            ));
        } else {
            let tip = [
                along[0],
                origin[1] - FORCE_SCALE * fibre_force * angle.sin(),
                0.0,
            ];
            scene.push(arrow(origin, tip, Role::Accent, String::new()));
            scene.push(line(vec![along, tip], Role::Guide));
            scene.push(label(
                [middle, origin[1] + 0.009, 0.0],
                format!("along the tendon {tendon_force:.0} N"),
            ));
            scene.push(label(
                [along[0] - 0.036, tip[1].max(thickness + 0.012), 0.0],
                format!("fibre force {fibre_force:.0} N"),
            ));
        }

        let sweep: Vec<MuscleState> = (-10..=30)
            .filter_map(|step| self.state(f64::from(step)).ok())
            .collect();
        let curve = |pick: fn(&MuscleState) -> f64| -> Vec<[f64; 2]> {
            sweep
                .iter()
                .map(|s| [s.norm_fiber_length, pick(s)])
                .collect()
        };
        let notice = if shortening >= MOST_SHORTENING {
            "The belly has shortened by 30 mm, the end of this lab's range.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Belly length along the tendon", 1e3 * belly, "mm"),
                readout("Fibre length", 1e3 * value(|s| s.fiber_length), "mm"),
                readout("Fibre length ÷ optimal length", norm_length, ""),
                readout("Pennation angle", angle.to_degrees(), "°"),
                readout("Fibre force", fibre_force, "N"),
                readout("Force along the tendon", tendon_force, "N"),
                readout(
                    "Share of the fibre force that reaches the tendon",
                    100.0 * tendon_force / fibre_force,
                    "%",
                ),
                readout("Belly thickness", 1e3 * thickness, "mm"),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "angle".into(),
                    series: vec![
                        model_series(
                            "model (constant thickness)",
                            curve(|s| s.pennation_angle.to_degrees()),
                        ),
                        measured_series(
                            "elbow muscles at optimal length, cadavers",
                            MEASURED_ANGLES.iter().map(|a| [1.0, *a]).collect(),
                            "murray2000",
                        ),
                    ],
                    cursor: Some([norm_length, angle.to_degrees()]),
                },
                PlotData {
                    name: "force".into(),
                    series: vec![
                        model_series(
                            "fibre force",
                            curve(|s| s.active_fiber_force + s.passive_fiber_force),
                        ),
                        model_series("force along the tendon", curve(|s| s.tendon_force)),
                    ],
                    cursor: Some([norm_length, tendon_force]),
                },
            ],
            notice,
        }
    }
}
