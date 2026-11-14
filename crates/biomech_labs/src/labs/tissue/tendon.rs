//! A length of tendon as a solid: the same bricks as muscle with a different
//! fibre law, pulled between two plates and compared with the tendon curve
//! of the one-dimensional model.

use biomech::muscle::curves::tendon_force;
use biomech::tissue::fibre::TendonFibre;
use biomech::tissue::solid::Material;
use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

use super::block::{model_error, plate, Axis, Block};
use super::{
    arrow, dashed_series, label, model_series, plot_spec, readout, ruler_mm, sample, settle,
    source, upright_ruler_mm, BRICKS,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, PlotData, Role};
use crate::{Lab, LabError};

/// Seconds Play takes to pull the tendon from slack to the strain set.
const PULL_SECONDS: f64 = 2.0;
/// Length of the piece of tendon at its slack length, in metres.
const PIECE: f64 = 0.04;
/// Cross-section of the biceps tendon at the elbow in young men, in square
/// metres: 23 mm² (source `smart2021`).
const AREA: f64 = 23.0e-6;
/// Maximum isometric force of the muscle this tendon belongs to, the long
/// head of the biceps of the one-dimensional chapters, in newtons.
const MUSCLE_FORCE: f64 = 350.0;
/// Tendon strain at which the tendon carries `MUSCLE_FORCE` (model default).
const REFERENCE_STRAIN: f64 = 0.049;
/// Shear modulus of the tendon's ground substance in a published model of
/// the biceps, in pascals (source `blemker2005`, Table 2).
const SHEAR_MODULUS: f64 = 5.0e4;
/// Bulk modulus, in pascals. Tendon carries stresses of tens of megapascals,
/// and the fibre law follows the one-dimensional curve only as far as the
/// volume is kept, so the bulk modulus has to be far above those stresses.
const BULK_MODULUS: f64 = 2.0e10;
/// Tendon strains at which the block's pull is plotted.
const SWEEP: [f64; 9] = [-0.02, -0.01, 0.0, 0.01, 0.02, 0.03, 0.04, 0.05, 0.06];

/// What the simulator reports for one strain.
#[derive(Clone, Copy)]
struct Pulled {
    strain: f64,
    /// Pull of the tendon on its end plates, in newtons.
    force: f64,
    width_ratio: f64,
    volume_ratio: f64,
}

pub(crate) struct TendonLab {
    panel: Panel,
    time: f64,
    block: Block,
    x: Vec<Vector3<f64>>,
    shown: Pulled,
    sweep: Vec<Pulled>,
}

impl TendonLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new().range(
            "strain",
            "Stretch beyond slack length",
            "%",
            (-2.0, 6.0, 0.5),
            2.5,
            true,
        );
        let material = Material {
            shear_modulus: SHEAR_MODULUS,
            bulk_modulus: BULK_MODULUS,
            fibre_law: Some(Box::new(TendonFibre {
                reference_stress: MUSCLE_FORCE / AREA,
                strain_at_reference_stress: REFERENCE_STRAIN,
                reference_norm_length: 1.0,
            })),
        };
        let side = AREA.sqrt();
        let block = Block::new(
            Vector3::new(PIECE, side, side),
            BRICKS,
            material,
            Vector3::x(),
        )?;
        let x = block.solid.reference().to_vec();
        let slack = Pulled {
            strain: 0.0,
            force: 0.0,
            width_ratio: 1.0,
            volume_ratio: 1.0,
        };
        let mut lab = Self {
            panel,
            time: 0.0,
            block,
            x,
            shown: slack,
            sweep: Vec::new(),
        };
        for strain in SWEEP {
            let pulled = lab.pull(strain)?;
            lab.sweep.push(pulled);
        }
        lab.shown = lab.pull(lab.strain())?;
        Ok(lab)
    }

    /// The strain at the current time: the value set while the lab is at
    /// rest, and a steady pull from slack toward it while it runs.
    fn strain(&self) -> f64 {
        let target = 0.01 * self.panel.get("strain");
        if self.time == 0.0 {
            target
        } else {
            target * (self.time / PULL_SECONDS).min(1.0)
        }
    }

    /// Holds both end plates `1 + strain` slack lengths apart and lets the
    /// tendon settle, starting from the shape that keeps the volume exactly.
    fn pull(&mut self, strain: f64) -> Result<Pulled, LabError> {
        let stretch = 1.0 + strain;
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
        // One millionth of the force the tendon carries at its reference strain.
        let tolerance = 1e-6 * MUSCLE_FORCE;
        settle(&self.block, &mut self.x, &held, &loads, 0.0, tolerance)?;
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
            strain,
            force,
            width_ratio: Block::span(&self.x, &all, Axis::Y) / self.block.size.y,
            volume_ratio: state.total_volume_ratio,
        })
    }

    /// Force of the one-dimensional tendon at `strain`, in newtons: zero when slack.
    fn one_dimensional(strain: f64) -> f64 {
        if strain <= 0.0 {
            0.0
        } else {
            MUSCLE_FORCE * tendon_force(1.0 + strain, REFERENCE_STRAIN).0
        }
    }

    /// Pull of the ground substance of a piece that keeps its volume, in newtons.
    fn ground_substance(strain: f64) -> f64 {
        let stretch = 1.0 + strain;
        SHEAR_MODULUS * (stretch - stretch.powi(-2)) * AREA
    }
}

