//! A hinge held sideways by two ligaments: how far it opens under a
//! sideways torque, with each tie intact or cut.

use biomech::ligament::LigamentLaw;
use biomech::multibody::Multibody;
use biomech::path::{MusclePath, PathPoint};
use nalgebra::{DVector, Vector3};

use super::leverage_kit::{
    arrow, capsule, crossing, hinge, label, line, measured, model_error, plot, readout, series,
    sphere, stopped, trimmed, FIXED, MOVING,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind, Source};
use crate::{Lab, LabError};

/// Length of each tie with the joint straight, in metres: the mean length of
/// the anterior bundle of the medial collateral ligament in 20 elbows
/// (Beason et al. 2025, Table 2).
const NEUTRAL_LENGTH: f64 = 0.0218;
/// Stiffness of the medial tie, in N/m: the spring given to the anterior
/// part of the medial collateral ligament in an elbow model (Miguel-Andres et
/// al. 2017).
const MEDIAL_STIFFNESS: f64 = 72_300.0;
/// Stiffness of the lateral tie, in N/m: the sum of the two lateral springs
/// of the same model, 57.0 and 15.5 N/mm.
const LATERAL_STIFFNESS: f64 = 72_500.0;
/// Toe strain of both ties (Rahman et al. 2018).
const TOE_STRAIN: f64 = 0.03;
/// The lab follows the joint up to this opening either way, in degrees.
const LIMIT: f64 = 25.0;
/// The largest torque of the plots, in newton-metres.
const MOST_TORQUE: f64 = 10.0;
/// Seconds Play takes to swing the torque over to the other side and back.
const CYCLE: f64 = 8.0;
/// Spacing of the openings sampled for the plots, in degrees.
const PLOT_STEP: f64 = 0.1;
/// Valgus stiffness of 20 elbows at 90° of flexion, in N·m per degree: the
/// mean, and one standard deviation below and above it (Beason et al. 2025).
const MEASURED_STIFFNESS: [f64; 3] = [2.24, 2.72, 3.20];

/// Points of one plotted curve.
type Curve = Vec<[f64; 2]>;

#[derive(Clone, Copy, PartialEq)]
enum Side {
    Medial,
    Lateral,
}

/// One tie at one opening of the joint.
#[derive(Clone, Copy)]
struct Tie {
    /// Metres.
    length: f64,
    strain: f64,
    /// Newtons.
    tension: f64,
    /// Joint torque per unit of tension, in metres; negative when the tie resists opening.
    moment_arm: f64,
    ends: [Vector3<f64>; 2],
}

struct Model {
    skeleton: Multibody,
    paths: [MusclePath; 2],
    laws: [LigamentLaw; 2],
    cut: [bool; 2],
}

impl Model {
    fn tie(&self, side: Side, opening: f64) -> Result<Tie, LabError> {
        let index = if side == Side::Medial { 0 } else { 1 };
        let (Some(path), Some(law), Some(cut)) = (
            self.paths.get(index),
            self.laws.get(index),
            self.cut.get(index),
        ) else {
            return Err(model_error("no such tie"));
        };
        let state = path
            .state(&self.skeleton, &DVector::from_element(1, opening))
            .map_err(model_error)?;
        let stretched = law.state(state.length);
        let ends = match state.points.as_slice() {
            [from, to] => [*from, *to],
            _ => [Vector3::zeros(); 2],
        };
        Ok(Tie {
            length: state.length,
            strain: stretched.strain,
            tension: if *cut { 0.0 } else { stretched.force },
            moment_arm: state.moment_arms.get(0).copied().unwrap_or(0.0),
            ends,
        })
    }

    /// The torque of both ties about the joint, in newton-metres: negative
    /// when it resists a valgus opening.
    fn torque(&self, opening: f64) -> Result<f64, LabError> {
        let (medial, lateral) = (
            self.tie(Side::Medial, opening)?,
            self.tie(Side::Lateral, opening)?,
        );
        Ok(medial.tension * medial.moment_arm + lateral.tension * lateral.moment_arm)
    }

    /// The opening, in radians, at which the ties balance the applied torque.
    fn opening(&self, applied: f64) -> Result<f64, LabError> {
        // With no load the joint is taken to rest straight if it can.
        if applied == 0.0 && self.torque(0.0)? == 0.0 {
            return Ok(0.0);
        }
        let limit = LIMIT.to_radians();
        crossing(|q| Ok(applied + self.torque(q)?), (-limit, limit))
    }

