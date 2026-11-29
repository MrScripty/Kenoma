//! One sarcomere stretched slowly: filament overlap beside the force–length curves.
//!
//! Scene lengths are micrometres. The filament dimensions and the measured
//! points are those of Gordon, Huxley & Julian (1966) for frog muscle fibres.

use biomech::muscle::curves::{active_force_length, passive_force_length};

use super::support::{
    arrow, bar, dashed_series, label, line, measured_series, model_series, plot_spec, readout,
    ruler, sample, source,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role};
use crate::{Lab, LabError};

/// Thick filament length (their `a`).
const THICK: f64 = 1.6;
/// Thin filaments tip to tip through the Z-disc (their `b`).
const THIN_SPAN: f64 = 2.05;
/// Width of the Z-disc (their `z`).
const Z_WIDTH: f64 = 0.05;
/// Middle of the thick filament that carries no cross-bridges (upper end of their `c`).
const BARE: f64 = 0.2;
/// Their "standard length", in the middle of the plateau; used here as the model's optimal length.
const STANDARD: f64 = 2.13;
/// Corners of their summary of tension against sarcomere length (Fig. 12), in percent.
const CORNERS: [[f64; 2]; 5] = [
    [1.27, 0.0],
    [1.67, 84.0],
    [2.0, 100.0],
    [2.25, 100.0],
    [3.65, 0.0],
];
/// Mean tension near the plateau as a percentage of that at 2.13 µm (Table 1).
const PLATEAU_MEANS: [[f64; 2]; 7] = [
    [1.98, 97.09],
    [2.03, 98.60],
    [2.08, 99.87],
    [2.13, 100.0],
    [2.18, 100.09],
    [2.23, 98.85],
    [2.28, 97.06],
];
const SHORTEST: f64 = 1.3;
const LONGEST: f64 = 3.8;
/// Stretch rate while playing, in micrometres per second.
const RATE: f64 = 0.2;
const PASSIVE_STRAIN_AT_ONE: f64 = 0.6;
/// Passive values above this are left off the plot so the active curve stays readable.
const PASSIVE_PLOT_LIMIT: f64 = 1.5;

pub(crate) struct SarcomereLab {
    panel: Panel,
    time: f64,
}

/// Length of thick filament carrying cross-bridges that lies beside a thin
/// filament from its own end of the sarcomere, for one half.
fn overlap(length: f64) -> f64 {
    let (start, end) = bridge_zone(length);
    (end - start).max(0.0)
}

/// The stretch of the left half, measured from the left Z-disc, where
/// cross-bridges face a thin filament anchored in that Z-disc.
fn bridge_zone(length: f64) -> (f64, f64) {
    let half = 0.5 * length;
    let thin_tip = 0.5 * THIN_SPAN;
    let start = (half - 0.5 * THICK).max(0.5 * Z_WIDTH);
    let end = (half - 0.5 * BARE).min(thin_tip);
    (start, end.max(start))
}

/// Their straight-line summary of measured tension, in percent of the greatest.
fn measured(length: f64) -> f64 {
    CORNERS
        .windows(2)
        .find(|pair| length >= pair[0][0] && length <= pair[1][0])
        .map_or(0.0, |pair| {
            let share = (length - pair[0][0]) / (pair[1][0] - pair[0][0]);
            pair[0][1] + share * (pair[1][1] - pair[0][1])
        })
}

