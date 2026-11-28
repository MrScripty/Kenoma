//! A weighted fit of one unknown to two measured relations: how far to
//! extend the atlas ulna's olecranon, scored against the olecranon-to-
//! coronoid span of nine scanned arms and the ulna-minus-radius length
//! difference of whole populations, each residual in its measured standard
//! deviations, and the choice made by Akaike's criterion.

use nalgebra::Vector3;

use super::kit::{label, line, panel, plot, readout, series, source, sphere, trimmed};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// The atlas ulna's span from the olecranon's tip to the coronoid's tip
/// along the ulna's axis, mm (`tools/research/jr16/out_joint_fit_r24b.txt`,
/// R24b's rule).
const ATLAS_SPAN: f64 = 23.93;
/// The same span in nine scanned arms, mean and standard deviation, mm
/// (`multis-simtk`, R24b).
const SPAN: (f64, f64) = (27.46, 1.52);
/// The model's ulna less its radius, Martin's M1, before the olecranon was
/// extended: the atlas's 17.60 mm less joint round 15's 3.86 mm shortening
/// (`tools/research/jr15/out_joint_fit.txt`), mm.
const SHORTENED_DIFFERENCE: f64 = 13.74;
/// Ulna less radius in four populations (mean of their means) and its
/// per-person standard deviation (`hong2021`'s donors), mm.
const DIFFERENCE: (f64, f64) = (17.2, 3.17);
/// The largest extension the lab tries, mm.
const LARGEST: f64 = 8.0;
/// Seconds Play takes to sweep the extension to its largest and back.
const CYCLE: f64 = 8.0;
/// Millimetres of a relation to the scene's metres along its number line.
const SCALE: f64 = 0.012;

/// One measured relation and the model's value of it for an extension.
struct Relation {
    name: &'static str,
    /// The model's value with no extension, mm; each millimetre of extension
    /// adds one.
    start: f64,
    mean: f64,
    sd: f64,
    /// The span of its number line, mm.
    shown: (f64, f64),
}

impl Relation {
    fn value(&self, extension: f64) -> f64 {
        self.start + extension
    }

    /// The residual in standard deviations.
    fn residual(&self, extension: f64) -> f64 {
        (self.value(extension) - self.mean) / self.sd
    }
}

pub(crate) struct WeightedFitLab {
    panel: Panel,
    time: f64,
}

