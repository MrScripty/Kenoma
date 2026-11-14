//! A block of muscle held at a set length: its pull on the end plates against
//! the force of the one-dimensional muscle model.

use biomech::muscle::unit::MuscleParameters;
use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

use super::block::{model_error, plate, Axis, Block};
use super::{
    arrow, block_size, cross_section, dashed_series, label, model_series, muscle, plot_spec,
    readout, ruler_mm, sample, settle, source, upright_ruler_mm, BRICKS, LENGTH,
    MUSCLE_SHEAR_MODULUS, PEAK_STRESS, SIDE,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, PlotData, Role};
use crate::{Lab, LabError};

/// Seconds Play takes to raise the activation from zero to the value set.
const RAMP_SECONDS: f64 = 2.0;
/// Bulk modulus of the block, in pascals. It is ten times the published
/// muscle value used elsewhere in this part, because at full activation the
/// fibre stress here reaches 300 kPa, and the comparison with the
/// one-dimensional model is only as close as the volume is kept.
const BULK_MODULUS: f64 = 1.0e8;
/// Largest unbalanced force accepted on a node, in newtons, with the fibres
/// along the block.
const FORCE_TOLERANCE: f64 = 1e-6;
/// The same with the fibres across the block. There they shorten to about
/// half their optimal length, where the simulator's fibre energy, which it
/// finds by numerical integration, agrees with its fibre stress only to a
/// few ten-thousandths of a newton on this block, and the search cannot
/// balance the block more finely than that.
const FORCE_TOLERANCE_ACROSS: f64 = 1e-3;
/// Largest step in activation taken in one search for the balanced shape.
const LARGEST_STEP: f64 = 0.1;
/// Number of equal steps of block length, from 0.6 to 1.4 optimal lengths, at
/// which the block's pull is plotted.
const SWEEP_STEPS: u32 = 16;
/// A tendon short and stiff enough to play no part in the one-dimensional model, in metres.
const RIGID_TENDON: f64 = 0.01;

/// What the simulator reports for the block in one state.
#[derive(Clone, Copy)]
struct Held3d {
    /// Pull of the block on its end plates, in newtons (negative when it pushes).
    force: f64,
    /// Length of the fibres divided by their optimal length.
    fibre_stretch: f64,
    /// Width (along y) and depth (along z), each divided by its value with
    /// the fibres at their optimal length.
    width_ratio: f64,
    depth_ratio: f64,
    volume_ratio: f64,
}

pub(crate) struct FibreLab {
    panel: Panel,
    time: f64,
    /// The same block with its fibres along its length and across it.
    along: Block,
    across: Block,
    x: Vec<Vector3<f64>>,
    /// Activation and block length ratio of the shape in `x`.
    shown: (f64, f64),
    state: Held3d,
    /// The block's pull at evenly spaced lengths, fibres along the block.
    sweep: Vec<[f64; 2]>,
}

