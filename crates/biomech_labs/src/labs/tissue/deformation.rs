//! A block stretched, sheared and turned by a deformation gradient, with one
//! arrow drawn in the material and the volume ratio read from the bricks.

use biomech::tissue::solid::Material;
use nalgebra::{Matrix3, Vector3};

use super::block::{model_error, plate, point, Block};
use super::{
    arrow, block_size, label, readout, ruler_mm, source, upright_ruler_mm, BRICKS,
    MUSCLE_BULK_MODULUS, MUSCLE_SHEAR_MODULUS, SIDE,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, Role};
use crate::{Lab, LabError};

/// Seconds Play takes to carry the block from its rest shape to the shape set.
const MOVE_SECONDS: f64 = 2.0;
/// Where the material arrow starts on the front face of the block at rest, in metres.
const ARROW_START: [f64; 2] = [0.005, -0.0075];
/// The view in a view as wide as the book's.
const WIDE_VIEW: Camera = Camera {
    target: [0.024, 0.01, 0.0],
    extent: [0.112, 0.118],
    azimuth: 18.0,
    elevation: 14.0,
};
/// A view narrower than this many pixels, as on a phone, gets the narrow
/// layout. Labels are as many pixels high in a view of any size, so in a
/// view some 260 to 390 pixels wide the wide layout's numbers run into one
/// another and its lines of text are wider than the view.
const NARROW_VIEW_PIXELS: f64 = 400.0;
/// The narrow layout's view: as wide, and taller, with room below the
/// block for four short lines of text in place of the two long ones and
/// the label at the purple arrow's tip.
const NARROW_VIEW: Camera = Camera {
    target: [0.018, -0.003, 0.0],
    extent: [0.124, 0.177],
    azimuth: 18.0,
    elevation: 14.0,
};
/// In the narrow layout: where the lines of text are centred across, the
/// height of the first, and from one line to the next, in metres; about 21
/// pixels in the narrowest view.
const NARROW_LINES_MIDDLE: f64 = 0.021;
const NARROW_FIRST_LINE: f64 = -0.045;
const NARROW_LINE_SPACING: f64 = 0.0105;

/// A ruler with its numbers written without their unit.
fn unitless(ruler: Item) -> Item {
    match ruler {
        Item::Ruler {
            from,
            to,
            ticks,
            major,
            value_from,
            value_to,
            ..
        } => Item::Ruler {
            from,
            to,
            ticks,
            major,
            value_from,
            value_to,
            unit: String::new(),
        },
        other => other,
    }
}

pub(crate) struct DeformationLab {
    panel: Panel,
    time: f64,
    block: Block,
    /// Whether the view is narrower than [`NARROW_VIEW_PIXELS`].
    narrow: bool,
}

