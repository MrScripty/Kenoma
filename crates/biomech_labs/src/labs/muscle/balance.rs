//! A muscle–tendon unit held at a fixed total length while its activation
//! rises: the fibres shorten, the tendon stretches, and the two forces meet.

use biomech::muscle::curves::tendon_force;
use biomech::muscle::unit::{MuscleError, MuscleParameters, MuscleState};

use super::support::{
    arrow, biceps, dashed_series, label, line, model_series, plot_spec, readout, ruler, source,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role};
use crate::{Lab, LabError};

/// Activation gained per second while playing.
const RATE: f64 = 0.1;
/// Lowest activation the stretchy-tendon formulation is run at.
const RESTING: f64 = 0.01;

pub(crate) struct BalanceLab {
    panel: Panel,
    time: f64,
}

fn model_error(error: MuscleError) -> LabError {
    LabError::Model(error.to_string())
}

impl BalanceLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "start",
                "Activation at the start",
                "",
                (RESTING, 1.0, 0.01),
                RESTING,
                true,
            )
            .range(
                "length",
                "Length of the whole unit",
                "mm",
                (340.0, 375.0, 1.0),
                357.0,
                true,
            )
            .range(
                "reference",
                "Tendon strain at the muscle's greatest force",
                "%",
                (0.5, 10.0, 0.1),
                4.9,
                true,
            );
        let lab = Self { panel, time: 0.0 };
        lab.balanced(lab.activation()).map_err(model_error)?;
        Ok(lab)
    }

    fn muscle(&self) -> MuscleParameters {
        let mut muscle = MuscleParameters::new(
            biceps::MAX_ISOMETRIC_FORCE,
            biceps::OPTIMAL_FIBRE_LENGTH,
            biceps::TENDON_SLACK_LENGTH,
            0.0,
        );
        muscle.tendon_strain_at_one_norm_force = 1e-2 * self.panel.get("reference");
        muscle
    }

    fn unit_length(&self) -> f64 {
        1e-3 * self.panel.get("length")
    }

    fn activation(&self) -> f64 {
        (self.panel.get("start") + RATE * self.time).min(1.0)
    }

    fn balanced(&self, activation: f64) -> Result<MuscleState, MuscleError> {
        self.muscle()
            .equilibrium(self.unit_length(), 0.0, activation)
    }

    fn rigid(&self, activation: f64) -> Result<MuscleState, MuscleError> {
        self.muscle()
            .rigid_tendon(self.unit_length(), 0.0, activation)
    }
}

