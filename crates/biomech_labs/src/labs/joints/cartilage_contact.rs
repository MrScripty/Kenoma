//! A ball pressed onto a flat layer of cartilage: force against overlap from
//! the simulator's contact element, beside the closed form.

use nalgebra::Vector3;

use super::ball::BallOnLayer;
use super::kit::{label, plot, readout, series, source, stopped, there_and_back, trimmed};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Seconds Play takes to lift the ball clear and press it down again.
const CYCLE: f64 = 6.0;
/// Deepest overlap the lab allows, in millimetres. With the thinnest layer
/// it is a quarter of the thickness; the straight-line pressure law is not
/// meant for more.
const DEEPEST: f64 = 0.4;
/// Thinnest and thickest layer, in millimetres.
const THICKNESS: (f64, f64) = (1.6, 4.0);
/// Poisson's ratio of the layer (Rahman, Cil and Stylianou 2018).
const POISSON: f64 = 0.495;
/// Rings of points on the ball.
const RINGS: usize = 400;
/// Samples of the plotted curves.
const SAMPLES: u32 = 50;

pub(crate) struct CartilageContactLab {
    panel: Panel,
    time: f64,
}

impl CartilageContactLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .range(
                "overlap",
                "Overlap: how far the ball is pressed into the layer",
                "mm",
                (0.0, DEEPEST, 0.01),
                0.2,
                true,
            )
            .range(
                "radius",
                "Radius of the ball",
                "mm",
                (5.0, 20.0, 0.5),
                10.0,
                true,
            )
            .range(
                "thickness",
                "Thickness of the cartilage layer",
                "mm",
                (THICKNESS.0, THICKNESS.1, 0.01),
                1.87,
                true,
            )
            .range(
                "modulus",
                "Young's modulus of cartilage",
                "MPa",
                (0.3, 4.0, 0.1),
                0.7,
                true,
            );
        Self { panel, time: 0.0 }
    }

    fn model(&self) -> Result<BallOnLayer, LabError> {
        BallOnLayer::new(
            self.panel.get("radius") / 1e3,
            self.panel.get("thickness") / 1e3,
            self.panel.get("modulus") * 1e6,
            POISSON,
            DEEPEST / 1e3,
            RINGS,
        )
    }

    /// The overlap now, in metres: the slider value, lifted clear and
    /// pressed down again by Play.
    fn overlap(&self) -> f64 {
        self.panel.get("overlap") / 1e3 * (1.0 - there_and_back(self.time / CYCLE))
    }

    fn build(&self) -> Result<Frame, LabError> {
        let model = self.model()?;
        let overlap = self.overlap();
        let found = model.pressed(overlap)?;
        let force = -found.force_on_surface.y;
        // Change of the stored energy per unit of overlap, by a small step either way.
        let step = 1e-7;
        let slope = (model.pressed(overlap + step)?.energy
            - model.pressed((overlap - step).max(0.0))?.energy)
            / (step + step.min(overlap));
        let per_overlap = model.pressure_per_overlap();

        let (mut pushed, mut exact, mut stored, mut exact_stored) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for i in 0..=SAMPLES {
            let depth = DEEPEST / 1e3 * f64::from(i) / f64::from(SAMPLES);
            let at = model.pressed(depth)?;
            pushed.push([1e3 * depth, -at.force_on_surface.y]);
            exact.push([1e3 * depth, model.closed_form_force(depth)]);
            stored.push([1e3 * depth, 1e3 * at.energy]);
            exact_stored.push([1e3 * depth, 1e3 * model.closed_form_energy(depth)]);
        }

        let mut scene = model.scene(overlap);
        if force > 0.0 {
            scene.push(model.force_arrow(
                overlap,
                force,
                Role::Force,
                format!("layer pushes back {} N", trimmed(force, 1)),
            ));
        }
        let contact_radius = (found.area / std::f64::consts::PI).sqrt();
        scene.push(label(
            &Vector3::new(-0.0085, 0.0016, model.radius),
            format!(
                "overlap {} mm, contact circle {} mm across",
                trimmed(1e3 * overlap, 3),
                trimmed(2e3 * contact_radius, 2)
            ),
        ));
        let notice = if self.time >= CYCLE {
            "The ball has been lifted clear and pressed down again. Press Reset to repeat."
                .to_string()
        } else {
            String::new()
        };
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout("Overlap", 1e3 * overlap, "mm"),
                readout(
                    "Stiffness of the layer against being squeezed",
                    model.foundation.confined_modulus() / 1e6,
                    "MPa",
                ),
                readout(
                    "Pressure per millimetre of overlap",
                    per_overlap / 1e9,
                    "MPa/mm",
                ),
                readout("Greatest pressure", found.peak_pressure / 1e6, "MPa"),
                readout("Radius of the contact circle", 1e3 * contact_radius, "mm"),
                readout("Area in contact", 1e6 * found.area, "mm²"),
                readout("Force from the simulator", force, "N"),
                readout(
                    "Force from the closed form",
                    model.closed_form_force(overlap),
                    "N",
                ),
                readout("Energy stored", 1e3 * found.energy, "mJ"),
                readout("Rise of the energy per unit of overlap", slope, "N"),
                readout(
                    "Overlap as a share of the layer's thickness",
                    100.0 * overlap / model.foundation.thickness,
                    "%",
                ),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "force".into(),
                    series: vec![
                        series("simulator", pushed, SeriesKind::Model),
                        series(
                            "closed form: π × pressure per overlap × radius × overlap²",
                            exact,
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: Some([1e3 * overlap, force]),
                },
                PlotData {
                    name: "energy".into(),
                    series: vec![
                        series("simulator", stored, SeriesKind::Model),
                        series(
                            "closed form: a third of force × overlap",
                            exact_stored,
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: Some([1e3 * overlap, 1e3 * found.energy]),
                },
            ],
            notice,
        })
    }
}

impl Lab for CartilageContactLab {
    fn describe(&self) -> Description {
        Description {
            name: "cartilage-contact".into(),
            title: "A ball pressed onto a layer of cartilage".into(),
            summary: "A hard ball is pressed into a soft layer on flat bone, seen from the \
                      side. The layer is treated as a bed of springs standing side by side: \
                      each one is squeezed by the amount the ball overlaps it and pushes back \
                      in proportion, without regard to its neighbours. Press Play to lift the \
                      ball clear and press it down again. Friction, the sideways bulging of \
                      the layer and the slow seeping of fluid out of real cartilage are left \
                      out."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "force",
                    "Force against overlap",
                    "overlap (mm)",
                    "force (N)",
                ),
                plot(
                    "energy",
                    "Energy stored against overlap",
                    "overlap (mm)",
                    "energy (mJ)",
                ),
            ],
            sources: vec![
                source(
                    "bei2004",
                    "The pressure law of a thin layer on a rigid base: pressure in proportion \
                     to overlap divided by thickness (equation 1).",
                ),
                source(
                    "rahman2018mcl",
                    "Young's modulus 0.7 MPa and Poisson's ratio 0.495 used for elbow \
                     cartilage in a published model (section 2).",
                ),
                source(
                    "miyamura2019",
                    "Cartilage thickness at the elbow: 0.96 mm on the trochlea and a mean of \
                     0.91 mm in the notch of the ulna, 1.87 mm together.",
                ),
            ],
            camera: Camera {
                target: [0.0, 0.0065, 0.0],
                extent: [0.036, 0.024],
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
            .unwrap_or_else(|error| stopped(self.time, &error))
    }
}
