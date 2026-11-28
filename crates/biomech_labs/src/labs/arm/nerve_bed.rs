//! Nerves that slide: the ulnar or the median nerve of the arm model
//! (`biomech_arm::nerves`) followed through an elbow bend in one of three
//! beds (frictionless rings, the living bed, the cadaver bed), drawn
//! straightened out along its length, with how far it slides and how much
//! it stretches at every point.

use biomech::model::Tendon;
use biomech_arm::nerves::{Bed, BedCondition, LineState, NerveSet, NerveState};
use biomech_arm::Arm;
use nalgebra::{DVector, Vector3};

use crate::labs::joints::kit::{
    arrow, label, line, measured, model_error, plot, readout, ruler, series, source, sphere,
    stopped, trimmed,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

const ELBOW: &str = "elbow_flexion";
/// The bend Play reaches before it returns, in degrees.
const FULL_BEND: f64 = 140.0;
/// Seconds Play takes to bend to [`FULL_BEND`] and return.
const CYCLE: f64 = 8.0;
/// The bend between two stored states of Play's sweep, in degrees.
const SWEEP_STEP: f64 = 2.0;
/// How many times the drawn slides are magnified.
const MAGNIFY: f64 = 5.0;

const LINES: [&str; 2] = ["ulnar", "median"];
const BEDS: [&str; 3] = ["frictionless rings", "living bed", "cadaver bed"];

const STRUTHERS: &str = "arcade of Struthers";
const TUNNEL: &str = "cubital tunnel (Osborne's band)";
const PALMAR: &str = "palmar cutaneous branch origin";
const FDS: &str = "arch of flexor digitorum superficialis";
const UPPER: &str = "medial bicipital groove, with the brachial artery";
const PRONATOR: &str = "between the heads of pronator teres";

/// The stations drawn and named on each line, with their short names.
fn shown_stations(line: &str) -> &'static [(&'static str, &'static str)] {
    if line == "ulnar" {
        &[
            ("C8 root, leaving its foramen", "C8 root"),
            ("medial to the brachial artery, upper arm", "upper arm"),
            (TUNNEL, "cubital tunnel"),
            ("Guyon's canal, proximal", "Guyon's canal"),
            ("end in the little finger", "little finger"),
        ]
    } else {
        &[
            ("C7 root, leaving its foramen", "C7 root"),
            (UPPER, "upper arm"),
            (PRONATOR, "pronator heads"),
            (PALMAR, "palmar branch"),
            ("end in the index finger", "index finger"),
        ]
    }
}

/// The states of one motion: from the reference pose to the start bend,
/// then to the chosen bend, then Play's sweep to the full bend and back.
struct Motion {
    start: NerveState,
    /// `(bend in degrees, state)`, the chosen bend first; Play's sweep is
    /// followed when Play first runs.
    sweep: Vec<(f64, NerveState)>,
    swept: bool,
}

pub(crate) struct NerveBedLab {
    panel: Panel,
    arm: Arm,
    living: NerveSet,
    cadaver: NerveSet,
    frictionless: NerveSet,
    /// The forearm and hand's gravity moment about the elbow, forearm
    /// horizontal, N·m.
    gravity: f64,
    motion: Result<Motion, String>,
    time: f64,
}

