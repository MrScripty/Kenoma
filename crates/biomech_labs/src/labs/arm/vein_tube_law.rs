//! A vein's tube law: the brachial vein's lumen against the pressure across
//! its wall, through distension (measured, `oue2017`) and collapse
//! (Shapiro's buckled tube, its stiffness derived from `thalhammer2007`).
//! The law is `biomech::vessel::tube_law`; the lab only reads it. Oue's
//! points are measured against the cuff pressure and are plotted at the
//! transmural pressure the law converts them to (neurovascular round 3:
//! `halliwill1999`'s intravenous pressure less `ryder1944`'s tissue
//! pressure).

use biomech::vessel::hydrostatic::MMHG;
use biomech::vessel::tube_law::VenousTubeLaw;
use nalgebra::Vector3;

use super::support::{
    label, line, measured_series, model_series, plot_spec, readout, source, sweep,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role};
use crate::{Lab, LabError};

/// The pressures the lab covers, mmHg: a little collapse below zero, and
/// just past the highest measured point (58 mmHg).
const LOWEST: f64 = -5.0;
const HIGHEST: f64 = 60.0;
/// The measured range of the distension branch, cuff pressure, mmHg
/// (`oue2017`).
const MEASURED_FROM: f64 = 10.0;
const MEASURED_TO: f64 = 58.0;
/// Spacing of the plotted samples, mmHg: finer below zero, where the
/// collapsing vein's area falls steeply.
const PLOT_STEP: f64 = 0.25;
const COLLAPSE_STEP: f64 = 0.02;
/// Seconds Play takes to sweep the pressure up, down and back.
const SWEEP_PERIOD: f64 = 16.0;
/// Square millimetres per square metre.
const MM2_PER_M2: f64 = 1e6;

/// The brachial vein's cross-section at the cuff pressures 10, 14, … 58
/// mmHg, both resting groups of `oue2017` (Fig. 2A, 8 men; Fig. 3A, 13
/// adults) pooled by subjects, mm²: the pooled rows of
/// `reference/measurements/k_oue2017_brachial_vein_pressure_area.csv`.
pub(crate) const OUE2017_POOLED: [[f64; 2]; 13] = [
    [10.0, 5.665],
    [14.0, 6.27],
    [18.0, 6.782],
    [22.0, 7.267],
    [26.0, 7.62],
    [30.0, 7.824],
    [34.0, 8.022],
    [38.0, 8.138],
    [42.0, 8.18],
    [46.0, 8.336],
    [50.0, 8.378],
    [54.0, 8.488],
    [58.0, 8.488],
];

/// The brachial vein's lumen 5 cm above the elbow in 59 cadaver sides,
/// circumference over π, mm (`shima1992`, Table 4).
pub(crate) const SHIMA1992_LUMEN: f64 = 2.7;

pub(crate) struct VeinTubeLawLab {
    law: VenousTubeLaw,
    panel: Panel,
    time: f64,
}