impl WeightedFitLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .range(
                "extension",
                "Olecranon's tip extended by",
                "mm",
                (0.0, LARGEST, 0.01),
                0.0,
                true,
            )
            .range(
                "span_sd",
                "Standard deviation of the span",
                "mm",
                (0.5, 6.0, 0.01),
                SPAN.1,
                true,
            )
            .range(
                "difference_sd",
                "Standard deviation of ulna − radius",
                "mm",
                (0.5, 8.0, 0.01),
                DIFFERENCE.1,
                true,
            );
        Self { panel, time: 0.0 }
    }

    fn relations(&self) -> [Relation; 2] {
        [
            Relation {
                name: "span, olecranon tip to coronoid tip",
                start: ATLAS_SPAN,
                mean: SPAN.0,
                sd: self.panel.get("span_sd"),
                shown: (16.0, 36.0),
            },
            Relation {
                name: "ulna − radius",
                start: SHORTENED_DIFFERENCE,
                mean: DIFFERENCE.0,
                sd: self.panel.get("difference_sd"),
                shown: (6.0, 26.0),
            },
        ]
    }

    /// The extension shown: the slider's, swept to the largest and back by
    /// Play.
    fn extension(&self) -> f64 {
        let chosen = self.panel.get("extension");
        let phase = (self.time / CYCLE).clamp(0.0, 1.0);
        let swing = 1.0 - (2.0 * phase - 1.0).abs();
        chosen + (LARGEST - chosen) * swing
    }

    fn build(&self) -> Frame {
        let relations = self.relations();
        let extension = self.extension();
        let misfit = |o: f64| -> f64 { relations.iter().map(|r| r.residual(o).powi(2)).sum() };
        // The least misfit: the derivative of the sum of squares is zero
        // where the weighted mean of the relations' shortfalls is reached.
        let weight: f64 = relations.iter().map(|r| r.sd.powi(-2)).sum();
        let best = relations
            .iter()
            .map(|r| (r.mean - r.start) * r.sd.powi(-2))
            .sum::<f64>()
            / weight;
        let keep = misfit(0.0);
        let extend = misfit(best) + 2.0;

        let mut readouts = vec![readout("Olecranon's tip extended by", extension, "mm")];
        for r in &relations {
            readouts.push(readout(
                &format!("Model's {}", r.name),
                r.value(extension),
                "mm",
            ));
            readouts.push(readout(
                &format!("Residual of the {}", r.name),
                r.residual(extension),
                "SD",
            ));
        }
        readouts.extend([
            readout(
                "Misfit: the sum of the squared residuals",
                misfit(extension),
                "",
            ),
            readout("Extension with the least misfit", best, "mm"),
            readout("Least misfit", misfit(best), ""),
            readout("AIC keeping the atlas's olecranon (no unknown)", keep, ""),
            readout(
                "AIC extending it by the best amount (one unknown)",
                extend,
                "",
            ),
        ]);

        let mut curve = Vec::new();
        let (mut first, mut second) = (Vec::new(), Vec::new());
        for i in 0..=160 {
            let o = LARGEST * f64::from(i) / 160.0;
            curve.push([o, misfit(o)]);
            first.push([o, relations[0].residual(o).powi(2)]);
            second.push([o, relations[1].residual(o).powi(2)]);
        }
        let notice = if self.time >= CYCLE {
            "The extension has been swept to 8 mm and back. Press Reset to repeat.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts,
            scene: Self::scene(&relations, extension, keep <= extend),
            plots: vec![PlotData {
                name: "misfit".into(),
                series: vec![
                    series("misfit, both relations", curve, SeriesKind::Model),
                    series("squared residual of the span", first, SeriesKind::Model),
                    series(
                        "squared residual of ulna − radius",
                        second,
                        SeriesKind::Model,
                    ),
                ],
                cursor: Some([extension, misfit(extension)]),
            }],
            notice,
        }
    }

    /// Each relation on its own number line: the measured mean with bands
    /// of one and two standard deviations, and the model's value.
    fn scene(relations: &[Relation; 2], extension: f64, keeps: bool) -> Vec<Item> {
        let mut scene = Vec::new();
        for (row, r) in relations.iter().enumerate() {
            let y = 0.12 * (1.0 - row as f64);
            let x = |value: f64| (value - r.shown.0) * SCALE;
            let at = |value: f64, up: f64| Vector3::new(x(value), y + up, 0.0);
            scene.push(Item::Ruler {
                from: [0.0, y, 0.0],
                to: [x(r.shown.1), y, 0.0],
                ticks: (r.shown.1 - r.shown.0) as u32,
                major: 4,
                value_from: r.shown.0,
                value_to: r.shown.1,
                unit: "mm".into(),
            });
            let clip = |value: f64| value.clamp(r.shown.0, r.shown.1);
            scene.push(panel(
                (x(clip(r.mean - 2.0 * r.sd)), y + 0.004),
                (x(clip(r.mean + 2.0 * r.sd)), y + 0.016),
                -0.001,
                Role::Guide,
            ));
            scene.push(panel(
                (x(clip(r.mean - r.sd)), y + 0.004),
                (x(clip(r.mean + r.sd)), y + 0.016),
                0.0,
                Role::Reference,
            ));
            scene.push(line(&[at(r.mean, 0.002), at(r.mean, 0.018)], Role::Accent));
            scene.push(label(
                &at(r.mean, 0.052),
                format!("measured {} ± {} mm", trimmed(r.mean, 2), trimmed(r.sd, 2)),
            ));
            let value = r.value(extension);
            scene.push(sphere(&at(clip(value), 0.010), 0.0035, Role::Load));
            scene.push(label(
                &at(clip(value), 0.032),
                format!(
                    "model {} mm ({} SD)",
                    trimmed(value, 2),
                    trimmed(r.residual(extension), 2)
                ),
            ));
            scene.push(label(&at(r.shown.0, 0.072), r.name));
        }
        scene.push(label(
            &Vector3::new(0.12, -0.05, 0.0),
            if keeps {
                "AIC keeps the atlas's olecranon: the extension does not pay for its unknown"
            } else {
                "AIC extends the olecranon: the fit gains more than the unknown costs"
            },
        ));
        scene
    }
}

impl Lab for WeightedFitLab {
    fn describe(&self) -> Description {
        Description {
            name: "weighted-fit".into(),
            title: "Scoring a correction in standard deviations".into(),
            summary: "One unknown, how far the atlas ulna's olecranon is extended, against \
                      two measured relations: the span from the olecranon's tip to the \
                      coronoid's tip in nine scanned arms, and the ulna's length less the \
                      radius's in whole populations. Each residual is the model's value less \
                      the measured mean, in standard deviations; the misfit is the sum of \
                      their squares, and Akaike's criterion decides whether the extension is \
                      worth its unknown. The model's full fit weighs every relation of the forearm and wrist at \
                      once and moves every bone it may; this lab keeps the ulna's shortening \
                      and every other bone as they were."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot(
                "misfit",
                "Misfit against the extension",
                "olecranon's tip extended by (mm)",
                "misfit (sum of squared residuals)",
            )],
            sources: vec![
                source(
                    "multis-simtk",
                    "The span from the olecranon's tip to the coronoid's tip in nine CT \
                     scans of donated arms: 27.46 ± 1.52 mm.",
                ),
                source(
                    "hong2021",
                    "The per-person spread of the ulna's length less the radius's: 3.17 mm.",
                ),
                source(
                    "duangto2020",
                    "The ulna's length less the radius's in a population: about 17 mm.",
                ),
                source("akaike1974", "The criterion that weighs a fit against its unknowns."),
            ],
            camera: Camera {
                target: [0.12, 0.075, 0.0],
                extent: [0.28, 0.24],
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
        self.time = (self.time + seconds.max(0.0)).min(CYCLE);
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.build()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_best_extension_is_where_the_misfit_is_least() {
        let lab = WeightedFitLab::new();
        let relations = lab.relations();
        let misfit = |o: f64| -> f64 { relations.iter().map(|r| r.residual(o).powi(2)).sum() };
        let frame = lab.frame();
        let best = frame
            .readouts
            .iter()
            .find(|r| r.label == "Extension with the least misfit")
            .map(|r| r.value)
            .unwrap_or(f64::NAN);
        for step in [-0.01, 0.01] {
            assert!(misfit(best) < misfit(best + step));
        }
    }
}