impl SarcomereLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new().range(
            "start",
            "Sarcomere length at the start",
            "µm",
            (SHORTEST, LONGEST, 0.05),
            2.95,
            true,
        );
        Self { panel, time: 0.0 }
    }

    fn length(&self) -> f64 {
        (self.panel.get("start") + RATE * self.time).min(LONGEST)
    }

    fn scene(&self, length: f64, active: f64, passive: f64) -> Vec<Item> {
        let half = 0.5 * length;
        let thin_tip = 0.5 * THIN_SPAN;
        let thick_half = (0.5 * THICK).min(half - 0.5 * Z_WIDTH);
        let (zone_start, zone_end) = bridge_zone(length);
        let mut scene = vec![ruler(0.0, 4.0, -0.95, (40, 10), (0.0, 4.0), "µm")];
        for x in [0.0, length] {
            scene.push(bar(
                x - 0.5 * Z_WIDTH,
                x + 0.5 * Z_WIDTH,
                0.0,
                0.0,
                [0.58, 0.16],
                Role::Bone,
            ));
            scene.push(label([x, 0.95, 0.0], "Z-disc"));
        }
        for y in [-0.45, -0.15, 0.15, 0.45] {
            scene.push(bar(
                0.5 * Z_WIDTH,
                thin_tip,
                y,
                0.05,
                [0.022, 0.022],
                Role::Load,
            ));
            scene.push(bar(
                length - thin_tip,
                length - 0.5 * Z_WIDTH,
                y,
                -0.05,
                [0.022, 0.022],
                Role::Load,
            ));
        }
        for y in [-0.3, 0.0, 0.3] {
            let bare_half = (0.5 * BARE).min(thick_half);
            scene.push(bar(
                half - bare_half,
                half + bare_half,
                y,
                0.0,
                [0.032, 0.032],
                Role::Reference,
            ));
            if thick_half > bare_half {
                for (x0, x1) in [
                    (half - thick_half, half - bare_half),
                    (half + bare_half, half + thick_half),
                ] {
                    scene.push(bar(x0, x1, y, 0.0, [0.05, 0.05], Role::Muscle));
                }
            }
            // Cross-bridges reach from the thick filament to the thin filaments beside it.
            let mut x = zone_start + 0.035;
            while x < zone_end {
                for side in [-1.0, 1.0] {
                    for (at, lean) in [(x, -0.03), (length - x, 0.03)] {
                        scene.push(line(
                            vec![
                                [at, y + side * 0.05, 0.0],
                                [at + lean, y + side * 0.128, 0.0],
                            ],
                            Role::Accent,
                        ));
                    }
                }
                x += 0.07;
            }
        }
        if zone_end > zone_start {
            for (x0, x1) in [
                (zone_start, zone_end),
                (length - zone_end, length - zone_start),
            ] {
                scene.push(line(
                    vec![
                        [x0, 0.61, 0.0],
                        [x0, 0.66, 0.0],
                        [x1, 0.66, 0.0],
                        [x1, 0.61, 0.0],
                    ],
                    Role::Accent,
                ));
            }
        }
        scene.push(label(
            [0.5 * (zone_start + zone_end), 0.76, 0.0],
            format!("overlap {:.2} µm", zone_end - zone_start),
        ));
        scene.push(label([0.35, -0.74, 0.0], "thin (actin)"));
        scene.push(label(
            [(half + 0.5).max(2.1), -0.74, 0.0],
            if thick_half < 0.5 * THICK {
                "thick, pressed on the Z-discs"
            } else {
                "thick (myosin)"
            },
        ));
        // Tension passed on to the next sarcomere, drawn beside the right Z-disc.
        scene.push(arrow(
            [length + 0.1, 0.22, 0.0],
            [length + 0.1 + 0.5 * active.max(0.02), 0.22, 0.0],
            Role::Force,
            String::new(),
        ));
        scene.push(label(
            [length + 0.72, 0.46, 0.0],
            format!("active {:.0} %", 100.0 * active),
        ));
        if passive >= 0.005 {
            scene.push(arrow(
                [length + 0.1, -0.22, 0.0],
                [length + 0.1 + 0.5 * passive.min(1.2), -0.22, 0.0],
                Role::Tendon,
                String::new(),
            ));
            scene.push(label(
                [length + 0.72, -0.46, 0.0],
                format!("passive {:.0} %", 100.0 * passive),
            ));
        }
        scene
    }
}