impl NerveBedLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let arm = Arm::atlas(Tendon::Rigid).map_err(model_error)?;
        let living = NerveSet::atlas(&arm).map_err(model_error)?;
        let cadaver = living.clone().in_condition(BedCondition::Cadaver);
        let frictionless = living.clone().with_bed(Bed::FRICTIONLESS);
        let gravity = gravity_moment(&arm)?;
        let panel = Panel::new()
            .choice("line", "Nerve", &["ulnar nerve", "median nerve"], 0)
            .choice("bed", "What holds the nerve in its bed", &BEDS, 0)
            .range(
                "start",
                "Elbow bend at the start",
                "°",
                (0.0, FULL_BEND, 5.0),
                0.0,
                true,
            )
            .range("bend", "Elbow bend", "°", (0.0, FULL_BEND, 5.0), 90.0, true);
        let mut lab = Self {
            panel,
            arm,
            living,
            cadaver,
            frictionless,
            gravity,
            motion: Err("not yet followed".into()),
            time: 0.0,
        };
        lab.follow(false);
        Ok(lab)
    }

    fn line_name(&self) -> &'static str {
        LINES[(self.panel.get("line") as usize).min(LINES.len() - 1)]
    }

    fn nerves(&self) -> &NerveSet {
        match self.panel.get("bed") as usize {
            1 => &self.living,
            2 => &self.cadaver,
            _ => &self.frictionless,
        }
    }

    fn pose(&self, bend: f64) -> Result<DVector<f64>, LabError> {
        let mut q = self.arm.reference_pose();
        let e = self
            .arm
            .coordinate(ELBOW)
            .ok_or_else(|| LabError::Model("the arm has no elbow".into()))?;
        q[e] = bend.to_radians();
        Ok(q)
    }

    /// Follows the nerves from the reference pose through the start bend to
    /// the chosen bend, and on through Play's sweep if `swept`.
    fn follow(&mut self, swept: bool) {
        self.motion = self.followed(swept).map_err(|error| error.to_string());
    }

    fn followed(&self, swept: bool) -> Result<Motion, LabError> {
        let (start, bend) = (self.panel.get("start"), self.panel.get("bend"));
        let mut motion = self.nerves().motion();
        let mut to = |b: f64| -> Result<NerveState, LabError> {
            motion
                .move_to(&self.arm, &self.pose(b)?)
                .map_err(model_error)
        };
        let first = to(start)?;
        let mut sweep = vec![(bend, to(bend)?)];
        let mut at = bend;
        while swept && at < FULL_BEND - 1e-9 {
            at = (at + SWEEP_STEP).min(FULL_BEND);
            sweep.push((at, to(at)?));
        }
        while swept && at > bend + 1e-9 {
            at = (at - SWEEP_STEP).max(bend);
            sweep.push((at, to(at)?));
        }
        Ok(Motion {
            start: first,
            sweep,
            swept,
        })
    }

    fn build(&self) -> Result<Frame, LabError> {
        let motion = self
            .motion
            .as_ref()
            .map_err(|error| LabError::Model(error.clone()))?;
        let count = motion.sweep.len();
        let index = if self.time <= 0.0 || count < 2 {
            0
        } else {
            (((self.time / CYCLE).min(1.0) * (count - 1) as f64).round() as usize).min(count - 1)
        };
        let (bend, now) = &motion.sweep[index];
        let name = self.line_name();
        let missing = || LabError::Model(format!("the model has no {name} nerve"));
        let line = now.line(name).ok_or_else(missing)?;
        let start = motion.start.line(name).ok_or_else(missing)?;

        let slide = |station: &str| -> Result<f64, LabError> {
            let at = |l: &LineState| {
                l.station(station)
                    .map(|s| s.excursion)
                    .ok_or_else(|| LabError::Model(format!("no station `{station}`")))
            };
            Ok((at(line)? - at(start)?) * 1e3)
        };
        let segment = |from: &str, to: &str| -> Result<f64, LabError> {
            let at = |l: &LineState| {
                l.strain_between_stations(from, to)
                    .ok_or_else(|| LabError::Model("no such segment".into()))
            };
            Ok(100.0 * (at(line)? - at(start)?))
        };
        let above = |back: f64| -> Result<f64, LabError> {
            let nerves = self.nerves();
            let at = |s: &NerveState| {
                nerves
                    .excursion_beyond(s, name, TUNNEL, -back)
                    .map_err(model_error)
            };
            Ok((at(now)? - at(&motion.start)?) * 1e3)
        };

        let mut readouts = vec![
            readout("Elbow bend", *bend, "°"),
            readout(
                "Whole nerve: lengthening since the start",
                (line.length - start.length) * 1e3,
                "mm",
            ),
            readout(
                "Whole nerve: strain change since the start",
                100.0 * (line.strain - start.strain),
                "%",
            ),
        ];
        if name == "ulnar" {
            readouts.extend([
                readout(
                    "Strain change, arcade of Struthers to the cubital tunnel",
                    segment(STRUTHERS, TUNNEL)?,
                    "%",
                ),
                readout("Slide at the cubital tunnel", slide(TUNNEL)?.abs(), "mm"),
                readout(
                    "Slide 3 cm above the cubital tunnel",
                    above(0.03)?.abs(),
                    "mm",
                ),
                readout(
                    "Slide 14 cm above the cubital tunnel",
                    above(0.14)?.abs(),
                    "mm",
                ),
            ]);
        } else {
            readouts.extend([
                readout(
                    "Strain change, FDS arch to the palmar branch's origin",
                    segment(FDS, PALMAR)?,
                    "%",
                ),
                readout(
                    "Slide between the heads of pronator teres",
                    slide(PRONATOR)?.abs(),
                    "mm",
                ),
                readout(
                    "Slide at the palmar branch's origin (distal forearm)",
                    slide(PALMAR)?.abs(),
                    "mm",
                ),
                readout("Slide in the upper arm", slide(UPPER)?.abs(), "mm"),
            ]);
        }
        let tension = line.tension.unwrap_or(0.0);
        let elbow = self
            .arm
            .coordinate(ELBOW)
            .ok_or_else(|| LabError::Model("the arm has no elbow".into()))?;
        let moment = line.moments.as_ref().map_or(0.0, |m| m[elbow].abs());
        readouts.extend([
            readout("Largest tension in the nerve", tension, "N"),
            readout(
                "Its moment about the elbow, share of the forearm's weight moment",
                100.0 * moment / self.gravity,
                "%",
            ),
        ]);

        // Along the nerve: how far each point has slid, and how much each piece
        // between rings has stretched, since the start bend.
        let mut slid = Vec::new();
        for (now, then) in line.profile.iter().zip(&start.profile) {
            slid.push([
                now.reference_arc * 1e3,
                (now.excursion - then.excursion).abs() * 1e3,
            ]);
        }
        // The strain change of the piece between each pair of neighbouring
        // stations, drawn as a step along the piece.
        let mut stretched = Vec::new();
        for pair in start.stations.windows(2) {
            let (from, to) = (pair[0].reference_arc, pair[1].reference_arc);
            if to - from < 1e-6 {
                continue;
            }
            if let (Some(a), Some(b)) = (
                line.strain_between(from, to),
                start.strain_between(from, to),
            ) {
                let change = 100.0 * (a - b);
                stretched.push([1e3 * from, change]);
                stretched.push([1e3 * to, change]);
            }
        }
        let mut slides = vec![series(
            "the model, since the start bend",
            slid,
            SeriesKind::Model,
        )];
        let tunnel_arc = start.station(TUNNEL).map(|s| s.reference_arc * 1e3);
        let palmar_arc = start.station(PALMAR).map(|s| s.reference_arc * 1e3);
        if name == "ulnar" {
            if let Some(t) = tunnel_arc {
                slides.push(measured(
                    "cadaver arms, 0° to full bend, 3 and 14 cm above the epicondyle (7 ± 3 and 2 ± 2 mm)",
                    vec![[t - 30.0, 7.0], [t - 140.0, 2.0]],
                    "novak2012",
                ));
            }
        } else if let Some(p) = palmar_arc {
            slides.push(measured(
                "living arms, 90° to straight, distal forearm (3.8 ± 1.2 mm)",
                vec![[p, 3.8]],
                "tomazin2026",
            ));
        }

        let notice = if self.time >= CYCLE {
            "The elbow has bent fully and come back. Press Reset to repeat.".to_string()
        } else {
            String::new()
        };
        Ok(Frame {
            time: self.time,
            readouts,
            scene: self.scene(line, start),
            plots: vec![
                PlotData {
                    name: "slide".into(),
                    series: slides,
                    cursor: None,
                },
                PlotData {
                    name: "strain".into(),
                    series: vec![series(
                        "the model, each piece between rings since the start bend",
                        stretched,
                        SeriesKind::Model,
                    )],
                    cursor: None,
                },
            ],
            notice,
        })
    }

    /// The nerve laid out straight along its length, with its named
    /// stations and, at each, how far it has slid (magnified).
    fn scene(&self, line: &LineState, start: &LineState) -> Vec<Item> {
        let length = start.profile.last().map_or(0.8, |p| p.reference_arc);
        // A ruler of whole tenths of a metre, ticked every 20 mm and
        // numbered every 200 mm.
        let tenths = (length * 10.0).ceil().max(1.0);
        let mut scene = vec![
            ruler(
                (0.0, 0.0),
                (tenths / 10.0, 0.0),
                ((tenths * 5.0) as u32, 10),
                (0.0, tenths * 100.0),
                "mm",
            ),
            line_item(length),
            label(
                &Vector3::new(0.5 * length, -0.06, 0.0),
                format!(
                    "the {} nerve, laid out straight; arrows: its slide since the start, × {}",
                    self.line_name(),
                    trimmed(MAGNIFY, 0)
                ),
            ),
        ];
        for (i, (station, short)) in shown_stations(self.line_name()).iter().enumerate() {
            let (Some(now), Some(then)) = (line.station(station), start.station(station)) else {
                continue;
            };
            let x = then.reference_arc;
            let moved = now.excursion - then.excursion;
            let at = Vector3::new(x, 0.03, 0.0);
            scene.push(sphere(&at, 0.004, Role::Accent));
            let high = if i % 2 == 0 { 0.075 } else { 0.115 };
            scene.push(label(&Vector3::new(x, high, 0.0), *short));
            if moved.abs() * 1e3 >= 0.05 {
                scene.push(arrow(
                    &at,
                    &Vector3::new(x + MAGNIFY * moved, 0.03, 0.0),
                    Role::Velocity,
                    format!("{} mm", trimmed(moved.abs() * 1e3, 1)),
                ));
            }
        }
        scene
    }
}

