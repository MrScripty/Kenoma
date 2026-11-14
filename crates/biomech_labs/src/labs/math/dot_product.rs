//! How much of a pull acts along a chosen direction: the dot product.

use biomech::spatial::rotation_about;
use nalgebra::Vector3;

use super::{
    angle_between, arrow, label, line, number, readout, turning_axis, unit_or, world_axes, Scale,
};
use crate::labs::Panel;
use crate::view::{
    Camera, Description, Frame, Item, PlotData, PlotSpec, Role, Series, SeriesKind, Source,
};
use crate::{Lab, LabError};

/// How fast Play turns the direction arrow, in radians per second.
const TURN_RATE: f64 = std::f64::consts::FRAC_PI_6;
/// Seconds for one full turn at [`TURN_RATE`].
const FULL_TURN_SECONDS: f64 = 12.0;
/// How far each axis and the measuring ruler reach from the origin. Forces are
/// drawn at one metre of scene per newton.
const REACH: f64 = 6.0;
/// Distance from the line of `d` to the measuring ruler drawn beside it.
const MEASURE_GAP: f64 = 1.0;
/// Angle between plotted samples, in radians.
const PLOT_STEP: f64 = std::f64::consts::PI / 60.0;

pub(crate) struct DotProductLab {
    panel: Panel,
    time: f64,
}

impl DotProductLab {
    pub(crate) fn new() -> Self {
        let span = (-5.0, 5.0, 0.5);
        let panel = Panel::new()
            .range("fx", "F: x component", "N", span, 3.0, true)
            .range("fy", "F: y component", "N", span, 4.0, true)
            .range("fz", "F: z component", "N", span, 0.0, true)
            .range("dx", "d: x component", "", span, 4.0, true)
            .range("dy", "d: y component", "", span, 0.0, true)
            .range("dz", "d: z component", "", span, 0.0, true);
        Self { panel, time: 0.0 }
    }

    /// The pull and the direction arrow as the controls give them.
    fn arrows(&self) -> (Vector3<f64>, Vector3<f64>) {
        let get = |name| self.panel.get(name);
        (
            Vector3::new(get("fx"), get("fy"), get("fz")),
            Vector3::new(get("dx"), get("dy"), get("dz")),
        )
    }

    /// The direction arrow after it has been turned by `turned` radians away
    /// from the pull, in the plane the two arrows share.
    fn direction_after(&self, turned: f64) -> Vector3<f64> {
        let (pull, start) = self.arrows();
        rotation_about(&turning_axis(&pull, &start), turned) * start
    }

    /// The part of the pull that lies along the direction arrow turned by `turned`.
    fn part_after(&self, turned: f64) -> f64 {
        let (pull, _) = self.arrows();
        pull.dot(&unit_or(&self.direction_after(turned), Vector3::zeros()))
    }
}