impl FibreLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range("activation", "Activation", "", (0.0, 1.0, 0.05), 0.5, true)
            .range(
                "length",
                "Block length ÷ optimal fibre length",
                "",
                (0.6, 1.4, 0.05),
                0.9,
                true,
            )
            .choice(
                "direction",
                "Fibre direction",
                &["Along the block", "Across the block"],
                0,
            );
        let along = Block::new(block_size(), BRICKS, muscle(BULK_MODULUS), Vector3::x())?;
        let across = Block::new(block_size(), BRICKS, muscle(BULK_MODULUS), Vector3::y())?;
        let x = along.solid.reference().to_vec();
        let mut lab = Self {
            panel,
            time: 0.0,
            along,
            across,
            x,
            shown: (0.0, 1.0),
            state: Held3d {
                force: 0.0,
                fibre_stretch: 1.0,
                width_ratio: 1.0,
                depth_ratio: 1.0,
                volume_ratio: 1.0,
            },
            sweep: Vec::new(),
        };
        lab.restart()?;
        Ok(lab)
    }

    fn fibres_along(&self) -> bool {
        self.panel.get("direction") < 0.5
    }

    fn block(&self) -> &Block {
        if self.fibres_along() {
            &self.along
        } else {
            &self.across
        }
    }

    fn length_ratio(&self) -> f64 {
        self.panel.get("length")
    }

    /// The activation at the current time: the value set while the lab is at
    /// rest, and a steady climb to it while it runs.
    fn activation(&self) -> f64 {
        let target = self.panel.get("activation");
        if self.time == 0.0 {
            target
        } else {
            target * (self.time / RAMP_SECONDS).min(1.0)
        }
    }

    /// Every cross-section of the block is held at its even spacing along
    /// the length; the tissue is free to move across it.
    fn supports(&self) -> Vec<Held> {
        let mut held = self.block().centred();
        for flags in &mut held {
            flags[0] = true;
        }
        held
    }

    /// Lets the block settle at `activation`, starting from the shape `x`,
    /// which is balanced at the activation `from`. The activation is raised
    /// in steps no larger than `largest_step`.
    fn settle_from(
        &self,
        mut x: Vec<Vector3<f64>>,
        from: f64,
        activation: f64,
        largest_step: f64,
    ) -> Result<(Vec<Vector3<f64>>, Held3d), LabError> {
        let block = self.block();
        let held = self.supports();
        let loads = vec![Vector3::zeros(); block.node_count()];
        let steps = ((activation - from).abs() / largest_step).ceil().max(1.0) as u32;
        for step in 1..=steps {
            let value = from + (activation - from) * f64::from(step) / f64::from(steps);
            let tolerance = if self.fibres_along() {
                FORCE_TOLERANCE
            } else {
                FORCE_TOLERANCE_ACROSS
            };
            settle(block, &mut x, &held, &loads, value, tolerance)?;
        }
        let state = block
            .solid
            .assemble(&x, &[activation], None)
            .map_err(model_error)?;
        // The far plate holds its nodes against the block's pull with the
        // sum of the forces the tissue would otherwise need there.
        let force = block
            .end(true)
            .iter()
            .filter_map(|&node| state.gradient.get(node))
            .map(|g| g.x)
            .sum();
        let all: Vec<usize> = (0..block.node_count()).collect();
        let width_ratio = Block::span(&x, &all, Axis::Y) / SIDE;
        let depth_ratio = Block::span(&x, &all, Axis::Z) / SIDE;
        let fibre_stretch = if self.fibres_along() {
            Block::span(&x, &all, Axis::X) / LENGTH
        } else {
            width_ratio
        };
        Ok((
            x,
            Held3d {
                force,
                fibre_stretch,
                width_ratio,
                depth_ratio,
                volume_ratio: state.total_volume_ratio,
            },
        ))
    }

    /// The relaxed block at `ratio` times its reference length, thinned or
    /// thickened so that its volume is kept: where every search starts.
    fn relaxed(&self, ratio: f64) -> Vec<Vector3<f64>> {
        self.block().scaled(ratio, ratio.powf(-0.5))
    }

    fn show(&mut self, activation: f64) -> Result<(), LabError> {
        let (x, state) =
            self.settle_from(self.x.clone(), self.shown.0, activation, LARGEST_STEP)?;
        self.x = x;
        self.state = state;
        self.shown = (activation, self.length_ratio());
        Ok(())
    }

    /// Starts again from the relaxed block at the length set, replots the
    /// block's pull against length, and settles at the activation set.
    fn restart(&mut self) -> Result<(), LabError> {
        self.time = 0.0;
        let activation = self.activation();
        self.sweep.clear();
        if self.fibres_along() {
            for step in 0..=SWEEP_STEPS {
                let ratio = 0.6 + 0.8 * f64::from(step) / f64::from(SWEEP_STEPS);
                // With the fibres along a block whose cross-sections are all
                // held, only the width is left to find, and one search from
                // the relaxed block reaches it. Small steps are the fallback.
                let (_, state) = self
                    .settle_from(self.relaxed(ratio), 0.0, activation, 1.0)
                    .or_else(|_| {
                        self.settle_from(self.relaxed(ratio), 0.0, activation, LARGEST_STEP)
                    })?;
                self.sweep.push([ratio, state.force]);
            }
        }
        self.x = self.relaxed(self.length_ratio());
        self.shown = (0.0, self.length_ratio());
        self.show(activation)
    }

    /// Fibre force of the one-dimensional model, in newtons, for fibres
    /// `stretch` times their optimal length at `activation`, held still.
    fn one_dimensional(stretch: f64, activation: f64) -> f64 {
        let model = MuscleParameters::new(PEAK_STRESS * cross_section(), LENGTH, RIGID_TENDON, 0.0);
        model
            .rigid_tendon(RIGID_TENDON + stretch * LENGTH, 0.0, activation)
            .map_or(f64::NAN, |state| state.tendon_force)
    }

    /// Pull of the ground substance of a block that keeps its volume, in newtons.
    fn ground_substance(stretch: f64) -> f64 {
        MUSCLE_SHEAR_MODULUS * (stretch - stretch.powi(-2)) * cross_section()
    }
}

