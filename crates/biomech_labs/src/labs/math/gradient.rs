//! A bowl-shaped landscape, its gradient at a marker, and a walk downhill.

use biomech::integrate::rk4_step;
use nalgebra::{DVector, Vector3};

use super::{arrow, label, line, number, readout, sphere, Scale};
use crate::labs::{Panel, Trace};
use crate::view::{
    Camera, Description, Frame, Item, PlotData, PlotSpec, Role, Series, SeriesKind, Source,
};
use crate::{Lab, LabError};

/// The landscape is `height = ALONG_X·x² + ALONG_Z·z²`, in metres.
const ALONG_X: f64 = 1.0;
const ALONG_Z: f64 = 0.5;
/// The landscape is drawn from −1 m to 1 m along x and along z.
const HALF_WIDTH: f64 = 1.0;
/// Speed of the downhill walk, in metres per second for each unit of steepness.
const DESCENT_RATE: f64 = 0.25;
/// Ground with a steepness below this counts as level, and the walk ends.
const LEVEL: f64 = 0.01;
const LAST_TIME: f64 = 30.0;
/// Longest step handed to the integrator, in seconds.
const SUBSTEP: f64 = 0.02;
/// Ground distance covered by the uphill arrow for a steepness of one.
const ARROW_SCALE: f64 = 0.6;
/// How far outside the landscape the two ground rulers lie.
const RULER_GAP: f64 = 0.3;
/// Thickness of the two walks drawn through the marker.
const WALK_RADIUS: f64 = 0.008;
/// Lines drawn on the surface are lifted this far so the surface does not hide them.
const LIFT: f64 = 0.006;
const MARKER_RADIUS: f64 = 0.06;
/// Heights of the contour rings drawn on the surface, in metres.
const CONTOURS: [f64; 5] = [0.1, 0.2, 0.3, 0.4, 0.5];
/// Squares along each side of the drawn surface.
const GRID: u32 = 24;

pub(crate) struct GradientLab {
    panel: Panel,
    time: f64,
    /// Ground position of the marker: x and z, in metres.
    at: [f64; 2],
    height: Trace,
    steepness: Trace,
    path: Vec<Vector3<f64>>,
}

fn height(x: f64, z: f64) -> f64 {
    ALONG_X * x * x + ALONG_Z * z * z
}

/// The two partial derivatives of the height: its slope along x and along z.
fn gradient(x: f64, z: f64) -> [f64; 2] {
    [2.0 * ALONG_X * x, 2.0 * ALONG_Z * z]
}

fn on_surface(x: f64, z: f64, lift: f64) -> Vector3<f64> {
    Vector3::new(x, height(x, z) + lift, z)
}

impl GradientLab {
    pub(crate) fn new() -> Self {
        let span = (-HALF_WIDTH, HALF_WIDTH, 0.1);
        let panel = Panel::new()
            .range("x", "Start: x", "m", span, 0.4, true)
            .range("z", "Start: z", "m", span, 0.6, true);
        let mut lab = Self {
            panel,
            time: 0.0,
            at: [0.0; 2],
            height: Trace::new(600),
            steepness: Trace::new(600),
            path: Vec::new(),
        };
        lab.reset();
        lab
    }

    fn steepness_here(&self) -> f64 {
        let [gx, gz] = gradient(self.at[0], self.at[1]);
        gx.hypot(gz)
    }

    fn record(&mut self) {
        let [x, z] = self.at;
        self.height.push(self.time, height(x, z));
        self.steepness.push(self.time, self.steepness_here());
        let here = on_surface(x, z, LIFT);
        if self
            .path
            .last()
            .is_none_or(|last| (here - last).norm() > 0.01)
        {
            self.path.push(here);
        }
    }

    /// Height the exact downhill path has reached after `time` seconds. Each
    /// coordinate shrinks toward zero at its own steady percentage rate.
    fn exact_height(&self, time: f64) -> f64 {
        let (x0, z0) = (self.panel.get("x"), self.panel.get("z"));
        let x = x0 * (-2.0 * ALONG_X * DESCENT_RATE * time).exp();
        let z = z0 * (-2.0 * ALONG_Z * DESCENT_RATE * time).exp();
        height(x, z)
    }

    fn exact_steepness(&self, time: f64) -> f64 {
        let (x0, z0) = (self.panel.get("x"), self.panel.get("z"));
        let x = x0 * (-2.0 * ALONG_X * DESCENT_RATE * time).exp();
        let z = z0 * (-2.0 * ALONG_Z * DESCENT_RATE * time).exp();
        let [gx, gz] = gradient(x, z);
        gx.hypot(gz)
    }