impl DeformationLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "along",
                "Stretch ratio along the length",
                "",
                (0.5, 1.6, 0.05),
                1.3,
                false,
            )
            .range(
                "across",
                "Stretch ratio across",
                "",
                (0.6, 1.4, 0.05),
                0.9,
                false,
            )
            .range(
                "shear",
                "Shear: slide along the length per unit of height",
                "",
                (-0.5, 0.5, 0.05),
                0.0,
                false,
            )
            .range(
                "turn",
                "Turn of the whole block",
                "°",
                (0.0, 60.0, 5.0),
                0.0,
                false,
            )
            .range(
                "arrow-along",
                "Arrow: part along the length",
                "mm",
                (5.0, 30.0, 1.0),
                20.0,
                false,
            )
            .range(
                "arrow-up",
                "Arrow: part across",
                "mm",
                (0.0, 15.0, 1.0),
                15.0,
                false,
            );
        // The block only has to carry a shape here; its stiffness is not used.
        let material = Material {
            shear_modulus: MUSCLE_SHEAR_MODULUS,
            bulk_modulus: MUSCLE_BULK_MODULUS,
            fibre_law: None,
        };
        let block = Block::new(block_size(), BRICKS, material, Vector3::x())?;
        Ok(Self {
            panel,
            time: 0.0,
            block,
            narrow: false,
        })
    }

    /// How far the block has moved toward the shape set, from 0 to 1. At rest
    /// the lab shows the finished move.
    fn progress(&self) -> f64 {
        if self.time == 0.0 {
            1.0
        } else {
            (self.time / MOVE_SECONDS).min(1.0)
        }
    }

    /// The deformation gradient when the move is the share `progress` done:
    /// stretch, then shear, then turn about the z axis.
    fn gradient(&self, progress: f64) -> Matrix3<f64> {
        let ease = |rest: f64, name: &str| rest + progress * (self.panel.get(name) - rest);
        let (along, across) = (ease(1.0, "along"), ease(1.0, "across"));
        let shear = ease(0.0, "shear");
        let (sin, cos) = ease(0.0, "turn").to_radians().sin_cos();
        let stretch = Matrix3::from_diagonal(&Vector3::new(along, across, across));
        let slide = Matrix3::new(1.0, shear, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0);
        let turn = Matrix3::new(cos, -sin, 0.0, sin, cos, 0.0, 0.0, 0.0, 1.0);
        turn * slide * stretch
    }

    /// The material arrow at rest, in metres.
    fn arrow(&self) -> Vector3<f64> {
        Vector3::new(
            0.001 * self.panel.get("arrow-along"),
            0.001 * self.panel.get("arrow-up"),
            0.0,
        )
    }
}

impl Lab for DeformationLab {
    fn describe(&self) -> Description {
        Description {
            name: "deformation-gradient".into(),
            title: "A deformation gradient carries an arrow".into(),
            summary: "A block of soft tissue, 40 mm long and 20 mm square, is stretched along \
                      its length, thinned or thickened across it, sheared and turned as a \
                      whole. The thin outline is the block at rest. The grey arrow is drawn \
                      in the material at rest; the purple arrow is the same line of material \
                      afterwards. The block has no stiffness here: the lab moves its corners \
                      and measures the result, and every part of the block is deformed \
                      alike."
                .into(),
            controls: self.panel.controls(),
            plots: Vec::new(),
            sources: vec![source(
                "bower-solids",
                "The deformation gradient as the matrix that carries a small line of \
                 material to its new place (section 2.2.4) and its determinant as the \
                 ratio of new volume to old (section 2.2.6).",
            )],
            camera: WIDE_VIEW,
            frame_seconds: 1.0 / 60.0,
        }
    }

    /// The lab's own view: as wide as the book's, or narrow.
    fn view(&self) -> Option<Camera> {
        Some(if self.narrow { NARROW_VIEW } else { WIDE_VIEW })
    }

