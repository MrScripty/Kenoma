//! Four muscles, one elbow: the activation pattern of least effort that
//! delivers a wanted torque, beside a pattern in which opposing muscles work
//! against each other.

use biomech::control::share_load;
use nalgebra::{DMatrix, DVector, Vector3};

use super::leverage_kit::{
    arrow, label, line, panel as flat, plot, readout, series, sphere, trimmed, Upright,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

/// One muscle of the lab: its greatest force and its moment arm about the
/// elbow (positive flexes).
struct Row {
    name: &'static str,
    /// Newtons at full activation.
    max_force: f64,
    /// Metres.
    moment_arm: f64,
}

/// Round numbers of the size measured in ten arms by Murray et al. (2000,
/// Table 2): biceps and brachialis have about the same cross-section (5.1 and
/// 5.4 cm²) and average moment arms of 3.7 and 2.1 cm; brachioradialis is
/// slender (1.2 cm²) with a long arm (5.4 cm); triceps is the largest
/// (14.9 cm²) with a 2.0 cm arm. The triceps force is set so that the three
/// flexors together are 1.47 times as strong as it, close to the 1.45
/// measured in eleven men at 90° by Buchanan (1995).
const MUSCLES: [Row; 4] = [
    Row {
        name: "biceps",
        max_force: 600.0,
        moment_arm: 0.04,
    },
    Row {
        name: "brachialis",
        max_force: 600.0,
        moment_arm: 0.02,
    },
    Row {
        name: "brachioradialis",
        max_force: 160.0,
        moment_arm: 0.05,
    },
    Row {
        name: "triceps",
        max_force: 1500.0,
        moment_arm: -0.02,
    },
];
const COUNT: usize = MUSCLES.len();

/// How fast Play raises the wanted torque, in newton-metres per second.
const RAMP: f64 = 4.0;
/// The torques the lab covers, in newton-metres.
const LEAST_TORQUE: f64 = -35.0;
const MOST_TORQUE: f64 = 50.0;
/// Spacing of the plotted samples, in newton-metres.
const PLOT_STEP: f64 = 0.5;
/// The torque ruler in the scene: where −40 N·m sits, and scene units per newton-metre.
const RULER_LEFT: f64 = 0.1;
const RULER_SCALE: f64 = 0.04;
const RULER_HEIGHT: f64 = -1.15;

/// The torque each muscle gives at full activation, in newton-metres.
fn capacities() -> [f64; COUNT] {
    MUSCLES.map(|row| row.max_force * row.moment_arm)
}

/// One way of sharing a wanted torque among the muscles.
#[derive(Clone, Copy)]
struct Pattern {
    activations: [f64; COUNT],
    /// Wanted torque minus delivered torque.
    shortfall: f64,
}

impl Pattern {
    fn effort(&self) -> f64 {
        self.activations.iter().map(|a| a * a).sum()
    }

    fn delivered(&self) -> f64 {
        self.activations
            .iter()
            .zip(capacities())
            .map(|(a, k)| a * k)
            .sum()
    }

    fn tension(&self) -> f64 {
        self.activations
            .iter()
            .zip(&MUSCLES)
            .map(|(a, row)| a * row.max_force)
            .sum()
    }
}

/// The pattern of least total squared activation that delivers `wanted`
/// while every muscle that opposes it is held at `opposing` or above.
fn share(wanted: f64, opposing: f64) -> Pattern {
    let direction = if wanted < 0.0 { -1.0 } else { 1.0 };
    let floors = capacities().map(|k| if k * direction < 0.0 { opposing } else { 0.0 });
    // What the floors deliver is credited first; the solver then shares the
    // rest over each muscle's range above its floor.
    let passive: f64 = floors.iter().zip(capacities()).map(|(f, k)| f * k).sum();
    let range = DMatrix::from_fn(1, COUNT, |_, column| {
        let (k, floor) = (
            capacities().get(column).copied().unwrap_or(0.0),
            floors.get(column).copied().unwrap_or(0.0),
        );
        k * (1.0 - floor)
    });
    let shared = share_load(
        &range,
        &DVector::from_element(1, passive),
        &DVector::from_element(1, wanted),
    );
    let mut activations = [0.0; COUNT];
    for ((slot, floor), fraction) in activations
        .iter_mut()
        .zip(floors)
        .zip(shared.activations.iter())
    {
        *slot = floor + (1.0 - floor) * fraction;
    }
    Pattern {
        activations,
        shortfall: shared.shortfall.get(0).copied().unwrap_or(0.0),
    }
}

/// The sharing patterns over the whole range of torques, for the plots.
struct Sweep {
    torques: Vec<f64>,
    least: Vec<Pattern>,
    chosen: Vec<Pattern>,
}

pub(crate) struct LoadSharingLab {
    panel: Panel,
    time: f64,
    sweep: Sweep,
}

impl LoadSharingLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .range(
                "torque",
                "Wanted torque (flexing is positive)",
                "N·m",
                (LEAST_TORQUE, MOST_TORQUE, 0.1),
                9.8,
                true,
            )
            .range(
                "opposing",
                "Co-contraction: least activation of the opposing muscles",
                "",
                (0.0, 1.0, 0.05),
                0.0,
                true,
            );
        let sweep = Self::sweep(0.0);
        Self {
            panel,
            time: 0.0,
            sweep,
        }
    }

    fn sweep(opposing: f64) -> Sweep {
        let count = ((MOST_TORQUE - LEAST_TORQUE) / PLOT_STEP).round() as u32;
        let torques: Vec<f64> = (0..=count)
            .map(|i| LEAST_TORQUE + PLOT_STEP * f64::from(i))
            .collect();
        Sweep {
            least: torques.iter().map(|&torque| share(torque, 0.0)).collect(),
            chosen: torques
                .iter()
                .map(|&torque| share(torque, opposing))
                .collect(),
            torques,
        }
    }

    /// The wanted torque now: the slider value, raised by Play.
    fn wanted(&self) -> f64 {
        (self.panel.get("torque") + RAMP * self.time).min(MOST_TORQUE)
    }

    fn scene(&self, wanted: f64, least: &Pattern, chosen: &Pattern) -> Vec<Item> {
        let opposing = self.panel.get("opposing");
        let mut scene = Upright {
            at: (-0.05, 0.0),
            height: 1.0,
            ticks: 10,
            major: 5,
            value_from: 0.0,
            value_to: 1.0,
            unit: "",
            number_gap: -0.2,
        }
        .items();
        scene.push(label(&Vector3::new(0.1, 1.2, 0.0), "activation"));
        scene.push(line(
            &[Vector3::new(-0.05, 0.0, 0.0), Vector3::new(3.75, 0.0, 0.0)],
            Role::Guide,
        ));
        for (index, row) in MUSCLES.iter().enumerate() {
            let x = 0.6 + 0.9 * index as f64;
            let now = chosen.activations.get(index).copied().unwrap_or(0.0);
            let lowest = least.activations.get(index).copied().unwrap_or(0.0);
            scene.push(flat((x - 0.14, 0.0), (x + 0.14, now), 0.0, Role::Muscle));
            if opposing > 0.0 {
                // The least-effort pattern, for comparison.
                scene.push(flat(
                    (x - 0.3, 0.0),
                    (x - 0.2, lowest),
                    0.0,
                    Role::Reference,
                ));
            }
            scene.push(label(&Vector3::new(x, now + 0.09, 0.0), trimmed(now, 3)));
            scene.push(label(&Vector3::new(x, -0.12, 0.0), row.name));
            scene.push(label(
                &Vector3::new(x, -0.32, 0.0),
                format!("k = {} N·m", trimmed(row.max_force * row.moment_arm, 1)),
            ));
        }

        // The torques laid along a ruler: the muscles that help, then the
        // muscles that oppose pulling the total back.
        let along = |torque: f64| RULER_LEFT + (torque + 40.0) * RULER_SCALE;
        scene.push(Item::Ruler {
            from: [along(-40.0), RULER_HEIGHT, 0.0],
            to: [along(50.0), RULER_HEIGHT, 0.0],
            ticks: 18,
            major: 4,
            value_from: -40.0,
            value_to: 50.0,
            unit: "N·m".into(),
        });
        let (mut flexing, mut extending) = (0.0, 0.0);
        for (a, k) in chosen.activations.iter().zip(capacities()) {
            if k > 0.0 {
                flexing += a * k;
            } else {
                extending += a * k;
            }
        }
        let (first, second, first_name, second_name) = if wanted < 0.0 {
            (extending, flexing, "triceps", "flexors")
        } else {
            (flexing, extending, "flexors", "triceps")
        };
        let row = |height: f64, from: f64, by: f64, name: &str| {
            arrow(
                &Vector3::new(along(from), height, 0.0),
                &Vector3::new(along(from + by), height, 0.0),
                Role::Muscle,
                format!("{name} {} N·m", trimmed(by, 1)),
            )
        };
        if first.abs() > 1e-9 {
            scene.push(row(RULER_HEIGHT + 0.47, 0.0, first, first_name));
        }
        if second.abs() > 1e-9 {
            scene.push(row(RULER_HEIGHT + 0.3, first, second, second_name));
        }
        let delivered = chosen.delivered();
        scene.push(sphere(
            &Vector3::new(along(delivered), RULER_HEIGHT, 0.0),
            0.035,
            Role::Accent,
        ));
        scene.push(line(
            &[
                Vector3::new(along(wanted), RULER_HEIGHT - 0.07, 0.0),
                Vector3::new(along(wanted), RULER_HEIGHT + 0.07, 0.0),
            ],
            Role::Force,
        ));
        scene.push(label(
            &Vector3::new(along(wanted), RULER_HEIGHT + 0.14, 0.0),
            format!(
                "wanted {} N·m, delivered {} N·m",
                trimmed(wanted, 1),
                trimmed(delivered, 1)
            ),
        ));
        scene
    }
}