impl Lab for FibreLab {
    fn describe(&self) -> Description {
        Description {
            name: "fibre-block".into(),
            title: "A block of fibres against the one-dimensional muscle".into(),
            summary: "A block of muscle tissue, 40 mm long and 20 mm square when its fibres \
                      are at their optimal length (the thin outline), held between two \
                      plates at the length you set. Its fibres carry the active and \
                      passive stress of the one-dimensional muscle model, with a greatest \
                      active stress of 300 kPa, so the block is a muscle with a maximum \
                      isometric force of 120 N. The pale lines show the fibre direction. \
                      Every cross-section is held at an even spacing along the block, so the \
                      stretch is the same all along it, and the tissue is held still, so \
                      speed plays no part."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "force-length",
                "Pull against length",
                "block length ÷ optimal fibre length",
                "pull on the end plates (N)",
            )],
            sources: vec![
                source(
                    "blemker2005",
                    "Fibre force added to a solid as a stress along the fibre direction, \
                     scaled by a greatest active stress of 300 kPa (equations 5 to 7 and \
                     Table 2).",
                ),
                source(
                    "degroote2016-supplement",
                    "Active and passive force–length curves of the one-dimensional model.",
                ),
                source(
                    "eby2015",
                    "Shear modulus of relaxed biceps muscle, 5.2 kPa (Table 1), rounded to \
                     5 kPa for the ground substance.",
                ),
            ],
            camera: Camera {
                target: [0.026, -0.002, 0.0],
                extent: [0.115, 0.075],
                azimuth: 24.0,
                elevation: 16.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.restart()?;
        }
        Ok(())
    }

    fn reset(&mut self) {
        // These settings were balanced when they were made; if the search
        // failed now, the last good shape would stay on show.
        let _ = self.restart();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if self.time == 0.0 {
            // Play starts from the relaxed block.
            self.x = self.relaxed(self.length_ratio());
            self.shown = (0.0, self.length_ratio());
        }
        self.time = (self.time + seconds.max(0.0)).min(RAMP_SECONDS);
        self.show(self.activation())
    }

    fn frame(&self) -> Frame {
        let along = self.fibres_along();
        let (activation, ratio) = self.shown;
        let length = ratio * LENGTH;
        let state = self.state;
        let model = Self::one_dimensional(ratio, activation);
        let ground = Self::ground_substance(ratio);
        let strongest = PEAK_STRESS * cross_section();
        let half = 0.5 * state.width_ratio * SIDE;
        let front = 0.5 * state.depth_ratio * SIDE;

        let block = self.block();
        let mut scene = vec![
            plate(0.0, -1.0, 0.003, [0.024, 0.024], Role::Bone),
            plate(length, 1.0, 0.003, [0.024, 0.024], Role::Bone),
            block.mesh(&self.x, Role::Muscle),
        ];
        scene.extend(block.brick_lines(&self.x, Role::Guide));
        scene.extend(block.fibre_lines(
            &self.x,
            if along { Axis::X } else { Axis::Y },
            Role::Tendon,
        ));
        scene.extend(block.outline(|p| *p, Role::Reference));
        scene.push(ruler_mm(0.0, 0.06, -0.028, 0.5 * SIDE, 0.005, 2));
        scene.extend(upright_ruler_mm(-0.014, -0.02, 0.02, 0.5 * SIDE, 0.005, 2));
        scene.extend([
            label(
                [LENGTH + 0.012, -0.5 * SIDE - 0.004, -0.5 * SIDE],
                "fibres at optimal length",
            ),
            label(
                [0.5 * length, half + 0.007, 0.0],
                format!(
                    "fibres {} the block, {:.3} of their optimal length",
                    if along { "along" } else { "across" },
                    state.fibre_stretch
                ),
            ),
            label(
                [0.5 * length, -half - 0.005, front],
                format!("activation {activation:.2}"),
            ),
        ]);
        if state.force.abs() > 1e-6 {
            // The block's pull on the far plate points back along the block.
            let reach = 0.004 + 0.016 * state.force.abs() / strongest;
            scene.push(arrow(
                [length + 0.003, 0.0, 0.0],
                [length + 0.003 - reach * state.force.signum(), 0.0, 0.0],
                Role::Force,
                format!(
                    "block {} the plate with {:.1} N",
                    if state.force > 0.0 { "pulls" } else { "pushes" },
                    state.force.abs()
                ),
            ));
        }
        // A notice pauses a running lab, so the remark on fibres lying
        // across the block is shown only while the lab is at rest.
        let notice = if self.time >= RAMP_SECONDS {
            "The activation has reached the value set. Press Reset to watch it again.".to_string()
        } else if !along && self.time == 0.0 {
            "The fibres lie across the block. The one-dimensional model has no direction, so \
             it still predicts a pull along the block. The block's fibres shorten across it \
             instead, the tissue they squeeze moves out of the way, and the plates feel a \
             push."
                .to_string()
        } else {
            String::new()
        };
        // The curve and the plotted points are for the activation set; the
        // cursor shows the activation reached so far.
        let target = self.panel.get("activation");
        Frame {
            time: self.time,
            readouts: vec![
                readout("Activation", activation, ""),
                readout("Fibre length ÷ optimal length", state.fibre_stretch, ""),
                readout("Pull of the block on its end plates", state.force, "N"),
                readout("One-dimensional model: fibre force", model, "N"),
                readout("Ground substance: μ (λ − 1/λ²) × area", ground, "N"),
                readout(
                    "One-dimensional model plus ground substance",
                    model + ground,
                    "N",
                ),
                readout(
                    "Block minus that sum, as a share of 120 N",
                    100.0 * (state.force - model - ground) / strongest,
                    "%",
                ),
                readout("Width ÷ width at optimal length", state.width_ratio, ""),
                readout("Volume ÷ volume at optimal length", state.volume_ratio, ""),
            ],
            scene,
            plots: vec![PlotData {
                name: "force-length".into(),
                series: vec![
                    model_series(
                        "the simulated block, fibres along it",
                        if along {
                            self.sweep.clone()
                        } else {
                            vec![[ratio, state.force]]
                        },
                    ),
                    dashed_series(
                        "one-dimensional model plus ground substance",
                        sample(0.6, 1.4, 80, |stretch| {
                            Self::one_dimensional(stretch, target) + Self::ground_substance(stretch)
                        }),
                    ),
                ],
                cursor: Some([ratio, state.force]),
            }],
            notice,
        }
    }
}