impl Lab for TendonLab {
    fn describe(&self) -> Description {
        Description {
            name: "tendon-block".into(),
            title: "Tendon as a solid".into(),
            summary: "A piece of tendon 40 mm long at its slack length, with the 23 mm² \
                      cross-section of the biceps tendon at the elbow, held between two \
                      plates. It is the same solid as the block of muscle with one change: \
                      its fibres follow the tendon curve of the one-dimensional model, which \
                      carries 350 N at 4.9 % strain. The pale lines show the fibre \
                      direction and the thin outline is the piece at its slack length. Real tendon loses some of the work of stretching it as \
                      heat; this one gives it all back."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "force-strain",
                "Pull against strain",
                "stretch beyond slack length (%)",
                "pull on the end plates (N)",
            )],
            sources: vec![
                source(
                    "degroote2016-supplement",
                    "The tendon force curve of the one-dimensional model (equation S1).",
                ),
                source(
                    "opensim-degrootefregly2016muscle",
                    "The reference strain of 4.9 % at which the tendon carries its \
                     muscle's maximum isometric force.",
                ),
                source(
                    "smart2021",
                    "Cross-section of the biceps tendon at the elbow, 23 mm².",
                ),
                source(
                    "blemker2005",
                    "Shear modulus of tendon tissue, 50 kPa (Table 2), and tendon as the \
                     same solid as muscle with its own stress along the fibres (equation 8).",
                ),
            ],
            camera: Camera {
                target: [0.021, 0.0, 0.0],
                extent: [0.066, 0.03],
                azimuth: 24.0,
                elevation: 16.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.time = 0.0;
            self.shown = self.pull(self.strain())?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
        // This strain was balanced when it was set; if the search failed
        // now, the last good shape would stay on show.
        if let Ok(pulled) = self.pull(self.strain()) {
            self.shown = pulled;
        }
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time = (self.time + seconds.max(0.0)).min(PULL_SECONDS);
        if (self.strain() - self.shown.strain).abs() > 1e-12 {
            self.shown = self.pull(self.strain())?;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let shown = self.shown;
        let length = (1.0 + shown.strain) * PIECE;
        let side = self.block.size.y;
        let half = 0.5 * shown.width_ratio * side;
        let model = Self::one_dimensional(shown.strain);
        let ground = Self::ground_substance(shown.strain);

        let mut scene = vec![
            plate(0.0, -1.0, 0.0015, [0.006, 0.006], Role::Bone),
            plate(length, 1.0, 0.0015, [0.006, 0.006], Role::Reference),
            self.block.mesh(&self.x, Role::Tendon),
        ];
        scene.extend(self.block.brick_lines(&self.x, Role::Guide));
        scene.extend(self.block.fibre_lines(&self.x, Axis::X, Role::Bone));
        scene.extend(self.block.outline(|p| *p, Role::Reference));
        scene.push(ruler_mm(0.0, 0.045, -0.008, 0.5 * side, 0.001, 5));
        scene.extend(upright_ruler_mm(
            -0.006,
            -0.004,
            0.004,
            0.5 * side,
            0.001,
            4,
        ));
        scene.extend([
            label([-0.002, 0.009, 0.0], "fixed plate"),
            label(
                [0.5 * PIECE, -0.5 * side - 0.002, -0.5 * side],
                "slack length",
            ),
            label([length + 0.002, 0.009, 0.0], "moving plate"),
            label(
                [0.5 * length, half + 0.003, 0.0],
                format!(
                    "{:.2} mm long: {:.1} % beyond slack",
                    1000.0 * length,
                    100.0 * shown.strain
                ),
            ),
        ]);
        if shown.force.abs() > 1e-3 {
            let reach = 0.002 + 0.008 * (shown.force.abs() / MUSCLE_FORCE).min(2.0);
            scene.push(arrow(
                [length + 0.0015, 0.0, 0.0],
                [length + 0.0015 - reach * shown.force.signum(), 0.0, 0.0],
                Role::Force,
                format!(
                    "tendon {} the plate with {:.1} N",
                    if shown.force > 0.0 { "pulls" } else { "pushes" },
                    shown.force.abs()
                ),
            ));
        }
        let notice = if self.time >= PULL_SECONDS {
            "The plate has reached the strain set. Press Reset to watch it again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Stretch beyond slack length", 100.0 * shown.strain, "%"),
                readout("Pull of the tendon on its end plates", shown.force, "N"),
                readout("One-dimensional tendon curve", model, "N"),
                readout("Ground substance: μ (λ − 1/λ²) × area", ground, "N"),
                readout(
                    "One-dimensional curve plus ground substance",
                    model + ground,
                    "N",
                ),
                readout(
                    "Stress: pull ÷ cross-section at rest",
                    1.0e-6 * shown.force / AREA,
                    "MPa",
                ),
                readout("Width ÷ width at rest", shown.width_ratio, ""),
                readout("Volume ÷ volume at rest", shown.volume_ratio, ""),
            ],
            scene,
            plots: vec![PlotData {
                name: "force-strain".into(),
                series: vec![
                    model_series(
                        "the simulated piece of tendon",
                        self.sweep
                            .iter()
                            .map(|p| [100.0 * p.strain, p.force])
                            .collect(),
                    ),
                    dashed_series(
                        "one-dimensional tendon curve plus ground substance",
                        sample(-2.0, 6.0, 80, |percent| {
                            Self::one_dimensional(0.01 * percent)
                                + Self::ground_substance(0.01 * percent)
                        }),
                    ),
                ],
                cursor: Some([100.0 * shown.strain, shown.force]),
            }],
            notice,
        }
    }
}