    /// Change of the ties' resisting torque per radian of opening.
    fn stiffness(&self, opening: f64) -> Result<f64, LabError> {
        let step = 1e-5;
        Ok((self.torque(opening - step)? - self.torque(opening + step)?) / (2.0 * step))
    }
}

pub(crate) struct LigamentRestraintLab {
    panel: Panel,
    time: f64,
}

impl LigamentRestraintLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .range(
                "torque",
                "Sideways torque (valgus is positive)",
                "N·m",
                (-MOST_TORQUE, MOST_TORQUE, 0.1),
                2.0,
                true,
            )
            .choice(
                "cut",
                "Ties",
                &["both intact", "medial tie cut", "lateral tie cut"],
                0,
            )
            .range(
                "slack",
                "Slack length of the ties, compared with their length in the straight joint",
                "mm",
                (-1.0, 2.0, 0.1),
                0.0,
                true,
            )
            .range(
                "lever",
                "Distance of each tie from the pivot",
                "cm",
                (2.5, 5.0, 0.1),
                3.0,
                true,
            );
        Self { panel, time: 0.0 }
    }

    fn lever(&self) -> f64 {
        self.panel.get("lever") / 100.0
    }

    /// The torque applied now: the slider value, swung to the other side and back by Play.
    fn applied(&self) -> f64 {
        let torque = self.panel.get("torque") * (std::f64::consts::TAU * self.time / CYCLE).cos();
        // The swing passes through zero; rounding there is not a load.
        if torque.abs() < 1e-9 {
            0.0
        } else {
            torque
        }
    }

    /// The joint with the ties cut as chosen, or with both intact.
    fn model(&self, intact: bool) -> Result<Model, LabError> {
        let lever = self.lever();
        let half = 0.5 * NEUTRAL_LENGTH;
        let path = |x: f64| {
            MusclePath::new(vec![
                PathPoint {
                    link: FIXED,
                    location: Vector3::new(x, half, 0.0),
                },
                PathPoint {
                    link: MOVING,
                    location: Vector3::new(x, -half, 0.0),
                },
            ])
            .map_err(model_error)
        };
        let slack = NEUTRAL_LENGTH + self.panel.get("slack") / 1000.0;
        let choice = if intact { 0.0 } else { self.panel.get("cut") };
        Ok(Model {
            // A positive joint angle swings the forearm towards −x: valgus,
            // with the medial side at +x.
            skeleton: hinge(-Vector3::z())?,
            paths: [path(lever)?, path(-lever)?],
            laws: [
                LigamentLaw::from_linear_stiffness(slack, MEDIAL_STIFFNESS, TOE_STRAIN),
                LigamentLaw::from_linear_stiffness(slack, LATERAL_STIFFNESS, TOE_STRAIN),
            ],
            cut: [choice == 1.0, choice == 2.0],
        })
    }

    /// Opening against torque, and joint stiffness against torque when
    /// `with_stiffness` is set, found by stepping the opening and reading the
    /// torque the ties resist with.
    fn curves(model: &Model, with_stiffness: bool) -> Result<(Curve, Curve), LabError> {
        let count = (2.0 * LIMIT / PLOT_STEP).round() as u32;
        let (mut openings, mut stiffnesses) = (Vec::new(), Vec::new());
        for i in 0..=count {
            let degrees = -LIMIT + PLOT_STEP * f64::from(i);
            let resisted = -model.torque(degrees.to_radians())?;
            if resisted.abs() <= MOST_TORQUE {
                openings.push([resisted, degrees]);
                if with_stiffness {
                    stiffnesses.push([
                        resisted,
                        model.stiffness(degrees.to_radians())?.to_radians(),
                    ]);
                }
            }
        }
        Ok((openings, stiffnesses))
    }

    fn build(&self) -> Result<Frame, LabError> {
        let model = self.model(false)?;
        let applied = self.applied();
        let opening = model.opening(applied)?;
        let (medial, lateral) = (
            model.tie(Side::Medial, opening)?,
            model.tie(Side::Lateral, opening)?,
        );
        let stiffness = model.stiffness(opening)?.to_radians();
        let (openings, stiffnesses) = Self::curves(&model, true)?;
        let (intact, _) = Self::curves(&self.model(true)?, false)?;
        let lever = self.lever();
        // For small openings on the straight part of the law, a tie of
        // stiffness k at lever d resists with k d² per radian.
        let simple = (MEDIAL_STIFFNESS * lever * lever).to_radians();

        let free = opening.abs() >= LIMIT.to_radians() - 1e-9;
        let notice = if free {
            "Nothing in this model resists that torque, so the joint opens past 25°. In an \
             elbow the joint surfaces and the capsule would still resist."
                .to_string()
        } else if self.time >= CYCLE {
            "The torque has swung to the other side and back. Press Reset to repeat.".to_string()
        } else {
            String::new()
        };
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout("Torque applied (valgus is positive)", applied, "N·m"),
                readout(
                    "Joint opening (valgus is positive)",
                    opening.to_degrees(),
                    "°",
                ),
                readout("Medial tie: length", 1000.0 * medial.length, "mm"),
                readout("Medial tie: strain", 100.0 * medial.strain, "%"),
                readout("Medial tie: tension", medial.tension, "N"),
                readout("Lateral tie: tension", lateral.tension, "N"),
                readout(
                    "Medial tie: lever about the pivot",
                    100.0 * medial.moment_arm.abs(),
                    "cm",
                ),
                readout("Stiffness of the joint at this load", stiffness, "N·m/°"),
            ],
            scene: self.scene(&model, opening, applied, &medial, &lateral),
            plots: vec![
                PlotData {
                    name: "opening".into(),
                    series: vec![
                        series("both ties intact", intact, SeriesKind::Model),
                        series("ties as chosen", openings, SeriesKind::Model),
                    ],
                    cursor: Some([applied, opening.to_degrees()]),
                },
                PlotData {
                    name: "stiffness".into(),
                    series: vec![
                        series("ties as chosen", stiffnesses, SeriesKind::Model),
                        series(
                            "tie stiffness × lever², on the straight part of the law",
                            vec![[-MOST_TORQUE, simple], [MOST_TORQUE, simple]],
                            SeriesKind::Exact,
                        ),
                        measured(
                            "measured in valgus at 90° of flexion: mean and one standard \
                             deviation either side",
                            MEASURED_STIFFNESS
                                .map(|value| [MOST_TORQUE, value])
                                .to_vec(),
                            "beason2025",
                        ),
                    ],
                    cursor: Some([applied, stiffness]),
                },
            ],
            notice,
        })
    }

    fn scene(
        &self,
        model: &Model,
        opening: f64,
        applied: f64,
        medial: &Tie,
        lateral: &Tie,
    ) -> Vec<Item> {
        let lever = self.lever();
        let width = lever + 0.009;
        // The bone ends lie just outside the ties' attachments.
        let bar = 0.5 * NEUTRAL_LENGTH + 0.006;
        // Where a point of the forearm is, with the joint opened.
        let turned = |x: f64, y: f64| {
            Vector3::new(
                x * opening.cos() + y * opening.sin(),
                -x * opening.sin() + y * opening.cos(),
                0.0,
            )
        };
        let hand = turned(0.0, -0.1);
        let mut scene = vec![
            capsule(
                &Vector3::new(0.0, 0.08, 0.0),
                &Vector3::new(0.0, bar, 0.0),
                0.006,
                Role::Bone,
            ),
            capsule(
                &Vector3::new(-width, bar, 0.0),
                &Vector3::new(width, bar, 0.0),
                0.006,
                Role::Bone,
            ),
            capsule(
                &turned(-width, -bar),
                &turned(width, -bar),
                0.006,
                Role::Bone,
            ),
            capsule(&turned(0.0, -bar), &hand, 0.006, Role::Bone),
            sphere(&Vector3::new(0.0, 0.0, 0.006), 0.003, Role::Cartilage),
            label(&Vector3::new(0.0, 0.006, 0.006), "pivot"),
            label(&Vector3::new(0.04, 0.07, 0.0), "upper arm bone"),
            label(&(hand + Vector3::new(0.035, 0.025, 0.0)), "forearm"),
            line(
                &[Vector3::zeros(), Vector3::new(0.0, -0.1, 0.0)],
                Role::Guide,
            ),
            Item::Ruler {
                from: [-0.06, -0.118, 0.0],
                to: [0.06, -0.118, 0.0],
                ticks: 12,
                major: 3,
                value_from: -6.0,
                value_to: 6.0,
                unit: "cm".into(),
            },
        ];
        if opening.abs() > 1e-5 {
            scene.push(Item::Arc {
                center: [0.0; 3],
                start: [0.0, -1.0, 0.0],
                axis: [0.0, 0.0, -1.0],
                angle: opening,
                radius: 0.04,
                label: format!("opening {}°", trimmed(opening.to_degrees(), 2)),
            });
        }
        let front = Vector3::new(0.0, 0.0, 0.012);
        for (tie, name, cut, outward) in [
            (medial, "medial tie", model.cut.first(), 1.0),
            (lateral, "lateral tie", model.cut.get(1), -1.0),
        ] {
            let [from, to] = tie.ends.map(|end| end + front);
            let state = if cut.copied().unwrap_or(false) {
                // Two loose ends.
                scene.push(capsule(
                    &from,
                    &(from + (to - from) * 0.3),
                    0.0012,
                    Role::Reference,
                ));
                scene.push(capsule(
                    &to,
                    &(to + (from - to) * 0.3),
                    0.0012,
                    Role::Reference,
                ));
                "cut".to_string()
            } else if tie.tension > 0.0 {
                scene.push(capsule(&from, &to, 0.0022, Role::Ligament));
                format!("{} N", trimmed(tie.tension, 1))
            } else {
                scene.push(line(&[from, to], Role::Ligament));
                "slack".to_string()
            };
            scene.push(label(
                &Vector3::new(outward * (lever + 0.04), 0.0, 0.0),
                format!("{name}: {state}"),
            ));
        }
        if applied != 0.0 {
            let push = -applied.signum() * (0.012 + 0.004 * applied.abs());
            let name = if applied > 0.0 { "valgus" } else { "varus" };
            scene.push(arrow(
                &hand,
                &(hand + Vector3::new(push, 0.0, 0.0)),
                Role::Force,
                format!("{name} torque {} N·m", trimmed(applied.abs(), 1)),
            ));
        }
        scene
    }
}

