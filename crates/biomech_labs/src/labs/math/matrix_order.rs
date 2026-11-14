//! The same two moves applied in both orders, side by side.

use biomech::spatial::rotation_about;
use nalgebra::{Matrix3, Vector3};

use super::{box_corners, box_edges, box_mesh, label, readout, sphere, triple, Scale};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, Role, Source};
use crate::{Lab, LabError};

/// Seconds Play spends on each of the two moves.
const STAGE_SECONDS: f64 = 1.0;
/// Side lengths of the block along x, y and z, in metres.
const BLOCK: [f64; 3] = [1.0, 0.3, 0.3];
/// World x of the corner each block is anchored at: turn-then-stretch on the
/// left, stretch-then-turn on the right.
const LEFT: f64 = -2.5;
const RIGHT: f64 = 0.7;
/// World x of the height ruler standing between the two blocks.
const RULER_X: f64 = -0.15;

pub(crate) struct MatrixOrderLab {
    panel: Panel,
    time: f64,
}

/// The stretch along the world x axis by `factor`.
fn stretch(factor: f64) -> Matrix3<f64> {
    Matrix3::from_diagonal(&Vector3::new(factor, 1.0, 1.0))
}

/// The turn about the world z axis by `angle` radians.
fn turn(angle: f64) -> Matrix3<f64> {
    rotation_about(&Vector3::z(), angle)
}

impl MatrixOrderLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .range(
                "angle",
                "Turn about the z axis",
                "°",
                (0.0, 90.0, 5.0),
                90.0,
                false,
            )
            .range(
                "stretch",
                "Stretch along the x axis",
                "×",
                (0.5, 2.0, 0.1),
                2.0,
                false,
            );
        Self { panel, time: 0.0 }
    }

    fn angle(&self) -> f64 {
        self.panel.get("angle").to_radians()
    }

    fn factor(&self) -> f64 {
        self.panel.get("stretch")
    }

    /// How much of the first and of the second move has been applied, each
    /// from 0 to 1. At rest the lab shows both moves finished.
    fn stages(&self) -> (f64, f64) {
        if self.time == 0.0 {
            (1.0, 1.0)
        } else {
            (
                (self.time / STAGE_SECONDS).min(1.0),
                ((self.time - STAGE_SECONDS) / STAGE_SECONDS).clamp(0.0, 1.0),
            )
        }
    }

    /// One block: its starting outline, where it is now, a ruler under it and
    /// its far end marked.
    fn block(
        &self,
        anchor_x: f64,
        title: &str,
        shown: &Matrix3<f64>,
        finished: &Matrix3<f64>,
    ) -> Vec<Item> {
        let anchor = Vector3::new(anchor_x, 0.0, 0.0);
        let [length, height, depth] = BLOCK;
        let before = box_corners(
            &anchor,
            &[
                Vector3::x() * length,
                Vector3::y() * height,
                Vector3::z() * depth,
            ],
        );
        let now = before.map(|corner| anchor + shown * (corner - anchor));
        let far = Vector3::x() * length;
        let far_after = finished * far;
        let mut items = vec![Item::Ruler {
            from: [anchor_x, 0.0, depth],
            to: [anchor_x + 2.0, 0.0, depth],
            ticks: 4,
            major: 2,
            value_from: 0.0,
            value_to: 2.0,
            unit: "m".into(),
        }];
        items.extend(box_edges(&before, Role::Guide));
        items.push(box_mesh(&now, Role::Muscle));
        items.extend(box_edges(&now, Role::Guide));
        items.push(sphere(&(anchor + shown * far), 0.05, Role::Accent));
        items.push(label(
            &(anchor + shown * far + Vector3::new(0.55, 0.22, depth)),
            format!("far end at {} m", triple(&far_after)),
        ));
        items.push(label(&Vector3::new(anchor_x + 1.0, -0.45, depth), title));
        items
    }
}

impl Lab for MatrixOrderLab {
    fn describe(&self) -> Description {
        Description {
            name: "matrix-order".into(),
            title: "The order of two moves matters".into(),
            summary: "Two copies of a forearm-shaped block receive the same two moves: a turn \
                      about the z axis and a stretch along the world x axis. The left block is \
                      turned first, the right block is stretched first. Press Play to watch \
                      each move in turn. The stretch always acts along the fixed x axis of the \
                      world, never along the block's own length."
                .into(),
            controls: self.panel.controls(),
            plots: Vec::new(),
            sources: vec![Source {
                id: "margalit-rabinoff-ila".into(),
                used_for: "One move after another as a product of matrices, and the fact that \
                           the order of the product matters (section 4.4)."
                    .into(),
            }],
            camera: Camera {
                target: [-0.2, 0.95, 0.0],
                extent: [6.3, 3.4],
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
        self.time = (self.time + seconds.max(0.0)).min(2.0 * STAGE_SECONDS);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let (angle, factor) = (self.angle(), self.factor());
        let (first, second) = self.stages();
        let partial_turn = |stage: f64| turn(stage * angle);
        let partial_stretch = |stage: f64| stretch(1.0 + stage * (factor - 1.0));
        // A product applies its right-hand matrix first.
        let turn_then_stretch = stretch(factor) * turn(angle);
        let stretch_then_turn = turn(angle) * stretch(factor);
        let far = Vector3::x() * BLOCK[0];
        let (left_end, right_end) = (turn_then_stretch * far, stretch_then_turn * far);

        let mut scene = self.block(
            LEFT,
            "turn, then stretch",
            &(partial_stretch(second) * partial_turn(first)),
            &turn_then_stretch,
        );
        scene.extend(self.block(
            RIGHT,
            "stretch, then turn",
            &(partial_turn(second) * partial_stretch(first)),
            &stretch_then_turn,
        ));
        scene.extend(
            Scale {
                from: Vector3::new(RULER_X, 0.0, 0.0),
                to: Vector3::new(RULER_X, 2.0, 0.0),
                across: Vector3::x(),
                ticks: 4,
                major: 2,
                value_from: 0.0,
                value_to: 2.0,
                unit: "m",
                number_gap: 0.25,
            }
            .items(),
        );
        let notice = if self.time >= 2.0 * STAGE_SECONDS {
            "Both moves are complete. Press Reset to watch them again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Turn first: far end x", left_end.x, "m"),
                readout("Turn first: far end y", left_end.y, "m"),
                readout("Stretch first: far end x", right_end.x, "m"),
                readout("Stretch first: far end y", right_end.y, "m"),
                readout(
                    "Gap between the far ends",
                    (left_end - right_end).norm(),
                    "m",
                ),
                readout(
                    "Determinant, turn first",
                    turn_then_stretch.determinant(),
                    "",
                ),
                readout(
                    "Determinant, stretch first",
                    stretch_then_turn.determinant(),
                    "",
                ),
            ],
            scene,
            plots: Vec::new(),
            notice,
        }
    }
}