impl Lab for SarcomereLab {
    fn describe(&self) -> Description {
        Description {
            name: "sarcomere".into(),
            title: "A sarcomere at different lengths".into(),
            summary: "One sarcomere of a frog muscle fibre, drawn with the filament lengths \
                      used by Gordon, Huxley and Julian. Play stretches it slowly, so the force \
                      at each length is the force of a fibre held still there; the effect of \
                      speed is left out. The curves are the simulator's, with its optimal \
                      length placed at 2.13 µm."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "force-length",
                    "Force against sarcomere length",
                    "sarcomere length (µm)",
                    "force ÷ greatest active force",
                ),
                plot_spec(
                    "plateau",
                    "The top of the curve, enlarged",
                    "sarcomere length (µm)",
                    "active force (% of greatest)",
                ),
            ],
            sources: vec![
                source(
                    "gordon1966",
                    "Filament lengths, and tension measured against sarcomere length in frog fibres.",
                ),
                source(
                    "degroote2016-supplement",
                    "Active and passive force–length curves of the simulator's muscle model, in the corrected form of OpenSim 4.6.",
                ),
            ],
            camera: Camera {
                target: [2.35, -0.1, 0.0],
                extent: [5.6, 2.45],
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
        if self.length() < LONGEST {
            self.time += seconds.max(0.0);
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let length = self.length();
        let normalised = length / STANDARD;
        let active = active_force_length(normalised).0;
        let passive = passive_force_length(normalised, PASSIVE_STRAIN_AT_ONE).0;
        let greatest_overlap = overlap(THIN_SPAN + BARE);
        let model_active = |s: f64| active_force_length(s / STANDARD).0;
        let passive_points: Vec<[f64; 2]> = sample(1.2, LONGEST, 130, |s| {
            passive_force_length(s / STANDARD, PASSIVE_STRAIN_AT_ONE).0
        })
        .into_iter()
        .filter(|point| point[1] <= PASSIVE_PLOT_LIMIT)
        .collect();
        let percent = |points: &[[f64; 2]]| points.iter().map(|p| [p[0], p[1] / 100.0]).collect();
        let notice = if length >= LONGEST {
            "The stretch ends at 3.8 µm. Beyond 3.65 µm the thick and thin filaments no longer \
             overlap, and only the passive force is left."
                .to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Sarcomere length", length, "µm"),
                readout("Length ÷ optimal length", normalised, ""),
                readout("Overlap, each half", overlap(length), "µm"),
                readout(
                    "Overlap ÷ greatest overlap",
                    100.0 * overlap(length) / greatest_overlap,
                    "%",
                ),
                readout("Measured force, frog fibre", measured(length), "%"),
                readout("Model active force", 100.0 * active, "%"),
                readout("Model passive force", 100.0 * passive, "%"),
            ],
            scene: self.scene(length, active, passive),
            plots: vec![
                PlotData {
                    name: "force-length".into(),
                    series: vec![
                        model_series("model, active", sample(1.2, LONGEST, 130, model_active)),
                        model_series("model, passive (shown up to 1.5)", passive_points),
                        dashed_series(
                            "filament overlap ÷ greatest overlap",
                            sample(THIN_SPAN, LONGEST, 70, |s| overlap(s) / greatest_overlap),
                            None,
                        ),
                        measured_series(
                            "measured in frog fibres (corners of the summary)",
                            percent(&CORNERS),
                            "gordon1966",
                        ),
                    ],
                    cursor: Some([length, active]),
                },
                PlotData {
                    name: "plateau".into(),
                    series: vec![
                        model_series(
                            "model, active",
                            sample(1.94, 2.32, 76, |s| 100.0 * model_active(s)),
                        ),
                        measured_series(
                            "measured in frog fibres (means of seven runs)",
                            PLATEAU_MEANS.to_vec(),
                            "gordon1966",
                        ),
                    ],
                    cursor: (1.94..=2.32)
                        .contains(&length)
                        .then_some([length, 100.0 * active]),
                },
            ],
            notice,
        }
    }
}
