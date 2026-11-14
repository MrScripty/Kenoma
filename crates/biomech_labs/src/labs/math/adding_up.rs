//! Distance as the area under a speed curve, added up from thin pieces.

use nalgebra::Vector3;

use super::{label, line, number, readout, ribbon, Scale};
use crate::labs::Panel;
use crate::view::{
    Camera, Description, Frame, Item, PlotData, PlotSpec, Role, Series, SeriesKind, Source,
};
use crate::{Lab, LabError};

/// The stretch of time that is cut into pieces, in seconds.
const DURATION: f64 = 2.0;
/// Width of the graph in the scene, in metres of scene per second of time.
const TIME_SCALE: f64 = 2.0;
/// Height of the graph in the scene, in metres.
const GRAPH_HEIGHT: f64 = 4.0;
const MOST_PIECES: f64 = 64.0;
/// With more pieces than this there is no room to write each piece's area on it.
const MOST_LABELLED_PIECES: usize = 4;
const RULES: [&str; 2] = ["Rectangles", "Trapezoids"];

/// A speed curve: its name, its speed in m/s at time `t`, the exact distance
/// covered from time zero to `t`, and the top of its speed axis.
struct Curve {
    name: &'static str,
    speed: fn(f64) -> f64,
    distance: fn(f64) -> f64,
    top_speed: f64,
}

static CURVES: [Curve; 2] = [
    Curve {
        name: "v = 2t",
        speed: |t| 2.0 * t,
        distance: |t| t * t,
        top_speed: 4.0,
    },
    Curve {
        name: "v = 3t²",
        speed: |t| 3.0 * t * t,
        distance: |t| t * t * t,
        top_speed: 12.0,
    },
];

pub(crate) struct AddingUpLab {
    panel: Panel,
    time: f64,
}

impl AddingUpLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .choice("curve", "Speed curve", &[CURVES[0].name, CURVES[1].name], 0)
            .choice("rule", "Shape of each piece", &RULES, 0)
            .range(
                "pieces",
                "Number of pieces",
                "",
                (1.0, MOST_PIECES, 1.0),
                4.0,
                false,
            );
        Self { panel, time: 0.0 }
    }

    fn curve(&self) -> &'static Curve {
        &CURVES[(self.panel.get("curve") as usize).min(CURVES.len() - 1)]
    }

    fn trapezoids(&self) -> bool {
        self.panel.get("rule") as usize == 1
    }

    fn pieces(&self) -> usize {
        self.panel.get("pieces").round().clamp(1.0, MOST_PIECES) as usize
    }

    /// Speeds the rule uses at the two ends of the piece starting at `from`
    /// with the given `width`. A rectangle holds the starting speed throughout.
    fn piece_speeds(&self, from: f64, width: f64) -> (f64, f64) {
        let speed = self.curve().speed;
        let start = speed(from);
        if self.trapezoids() {
            (start, speed(from + width))
        } else {
            (start, start)
        }
    }

    /// Distance added up from time zero to `until` using `pieces` pieces: every
    /// finished piece, and the part of the current piece covered so far.
    fn total(&self, pieces: usize, until: f64) -> f64 {
        let width = DURATION / pieces as f64;
        (0..pieces)
            .map(|i| {
                let from = width * i as f64;
                let covered = (until - from).clamp(0.0, width);
                let (start, end) = self.piece_speeds(from, width);
                let reached = start + (end - start) * covered / width;
                0.5 * (start + reached) * covered
            })
            .sum()
    }

    fn graph_point(&self, t: f64, speed: f64, depth: f64) -> [f64; 3] {
        [
            TIME_SCALE * t,
            speed * GRAPH_HEIGHT / self.curve().top_speed,
            depth,
        ]
    }

    /// The pieces between the times `from` and `to`, as one flat surface.
    fn area(&self, from: f64, to: f64, role: Role) -> Item {
        let pieces = self.pieces();
        let width = DURATION / pieces as f64;
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        for i in 0..pieces {
            let start = width * i as f64;
            let (left, right) = (start.max(from), (start + width).min(to));
            if right <= left {
                continue;
            }
            let (first, last) = self.piece_speeds(start, width);
            let top = |t: f64| first + (last - first) * (t - start) / width;
            let base = vertices.len() as u32;
            vertices.extend([
                self.graph_point(left, 0.0, -0.01),
                self.graph_point(right, 0.0, -0.01),
                self.graph_point(right, top(right), -0.01),
                self.graph_point(left, top(left), -0.01),
            ]);
            triangles.push([base, base + 1, base + 2]);
            triangles.push([base, base + 2, base + 3]);
        }
        Item::Mesh {
            vertices,
            triangles,
            role,
        }
    }
}

