//! A sleeve of deep fascia round a pressed body, seen in a cross-section:
//! a ring of incompressible membrane in balance with the pressure inside.

use biomech::tissue::membrane::{thickness_stretch, PressedRing, RingState, SheetLaw};

use super::super::{
    dashed_series, label, line, model_series, plot_spec, readout, ruler_mm, source,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role};
use crate::{Lab, LabError};

/// Pascals in one millimetre of mercury.
const PASCALS_PER_MMHG: f64 = 133.322;
/// Seconds Play takes to raise the pressure from zero to the value set.
const PRESSURE_SECONDS: f64 = 2.0;
/// Sides of the ring.
const SIDES: usize = 64;
/// Radius of the sleeve at rest, in metres: an arm 28 cm round, less its
/// skin and fat (a round figure).
const RADIUS: f64 = 0.04;
/// Thickness of the sheet, in metres: the antebrachial fascia, 0.70 to
/// 0.72 mm by ultrasound at four sites (source `pirri2021`).
const THICKNESS: f64 = 0.0007;
/// Modulus of the fibres, in pascals: the stiffer layer of human fascia
/// lata along its fibres, mean of 4 donors (source `bonaldi2023`, Table 1).
const FIBRE_MODULUS: f64 = 102.0e6;
/// Matrix constant `C₁`, in pascals: the geometric mean of the per-donor
/// fits of fascia lata, 0.107 to 0.681 MPa (source `bonaldi2023`; the mean
/// is our arithmetic).
const MATRIX_C1: f64 = 0.30e6;
/// The fibre directions offered: the angle of each family to the line
/// round the arm, in degrees. ±37° to the arm's long axis is 53° to it.
const FIBRE_ANGLES: [f64; 3] = [0.0, 53.0, 90.0];
/// Pressures at which the plot is made, in mmHg.
const PLOT_PRESSURES: [f64; 7] = [1.0, 5.0, 10.0, 13.0, 20.0, 25.0, 30.0];

fn law(fibre: usize, matrix: bool) -> SheetLaw {
    SheetLaw {
        thickness: THICKNESS,
        matrix_c1: if matrix { MATRIX_C1 } else { 0.0 },
        fibre_modulus: FIBRE_MODULUS,
        fibre_angle: FIBRE_ANGLES[fibre.min(FIBRE_ANGLES.len() - 1)].to_radians(),
    }
}

pub(crate) fn ring(fibre: usize, matrix: bool) -> PressedRing {
    PressedRing {
        sides: SIDES,
        radius: RADIUS,
        law: law(fibre, matrix),
    }
}

/// Distance from the centre of the regular polygon of [`SIDES`] sides and
/// circumradius `radius` to the middle of a side.
pub(crate) fn apothem(radius: f64) -> f64 {
    radius * (std::f64::consts::PI / SIDES as f64).cos()
}

pub(crate) struct SleeveLab {
    panel: Panel,
    time: f64,
    pressure: f64,
    state: Result<RingState, String>,
    /// Strain round the sleeve, in percent, against pressure in mmHg, for
    /// each fibre direction with the matrix chosen.
    curves: Vec<Vec<[f64; 2]>>,
}

impl SleeveLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "pressure",
                "Pressure inside the sleeve",
                "mmHg",
                (0.0, 30.0, 1.0),
                13.0,
                true,
            )
            .choice(
                "fibres",
                "Fibres of the two families",
                &[
                    "Round the arm",
                    "At ±37° to the arm's long axis",
                    "Along the arm",
                ],
                1,
            )
            .choice(
                "matrix",
                "Matrix between the fibres",
                &["C₁ 0.30 MPa, as fascia lata", "None: fibres only"],
                0,
            );
        let mut lab = Self {
            panel,
            time: 0.0,
            pressure: 0.0,
            state: Err(String::new()),
            curves: Vec::new(),
        };
        lab.restart();
        Ok(lab)
    }

    fn fibre(&self) -> usize {
        self.panel.get("fibres") as usize
    }

    fn matrix(&self) -> bool {
        self.panel.get("matrix") < 0.5
    }

    /// The pressure at the current time, in pascals: the value set while
    /// the lab is at rest, and a steady rise to it while it runs.
    fn pressure_now(&self) -> f64 {
        let target = PASCALS_PER_MMHG * self.panel.get("pressure");
        if self.time == 0.0 {
            target
        } else {
            target * (self.time / PRESSURE_SECONDS).min(1.0)
        }
    }

    fn solve(&mut self) {
        self.pressure = self.pressure_now();
        self.state = ring(self.fibre(), self.matrix())
            .balance(self.pressure)
            .map_err(|e| e.to_string());
    }

    fn restart(&mut self) {
        self.time = 0.0;
        let matrix = self.matrix();
        self.curves = (0..FIBRE_ANGLES.len())
            .map(|fibre| {
                let ring = ring(fibre, matrix);
                PLOT_PRESSURES
                    .iter()
                    .filter_map(|&mmhg| {
                        ring.balance(PASCALS_PER_MMHG * mmhg)
                            .ok()
                            .map(|s| [mmhg, 100.0 * (s.stretches[0] - 1.0)])
                    })
                    .collect()
            })
            .collect();
        self.solve();
    }
}

