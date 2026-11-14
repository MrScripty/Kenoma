//! A block of muscle lifting a weight: it shortens, thickens and keeps its volume.

use biomech::tissue::sparse::Held;
use nalgebra::Vector3;

use super::block::{model_error, plate, Axis, Block};
use super::{
    arrow, block_size, dashed_series, label, model_series, muscle, plot_spec, readout, ruler_mm,
    sample, settle, source, upright_ruler_mm, BRICKS, LENGTH, MUSCLE_BULK_MODULUS, SIDE,
};
use crate::labs::{Panel, Trace};
use crate::view::{Camera, Description, Frame, PlotData, Role};
use crate::{Lab, LabError};

/// Seconds Play takes to raise the activation from zero to the value set.
const RAMP_SECONDS: f64 = 3.0;
/// Largest unbalanced force accepted on a node, in newtons.
const FORCE_TOLERANCE: f64 = 1e-6;
/// Largest step in activation taken in one search for the balanced shape.
const LARGEST_STEP: f64 = 0.1;

pub(crate) struct BulgeLab {
    panel: Panel,
    time: f64,
    block: Block,
    held: Vec<Held>,
    /// The balanced shape for the activation in `shown`.
    x: Vec<Vector3<f64>>,
    shown: f64,
    volume_ratio: f64,
    /// Length ratio and width ratio of every balanced shape since the last reset.
    trace: Trace,
}

impl BulgeLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range("activation", "Activation", "", (0.0, 1.0, 0.05), 0.2, true)
            // Under less than 4 N the fully active fibres would shorten below
            // half their optimal length, where the simulator's fibre energy,
            // which it finds by numerical integration, no longer agrees
            // with its fibre stress closely enough to balance the block to a
            // millionth of a newton.
            .range("weight", "Weight", "N", (4.0, 24.0, 1.0), 12.0, true);
        let block = Block::new(
            block_size(),
            BRICKS,
            muscle(MUSCLE_BULK_MODULUS),
            Vector3::x(),
        )?;
        // The near end rests against a greased plate: it cannot move along
        // the block but slides freely across it.
        let mut held = block.centred();
        for node in block.end(false) {
            if let Some(flags) = held.get_mut(node) {
                flags[0] = true;
            }
        }
        let x = block.solid.reference().to_vec();
        let mut lab = Self {
            panel,
            time: 0.0,
            block,
            held,
            x,
            shown: 0.0,
            volume_ratio: 1.0,
            trace: Trace::new(400),
        };
        lab.restart()?;
        Ok(lab)
    }

    fn weight(&self) -> f64 {
        self.panel.get("weight")
    }

    /// The activation the block has at the current time: the value set while
    /// the lab is at rest, and a steady climb to it while it runs.
    fn activation(&self) -> f64 {
        let target = self.panel.get("activation");
        if self.time == 0.0 {
            target
        } else {
            target * (self.time / RAMP_SECONDS).min(1.0)
        }
    }

    /// Moves the block to the balanced shape for `activation`, in steps small
    /// enough for each search to start close to its answer.
    fn balance(&mut self, activation: f64) -> Result<(), LabError> {
        let loads = self.block.end_load(Vector3::new(self.weight(), 0.0, 0.0));
        let steps = ((activation - self.shown).abs() / LARGEST_STEP)
            .ceil()
            .max(1.0) as u32;
        let start = self.shown;
        for step in 1..=steps {
            let value = start + (activation - start) * f64::from(step) / f64::from(steps);
            settle(
                &self.block,
                &mut self.x,
                &self.held,
                &loads,
                value,
                FORCE_TOLERANCE,
            )?;
            self.shown = value;
        }
        let state = self
            .block
            .solid
            .assemble(&self.x, &[activation], None)
            .map_err(model_error)?;
        self.volume_ratio = state.total_volume_ratio;
        let (length, width) = self.ratios();
        self.trace.push(length, width);
        Ok(())
    }

    /// Returns to the relaxed block under its weight, then to the activation set.
    fn restart(&mut self) -> Result<(), LabError> {
        self.time = 0.0;
        self.x = self.block.solid.reference().to_vec();
        self.shown = 0.0;
        self.trace.clear();
        self.balance(0.0)?;
        self.trace.clear();
        self.balance(self.activation())
    }

    /// Length and width of the block, each divided by its value with the
    /// fibres at their optimal length.
    fn ratios(&self) -> (f64, f64) {
        let length = Block::mean(&self.x, &self.block.end(true)).x / LENGTH;
        let all: Vec<usize> = (0..self.block.node_count()).collect();
        (length, Block::span(&self.x, &all, Axis::Y) / SIDE)
    }
}

