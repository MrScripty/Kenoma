//! A block moved by an adjustable matrix, with the determinant as its change of volume.

use nalgebra::{Matrix3, Vector3};

use super::{
    arrow, box_bars, box_corners, box_edges, box_mesh, label, number, readout, sphere, triple,
    world_axes,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Role, Source};
use crate::{Lab, LabError};

/// Seconds Play takes to slide the block from its starting place to its new one.
const MOVE_SECONDS: f64 = 2.0;
/// How far each axis reaches from the origin, in metres.
const REACH: f64 = 3.0;
/// Thickness of the bars drawn along the edges of the moved block, in metres.
const EDGE_RADIUS: f64 = 0.02;
/// A determinant smaller than this counts as zero: the block has no volume left.
const FLAT: f64 = 1e-9;
/// The two starting shapes and their side lengths along x, y and z, in metres.
const SHAPES: [(&str, [f64; 3]); 2] = [
    ("Unit cube", [1.0, 1.0, 1.0]),
    ("Forearm-shaped block", [1.0, 0.3, 0.3]),
];

pub(crate) struct MatrixTransformLab {
    panel: Panel,
    time: f64,
}

impl MatrixTransformLab {
    pub(crate) fn new() -> Self {
        // Ranges that keep every block the controls can make inside the view.
        let (long, short) = ((-1.0, 2.0, 0.1), (-1.0, 1.0, 0.1));
        let panel = Panel::new()
            .range("m11", "Column 1: x part", "", long, 2.0, false)
            .range("m21", "Column 1: y part", "", short, 0.0, false)
            .range("m12", "Column 2: x part", "", short, 1.0, false)
            .range("m22", "Column 2: y part", "", long, 1.0, false)
            .range("m33", "Column 3: z part", "", long, 1.0, false)
            .choice("shape", "Shape", &SHAPES.map(|(name, _)| name), 0);
        Self { panel, time: 0.0 }
    }

    /// The matrix whose columns the controls set. The third column keeps to the
    /// z axis, so the first two columns act in the x–y plane.
    fn matrix(&self) -> Matrix3<f64> {
        let get = |name| self.panel.get(name);
        Matrix3::new(
            get("m11"),
            get("m12"),
            0.0,
            get("m21"),
            get("m22"),
            0.0,
            0.0,
            0.0,
            get("m33"),
        )
    }

    fn size(&self) -> Vector3<f64> {
        let (_, sides) = SHAPES[(self.panel.get("shape") as usize).min(SHAPES.len() - 1)];
        Vector3::from(sides)
    }

    /// How far the block has slid toward its new place, from 0 to 1. At rest
    /// the lab shows the finished move.
    fn progress(&self) -> f64 {
        if self.time == 0.0 {
            1.0
        } else {
            (self.time / MOVE_SECONDS).min(1.0)
        }
    }
}

impl Lab for MatrixTransformLab {
    fn describe(&self) -> Description {
        Description {
            name: "matrix-transform".into(),
            title: "A matrix moves a block".into(),
            summary: "The thin outline is a block before the move, and the block with bold \
                      edges is the same block after the matrix has moved every one of its \
                      points. The three arrows are the columns of the matrix: where the x, y \
                      and z axes are sent. Press Play to watch each point slide in a straight \
                      line to its new place. The third column stays on the z axis, and the \
                      block is only a shape: it has no stiffness and resists nothing."
                .into(),
            controls: self.panel.controls(),
            plots: Vec::new(),
            sources: vec![Source {
                id: "margalit-rabinoff-ila".into(),
                used_for: "A matrix as a rule that moves points, its columns as the images of \
                           the axes (section 4.1), and the determinant as the factor by which \
                           volume changes (section 5.3)."
                    .into(),
            }],
            camera: Camera {
                target: [0.6, 0.55, 0.5],
                extent: [6.0, 5.6],
                azimuth: 20.0,
                elevation: 18.0,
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
        self.time = (self.time + seconds.max(0.0)).min(MOVE_SECONDS);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let matrix = self.matrix();
        let size = self.size();
        let origin = Vector3::zeros();
        let before = box_corners(
            &origin,
            &[
                Vector3::x() * size.x,
                Vector3::y() * size.y,
                Vector3::z() * size.z,
            ],
        );
        let progress = self.progress();
        let slide = |p: &Vector3<f64>| p + (matrix * p - p) * progress;
        let shown = before.map(|corner| slide(&corner));
        let determinant = matrix.determinant();
        let volume_before = size.x * size.y * size.z;
        // A volume is never negative; the sign of the determinant says whether
        // the block was mirrored on the way.
        let volume_after = determinant.abs() * volume_before;
        let far_after = matrix * size;

        let mut scene = world_axes(REACH, 1.0, "m");
        scene.extend(box_edges(&before, Role::Guide));
        // See-through faces, so the column arrows inside the block stay in view.
        scene.push(box_mesh(&shown, Role::Reference));
        scene.extend(box_bars(&shown, EDGE_RADIUS, Role::Muscle));
        for (index, column) in matrix.column_iter().enumerate() {
            let column: Vector3<f64> = column.into();
            scene.push(arrow(
                &origin,
                &column,
                Role::Accent,
                format!("column {}: {}", index + 1, triple(&column)),
            ));
        }
        scene.extend([
            sphere(&slide(&size), 0.06, Role::Load),
            label(
                &(slide(&size) + Vector3::new(0.3, 0.42, 0.0)),
                format!("far corner: {} m", triple(&far_after)),
            ),
            label(
                &Vector3::new(-0.7, 0.5 * size.y, size.z),
                format!("before: {} m³", number(volume_before)),
            ),
            label(
                &(matrix * Vector3::new(0.5 * size.x, 0.0, size.z) - Vector3::new(0.0, 0.3, 0.0)),
                format!("after: {} m³", number(volume_after)),
            ),
        ]);
        let notice = if determinant.abs() < FLAT {
            "The determinant is zero: the block is squashed flat, and no matrix can undo that."
                .to_string()
        } else if determinant < 0.0 {
            "The determinant is negative: the block has been turned inside out, as a left \
             glove is the mirror of a right one. Living tissue cannot do this."
                .to_string()
        } else if self.time >= MOVE_SECONDS {
            "The move is complete. Press Reset to watch it again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Determinant", determinant, ""),
                readout("Volume before", volume_before, "m³"),
                readout("Volume after", volume_after, "m³"),
                readout("Far corner goes to: x", far_after.x, "m"),
                readout("Far corner goes to: y", far_after.y, "m"),
                readout("Far corner goes to: z", far_after.z, "m"),
            ],
            scene,
            plots: Vec::new(),
            notice,
        }
    }
}
