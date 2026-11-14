//! Holding a weight in the hand: the elbow torque that balances the torque of the weight.

use biomech::multibody::Multibody;
use biomech::spatial::{force_at_point, rotation_about};
use nalgebra::Vector3;

use super::{
    failed_frame, hanging_weight, label, model_error, moment, plot_spec, point, readout,
    right_angle_mark, scalar, series, sweep, Curve, ROD_LENGTH, WEIGHT_MASS,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

/// Largest elbow angle of the experiment, in degrees.
const LAST_ANGLE: f64 = 150.0;
/// How fast the forearm is raised while the lab plays, in degrees per second.
const CURL_RATE: f64 = 15.0;
/// Display length of the weight arrow, in metres per newton.
const WEIGHT_SCALE: f64 = 0.005;
/// Angle swept by a curved torque arrow, in degrees per newton metre.
const TORQUE_SWEEP: f64 = 5.0;
/// Height of the ruler below the elbow, in metres.
const RULER_HEIGHT: f64 = -0.63;

pub(crate) struct HoldingLab {
    panel: Panel,
    model: Multibody,
    time: f64,
    /// Elbow angle in degrees: 0 with the forearm hanging straight down, 90 with it horizontal.
    angle: f64,
}

/// The forces and torques on the forearm at one elbow angle.
struct Balance {
    hand: Vector3<f64>,
    /// Force of gravity on the held mass, in newtons.
    weight: Vector3<f64>,
    /// Perpendicular distance from the elbow to the weight's line of action, in metres.
    lever_arm: f64,
    /// Torque of the weight about the elbow, in newton metres (z component).
    weight_torque: f64,
    /// Torque the elbow must supply for the forearm not to accelerate, in newton metres.
    elbow_torque: f64,
}

/// A torque about the elbow drawn in the plane of the picture: an arc of
/// `radius` about the elbow that starts `start` degrees counter-clockwise
/// from +x and sweeps the way the torque turns, ending in an arrowhead.
/// Returns the drawing and the position of the arrowhead.
fn curved_torque_arrow(
    torque: f64,
    radius: f64,
    start: f64,
    role: Role,
) -> (Vec<Item>, Vector3<f64>) {
    let sweep = (TORQUE_SWEEP * torque).to_radians();
    let at = |fraction: f64| {
        rotation_about(&Vector3::z(), start.to_radians() + sweep * fraction)
            * Vector3::new(radius, 0.0, 0.0)
    };
    let steps = (sweep.abs() / 0.06).ceil().max(1.0) as u32;
    let arc: Vec<[f64; 3]> = (0..=steps)
        .map(|step| point(&at(f64::from(step) / f64::from(steps))))
        .collect();
    let tip = at(1.0);
    // Unit vectors at the tip: outward from the elbow, and along the way the torque turns.
    let outward = tip / radius;
    let onward = Vector3::z().cross(&outward) * sweep.signum();
    let barb = |side: f64| point(&(tip - onward * 0.03 + outward * (0.014 * side)));
    let items = vec![
        Item::Line { points: arc, role },
        Item::Line {
            points: vec![barb(1.0), point(&tip), barb(-1.0)],
            role,
        },
    ];
    (items, tip)
}

impl HoldingLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .range(
                "angle",
                "Elbow angle at the start",
                "°",
                (0.0, LAST_ANGLE, 5.0),
                90.0,
                true,
            )
            .range(
                "mass",
                "Mass in the hand",
                "kg",
                (0.5, 5.0, 0.5),
                WEIGHT_MASS,
                true,
            );
        Ok(Self {
            model: hanging_weight(panel.get("mass"), ROD_LENGTH)?,
            angle: panel.get("angle"),
            panel,
            time: 0.0,
        })
    }

    fn balance(&self, degrees: f64) -> Result<Balance, LabError> {
        let q = scalar(degrees.to_radians());
        let hand = self
            .model
            .kinematics(&q)
            .and_then(|kinematics| kinematics.point(0, &Vector3::new(0.0, -ROD_LENGTH, 0.0)))
            .map_err(model_error)?;
        let gravity = self.model.gravity();
        let weight = gravity * self.panel.get("mass");
        // With the forearm still, the joint torque that gives zero acceleration.
        let elbow_torque = self
            .model
            .inverse_dynamics(&q, &scalar(0.0), &scalar(0.0), &[])
            .map_err(model_error)?[0];
        Ok(Balance {
            hand,
            weight,
            lever_arm: moment(&force_at_point(&gravity.normalize(), &hand)).norm(),
            weight_torque: moment(&force_at_point(&weight, &hand)).z,
            elbow_torque,
        })
    }

    /// Elbow torque against elbow angle over the whole range: from the model, and from the formula.
    fn curves(&self) -> Result<(Curve, Curve), LabError> {
        let weight = self.panel.get("mass") * self.model.gravity().norm();
        let mut model = Vec::new();
        let mut formula = Vec::new();
        for step in 0..=30 {
            let degrees = 5.0 * f64::from(step);
            model.push([degrees, self.balance(degrees)?.elbow_torque]);
            formula.push([degrees, weight * ROD_LENGTH * degrees.to_radians().sin()]);
        }
        Ok((model, formula))
    }

    fn scene(&self, balance: &Balance) -> Vec<Item> {
        let hand = balance.hand;
        let mass = self.panel.get("mass");
        let weight = balance.weight.norm();
        let weight_tip = hand + balance.weight * WEIGHT_SCALE;
        let mut scene = vec![
            Item::Capsule {
                from: [0.0, 0.30, 0.0],
                to: [0.0, 0.0, 0.0],
                radius: 0.012,
                role: Role::Reference,
            },
            label([0.0, 0.335, 0.0], "upper arm, held still"),
            // Straight down from the elbow: the zero of the angle and of the ruler.
            Item::Line {
                points: vec![[0.0, 0.0, 0.0], [0.0, RULER_HEIGHT, 0.0]],
                role: Role::Guide,
            },
            Item::Line {
                points: vec![[hand.x, hand.y + 0.08, 0.0], [hand.x, RULER_HEIGHT, 0.0]],
                role: Role::Guide,
            },
            label([hand.x + 0.1, RULER_HEIGHT + 0.035, 0.0], "line of action"),
            Item::Ruler {
                from: [0.0, RULER_HEIGHT, 0.0],
                to: [0.4, RULER_HEIGHT, 0.0],
                ticks: 8,
                major: 2,
                value_from: 0.0,
                value_to: 0.4,
                unit: "m".into(),
            },
            Item::Capsule {
                from: [0.0, 0.0, 0.0],
                to: point(&hand),
                radius: 0.009,
                role: Role::Bone,
            },
            Item::Sphere {
                center: point(&hand),
                radius: 0.03 * (mass / WEIGHT_MASS).cbrt(),
                role: Role::Load,
            },
            label(
                [hand.x + 0.09, hand.y + 0.035, 0.0],
                format!("{mass:.1} kg"),
            ),
            Item::Arrow {
                from: point(&hand),
                to: point(&weight_tip),
                role: Role::Force,
                label: String::new(),
            },
            label(
                [hand.x + 0.13, 0.5 * (hand.y + weight_tip.y), 0.0],
                format!("weight {weight:.1} N"),
            ),
            Item::Sphere {
                center: [0.0, 0.0, 0.0],
                radius: 0.016,
                role: Role::Guide,
            },
            label([-0.05, -0.055, 0.0], "elbow"),
            Item::Arc {
                center: [0.0, 0.0, 0.0],
                start: [0.0, -1.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                angle: self.angle.to_radians(),
                radius: 0.09,
                label: format!("{:.0}°", self.angle),
            },
        ];
        if balance.lever_arm > 1e-6 {
            // The perpendicular from the elbow to the weight's vertical line of
            // action is horizontal. It is drawn just in front of the forearm so
            // that it stays visible when the forearm itself is horizontal.
            let foot = Vector3::new(hand.x, 0.0, 0.0);
            let front = Vector3::new(0.0, 0.0, 0.012);
            scene.push(Item::Capsule {
                from: point(&front),
                to: point(&(foot + front)),
                radius: 0.003,
                role: Role::Accent,
            });
            scene.push(right_angle_mark(
                &foot,
                &Vector3::new(-hand.x.signum(), 0.0, 0.0),
                &Vector3::new(0.0, if hand.y > 0.0 { 1.0 } else { -1.0 }, 0.0),
                0.018,
            ));
            scene.push(label(
                [(0.5 * hand.x).max(0.13), -0.035, 0.012],
                format!("lever arm {:.3} m", balance.lever_arm),
            ));
        }
        // The two torques about the elbow, each drawn the way it turns: the
        // weight's clockwise, the elbow's counter-clockwise. In balance the
        // two arrows sweep equal angles.
        if balance.weight_torque.abs() > 1e-9 {
            let (arrow, tip) = curved_torque_arrow(balance.weight_torque, 0.19, 185.0, Role::Load);
            scene.extend(arrow);
            scene.push(label(
                [(tip.x - 0.1).clamp(-0.31, -0.27), tip.y + 0.05, 0.0],
                format!("torque of the weight {:+.2} N·m", balance.weight_torque),
            ));
        }
        if balance.elbow_torque.abs() > 1e-9 {
            let (arrow, tip) = curved_torque_arrow(balance.elbow_torque, 0.14, 175.0, Role::Muscle);
            scene.extend(arrow);
            scene.push(label(
                [(tip.x - 0.1).clamp(-0.31, -0.27), tip.y - 0.1, 0.0],
                format!("elbow torque {:+.2} N·m", balance.elbow_torque),
            ));
        }
        scene
    }

    fn try_frame(&self) -> Result<Frame, LabError> {
        let balance = self.balance(self.angle)?;
        let (model, formula) = self.curves()?;
        let notice = if self.angle >= LAST_ANGLE {
            "The forearm has reached 150°. Press Reset to return to the starting angle."
        } else {
            ""
        };
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout("Elbow angle", self.angle, "°"),
                readout("Weight of the mass", balance.weight.norm(), "N"),
                readout("Lever arm of the weight", balance.lever_arm, "m"),
                readout(
                    "Torque of the weight about the elbow",
                    balance.weight_torque,
                    "N·m",
                ),
                readout(
                    "Elbow torque needed to hold it",
                    balance.elbow_torque,
                    "N·m",
                ),
            ],
            scene: self.scene(&balance),
            plots: vec![PlotData {
                name: "holding".into(),
                series: vec![
                    series("elbow torque from the model", model, SeriesKind::Model),
                    series(
                        "weight × forearm length × sin(angle)",
                        formula,
                        SeriesKind::Exact,
                    ),
                ],
                cursor: Some([self.angle, balance.elbow_torque]),
            }],
            notice: notice.into(),
        })
    }
}