impl VeinTubeLawLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new().range(
            "pressure",
            "Transmural pressure (inside less outside)",
            "mmHg",
            (LOWEST, HIGHEST, 0.1),
            Self::resting(&VenousTubeLaw::oue2017_brachial()),
            true,
        );
        Self {
            law: VenousTubeLaw::oue2017_brachial(),
            panel,
            time: 0.0,
        }
    }

    /// The resting transmural pressure, mmHg: lying, at heart level.
    fn resting(law: &VenousTubeLaw) -> f64 {
        law.reference_pressure / MMHG
    }

    /// The transmural pressure (mmHg) of `oue2017`'s vein at cuff pressure
    /// `cuff` (mmHg).
    fn transmural_at_cuff(&self, cuff: f64) -> f64 {
        self.law.transmural_at_cuff(cuff * MMHG) / MMHG
    }

    /// The transmural pressure now, mmHg: the control's, swept while
    /// playing.
    fn pressure(&self) -> f64 {
        sweep(
            self.panel.get("pressure"),
            (LOWEST, HIGHEST),
            self.time,
            SWEEP_PERIOD,
        )
    }

    /// Lumen area (mm²) at a transmural pressure in mmHg.
    fn area(&self, mmhg: f64) -> f64 {
        self.law.area(mmhg * MMHG) * MM2_PER_M2
    }

    fn scene(&self, area: f64) -> Vec<Item> {
        // Drawn in metres: 1 mm of the vein is 1 mm of the scene.
        let zero = self.area(0.0);
        let zero_radius = (zero / std::f64::consts::PI).sqrt() * 1e-3;
        let wall_length = 2.0 * std::f64::consts::PI * zero_radius;
        let (a, b) = if area >= zero {
            let r = (area / std::f64::consts::PI).sqrt() * 1e-3;
            (r, r)
        } else {
            flattened(area * 1e-6, wall_length)
        };
        let outline = |a: f64, b: f64| -> Vec<Vector3<f64>> {
            (0..=72)
                .map(|k| {
                    let t = f64::from(k) * std::f64::consts::TAU / 72.0;
                    Vector3::new(a * t.cos(), b * t.sin(), 0.0)
                })
                .collect()
        };
        let shape = if area >= zero {
            format!(
                "lumen {} mm², a circle {} mm across",
                shown(area),
                shown(2.0 * a * 1e3)
            )
        } else {
            format!(
                "lumen {} mm², flattened: {} × {} mm",
                shown(area),
                shown(2.0 * a * 1e3),
                shown(2.0 * b * 1e3)
            )
        };
        vec![
            line(&outline(zero_radius, zero_radius), Role::Guide),
            label(
                &Vector3::new(0.0, zero_radius.max(b) + 0.0012, 0.0),
                format!("at zero pressure: {} mm²", shown(zero)),
            ),
            line(&outline(a, b), Role::Accent),
            label(&Vector3::new(0.0, -zero_radius.max(b) - 0.0012, 0.0), shape),
            Item::Ruler {
                from: [-0.003, -0.0045, 0.0],
                to: [0.003, -0.0045, 0.0],
                ticks: 12,
                major: 4,
                value_from: 0.0,
                value_to: 6.0,
                unit: "mm".into(),
            },
        ]
    }
}