impl Lab for BalanceLab {
    fn describe(&self) -> Description {
        Description {
            name: "fibre-tendon-balance".into(),
            title: "Fibres against tendon at a fixed total length".into(),
            summary: "The long head of the biceps with its tendon, held between two fixed \
                      points while its activation rises slowly. At every moment the fibres and \
                      the tendon carry the same force. Nothing here has mass or speed: the \
                      picture shows the balance, not how quickly it is reached."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "balance",
                    "Two forces against tendon length",
                    "tendon length (mm)",
                    "force (N)",
                ),
                plot_spec(
                    "activation",
                    "Force against activation",
                    "activation",
                    "force on the bones (N)",
                ),
            ],
            sources: vec![
                source(
                    "degroote2016-paper",
                    "Fibre and tendon in series carry the same force: the equilibrium condition.",
                ),
                source(
                    "degroote2016-supplement",
                    "Tendon force as the unknown of the balance, found by bisection as in OpenSim 4.6.",
                ),
                source(
                    "murray2000",
                    "Fascicle length, tendon length and cross-section of the long head of the biceps.",
                ),
                source(
                    "holzbaur2005",
                    "Specific tension of 140 N/cm² used with those cross-sections.",
                ),
            ],
            camera: Camera {
                target: [0.185, 0.0, 0.0],
                extent: [0.45, 0.19],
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
        if self.activation() < 1.0 {
            self.time += seconds.max(0.0);
            self.balanced(self.activation()).map_err(model_error)?;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let muscle = self.muscle();
        let f0 = biceps::MAX_ISOMETRIC_FORCE;
        let slack = biceps::TENDON_SLACK_LENGTH;
        let unit_length = self.unit_length();
        let activation = self.activation();
        let state = self.balanced(activation).ok();
        let value = |pick: fn(&MuscleState) -> f64| state.as_ref().map_or(f64::NAN, pick);
        let force = value(|s| s.tendon_force);
        let fibre = value(|s| s.fiber_length);
        let tendon = value(|s| s.tendon_length);
        let rigid_force = self.rigid(activation).map_or(f64::NAN, |s| s.tendon_force);
        let relaxed_fibre = self.balanced(RESTING).map_or(f64::NAN, |s| s.fiber_length);

        let mut scene: Vec<Item> = vec![ruler(0.0, 0.4, -0.018, (40, 10), (0.0, 400.0), "mm")];
        for x in [-0.004, unit_length + 0.004] {
            scene.push(Item::Box {
                center: [x, 0.0, 0.0],
                half_extents: [0.004, 0.02, 0.014],
                axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                role: Role::Bone,
            });
        }
        scene.extend([
            Item::Capsule {
                from: [0.0, 0.0, 0.0],
                to: [fibre, 0.0, 0.0],
                radius: 0.007,
                role: Role::Muscle,
            },
            Item::Capsule {
                from: [fibre, 0.0, 0.0],
                to: [unit_length, 0.0, 0.0],
                radius: 0.003,
                role: Role::Tendon,
            },
            line(
                vec![
                    [unit_length - slack, -0.018, 0.0],
                    [unit_length - slack, 0.02, 0.0],
                ],
                Role::Guide,
            ),
            label(
                [unit_length - slack, 0.03, 0.0],
                "junction with the tendon slack",
            ),
            label(
                [0.5 * fibre, -0.062, 0.0],
                format!("fibres {:.1} mm", 1e3 * fibre),
            ),
            label(
                [fibre + 0.5 * tendon, -0.062, 0.0],
                format!(
                    "tendon {:.1} mm, stretched {:.2} %",
                    1e3 * tendon,
                    1e2 * value(|s| s.tendon_strain)
                ),
            ),
        ]);
        if force > 0.5 {
            let reach = (0.05 * force / f0).max(0.014);
            scene.push(arrow(
                [0.0, 0.055, 0.0],
                [reach, 0.055, 0.0],
                Role::Force,
                format!("pulls with {force:.0} N"),
            ));
            scene.push(arrow(
                [unit_length, 0.055, 0.0],
                [unit_length - reach, 0.055, 0.0],
                Role::Force,
                format!("pulls with {force:.0} N"),
            ));
        }

        // The two forces for every tendon length that leaves the fibres some room.
        let longest = slack * (1.0 + 1.3 * muscle.tendon_strain_at_one_norm_force);
        let lengths: Vec<f64> = (0..=80)
            .map(|step| slack + (longest - slack) * f64::from(step) / 80.0)
            .filter(|tendon_length| *tendon_length < unit_length - 0.02)
            .collect();
        let tendon_curve = lengths
            .iter()
            .map(|l| {
                [
                    1e3 * l,
                    f0 * tendon_force(l / slack, muscle.tendon_strain_at_one_norm_force).0,
                ]
            })
            .collect();
        let fibre_curve = lengths
            .iter()
            .filter_map(|l| {
                muscle
                    .fibers_at_tendon_length(unit_length, *l, activation)
                    .ok()
                    .map(|s| [1e3 * l, s.tendon_force])
            })
            .collect();
        let activations: Vec<f64> = (0..=50)
            .map(|step| RESTING + (1.0 - RESTING) * f64::from(step) / 50.0)
            .collect();
        let against_activation = |solve: &dyn Fn(f64) -> Result<MuscleState, MuscleError>| {
            activations
                .iter()
                .filter_map(|a| solve(*a).ok().map(|s| [*a, s.tendon_force]))
                .collect::<Vec<[f64; 2]>>()
        };
        let notice = if activation >= 1.0 && self.time > 0.0 {
            "Activation has reached 1. Press Reset to run it again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Activation", activation, ""),
                readout("Force on the bones", force, "N"),
                readout("Fibre length", 1e3 * fibre, "mm"),
                readout(
                    "Fibre length ÷ optimal length",
                    value(|s| s.norm_fiber_length),
                    "",
                ),
                readout(
                    "Fibre shortening since relaxed",
                    1e3 * (relaxed_fibre - fibre),
                    "mm",
                ),
                readout("Tendon length", 1e3 * tendon, "mm"),
                readout("Tendon strain", 1e2 * value(|s| s.tendon_strain), "%"),
                readout("Force if the tendon could not stretch", rigid_force, "N"),
                readout(
                    "Error of the rigid-tendon shortcut",
                    100.0 * (rigid_force - force) / force,
                    "%",
                ),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "balance".into(),
                    series: vec![
                        model_series("tendon force at this tendon length", tendon_curve),
                        model_series(
                            "fibre force for the room that tendon length leaves",
                            fibre_curve,
                        ),
                    ],
                    cursor: Some([1e3 * tendon, force]),
                },
                PlotData {
                    name: "activation".into(),
                    series: vec![
                        model_series("stretchy tendon", against_activation(&|a| self.balanced(a))),
                        dashed_series(
                            "tendon that cannot stretch",
                            against_activation(&|a| self.rigid(a)),
                            None,
                        ),
                    ],
                    cursor: Some([activation, force]),
                },
            ],
            notice,
        }
    }
}