impl Lab for LoadSharingLab {
    fn describe(&self) -> Description {
        Description {
            name: "load-sharing".into(),
            title: "Sharing one torque among four muscles".into(),
            summary: "Three flexors and one extensor cross an elbow. Each has a greatest force \
                      and a moment arm that stay fixed, so each gives a fixed torque at full \
                      activation. The bars show the activations of least total squared effort \
                      that deliver the wanted torque. Raise the co-contraction control to make \
                      the opposing muscles work as well. Press Play to raise the wanted torque \
                      steadily. Muscle force does not depend on length or speed here."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "activation",
                    "Activation of each muscle against wanted torque",
                    "wanted torque (N·m)",
                    "activation",
                ),
                plot(
                    "effort",
                    "Effort against wanted torque",
                    "wanted torque (N·m)",
                    "sum of squared activations",
                ),
            ],
            sources: vec![
                Source {
                    id: "anderson2001".into(),
                    used_for: "Choosing the activations that minimise the sum of squared \
                               activations while producing the wanted joint torque."
                        .into(),
                },
                Source {
                    id: "murray2000".into(),
                    used_for: "Cross-sections and average moment arms of the elbow muscles \
                               (Table 2), which the lab's round numbers follow."
                        .into(),
                },
                Source {
                    id: "buchanan1995".into(),
                    used_for: "The ratio of greatest flexing torque to greatest extending \
                               torque at 90°, 1.45, used to set the strength of triceps."
                        .into(),
                },
            ],
            camera: Camera {
                target: [1.8, -0.08, 0.0],
                extent: [4.7, 3.1],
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
        if control == "opposing" {
            self.sweep = Self::sweep(self.panel.get("opposing"));
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let remaining = (MOST_TORQUE - self.panel.get("torque")) / RAMP;
        // Time always moves on a little, so that Step is seen to act even at the last torque.
        self.time = (self.time + seconds.max(0.0)).min(remaining.max(0.1));
        Ok(())
    }

    fn frame(&self) -> Frame {
        let wanted = self.wanted();
        let least = share(wanted, 0.0);
        let chosen = share(wanted, self.panel.get("opposing"));

        let mut readouts = vec![readout("Wanted torque", wanted, "N·m")];
        for (row, activation) in MUSCLES.iter().zip(chosen.activations) {
            readouts.push(readout(
                &format!("Activation: {}", row.name),
                activation,
                "",
            ));
        }
        readouts.extend([
            readout("Torque delivered", chosen.delivered(), "N·m"),
            // Differences below a billionth of a newton-metre are the solver's rounding.
            readout(
                "Shortfall",
                if chosen.shortfall.abs() < 1e-9 {
                    0.0
                } else {
                    chosen.shortfall
                },
                "N·m",
            ),
            readout("Effort: sum of squared activations", chosen.effort(), ""),
            readout("Effort of the least-effort pattern", least.effort(), ""),
            readout("Sum of the muscle tensions", chosen.tension(), "N"),
            readout(
                "Sum of tensions in the least-effort pattern",
                least.tension(),
                "N",
            ),
        ]);

        let sweep = &self.sweep;
        let curve = |patterns: &[Pattern], value: &dyn Fn(&Pattern) -> f64| -> Vec<[f64; 2]> {
            sweep
                .torques
                .iter()
                .zip(patterns)
                .map(|(torque, pattern)| [*torque, value(pattern)])
                .collect()
        };
        let activations = MUSCLES
            .iter()
            .enumerate()
            .map(|(index, row)| {
                series(
                    row.name,
                    curve(&sweep.chosen, &|pattern: &Pattern| {
                        pattern.activations.get(index).copied().unwrap_or(0.0)
                    }),
                    SeriesKind::Model,
                )
            })
            .collect();
        // While no muscle is at a limit the least effort is wanted² ÷ Σk²,
        // summed over the muscles that help.
        let (mut flexors, mut extensors, mut strongest): (f64, f64, f64) = (0.0, 0.0, 0.0);
        for k in capacities() {
            if k > 0.0 {
                flexors += k * k;
                strongest = strongest.max(k);
            } else {
                extensors += k * k;
            }
        }
        let closed_form = (0..=60)
            .map(|i| {
                let low = -extensors.sqrt();
                let torque = low + (flexors / strongest - low) * f64::from(i) / 60.0;
                let sum = if torque < 0.0 { extensors } else { flexors };
                [torque, torque * torque / sum]
            })
            .collect();
        let notice = if self.time > 0.0 && wanted >= MOST_TORQUE {
            "The wanted torque has reached 50 N·m, the end of the range in this lab. Press \
             Reset to return to the chosen torque."
                .to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts,
            scene: self.scene(wanted, &least, &chosen),
            plots: vec![
                PlotData {
                    name: "activation".into(),
                    series: activations,
                    cursor: None,
                },
                PlotData {
                    name: "effort".into(),
                    series: vec![
                        series(
                            "least effort",
                            curve(&sweep.least, &Pattern::effort),
                            SeriesKind::Model,
                        ),
                        series(
                            "with the chosen co-contraction",
                            curve(&sweep.chosen, &Pattern::effort),
                            SeriesKind::Model,
                        ),
                        series(
                            "wanted² ÷ sum of squared capacities, while no muscle is at a limit",
                            closed_form,
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: Some([wanted, chosen.effort()]),
                },
            ],
            notice,
        }
    }
}