/// The nerve itself, a line above the ruler.
fn line_item(length: f64) -> Item {
    line(
        &[
            Vector3::new(0.0, 0.03, 0.0),
            Vector3::new(length, 0.03, 0.0),
        ],
        Role::Tendon,
    )
}

/// The gravity moment of the forearm and hand about the elbow with the
/// forearm horizontal (N·m), from the skeleton's potential energy.
fn gravity_moment(arm: &Arm) -> Result<f64, LabError> {
    let e = arm
        .coordinate(ELBOW)
        .ok_or_else(|| LabError::Model("the arm has no elbow".into()))?;
    let mut q = arm.reference_pose();
    q[e] = 90.0_f64.to_radians();
    let h = 1e-6;
    let (mut up, mut down) = (q.clone(), q);
    up[e] += h;
    down[e] -= h;
    let skeleton = arm.model.skeleton();
    let energy = |q: &DVector<f64>| skeleton.potential_energy(q).map_err(model_error);
    Ok(((energy(&up)? - energy(&down)?) / (2.0 * h)).abs())
}

impl Lab for NerveBedLab {
    fn describe(&self) -> Description {
        Description {
            name: "nerve-bed".into(),
            title: "A nerve sliding in its bed".into(),
            summary: "The arm model's ulnar or median nerve, from its spinal root to the \
                      finger, followed as the elbow bends from the start bend to the chosen \
                      bend. It slides through rings carried by the bones and is held along its \
                      length by its bed: not at all (frictionless rings), by the living bed \
                      fitted to ultrasound of living arms, or by the cadaver bed measured in \
                      embalmed arms. Press Play to bend the elbow fully and back. The nerve's \
                      wavy course, its branches as tethers and the pressure in its tunnels are \
                      left out, and it pushes nothing back on the arm."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "slide",
                    "How far each point of the nerve has slid",
                    "distance along the nerve from its root (mm)",
                    "slide since the start bend (mm)",
                ),
                plot(
                    "strain",
                    "How much each piece of the nerve between rings has stretched",
                    "distance along the nerve from its root (mm)",
                    "strain change since the start bend (%)",
                ),
            ],
            sources: vec![
                source(
                    "anatomicmaps2024",
                    "The courses of the nerves, corrected by the measured landmarks.",
                ),
                source(
                    "kwan1992",
                    "The nerve's tension law: its in situ point and the shape of its toe.",
                ),
                source(
                    "kleinrensink1995",
                    "The cadaver bed: the fall of the median nerve's tension along the \
                     forearm of embalmed arms.",
                ),
                source(
                    "tomazin2026",
                    "The living bed's fit, and the median nerve's slide in the distal forearm.",
                ),
                source(
                    "dilley2003",
                    "The living bed's fit: the forearm strain for 40° of wrist extension.",
                ),
                source(
                    "novak2012",
                    "The ulnar nerve's slide above the elbow in cadaver arms.",
                ),
                source(
                    "mihata2025",
                    "The ulnar nerve's strain from the arcade of Struthers to the cubital \
                     tunnel in cadaver arms.",
                ),
            ],
            camera: Camera {
                target: [0.4, 0.04, 0.0],
                extent: [0.86, 0.24],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.follow(false);
            self.reset();
        }
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        if seconds > 0.0 && self.motion.as_ref().is_ok_and(|m| !m.swept) {
            self.follow(true);
        }
        self.time = (self.time + seconds.max(0.0)).min(CYCLE);
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.build()
            .unwrap_or_else(|error| stopped(self.time, &error))
    }
}
