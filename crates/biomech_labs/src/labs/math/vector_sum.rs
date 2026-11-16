//! Two arrows placed tip to tail, and the single arrow that replaces them.

use nalgebra::Vector3;

use super::{arrow, beside, label, number, readout, sphere, unit_or, world_axes, LabelRoom};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Role, Source};
use crate::{Lab, LabError};

/// Seconds the marker takes to travel along each arrow.
const LEG_SECONDS: f64 = 1.5;
/// How far each axis reaches from the origin, in metres.
const REACH: f64 = 0.6;
/// Room kept around the label of an arrow or a joint.
const ROOM: LabelRoom = LabelRoom {
    gap: 0.055,
    half_width: 0.12,
};
const JOINT_RADIUS: f64 = 0.014;

pub(crate) struct VectorSumLab {
    panel: Panel,
    time: f64,
}

impl VectorSumLab {
    pub(crate) fn new() -> Self {
        let span = (-0.3, 0.3, 0.05);
        let panel = Panel::new()
            .range("ax", "a: x component", "m", span, 0.1, false)
            .range("ay", "a: y component (up)", "m", span, -0.3, false)
            .range("az", "a: z component", "m", span, 0.0, false)
            .range("bx", "b: x component", "m", span, 0.3, false)
            .range("by", "b: y component (up)", "m", span, 0.0, false)
            .range("bz", "b: z component", "m", span, 0.0, false);
        Self { panel, time: 0.0 }
    }

    fn arrows(&self) -> (Vector3<f64>, Vector3<f64>) {
        let get = |name| self.panel.get(name);
        (
            Vector3::new(get("ax"), get("ay"), get("az")),
            Vector3::new(get("bx"), get("by"), get("bz")),
        )
    }

    /// Where the marker is: it follows `a` from the shoulder, then `b` from the elbow.
    fn marker(&self) -> Vector3<f64> {
        let (a, b) = self.arrows();
        if self.time <= LEG_SECONDS {
            a * (self.time / LEG_SECONDS)
        } else {
            a + b * ((self.time - LEG_SECONDS) / LEG_SECONDS).min(1.0)
        }
    }
}

impl Lab for VectorSumLab {
    fn describe(&self) -> Description {
        Description {
            name: "vector-sum".into(),
            title: "Adding two arrows".into(),
            summary: "Arrow a runs from the shoulder to the elbow and arrow b from the elbow to \
                      the wrist. Their sum a + b runs straight from the shoulder to the wrist. \
                      Press Play and a marker follows a, then b, and arrives at the tip of a + b. \
                      The arrows are displacements only: nothing here has mass or is pushed by a \
                      force."
                .into(),
            controls: self.panel.controls(),
            plots: Vec::new(),
            sources: vec![Source {
                id: "hartman-apex-calculus".into(),
                used_for: "Adding arrows component by component, and the length of an arrow in \
                           three dimensions (sections 10.1 and 10.2)."
                    .into(),
            }],
            camera: Camera {
                target: [0.0, 0.0, 0.0],
                extent: [1.3, 1.3],
                azimuth: 30.0,
                elevation: 14.0,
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
        self.time = (self.time + seconds.max(0.0)).min(2.0 * LEG_SECONDS);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let (a, b) = self.arrows();
        let sum = a + b;
        let origin = Vector3::zeros();
        let marker = self.marker();
        // An arrow of zero length has no direction; its unit arrow is reported as zero.
        let direction = unit_or(&sum, Vector3::zeros());
        // Joint names sit outside the triangle the three arrows form.
        let middle = (a + sum) / 3.0;
        let outside = |joint: &Vector3<f64>, fallback: Vector3<f64>| {
            let push = unit_or(&(joint - middle), fallback);
            joint + push * (0.6 * ROOM.along(&push))
        };

        let mut scene = world_axes(REACH, 0.1, "m");
        scene.extend([
            arrow(&origin, &a, Role::Load, ""),
            arrow(&a, &sum, Role::Load, ""),
            arrow(&origin, &sum, Role::Accent, ""),
            sphere(&origin, JOINT_RADIUS, Role::Bone),
            sphere(&a, JOINT_RADIUS, Role::Bone),
            sphere(&sum, JOINT_RADIUS, Role::Bone),
            label(&outside(&origin, Vector3::y()), "shoulder"),
            label(&outside(&a, -Vector3::y()), "elbow"),
            label(&outside(&sum, Vector3::x()), "wrist"),
            label(
                &beside(&origin, &a, &sum, ROOM),
                format!("a: {} m", number(a.norm())),
            ),
            label(
                &beside(&a, &sum, &origin, ROOM),
                format!("b: {} m", number(b.norm())),
            ),
            label(
                &beside(&origin, &sum, &a, ROOM),
                format!("a + b: {} m", number(sum.norm())),
            ),
            sphere(&marker, 0.022, Role::Velocity),
            // The marker's name sits inside the triangle, clear of the arrow labels.
            label(
                &(marker + unit_or(&(middle - marker), Vector3::x()) * (0.8 * ROOM.gap + 0.03)),
                "marker",
            ),
        ]);
        let notice = if self.time >= 2.0 * LEG_SECONDS {
            "The marker followed a, then b, and stands at the tip of a + b. Press Reset to send \
             it round again."
                .to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("a + b: x component", sum.x, "m"),
                readout("a + b: y component", sum.y, "m"),
                readout("a + b: z component", sum.z, "m"),
                readout("Length of a", a.norm(), "m"),
                readout("Length of b", b.norm(), "m"),
                readout("Length of a + b", sum.norm(), "m"),
                readout("Direction of a + b: x", direction.x, ""),
                readout("Direction of a + b: y", direction.y, ""),
                readout("Direction of a + b: z", direction.z, ""),
                readout("Marker: distance from the shoulder", marker.norm(), "m"),
            ],
            scene,
            plots: Vec::new(),
            notice,
        }
    }
}