impl Lab for DotProductLab {
    fn describe(&self) -> Description {
        Description {
            name: "dot-product".into(),
            title: "How much of a pull acts along a bone".into(),
            summary: "A pull F acts at the origin and arrow d points along a bone. The dot \
                      product gives the part of F that lies along d, drawn on the ruler beside \
                      d. Press Play and d turns steadily through a full circle. Only the \
                      direction of d matters for that part; the bone itself is not modelled."
                .into(),
            controls: self.panel.controls(),
            plots: vec![PlotSpec {
                name: "part".into(),
                title: "Part of F along d as d turns".into(),
                x_label: "angle from F round to d (°)".into(),
                y_label: "part of F along d (N)".into(),
            }],
            sources: vec![Source {
                id: "strang-herman-calculus-3".into(),
                used_for: "The dot product by components, its link to the angle between two \
                           arrows, and the projection of one arrow on another (section 2.3)."
                    .into(),
            }],
            camera: Camera {
                target: [0.0, 0.0, 0.0],
                extent: [14.5, 13.5],
                azimuth: 24.0,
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
        self.time = (self.time + seconds.max(0.0)).min(FULL_TURN_SECONDS);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let (pull, start) = self.arrows();
        let turned = TURN_RATE * self.time;
        let direction = self.direction_after(turned);
        let along = unit_or(&direction, Vector3::zeros());
        let part = pull.dot(&along);
        let angle = angle_between(&pull, &direction);
        let origin = Vector3::zeros();
        let foot = along * part;

        let mut scene = world_axes(REACH, 1.0, "");
        scene.push(arrow(
            &origin,
            &pull,
            Role::Force,
            format!("pull F: {} N", number(pull.norm())),
        ));
        scene.push(arrow(&origin, &direction, Role::Bone, "bone direction d"));
        if direction.norm() > 1e-9 {
            // The ruler lies beside the line of d, on the side away from the pull.
            let axis = turning_axis(&direction, &pull);
            let away = unit_or(&(foot - pull), along.cross(&axis));
            let base = away * MEASURE_GAP;
            scene.push(line(&[along * -REACH, along * REACH], Role::Guide));
            scene.extend(
                Scale {
                    from: base - along * REACH,
                    to: base + along * REACH,
                    across: away,
                    ticks: 12,
                    major: 2,
                    value_from: -REACH,
                    value_to: REACH,
                    unit: "N",
                    number_gap: 0.8,
                }
                .items(),
            );
            // Lines dropped square onto the ruler from both ends of the pull.
            scene.push(line(&[origin, base], Role::Guide));
            scene.push(line(&[pull, foot, foot + base], Role::Guide));
            let corner = 0.3;
            let inward = along * -corner * part.signum();
            scene.push(line(
                &[
                    foot - away * corner,
                    foot - away * corner + inward,
                    foot + inward,
                ],
                Role::Guide,
            ));
            scene.push(arrow(
                &base,
                &(base + foot),
                Role::Accent,
                format!("part of F along d: {} N", number(part)),
            ));
            if angle > 1e-6 && pull.norm() > 1e-9 {
                scene.push(Item::Arc {
                    center: [0.0; 3],
                    start: [along.x, along.y, along.z],
                    axis: [axis.x, axis.y, axis.z],
                    angle,
                    radius: 1.3,
                    label: format!("{}°", number(angle.to_degrees())),
                });
            }
        } else {
            scene.push(label(
                &Vector3::new(0.0, -1.0, 0.0),
                "d has no length, so it has no direction",
            ));
        }

        let start_angle = angle_between(&pull, &start);
        let exact = (0..=120)
            .map(|i| {
                let theta = start_angle + PLOT_STEP * f64::from(i);
                [theta.to_degrees(), pull.norm() * theta.cos()]
            })
            .collect();
        let mut swept: Vec<[f64; 2]> = (0..)
            .map(|i| PLOT_STEP * f64::from(i))
            .take_while(|&sample| sample < turned)
            .chain([turned])
            .map(|sample| [(start_angle + sample).to_degrees(), self.part_after(sample)])
            .collect();
        if start.norm() < 1e-9 {
            swept.clear();
        }
        let notice = if self.time >= FULL_TURN_SECONDS {
            "The bone direction d has made a full turn. Press Reset to turn it again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Dot product F · d", pull.dot(&direction), "N"),
                readout("Length of F", pull.norm(), "N"),
                readout("Length of d", direction.norm(), ""),
                readout("Angle between F and d", angle.to_degrees(), "°"),
                readout("Part of F along d", part, "N"),
            ],
            scene,
            plots: vec![PlotData {
                name: "part".into(),
                series: vec![
                    Series {
                        label: "length of F × cosine of the angle".into(),
                        points: exact,
                        kind: SeriesKind::Exact,
                        source: None,
                    },
                    Series {
                        label: "from components: F · d ÷ length of d".into(),
                        points: swept,
                        kind: SeriesKind::Model,
                        source: None,
                    },
                ],
                cursor: Some([(start_angle + turned).to_degrees(), part]),
            }],
            notice,
        }
    }
}
