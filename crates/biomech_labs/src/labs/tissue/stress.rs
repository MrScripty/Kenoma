//! A block of the simplest soft solid pulled between two plates: the force
//! the simulator finds against the closed-form answer.

use biomech::tissue::solid::Material;
use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

use super::block::{model_error, plate, Axis, Block};
use super::{
    arrow, block_size, cross_section, dashed_series, label, model_series, plot_spec, readout,
    ruler_mm, sample, settle, source, upright_ruler_mm, BRICKS, LENGTH, MUSCLE_SHEAR_MODULUS, SIDE,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, PlotData, Role};
use crate::{Lab, LabError};

/// Seconds Play takes to pull the block from its rest length to the stretch set.
const PULL_SECONDS: f64 = 2.0;
/// Bulk modulus as a multiple of the shear modulus: large enough that the
/// block keeps its volume to about one part in a thousand.
const BULK_OVER_SHEAR: f64 = 1000.0;
/// Number of equal steps of stretch, from 0.6 to 1.6, at which the
/// simulator's answer is plotted.
const SWEEP_STEPS: u32 = 20;

/// Nominal stress of an incompressible neo-Hookean bar at stretch ratio
/// `stretch`, divided by the shear modulus.
fn closed_form_stress(stretch: f64) -> f64 {
    stretch - stretch.powi(-2)
}

/// Stored energy per unit volume of the same bar, divided by the shear modulus.
fn closed_form_energy(stretch: f64) -> f64 {
    0.5 * (stretch * stretch + 2.0 / stretch - 3.0)
}

/// What the simulator reports for one stretch.
#[derive(Clone, Copy)]
struct Pulled {
    stretch: f64,
    /// Force on the moving plate, in newtons.
    force: f64,
    /// Stored energy, in joules.
    energy: f64,
    width_ratio: f64,
    volume_ratio: f64,
    steps: usize,
}

pub(crate) struct StressLab {
    panel: Panel,
    time: f64,
    /// A block with a shear modulus of 1 Pa. Stress and energy are in
    /// proportion to the shear modulus when the bulk modulus keeps its ratio
    /// to it, so this one block serves every setting.
    block: Block,
    x: Vec<Vector3<f64>>,
    shown: Pulled,
    /// The simulator's answers at evenly spaced stretches, per pascal of shear modulus.
    sweep: Vec<Pulled>,
}

impl StressLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "stretch",
                "Stretch ratio along the length",
                "",
                (0.6, 1.6, 0.05),
                1.3,
                true,
            )
            .range(
                "shear-modulus",
                "Shear modulus",
                "kPa",
                (1.0, 20.0, 1.0),
                1.0e-3 * MUSCLE_SHEAR_MODULUS,
                true,
            );
        let material = Material {
            shear_modulus: 1.0,
            bulk_modulus: BULK_OVER_SHEAR,
            fibre_law: None,
        };
        let block = Block::new(block_size(), BRICKS, material, Vector3::x())?;
        let x = block.solid.reference().to_vec();
        let rest = Pulled {
            stretch: 1.0,
            force: 0.0,
            energy: 0.0,
            width_ratio: 1.0,
            volume_ratio: 1.0,
            steps: 0,
        };
        let mut lab = Self {
            panel,
            time: 0.0,
            block,
            x,
            shown: rest,
            sweep: Vec::new(),
        };
        for step in 0..=SWEEP_STEPS {
            let stretch = 0.6 + f64::from(step) / f64::from(SWEEP_STEPS);
            let pulled = lab.pull(stretch)?;
            lab.sweep.push(pulled);
        }
        lab.shown = lab.pull(lab.stretch())?;
        Ok(lab)
    }

    fn shear_modulus(&self) -> f64 {
        1000.0 * self.panel.get("shear-modulus")
    }

    /// The stretch at the current time: the value set while the lab is at
    /// rest, and a steady pull toward it while it runs.
    fn stretch(&self) -> f64 {
        let target = self.panel.get("stretch");
        if self.time == 0.0 {
            target
        } else {
            1.0 + (target - 1.0) * (self.time / PULL_SECONDS).min(1.0)
        }
    }

    /// Holds both end plates `stretch` rest lengths apart and lets the block
    /// settle. The search starts from the shape that keeps the volume exactly.
    fn pull(&mut self, stretch: f64) -> Result<Pulled, LabError> {
        let mut held: Vec<Held> = self.block.centred();
        for node in self
            .block
            .end(false)
            .into_iter()
            .chain(self.block.end(true))
        {
            if let Some(flags) = held.get_mut(node) {
                flags[0] = true;
            }
        }
        self.x = self.block.scaled(stretch, stretch.powf(-0.5));
        let loads = vec![Vector3::zeros(); self.block.node_count()];
        // One millionth of the force that a stress equal to the shear
        // modulus puts on the cross-section.
        let tolerance = 1e-6 * cross_section();
        let report = settle(&self.block, &mut self.x, &held, &loads, 0.0, tolerance)?;
        let state = self
            .block
            .solid
            .assemble(&self.x, &[0.0], None)
            .map_err(model_error)?;
        let force = self
            .block
            .end(true)
            .iter()
            .filter_map(|&node| state.gradient.get(node))
            .map(|g| g.x)
            .sum();
        let all: Vec<usize> = (0..self.block.node_count()).collect();
        Ok(Pulled {
            stretch,
            force,
            energy: state.energy,
            width_ratio: Block::span(&self.x, &all, Axis::Y) / SIDE,
            volume_ratio: state.total_volume_ratio,
            steps: report.iterations,
        })
    }
}