    fn set_view_width(&mut self, pixels: f64) {
        self.narrow = pixels < NARROW_VIEW_PIXELS;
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
        let gradient = self.gradient(self.progress());
        let x: Vec<Vector3<f64>> = self
            .block
            .solid
            .reference()
            .iter()
            .map(|p| gradient * p)
            .collect();
        // The simulator's own measure of the change of volume, brick by brick.
        let measured = self
            .block
            .solid
            .assemble(&x, &[], None)
            .map_err(model_error)
            .map(|state| state.total_volume_ratio);
        let determinant = gradient.determinant();
        let rest_volume = self.block.solid.reference_volume();

        let front = 0.5 * SIDE;
        let start = Vector3::new(ARROW_START[0], ARROW_START[1], front);
        let before = self.arrow();
        let after = gradient * before;
        let stretch = after.norm() / before.norm();
        // Drawn just in front of the face so the surface does not hide them.
        let lift = Vector3::new(0.0, 0.0, 0.0012);
        let mm = |v: &Vector3<f64>| format!("({:.1}, {:.1}) mm", 1000.0 * v.x, 1000.0 * v.y);
        let (length_before, length_after) = (1000.0 * before.norm(), 1000.0 * after.norm());
        let volume = 1.0e6 * rest_volume * determinant;

        let mut scene = vec![self.block.mesh(&x, Role::Muscle)];
        scene.extend(self.block.brick_lines(&x, Role::Guide));
        scene.extend(self.block.outline(|p| *p, Role::Reference));
        scene.push(label([0.044, 0.014, -front], "at rest"));
        scene.push(plate(0.0, -1.0, 0.0015, [0.004, 0.004], Role::Bone));
        scene.extend([
            arrow(
                point(&(start + lift)),
                point(&(start + before + lift)),
                Role::Guide,
                String::new(),
            ),
            // In the narrow layout the purple arrow's numbers are in the
            // lines of text below the block, where they cover nothing.
            arrow(
                point(&(gradient * start + gradient * lift)),
                point(&(gradient * (start + before) + gradient * lift)),
                Role::Accent,
                if self.narrow {
                    String::new()
                } else {
                    format!("now {}, {length_after:.2} mm long", mm(&after))
                },
            ),
        ]);
        if self.narrow {
            // A number every 20 mm on both rulers, without its unit, which
            // is written once by each ruler: in so narrow a view numbers
            // with the unit run into one another.
            scene.push(unitless(ruler_mm(-0.01, 0.07, -0.02, front, 0.005, 4)));
            scene.push(label([0.03, -0.0335, front], "mm"));
            scene.push(unitless(upright_ruler_mm(
                -0.026, -0.01, 0.06, front, 0.005, 4,
            )));
            scene.push(label([-0.026, 0.067, front], "mm"));
            let lines = [
                format!("grey arrow, at rest: {}", mm(&before)),
                format!("purple arrow, now: {}", mm(&after)),
                format!("lengths: {length_before:.2} mm, now {length_after:.2} mm"),
                format!("volume {volume:.2} cm³, {determinant:.4} times at rest"),
            ];
            for (row, text) in lines.into_iter().enumerate() {
                let height = NARROW_FIRST_LINE - NARROW_LINE_SPACING * row as f64;
                scene.push(label([NARROW_LINES_MIDDLE, height, front], text));
            }
        } else {
            scene.push(label(
                [0.03, -0.036, front],
                format!(
                    "grey arrow, at rest: {}, {length_before:.2} mm long",
                    mm(&before)
                ),
            ));
            // A number every 20 mm: seen from the lab's slant, numbers every
            // 10 mm run into one another in the book's view.
            scene.push(ruler_mm(-0.01, 0.07, -0.02, front, 0.005, 4));
            scene.push(upright_ruler_mm(-0.026, -0.01, 0.06, front, 0.005, 2));
            scene.push(label(
                [0.03, -0.043, front],
                format!("volume {volume:.2} cm³, {determinant:.4} times the volume at rest"),
            ));
        }
        let notice = match &measured {
            Err(error) => error.to_string(),
            Ok(_) if self.time >= MOVE_SECONDS => {
                "The move is complete. Press Reset to watch it again.".to_string()
            }
            Ok(_) => String::new(),
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("F: row 1, column 1", gradient[(0, 0)], ""),
                readout("F: row 1, column 2", gradient[(0, 1)], ""),
                readout("F: row 2, column 1", gradient[(1, 0)], ""),
                readout("F: row 2, column 2", gradient[(1, 1)], ""),
                readout("F: row 3, column 3", gradient[(2, 2)], ""),
                readout("Volume ratio: determinant of F", determinant, ""),
                readout(
                    "Volume ratio measured on the bricks",
                    measured.unwrap_or(f64::NAN),
                    "",
                ),
                readout("Volume at rest", 1.0e6 * rest_volume, "cm³"),
                readout("Volume now", 1.0e6 * rest_volume * determinant, "cm³"),
                readout("Arrow at rest: length", 1000.0 * before.norm(), "mm"),
                readout("Arrow now: part along x", 1000.0 * after.x, "mm"),
                readout("Arrow now: part along y", 1000.0 * after.y, "mm"),
                readout("Arrow now: length", 1000.0 * after.norm(), "mm"),
                readout("Stretch ratio along the arrow", stretch, ""),
            ],
            scene: scene.into_iter().collect::<Vec<Item>>(),
            plots: Vec::new(),
            notice,
        }
    }
}