impl Lab for SleeveLab {
    fn describe(&self) -> Description {
        Description {
            name: "pressed-sleeve".into(),
            title: "A sleeve of fascia round a pressed body".into(),
            summary: "A cross-section of a sleeve of deep fascia 0.7 mm thick and 40 mm in \
                      radius, cut into 64 straight sides. The body inside presses on it with a \
                      uniform pressure; the sleeve neither lengthens nor shortens along the \
                      arm. The sheet keeps its volume, so it thins as it stretches. It has two \
                      families of fibres that carry tension only and a soft matrix. The thin \
                      circle is the sleeve at rest. Left out: the body inside as a solid, \
                      friction and ties between it and the sleeve, the fibres' soft start, and \
                      any bending stiffness of the sheet."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "strain",
                "Stretch round the sleeve against pressure",
                "pressure inside, mmHg",
                "strain round the sleeve, %",
            )],
            sources: vec![
                source(
                    "pirri2021",
                    "Thickness of the antebrachial fascia, 0.70 to 0.72 mm (Tables 2 and 4).",
                ),
                source(
                    "bonaldi2023",
                    "Fascia lata's stiffer layer along its fibres, 102 MPa (Table 1); matrix \
                     constants per donor, 0.107 to 0.681 MPa.",
                ),
                source(
                    "tepole2015",
                    "Plane stress in an incompressible membrane through the law: the \
                     stretch across the thickness is 1/(λ₁λ₂) (section 3).",
                ),
                source(
                    "tharakan2016",
                    "Resting pressures of 9.7 to 12.9 mmHg in the forearm compartments of \
                     uninjured children (abstract).",
                ),
            ],
            camera: Camera {
                target: [0.0, 0.0, 0.0],
                extent: [0.13, 0.11],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.restart();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.restart();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time = (self.time + seconds.max(0.0)).min(PRESSURE_SECONDS);
        if (self.pressure_now() - self.pressure).abs() > 1e-12 {
            self.solve();
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let circle = |radius: f64| -> Vec<[f64; 3]> {
            (0..=SIDES)
                .map(|i| {
                    let a = std::f64::consts::TAU * i as f64 / SIDES as f64;
                    [radius * a.cos(), radius * a.sin(), 0.0]
                })
                .collect()
        };
        let mut scene = vec![
            line(circle(RADIUS), Role::Reference),
            ruler_mm(-0.05, 0.05, -0.048, 0.0, 0.005, 2),
        ];
        let mut readouts = vec![readout(
            "Pressure inside the sleeve",
            self.pressure / PASCALS_PER_MMHG,
            "mmHg",
        )];
        let mut notice = String::new();
        match &self.state {
            Ok(state) => {
                let mut points: Vec<[f64; 3]> =
                    state.nodes.iter().map(|p| [p[0], p[1], 0.0]).collect();
                if let Some(first) = points.first().copied() {
                    points.push(first);
                }
                scene.push(line(points, Role::Ligament));
                let r = state.nodes[0][0].hypot(state.nodes[0][1]);
                let stretch = state.stretches[0];
                let tension = state.tensions[0];
                let laplace = self.pressure * apothem(r);
                let thickness = THICKNESS * thickness_stretch(stretch, 1.0);
                scene.extend([
                    Item::Arrow {
                        from: [0.0, 0.0, 0.0],
                        to: [r, 0.0, 0.0],
                        role: Role::Guide,
                        label: format!("radius {:.3} mm", 1000.0 * r),
                    },
                    label(
                        [-0.035, 0.052, 0.0],
                        format!("tension round the sleeve {:.1} N/m", tension),
                    ),
                    label(
                        [-0.035, -0.040, 0.0],
                        format!("thickness {:.4} mm", 1000.0 * thickness),
                    ),
                ]);
                readouts.extend([
                    readout("Radius of the sleeve", 1000.0 * r, "mm"),
                    readout("Strain round the sleeve", 100.0 * (stretch - 1.0), "%"),
                    readout("Thickness now, 0.7 mm × 1/(λ₁λ₂)", 1000.0 * thickness, "mm"),
                    readout("Tension round the sleeve, T", tension, "N/m"),
                    readout(
                        "Pressure × distance to a side's middle, p a",
                        laplace,
                        "N/m",
                    ),
                    readout(
                        "T ÷ (p a)",
                        if laplace > 0.0 {
                            tension / laplace
                        } else {
                            1.0
                        },
                        "",
                    ),
                    readout(
                        "Stress round the sleeve, T ÷ thickness",
                        1e-6 * tension / thickness,
                        "MPa",
                    ),
                    readout(
                        "Steps of the search for balance",
                        state.iterations as f64,
                        "",
                    ),
                ]);
            }
            Err(message) => notice = format!("No balance: {message}."),
        }
        if notice.is_empty() && self.time >= PRESSURE_SECONDS {
            notice =
                "The pressure has reached the value set. Press Reset to watch it again.".into();
        }
        let names = [
            "fibres round the arm",
            "fibres at ±37° to the axis",
            "fibres along the arm",
        ];
        let mut series: Vec<_> = names
            .iter()
            .zip(&self.curves)
            .filter(|(_, points)| !points.is_empty())
            .map(|(name, points)| model_series(name, points.clone()))
            .collect();
        // The resting pressures of uninjured forearms, as the edges of a band.
        let top = self
            .curves
            .iter()
            .flatten()
            .map(|p| p[1])
            .fold(0.5, f64::max);
        for mmhg in [9.66, 12.9] {
            series.push(dashed_series(
                &format!("{mmhg} mmHg at rest (children)"),
                vec![[mmhg, 0.0], [mmhg, top]],
            ));
        }
        let cursor = self.state.as_ref().ok().map(|s| {
            [
                self.pressure / PASCALS_PER_MMHG,
                100.0 * (s.stretches[0] - 1.0),
            ]
        });
        Frame {
            time: self.time,
            readouts,
            scene,
            plots: vec![PlotData {
                name: "strain".into(),
                series,
                cursor,
            }],
            notice,
        }
    }
}