impl Lab for AddingUpLab {
    fn describe(&self) -> Description {
        Description {
            name: "adding-up".into(),
            title: "Distance as pieces added up".into(),
            summary: "The curve is the speed of a hand against time. Each piece stands for a \
                      short stretch of time in which the speed is treated as simple: constant \
                      for a rectangle, changing steadily for a trapezoid. The area of a piece \
                      is the distance covered in it. Press Play and the pieces are added one \
                      after another. The speed curve is given, not produced by any force."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                PlotSpec {
                    name: "total".into(),
                    title: "Distance covered so far".into(),
                    x_label: "time (s)".into(),
                    y_label: "distance (m)".into(),
                },
                PlotSpec {
                    name: "pieces".into(),
                    title: "Total minus exact, against the number of pieces".into(),
                    x_label: "number of pieces".into(),
                    y_label: "total minus exact (m)".into(),
                },
            ],
            sources: vec![
                Source {
                    id: "strang-herman-calculus-1".into(),
                    used_for: "Area under a curve as the limit of sums of rectangles \
                               (section 5.1) and its link with the derivative (section 5.3)."
                        .into(),
                },
                Source {
                    id: "strang-herman-calculus-2".into(),
                    used_for: "The trapezoid rule and how its error shrinks with the number of \
                               pieces (section 3.6)."
                        .into(),
                },
            ],
            camera: Camera {
                target: [1.8, 1.72, 0.0],
                extent: [5.8, 5.9],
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
        self.time = (self.time + seconds.max(0.0)).min(DURATION);
        Ok(())
    }

    fn frame(&self) -> Frame {
        let curve = self.curve();
        let pieces = self.pieces();
        let width = DURATION / pieces as f64;
        let all = self.total(pieces, DURATION);
        let exact = (curve.distance)(DURATION);
        let running = self.total(pieces, self.time);

        let samples: Vec<[f64; 2]> = (0..=80)
            .map(|i| {
                let t = DURATION * f64::from(i) / 80.0;
                let [x, y, _] = self.graph_point(t, (curve.speed)(t), 0.0);
                [x, y]
            })
            .collect();
        // One line round every piece: up its left side, along its top, down its right side.
        let mut outline = Vec::new();
        for i in 0..pieces {
            let from = width * i as f64;
            let (first, last) = self.piece_speeds(from, width);
            outline.extend(
                [
                    self.graph_point(from, 0.0, 0.0),
                    self.graph_point(from, first, 0.0),
                    self.graph_point(from + width, last, 0.0),
                    self.graph_point(from + width, 0.0, 0.0),
                ]
                .map(Vector3::from),
            );
        }
        let mut scene = vec![Item::Ruler {
            from: [0.0, 0.0, 0.0],
            to: [TIME_SCALE * DURATION, 0.0, 0.0],
            ticks: 8,
            major: 2,
            value_from: 0.0,
            value_to: DURATION,
            unit: "s".into(),
        }];
        scene.extend(
            Scale {
                from: Vector3::zeros(),
                to: Vector3::new(0.0, GRAPH_HEIGHT, 0.0),
                across: -Vector3::x(),
                ticks: 8,
                major: 2,
                value_from: 0.0,
                value_to: curve.top_speed,
                unit: "m/s",
                number_gap: 0.42,
            }
            .items(),
        );
        scene.extend([
            label(
                &Vector3::new(TIME_SCALE * DURATION * 0.5, -0.62, 0.0),
                "time",
            ),
            label(&Vector3::new(0.0, GRAPH_HEIGHT + 0.4, 0.0), "speed"),
            self.area(self.time, DURATION, Role::Reference),
            self.area(0.0, self.time, Role::Load),
            line(&outline, Role::Guide),
            ribbon(&samples, 0.022, 0.01, Role::Velocity),
            label(
                &Vector3::new(1.15, 2.9, 0.0),
                format!("speed {}", curve.name),
            ),
            line(
                &[
                    Vector3::new(TIME_SCALE * self.time, -0.8, 0.02),
                    Vector3::new(TIME_SCALE * self.time, GRAPH_HEIGHT + 0.15, 0.02),
                ],
                Role::Accent,
            ),
            label(
                &Vector3::new(TIME_SCALE * self.time, -1.0, 0.0),
                format!("now: {} m added", number(running)),
            ),
        ]);
        if pieces <= MOST_LABELLED_PIECES {
            for i in 0..pieces {
                let from = width * i as f64;
                let (first, last) = self.piece_speeds(from, width);
                let area = 0.5 * (first + last) * width;
                let [x, top, _] = self.graph_point(from + 0.5 * width, 0.5 * (first + last), 0.0);
                scene.push(label(
                    &Vector3::new(x, (0.5 * top).max(0.2), 0.0),
                    format!("{} m", number(area)),
                ));
            }
        }

        let boundaries = (0..=pieces)
            .map(|i| width * i as f64)
            .take_while(|&t| t < self.time)
            .chain([self.time]);
        let notice = if self.time >= DURATION {
            "Every piece has been added. Press Reset to add them up again.".to_string()
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Width of each piece", width, "s"),
                readout("Total of all the pieces", all, "m"),
                readout("Exact distance", exact, "m"),
                readout("Total minus exact", all - exact, "m"),
                readout("Added so far", running, "m"),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "total".into(),
                    series: vec![
                        Series {
                            label: "exact distance".into(),
                            points: (0..=80)
                                .map(|i| {
                                    let t = DURATION * f64::from(i) / 80.0;
                                    [t, (curve.distance)(t)]
                                })
                                .collect(),
                            kind: SeriesKind::Exact,
                            source: None,
                        },
                        Series {
                            label: "pieces added so far".into(),
                            points: boundaries.map(|t| [t, self.total(pieces, t)]).collect(),
                            kind: SeriesKind::Model,
                            source: None,
                        },
                    ],
                    cursor: Some([self.time, running]),
                },
                PlotData {
                    name: "pieces".into(),
                    series: vec![Series {
                        label: "total minus exact".into(),
                        points: (1..=MOST_PIECES as usize)
                            .map(|n| [n as f64, self.total(n, DURATION) - exact])
                            .collect(),
                        kind: SeriesKind::Model,
                        source: None,
                    }],
                    cursor: Some([pieces as f64, all - exact]),
                },
            ],
            notice,
        }
    }
}