impl Lab for StressLab {
    fn describe(&self) -> Description {
        Description {
            name: "stress-stretch".into(),
            title: "Stress against stretch for the simplest soft solid".into(),
            summary: "A block 40 mm long and 20 mm square, made of the neo-Hookean solid, is \
                      held between two greased plates that are moved apart or together. The \
                      simulator finds the shape in which every part of the block is in \
                      balance and reports the pull on the moving plate. The dashed curves \
                      are the closed-form answer for a block that keeps its volume exactly, and \
                      the thin outline is the block at rest. \
                      The solid has no fibres, and real tissue stiffens with stretch far \
                      more than this law does."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "stress",
                    "Stress against stretch",
                    "stretch ratio",
                    "pull ÷ cross-section at rest (kPa)",
                ),
                plot_spec(
                    "energy",
                    "Stored energy against stretch",
                    "stretch ratio",
                    "stored energy (mJ)",
                ),
            ],
            sources: vec![
                source(
                    "bower-solids",
                    "The neo-Hookean stored energy, a shear modulus times half the change \
                     in the summed squares of the stretch ratios (section 3.5.5), and stress \
                     as the rate of change of stored energy with deformation (section 3.5.3).",
                ),
                source(
                    "eby2015",
                    "Shear modulus of relaxed biceps muscle: 5.2 kPa with the elbow at a \
                     right angle and 16.1 kPa with it straight, adults aged 20 to 29 \
                     (Table 1). The default is 5 kPa.",
                ),
            ],
            camera: Camera {
                target: [0.03, -0.002, 0.0],
                extent: [0.115, 0.07],
                azimuth: 24.0,
                elevation: 16.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.time = 0.0;
            self.shown = self.pull(self.stretch())?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
        // This stretch was balanced when it was set; if the search failed
        // now, the last good shape would stay on show.
        if let Ok(pulled) = self.pull(self.stretch()) {
            self.shown = pulled;
        }
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time = (self.time + seconds.max(0.0)).min(PULL_SECONDS);
        if (self.stretch() - self.shown.stretch).abs() > 1e-12 {
            self.shown = self.pull(self.stretch())?;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let mu = self.shear_modulus();
        let area = cross_section();
        let volume = self.block.solid.reference_volume();
        let shown = self.shown;
        let stretch = shown.stretch;
        let length = stretch * LENGTH;
        let force = mu * shown.force;
        let stress = force / area;
        let exact_stress = mu * closed_form_stress(stretch);
        let energy = mu * shown.energy;
        let exact_energy = mu * volume * closed_form_energy(stretch);
        let half = 0.5 * shown.width_ratio * SIDE;
        let front = 0.5 * SIDE;

        let mut scene = vec![
            plate(0.0, -1.0, 0.003, [0.019, 0.019], Role::Bone),
            plate(length, 1.0, 0.003, [0.019, 0.019], Role::Reference),
            self.block.mesh(&self.x, Role::Muscle),
        ];
        scene.extend(self.block.brick_lines(&self.x, Role::Guide));
        scene.extend(self.block.outline(|p| *p, Role::Reference));
        scene.push(ruler_mm(0.0, 0.07, -0.022, front, 0.005, 2));
        scene.extend(upright_ruler_mm(-0.012, -0.02, 0.02, front, 0.005, 2));
        scene.extend([
            label([-0.004, 0.024, 0.0], "fixed plate"),
            label([0.5 * LENGTH, -0.5 * SIDE - 0.003, -0.5 * SIDE], "at rest"),
            label([length + 0.004, 0.024, 0.0], "moving plate"),
            label(
                [0.5 * length, half + 0.006, 0.0],
                format!(
                    "{:.1} mm long, {:.2} mm wide",
                    1000.0 * length,
                    2000.0 * half
                ),
            ),
            label(
                [0.5 * length, -half - 0.004, front],
                format!("stored energy {:.2} mJ", 1000.0 * energy),
            ),
        ]);
        if force.abs() > 1e-9 {
            // The plate's pull on the block: outward when the block is stretched.
            let reach = 0.012 * (stress / mu).clamp(-1.5, 1.5);
            scene.push(arrow(
                [length + 0.003, 0.0, 0.0],
                [length + 0.003 + reach, 0.0, 0.0],
                Role::Force,
                format!(
                    "plate {} with {:.2} N",
                    if force > 0.0 { "pulls" } else { "pushes" },
                    force.abs()
                ),
            ));
        }
        let scaled = |f: &dyn Fn(&Pulled) -> f64| -> Vec<[f64; 2]> {
            self.sweep.iter().map(|p| [p.stretch, f(p)]).collect()
        };
        let notice = if self.time >= PULL_SECONDS {
            "The plate has reached the stretch set. Press Reset to watch it again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Stretch ratio along the length", stretch, ""),
                readout("Pull on the moving plate", force, "N"),
                readout(
                    "Stress: pull ÷ cross-section at rest",
                    1.0e-3 * stress,
                    "kPa",
                ),
                readout("Closed form: μ (λ − 1/λ²)", 1.0e-3 * exact_stress, "kPa"),
                readout("Stored energy", 1000.0 * energy, "mJ"),
                readout(
                    "Closed form: volume × (μ/2)(λ² + 2/λ − 3)",
                    1000.0 * exact_energy,
                    "mJ",
                ),
                readout("Width ÷ width at rest", shown.width_ratio, ""),
                readout("Volume ÷ volume at rest", shown.volume_ratio, ""),
                readout("Steps of the search for balance", shown.steps as f64, ""),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "stress".into(),
                    series: vec![
                        model_series(
                            "the simulated block",
                            scaled(&|p| 1.0e-3 * mu * p.force / area),
                        ),
                        dashed_series(
                            "closed form: μ (λ − 1/λ²)",
                            sample(0.6, 1.6, 100, |s| 1.0e-3 * mu * closed_form_stress(s)),
                        ),
                    ],
                    cursor: Some([stretch, 1.0e-3 * stress]),
                },
                PlotData {
                    name: "energy".into(),
                    series: vec![
                        model_series("the simulated block", scaled(&|p| 1000.0 * mu * p.energy)),
                        dashed_series(
                            "closed form: volume × (μ/2)(λ² + 2/λ − 3)",
                            sample(0.6, 1.6, 100, |s| {
                                1000.0 * mu * volume * closed_form_energy(s)
                            }),
                        ),
                    ],
                    cursor: Some([stretch, 1000.0 * energy]),
                },
            ],
            notice,
        }
    }
}