    fn surface() -> Item {
        let side = GRID + 1;
        let coordinate = |i: u32| -HALF_WIDTH + 2.0 * HALF_WIDTH * f64::from(i) / f64::from(GRID);
        let mut vertices = Vec::with_capacity((side * side) as usize);
        let mut triangles = Vec::with_capacity((2 * GRID * GRID) as usize);
        for row in 0..side {
            for column in 0..side {
                let (x, z) = (coordinate(column), coordinate(row));
                vertices.push([x, height(x, z), z]);
            }
        }
        for row in 0..GRID {
            for column in 0..GRID {
                let corner = row * side + column;
                triangles.push([corner, corner + side, corner + 1]);
                triangles.push([corner + 1, corner + side, corner + side + 1]);
            }
        }
        Item::Mesh {
            vertices,
            triangles,
            role: Role::Reference,
        }
    }

    /// The closed curve on the surface where the height equals `level`.
    fn contour(level: f64) -> Item {
        let points: Vec<_> = (0..=72)
            .map(|i| {
                let turn = std::f64::consts::TAU * f64::from(i) / 72.0;
                let x = (level / ALONG_X).sqrt() * turn.cos();
                let z = (level / ALONG_Z).sqrt() * turn.sin();
                Vector3::new(x, level + LIFT, z)
            })
            .collect();
        line(&points, Role::Guide)
    }
}