impl Lab for BulgeLab {
    fn describe(&self) -> Description {
        Description {
            name: "muscle-bulge".into(),
            title: "A muscle that shortens must thicken".into(),
            summary: "A block of muscle tissue, 40 mm long and 20 mm square, with its fibres \
                      along its length, shown by the pale lines. Its left end rests against a \
                      greased plate and a \
                      weight pulls on its right end. Raising the activation makes the fibres \
                      pull: the block shortens, and because the tissue keeps its volume it \
                      grows thicker. The thin outline is the block with its fibres at their \
                      optimal length, the shape all the ratios are measured from. The tissue is \
                      held still at each activation, so the speed of shortening plays no \
                      part, and the ends are free to widen, which a muscle joined to tendon \
                      is not."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "bulge",
                "Width against length",
                "length ÷ optimal fibre length",
                "width ÷ width at optimal length",
            )],
            sources: vec![
                source(
                    "blemker2005",
                    "Bulk modulus of muscle tissue, 10 MPa, and greatest active fibre stress, \
                     300 kPa (Table 2); fibre force added as a stress along the fibres.",
                ),
                source(
                    "eby2015",
                    "Shear modulus of relaxed biceps muscle, 5.2 kPa at a right-angled elbow \
                     in adults aged 20 to 29 (Table 1), rounded to 5 kPa.",
                ),
                source(
                    "degroote2016-supplement",
                    "Active and passive force–length curves of the fibres.",
                ),
            ],
            camera: Camera {
                target: [0.024, -0.002, 0.0],
                extent: [0.105, 0.07],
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
        // The settings were balanced once already when they were made, so
        // the search cannot fail here; if it did, the last good shape stays.
        let _ = self.restart();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if self.time == 0.0 {
            // Play starts from the relaxed block.
            self.x = self.block.solid.reference().to_vec();
            self.shown = 0.0;
            self.trace.clear();
            self.balance(0.0)?;
        }
        self.time += seconds.max(0.0);
        if self.shown != self.activation() {
            self.balance(self.activation())?;
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let (length_ratio, width_ratio) = self.ratios();
        let length = length_ratio * LENGTH;
        let width = width_ratio * SIDE;
        let rest_volume = self.block.solid.reference_volume();
        let weight = self.weight();
        let half = 0.5 * width;
        let front = 0.5 * SIDE;

        let mut scene = vec![
            plate(0.0, -1.0, 0.003, [0.019, 0.019], Role::Bone),
            self.block.mesh(&self.x, Role::Muscle),
        ];
        scene.extend(self.block.brick_lines(&self.x, Role::Guide));
        scene.extend(self.block.fibre_lines(&self.x, Axis::X, Role::Tendon));
        scene.extend(self.block.outline(|p| *p, Role::Reference));
        scene.push(ruler_mm(0.0, 0.06, -0.022, front, 0.005, 2));
        scene.extend(upright_ruler_mm(-0.012, -0.02, 0.02, front, 0.005, 2));
        scene.extend([
            label([-0.004, 0.024, 0.0], "greased plate"),
            label(
                [0.5 * length, half + 0.008, 0.0],
                format!(
                    "{:.1} mm long, {:.1} mm wide",
                    1000.0 * length,
                    1000.0 * width
                ),
            ),
            label(
                [0.5 * length + 0.012, -half - 0.0045, front],
                format!(
                    "activation {:.2}, volume {:.2} cm³",
                    self.shown,
                    1.0e6 * rest_volume * self.volume_ratio
                ),
            ),
            label(
                [LENGTH + 0.006, 0.5 * SIDE + 0.004, -0.5 * SIDE],
                "fibres at optimal length",
            ),
        ]);
        if weight > 0.0 {
            scene.push(arrow(
                [length, 0.0, 0.0],
                [length + 0.004 + 0.0006 * weight, 0.0, 0.0],
                Role::Load,
                format!("weight pulls {weight:.0} N"),
            ));
        }
        let notice = if self.time >= RAMP_SECONDS {
            "The activation has reached the value set. Press Reset to watch it again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Activation", self.shown, ""),
                readout("Length", 1000.0 * length, "mm"),
                readout("Length ÷ optimal fibre length", length_ratio, ""),
                readout("Width", 1000.0 * width, "mm"),
                readout("Width ÷ width at optimal length", width_ratio, ""),
                readout(
                    "Width ratio that keeps the volume: 1 ÷ √(length ratio)",
                    length_ratio.powf(-0.5),
                    "",
                ),
                readout("Volume", 1.0e6 * rest_volume * self.volume_ratio, "cm³"),
                readout("Volume ÷ volume at optimal length", self.volume_ratio, ""),
            ],
            scene,
            plots: vec![PlotData {
                name: "bulge".into(),
                series: vec![
                    model_series("the simulated block", self.trace.points()),
                    dashed_series(
                        "volume kept exactly: 1 ÷ √(length ratio)",
                        sample(0.45, 1.45, 100, |ratio| ratio.powf(-0.5)),
                    ),
                ],
                cursor: Some([length_ratio, width_ratio]),
            }],
            notice,
        }
    }
}