/// The half-axes (m) of an ellipse with area `area` (m²) and perimeter
/// `perimeter` (m): a collapsing vein drawn with the length of its wall
/// at zero pressure (a drawing only; the law gives the area, not the
/// shape). Ramanujan's perimeter, solved for the ratio of the axes by
/// bisection.
fn flattened(area: f64, perimeter: f64) -> (f64, f64) {
    let around = |ratio: f64| {
        let a = (area / (std::f64::consts::PI * ratio)).sqrt();
        let b = ratio * a;
        std::f64::consts::PI * (3.0 * (a + b) - ((3.0 * a + b) * (a + 3.0 * b)).sqrt())
    };
    // The perimeter falls as the ratio rises toward a circle's 1.
    let (mut lo, mut hi) = (1e-6, 1.0);
    for _ in 0..100 {
        let mid = 0.5 * (lo + hi);
        if around(mid) > perimeter {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let ratio = 0.5 * (lo + hi);
    let a = (area / (std::f64::consts::PI * ratio)).sqrt();
    (a, ratio * a)
}

/// A value as the viewers print readouts.
fn shown(value: f64) -> String {
    let magnitude = value.abs();
    let decimals = if magnitude >= 100.0 {
        1
    } else if magnitude >= 10.0 {
        2
    } else {
        3
    };
    format!("{value:.decimals$}")
}

impl Lab for VeinTubeLawLab {
    fn describe(&self) -> Description {
        Description {
            name: "vein-tube-law".into(),
            title: "A vein's tube law".into(),
            summary: "The brachial vein's cross-section against the pressure across its wall. \
                      Above zero the vein is round and distends, steeply at first and then \
                      slowly, as measured in 21 young adults; below zero it buckles and \
                      flattens, and its area falls almost at once. Press Play to sweep the \
                      pressure. The law gives the area only: the flattened shape is drawn as an \
                      ellipse with the wall's length, and the vein's valves, wall thickness and \
                      the time it takes to fill are not modelled."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "area",
                "Lumen area against transmural pressure",
                "transmural pressure (mmHg)",
                "lumen area (mm²)",
            )],
            sources: vec![
                source(
                    "oue2017",
                    "The brachial vein's cross-section from 10 to 58 mmHg in two resting \
                     groups (Figs. 2A and 3A), to which the distension branch is fitted.",
                ),
                source(
                    "halliwill1999",
                    "The vein's pressure from the cuff's, 0.95 × cuff − 0.3 mmHg (abstract).",
                ),
                source(
                    "ryder1944",
                    "The tissue pressure about an arm vein, 2.03 mmHg, taken off to give the \
                     pressure across the wall.",
                ),
                source(
                    "lotti2024",
                    "The buckled tube's law for a vein, with the exponent −3/2.",
                ),
                source(
                    "thalhammer2007",
                    "A forearm vein shuts when the pressure on it exceeds the venous pressure, \
                     within 3.5 cmH₂O: the collapse branch's stiffness (abstract).",
                ),
                source(
                    "shoemaker1999",
                    "The resting venous pressure lying down, 11.3 mmHg (abstract), 9.27 mmHg \
                     across the wall.",
                ),
                source(
                    "shima1992",
                    "The brachial vein's lumen in 59 cadaver sides, 2.7 mm.",
                ),
            ],
            camera: Camera {
                target: [0.0, -0.0005, 0.0],
                extent: [0.014, 0.011],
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
        self.time += seconds.max(0.0);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let p = self.pressure();
        let area = self.area(p);
        let rest_p = Self::resting(&self.law);
        let resting = self.area(rest_p);
        let (measured_from, measured_to) = (
            self.transmural_at_cuff(MEASURED_FROM),
            self.transmural_at_cuff(MEASURED_TO),
        );
        let below = (-LOWEST / COLLAPSE_STEP).round() as u32;
        let above = (HIGHEST / PLOT_STEP).round() as u32;
        let curve = (0..below)
            .map(|k| LOWEST + COLLAPSE_STEP * f64::from(k))
            .chain((0..=above).map(|k| PLOT_STEP * f64::from(k)))
            .map(|x| [x, self.area(x)])
            .collect();
        let cadaver = std::f64::consts::PI * (0.5 * SHIMA1992_LUMEN).powi(2);
        let notice = if p < 0.0 {
            "Below zero the vein collapses. This branch is the buckled tube's law, with a \
             stiffness derived from one abstract; it is not measured in the arm."
        } else if p < measured_from {
            "Below 7.2 mmHg (a cuff pressure of 10 mmHg) the law runs past the lowest \
             measured point."
        } else if p > measured_to {
            "Above 52.8 mmHg (a cuff pressure of 58 mmHg) the law runs past the highest \
             measured point."
        } else {
            ""
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Transmural pressure", p, "mmHg"),
                readout("Lumen area", area, "mm²"),
                readout(
                    "Diameter of a circle of that area",
                    2.0 * (area / std::f64::consts::PI).sqrt(),
                    "mm",
                ),
                readout(
                    "Share of the resting area (9.27 mmHg across the wall)",
                    100.0 * area / resting,
                    "%",
                ),
                readout(
                    "Compliance: area gained per mmHg",
                    self.law.compliance(p * MMHG) * MMHG * MM2_PER_M2,
                    "mm²/mmHg",
                ),
            ],
            scene: self.scene(area),
            plots: vec![PlotData {
                name: "area".into(),
                series: vec![
                    model_series("the tube law", curve),
                    measured_series(
                        "brachial vein, 21 young adults (cuff pressure converted)",
                        OUE2017_POOLED
                            .iter()
                            .map(|&[c, a]| [self.transmural_at_cuff(c), a])
                            .collect(),
                        "oue2017",
                    ),
                    measured_series(
                        "brachial vein lumen, 59 cadaver sides, set at the resting pressure",
                        vec![[rest_p, cadaver]],
                        "shima1992",
                    ),
                ],
                cursor: Some([p, area]),
            }],
            notice: notice.into(),
        }
    }
}