impl Lab for GradientLab {
    fn describe(&self) -> Description {
        Description {
            name: "gradient".into(),
            title: "Which way is uphill, and how steep".into(),
            summary: "A bowl-shaped landscape whose height is x² + ½z². The rings are \
                      contours of equal height, from 0.1 m up to 0.5 m. Through the marker run \
                      two curves, the walk along x and the walk along z; their slopes at the \
                      marker are the two partial derivatives. Together they make the \
                      gradient: the arrow that points uphill. Press Play and the marker is \
                      moved steadily downhill, against the arrow. The marker has no mass and \
                      no momentum: it only follows the downhill direction."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                PlotSpec {
                    name: "height".into(),
                    title: "Height under the marker".into(),
                    x_label: "time (s)".into(),
                    y_label: "height (m)".into(),
                },
                PlotSpec {
                    name: "steepness".into(),
                    title: "Steepness under the marker".into(),
                    x_label: "time (s)".into(),
                    y_label: "steepness (m per m)".into(),
                },
            ],
            sources: vec![Source {
                id: "strang-herman-calculus-3".into(),
                used_for: "Partial derivatives (section 4.3), and the gradient as the direction \
                           and rate of steepest climb (section 4.6)."
                    .into(),
            }],
            camera: Camera {
                target: [0.15, 0.5, 0.1],
                extent: [4.3, 3.8],
                azimuth: 0.0,
                elevation: 40.0,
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
        self.at = [self.panel.get("x"), self.panel.get("z")];
        self.height.clear();
        self.steepness.clear();
        self.path.clear();
        self.record();
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        let steps = (seconds.max(0.0) / SUBSTEP).ceil().max(1.0);
        let step = seconds.max(0.0) / steps;
        // Move against the gradient: downhill, faster where the ground is steeper.
        let mut downhill = |_: f64, y: &DVector<f64>| -> Result<DVector<f64>, LabError> {
            let [gx, gz] = gradient(y[0], y[1]);
            Ok(DVector::from_vec(vec![
                -DESCENT_RATE * gx,
                -DESCENT_RATE * gz,
            ]))
        };
        for _ in 0..steps as u32 {
            if self.steepness_here() < LEVEL || self.time >= LAST_TIME {
                break;
            }
            let next = rk4_step(
                &mut downhill,
                self.time,
                &DVector::from_vec(self.at.to_vec()),
                step,
            )?;
            self.at = [next[0], next[1]];
            self.time += step;
            self.record();
        }
        Ok(())
    }

    fn frame(&self) -> Frame {
        let [x, z] = self.at;
        let [gx, gz] = gradient(x, z);
        let steepness = self.steepness_here();
        let here = on_surface(x, z, MARKER_RADIUS);

        let mut scene = vec![
            Self::surface(),
            Item::Ruler {
                from: [-HALF_WIDTH, 0.0, HALF_WIDTH + RULER_GAP],
                to: [HALF_WIDTH, 0.0, HALF_WIDTH + RULER_GAP],
                ticks: 4,
                major: 2,
                value_from: -HALF_WIDTH,
                value_to: HALF_WIDTH,
                unit: "m".into(),
            },
            Item::Ruler {
                from: [HALF_WIDTH + 1.5 * RULER_GAP, 0.0, -HALF_WIDTH],
                to: [HALF_WIDTH + 1.5 * RULER_GAP, 0.0, HALF_WIDTH],
                ticks: 4,
                major: 2,
                value_from: -HALF_WIDTH,
                value_to: HALF_WIDTH,
                unit: "m".into(),
            },
            label(&Vector3::new(0.5, 0.0, HALF_WIDTH + RULER_GAP + 0.2), "x"),
            label(
                &Vector3::new(HALF_WIDTH + 1.5 * RULER_GAP + 0.2, 0.0, 0.5),
                "z",
            ),
        ];
        // Heights are read off a ruler standing at the back left corner.
        scene.extend(
            Scale {
                from: Vector3::new(-HALF_WIDTH, 0.0, -HALF_WIDTH),
                to: Vector3::new(-HALF_WIDTH, 1.5, -HALF_WIDTH),
                across: -Vector3::x(),
                ticks: 3,
                major: 1,
                value_from: 0.0,
                value_to: 1.5,
                unit: "m",
                number_gap: 0.26,
            }
            .items(),
        );
        // Contours: rings of equal height, like those on a walking map.
        scene.extend(CONTOURS.map(Self::contour));
        // The two walks through the marker: along x with z held fixed, and
        // along z with x held fixed.
        let walk = |along_x: bool| {
            let at = move |i: u32| {
                let s = -HALF_WIDTH + 2.0 * HALF_WIDTH * f64::from(i) / 24.0;
                if along_x {
                    on_surface(s, z, LIFT)
                } else {
                    on_surface(x, s, LIFT)
                }
            };
            (0..24).map(move |i| Item::Capsule {
                from: at(i).into(),
                to: at(i + 1).into(),
                radius: WALK_RADIUS,
                role: Role::Accent,
            })
        };
        scene.extend(walk(true));
        scene.extend(walk(false));
        scene.extend([
            label(
                &(on_surface(HALF_WIDTH, z, 0.0) + Vector3::new(0.1, 0.45, 0.0)),
                format!("x walk: slope {}", number(gx)),
            ),
            label(
                &(on_surface(x, HALF_WIDTH, 0.0) + Vector3::new(0.0, -0.05, 0.25)),
                format!("z walk: slope {}", number(gz)),
            ),
        ]);
        if self.path.len() > 1 {
            scene.push(line(&self.path, Role::Load));
        }
        scene.push(sphere(&here, MARKER_RADIUS, Role::Load));
        scene.push(label(&(here + Vector3::new(-0.2, -0.1, 0.0)), "marker"));
        if steepness > 1e-9 {
            // The arrow runs to the point of the surface reached by going
            // along the ground in the direction of the gradient for a distance
            // in proportion to the steepness. A straight line between two
            // points of a bowl passes above the bowl, so the arrow stays in view.
            let tip = |sign: f64| {
                on_surface(
                    x + sign * ARROW_SCALE * gx,
                    z + sign * ARROW_SCALE * gz,
                    LIFT,
                )
            };
            scene.push(arrow(
                &here,
                &tip(1.0),
                Role::Accent,
                format!("uphill: steepness {}", number(steepness)),
            ));
        }

        let finished = steepness < LEVEL;
        let notice = if finished {
            "The marker is on level ground at the bottom of the bowl, where the gradient is zero."
                .to_string()
        } else if self.time >= LAST_TIME {
            "The walk ends at 30 s. Press Reset to start it again.".to_string()
        } else {
            String::new()
        };
        let span = self.time.max(4.0);
        let exact = |value: &dyn Fn(f64) -> f64| -> Vec<[f64; 2]> {
            (0..=100)
                .map(|i| {
                    let time = span * f64::from(i) / 100.0;
                    [time, value(time)]
                })
                .collect()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Height here", height(x, z), "m"),
                readout("Slope along x", gx, "m per m"),
                readout("Slope along z", gz, "m per m"),
                readout("Steepness: length of the gradient", steepness, "m per m"),
                readout(
                    "Uphill direction, turning from x toward z",
                    gz.atan2(gx).to_degrees(),
                    "°",
                ),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "height".into(),
                    series: vec![
                        Series {
                            label: "exact downhill path".into(),
                            points: exact(&|time| self.exact_height(time)),
                            kind: SeriesKind::Exact,
                            source: None,
                        },
                        Series {
                            label: "the marker".into(),
                            points: self.height.points(),
                            kind: SeriesKind::Model,
                            source: None,
                        },
                    ],
                    cursor: Some([self.time, height(x, z)]),
                },
                PlotData {
                    name: "steepness".into(),
                    series: vec![
                        Series {
                            label: "exact downhill path".into(),
                            points: exact(&|time| self.exact_steepness(time)),
                            kind: SeriesKind::Exact,
                            source: None,
                        },
                        Series {
                            label: "the marker".into(),
                            points: self.steepness.points(),
                            kind: SeriesKind::Model,
                            source: None,
                        },
                    ],
                    cursor: Some([self.time, steepness]),
                },
            ],
            notice,
        }
    }
}