impl Lab for LigamentRestraintLab {
    fn describe(&self) -> Description {
        Description {
            name: "ligament-restraint".into(),
            title: "Two ligaments holding a hinge sideways".into(),
            summary: "An elbow seen from the front, with the forearm free to tip sideways \
                      about a fixed pivot. A tie on each side, with the force law of a \
                      ligament, is all that resists. A valgus torque tips the forearm away \
                      from the body and stretches the medial tie. Press Play to swing the \
                      torque to the other side and back. The pivot does not move, and there \
                      are no joint surfaces, capsule or muscles to help."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "opening",
                    "Joint opening against sideways torque",
                    "torque (N·m)",
                    "opening (°)",
                ),
                plot(
                    "stiffness",
                    "Joint stiffness against sideways torque",
                    "torque (N·m)",
                    "stiffness (N·m per degree)",
                ),
            ],
            sources: vec![
                Source {
                    id: "beason2025".into(),
                    used_for: "The length of the anterior bundle, 21.8 mm, and the valgus \
                               stiffness of the elbow at 90° of flexion, 2.72 N·m per degree \
                               (Table 2)."
                        .into(),
                },
                Source {
                    id: "miguel2017".into(),
                    used_for: "The spring stiffnesses given to the collateral ligaments in an \
                               elbow model."
                        .into(),
                },
                Source {
                    id: "rahman2018msk".into(),
                    used_for: "The ligament force law and its toe strain of 0.03.".into(),
                },
                Source {
                    id: "kamineni2015".into(),
                    used_for: "The width of the elbow between its epicondyles, 66.8 mm, which \
                               bounds how far a collateral ligament can lie from the middle of \
                               the joint (Table 2)."
                        .into(),
                },
            ],
            camera: Camera {
                target: [0.0, -0.025, 0.0],
                extent: [0.22, 0.23],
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
        self.time = (self.time + seconds.max(0.0)).min(CYCLE);
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.build()
            .unwrap_or_else(|error| stopped(self.time, &error))
    }
}