impl Lab for HoldingLab {
    fn describe(&self) -> Description {
        Description {
            name: "holding".into(),
            title: "Holding a weight in the hand".into(),
            summary: "A light forearm 0.35 m long, hinged at the elbow, with a weight in the \
                      hand, seen from the side. The elbow supplies exactly the torque that \
                      balances the weight, so the forearm stays still; while the lab plays it \
                      is raised slowly and steadily. The curved arrows show which way each \
                      torque turns the forearm. The forearm's own weight and the muscles that \
                      produce the elbow torque are left out."
                .into(),
            controls: self.panel.controls(),
            plots: vec![plot_spec(
                "holding",
                "Elbow torque needed at each elbow angle",
                "elbow angle (°)",
                "elbow torque (N·m)",
            )],
            sources: vec![
                Source {
                    id: "dourmashkin-rotational-dynamics".into(),
                    used_for: "Torque of a force about a point, and its sign.".into(),
                },
                Source {
                    id: "nist-standard-gravity".into(),
                    used_for: "Acceleration of free fall, rounded to 9.81 m/s².".into(),
                },
            ],
            camera: Camera {
                target: [0.05, -0.155, 0.0],
                extent: [0.95, 1.09],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        let restarts = self.panel.set(control, value)?;
        if control == "mass" {
            self.model = hanging_weight(self.panel.get("mass"), ROD_LENGTH)?;
        }
        if restarts {
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
        self.angle = self.panel.get("angle");
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let (angle, elapsed) = sweep(self.angle, LAST_ANGLE, CURL_RATE, seconds);
        self.angle = angle;
        self.time += elapsed;
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.try_frame()
            .unwrap_or_else(|error| failed_frame(self.time, &error))
    }
}
