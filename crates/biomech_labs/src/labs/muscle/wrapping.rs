//! A muscle path that must pass round the rounded end of a bone: the taut
//! string over a cylinder, beside the straight line that ignores the bone.

use biomech::multibody::Multibody;
use biomech::path::{MusclePath, PathPoint, PathState, PathWrap};
use biomech::wrap::{Obstacle, Sense};
use nalgebra::{DVector, Vector3};

use super::leverage_kit::{
    arrow, capsule, cord, disc, hinge, label, line, measured, model_error, plot, readout, series,
    sphere, stopped, trimmed, FIXED, MOVING,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

/// How fast Play flexes the elbow, in radians per second.
const FLEX_RATE: f64 = 20.0 * std::f64::consts::PI / 180.0;
/// The largest elbow angle the lab reaches, in degrees.
const LAST_ANGLE: f64 = 140.0;
/// Length of the drawn bones, in metres.
const UPPER_ARM: f64 = 0.30;
const FOREARM: f64 = 0.28;
/// Spacing of the plotted samples, in degrees.
const PLOT_STEP: f64 = 1.0;
/// The scene is a close-up of the elbow: the top of the view and the height
/// of its ruler, in metres from the hinge.
const VIEW_TOP: f64 = 0.09;
const RULER_HEIGHT: f64 = 0.08;

/// One muscle of the lab: where it attaches and which way it passes the elbow.
struct Layout {
    /// Origin on the upper arm, in metres from the elbow (x forward, y up).
    origin: [f64; 2],
    /// Insertion on the forearm, in the forearm's frame: with the elbow
    /// straight the frame lines up with the world.
    insertion: [f64; 2],
    sense: Sense,
    /// A published peak moment arm to compare with: elbow angle in degrees,
    /// moment arm in centimetres (Murray et al. 2002, Table 3).
    measured: [f64; 2],
    measured_label: &'static str,
}

/// The flexor of the chapter's worked example: origin 20 cm up the upper arm,
/// insertion 4.5 cm down the forearm, both on the bones' centre lines.
const FLEXOR: Layout = Layout {
    origin: [0.0, 0.20],
    insertion: [0.0, -0.045],
    sense: Sense::Negative,
    measured: [88.0, 4.7],
    measured_label: "measured peak of biceps",
};

/// An extensor like the triceps: origin on the back of the upper arm, and an
/// insertion on the hook of the ulna behind and just above the hinge, at the
/// place the Arm26 model puts it (2.2 cm behind, 1.0 cm above).
const EXTENSOR: Layout = Layout {
    origin: [-0.03, 0.20],
    insertion: [-0.022, 0.010],
    sense: Sense::Positive,
    measured: [44.0, -2.3],
    measured_label: "measured peak of triceps",
};

pub(crate) struct WrappingLab {
    panel: Panel,
    time: f64,
}

struct Model {
    skeleton: Multibody,
    wrapped: MusclePath,
    straight: MusclePath,
}

impl Model {
    fn state(path: &MusclePath, skeleton: &Multibody, angle: f64) -> Result<PathState, LabError> {
        path.state(skeleton, &DVector::from_element(1, angle))
            .map_err(model_error)
    }

    fn wrapped(&self, angle: f64) -> Result<PathState, LabError> {
        Self::state(&self.wrapped, &self.skeleton, angle)
    }

    fn straight(&self, angle: f64) -> Result<PathState, LabError> {
        Self::state(&self.straight, &self.skeleton, angle)
    }
}

fn first(values: &DVector<f64>) -> f64 {
    values.get(0).copied().unwrap_or(0.0)
}

/// The angle, in radians, of the arc of a circle about the origin between
/// the first and last points at which a path touches it.
fn arc_angle(state: &PathState) -> f64 {
    match state.points.as_slice() {
        [_, first, .., last, _] => first.cross(last).norm().atan2(first.dot(last)),
        _ => 0.0,
    }
}

impl WrappingLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .range(
                "angle",
                "Elbow angle θ",
                "°",
                (0.0, LAST_ANGLE, 1.0),
                10.0,
                true,
            )
            .range(
                "radius",
                "Radius of the cylinder",
                "cm",
                (0.5, 2.3, 0.1),
                1.5,
                true,
            )
            .choice(
                "muscle",
                "Muscle",
                &["flexor in front of the elbow", "extensor behind the elbow"],
                0,
            );
        Self { panel, time: 0.0 }
    }

    fn layout(&self) -> &'static Layout {
        if self.panel.get("muscle") >= 0.5 {
            &EXTENSOR
        } else {
            &FLEXOR
        }
    }

    fn radius(&self) -> f64 {
        self.panel.get("radius") / 100.0
    }

    fn angle(&self) -> f64 {
        (self.panel.get("angle").to_radians() + FLEX_RATE * self.time).min(LAST_ANGLE.to_radians())
    }

    fn model(&self) -> Result<Model, LabError> {
        let layout = self.layout();
        let points = vec![
            PathPoint {
                link: FIXED,
                location: Vector3::new(layout.origin[0], layout.origin[1], 0.0),
            },
            PathPoint {
                link: MOVING,
                location: Vector3::new(layout.insertion[0], layout.insertion[1], 0.0),
            },
        ];
        // The cylinder lies along the hinge axis and is fixed to the upper arm.
        let wrap = PathWrap {
            after_point: 0,
            link: FIXED,
            obstacle: Obstacle::Cylinder {
                point: Vector3::zeros(),
                axis: Vector3::z(),
                radius: self.radius(),
                sense: layout.sense,
            },
        };
        Ok(Model {
            skeleton: hinge(Vector3::z())?,
            wrapped: MusclePath::with_wraps(points.clone(), vec![wrap]).map_err(model_error)?,
            straight: MusclePath::new(points).map_err(model_error)?,
        })
    }

    /// Length of the taut path by the tangent, arc, tangent formula, in
    /// metres: the closed form the model is compared with.
    fn formula_length(&self, angle: f64) -> f64 {
        let layout = self.layout();
        let radius = self.radius();
        let (a, b) = (
            layout.origin[0].hypot(layout.origin[1]),
            layout.insertion[0].hypot(layout.insertion[1]),
        );
        let direction = |p: [f64; 2]| p[1].atan2(p[0]);
        // Angle at the hinge from the origin round to the insertion, taken
        // the way the muscle passes the joint.
        let turn = direction(layout.insertion) + angle - direction(layout.origin);
        let between = match layout.sense {
            Sense::Negative => -turn,
            _ => turn,
        }
        .rem_euclid(std::f64::consts::TAU);
        let arc = between - (radius / a).acos() - (radius / b).acos();
        if arc > 0.0 {
            (a * a - radius * radius).sqrt() + (b * b - radius * radius).sqrt() + radius * arc
        } else {
            (a * a + b * b - 2.0 * a * b * between.cos()).sqrt()
        }
    }

    fn build(&self) -> Result<Frame, LabError> {
        let model = self.model()?;
        let layout = self.layout();
        let angle = self.angle();
        let radius = self.radius();
        let (wrapped, straight) = (model.wrapped(angle)?, model.straight(angle)?);
        let arc = arc_angle(&wrapped);

        // Where the path and the cylinder part company (or first meet).
        let mut parting = f64::NAN;
        let mut touching = None;
        let (mut round, mut direct, mut lengths_round, mut lengths_direct, mut formula) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let samples = (LAST_ANGLE / PLOT_STEP).round() as u32;
        for i in 0..=samples {
            let degrees = PLOT_STEP * f64::from(i);
            let at = degrees.to_radians();
            let (on, off) = (model.wrapped(at)?, model.straight(at)?);
            let touches = on.points.len() > 2;
            if touching.is_some_and(|before| before != touches) && parting.is_nan() {
                // Narrow the change down between this sample and the one before.
                let (mut low, mut high) = (degrees - PLOT_STEP, degrees);
                for _ in 0..30 {
                    let middle = 0.5 * (low + high);
                    if (model.wrapped(middle.to_radians())?.points.len() > 2) == touches {
                        high = middle;
                    } else {
                        low = middle;
                    }
                }
                parting = 0.5 * (low + high);
            }
            touching = Some(touches);
            round.push([degrees, 100.0 * first(&on.moment_arms)]);
            direct.push([degrees, 100.0 * first(&off.moment_arms)]);
            lengths_round.push([degrees, 100.0 * on.length]);
            lengths_direct.push([degrees, 100.0 * off.length]);
            formula.push([degrees, 100.0 * self.formula_length(at)]);
        }
        let pulley = match layout.sense {
            Sense::Positive => -100.0 * radius,
            _ => 100.0 * radius,
        };

        let degrees = angle.to_degrees();
        let notice = if self.time > 0.0 && degrees >= LAST_ANGLE {
            "The elbow has reached 140°, the end of its range in this lab. Press Reset to \
             return to the chosen angle."
                .to_string()
        } else {
            String::new()
        };
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout("Elbow angle", degrees, "°"),
                readout(
                    "Round the cylinder: path length",
                    100.0 * wrapped.length,
                    "cm",
                ),
                readout(
                    "Round the cylinder: moment arm",
                    100.0 * first(&wrapped.moment_arms),
                    "cm",
                ),
                readout("Straight line: path length", 100.0 * straight.length, "cm"),
                readout(
                    "Straight line: moment arm",
                    100.0 * first(&straight.moment_arms),
                    "cm",
                ),
                readout("Arc on the cylinder: angle", arc.to_degrees(), "°"),
                readout("Arc on the cylinder: length", 100.0 * radius * arc, "cm"),
                readout(
                    "Elbow angle where path and cylinder part",
                    if parting.is_nan() { 0.0 } else { parting },
                    "°",
                ),
            ],
            scene: self.scene(&wrapped, &straight, angle),
            plots: vec![
                PlotData {
                    name: "moment-arm".into(),
                    series: vec![
                        series("round the cylinder", round, SeriesKind::Model),
                        series("straight line through the bone", direct, SeriesKind::Model),
                        series(
                            "the cylinder's radius",
                            vec![[0.0, pulley], [LAST_ANGLE, pulley]],
                            SeriesKind::Exact,
                        ),
                        measured(layout.measured_label, vec![layout.measured], "murray2002"),
                    ],
                    cursor: Some([degrees, 100.0 * first(&wrapped.moment_arms)]),
                },
                PlotData {
                    name: "length".into(),
                    series: vec![
                        series("round the cylinder", lengths_round, SeriesKind::Model),
                        series(
                            "straight line through the bone",
                            lengths_direct,
                            SeriesKind::Model,
                        ),
                        series(
                            "tangent + arc + tangent, by formula",
                            formula,
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: Some([degrees, 100.0 * wrapped.length]),
                },
            ],
            notice,
        })
    }

    fn scene(&self, wrapped: &PathState, straight: &PathState, angle: f64) -> Vec<Item> {
        let elbow = Vector3::zeros();
        let radius = self.radius();
        let layout = self.layout();
        let along = Vector3::new(angle.sin(), -angle.cos(), 0.0);
        // Across the forearm, on the side away from a muscle in front of it.
        let across = -Vector3::new(angle.cos(), angle.sin(), 0.0);
        // +1 when the muscle passes in front of the elbow, −1 when behind.
        let side = match layout.sense {
            Sense::Positive => -1.0,
            _ => 1.0,
        };
        let behind = Vector3::new(0.0, 0.0, -0.02);
        let front = Vector3::new(0.0, 0.0, 0.012);
        let mut scene = vec![
            capsule(
                &(Vector3::new(0.0, UPPER_ARM, 0.0) + behind),
                &(elbow + behind),
                0.004,
                Role::Bone,
            ),
            capsule(
                &(elbow + behind),
                &(along * FOREARM + behind),
                0.004,
                Role::Bone,
            ),
            disc(&elbow, radius, -0.004, Role::Bone),
            label(
                &Vector3::new(-side * 0.03, VIEW_TOP - 0.03, 0.0),
                "upper arm",
            ),
            label(&(along * 0.062 + across * (side * 0.016)), "forearm"),
            label(
                &Vector3::new(-side * 0.04, -0.004, 0.0),
                format!("cylinder, radius {} cm", trimmed(100.0 * radius, 1)),
            ),
            Item::Ruler {
                from: [-0.05, RULER_HEIGHT, 0.0],
                to: [0.07, RULER_HEIGHT, 0.0],
                ticks: 12,
                major: 5,
                value_from: -5.0,
                value_to: 7.0,
                unit: "cm".into(),
            },
        ];
        if angle > 1e-6 {
            scene.push(Item::Arc {
                center: [0.0; 3],
                start: [0.0, -1.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                angle,
                radius: 0.03,
                label: format!("θ = {}°", trimmed(angle.to_degrees(), 1)),
            });
        }
        // The straight line that ignores the bone, then the taut path.
        scene.push(line(&straight.points, Role::Force));
        let lifted: Vec<Vector3<f64>> = wrapped.points.iter().map(|p| p + front).collect();
        scene.extend(cord(&lifted, 0.0012, Role::Muscle));
        if let (Some(origin), Some(insertion)) = (lifted.first(), lifted.last()) {
            // The origin is above the top of the close-up view.
            scene.push(sphere(origin, 0.0025, Role::Tendon));
            scene.push(label(
                &Vector3::new(side * 0.04, VIEW_TOP - 0.03, 0.0),
                format!(
                    "to the origin, {} cm up",
                    trimmed(100.0 * layout.origin[1], 1)
                ),
            ));
            scene.push(sphere(insertion, 0.0025, Role::Tendon));
            let outward = if side > 0.0 {
                across
            } else {
                (insertion - front).normalize()
            };
            scene.push(label(&(insertion + outward * 0.02), "insertion"));
        }
        let arm = first(&wrapped.moment_arms);
        let text = format!("moment arm {} cm", trimmed(100.0 * arm, 2));
        match wrapped.points.as_slice() {
            // On the cylinder: the radius to a tangent point meets the path
            // at a right angle, so it is the moment arm.
            [_, touch, .., leave, _] => {
                scene.push(sphere(&(touch + front), 0.0016, Role::Accent));
                scene.push(sphere(&(leave + front), 0.0016, Role::Accent));
                scene.push(line(&[elbow + front, leave + front], Role::Guide));
                scene.push(arrow(
                    &(elbow + front),
                    &(touch + front),
                    Role::Accent,
                    text,
                ));
            }
            [from, to] => {
                if let Some(direction) = (to - from).try_normalize(1e-12) {
                    let foot = from + direction * (-from).dot(&direction);
                    if foot.norm() > 1e-6 {
                        scene.push(arrow(&(elbow + front), &(foot + front), Role::Accent, text));
                    }
                }
            }
            _ => {}
        }
        scene
    }
}

impl Lab for WrappingLab {
    fn describe(&self) -> Description {
        Description {
            name: "wrapping".into(),
            title: "A muscle path round the end of a bone".into(),
            summary: "The thick path is a taut string from origin to insertion that cannot \
                      enter the cylinder standing for the rounded end of the upper arm bone: it \
                      runs straight to the cylinder, round it, and straight on. The thin line \
                      is the straight path that ignores the bone. The view is close in on the \
                      elbow; both bones run on out of it. Press Play to flex the elbow. The cylinder is centred on the hinge and perfectly round, which a \
                      real bone end is not."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "moment-arm",
                    "Moment arm against elbow angle (flexing is positive)",
                    "elbow angle (°)",
                    "moment arm (cm)",
                ),
                plot(
                    "length",
                    "Path length against elbow angle",
                    "elbow angle (°)",
                    "path length (cm)",
                ),
            ],
            sources: vec![
                Source {
                    id: "garner2000-obstacle-set".into(),
                    used_for: "The muscle path as a frictionless band stretched over obstacles \
                               such as spheres and cylinders."
                        .into(),
                },
                Source {
                    id: "murray2002".into(),
                    used_for: "Measured peak moment arms of biceps and triceps and the elbow \
                               angles at which they occur (Table 3)."
                        .into(),
                },
                Source {
                    id: "arm26-osim".into(),
                    used_for: "Where the extensor attaches to the forearm, behind and above the \
                               hinge."
                        .into(),
                },
            ],
            camera: Camera {
                target: [0.012, 0.012, 0.0],
                extent: [0.156, 0.156],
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
        let remaining = (LAST_ANGLE - self.panel.get("angle")).to_radians() / FLEX_RATE;
        // Time always moves on a little, so that Step is seen to act even at the last angle.
        self.time = (self.time + seconds.max(0.0)).min(remaining.max(0.1));
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.build()
            .unwrap_or_else(|error| stopped(self.time, &error))
    }
}
