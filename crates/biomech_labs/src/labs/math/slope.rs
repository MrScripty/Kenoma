//! The slope of a curve at one moment, estimated with a step that keeps shrinking.

use nalgebra::Vector3;

use super::{arrow, label, line, number, ribbon, sphere, Scale};
use crate::labs::Panel;
use crate::view::{
    Camera, Description, Frame, Item, PlotData, PlotSpec, Readout, Role, Series, SeriesKind, Source,
};
use crate::{Lab, LabError};

/// The position curves on offer; positions are metres, times are seconds.
const CURVES: [&str; 3] = ["x = t²", "x = ½ t³", "x = 2 sin t"];
/// How many times per second Play divides the step by ten.
const SHRINK_RATE: f64 = 1.0;
/// The smallest step is one second divided by ten this many times.
const MOST_DIVISIONS: f64 = 17.0;
/// The graph shows times from zero to this many seconds…
const LAST_TIME: f64 = 2.0;
/// …and positions from zero to this many metres.
const TOP: f64 = 4.0;
/// Width of the graph in the scene, in metres of scene per second of time.
const TIME_SCALE: f64 = 2.0;
/// Steps shorter than this are too small to draw as a separate run and rise.
const SMALLEST_DRAWN_STEP: f64 = 0.12;
/// Spacing of the plotted samples, in divisions by ten.
const PLOT_STEP: f64 = 0.125;
/// A difference of exactly zero is plotted at this power of ten.
const PLOT_FLOOR: f64 = -17.0;

pub(crate) struct SlopeLab {
    panel: Panel,
    time: f64,
}

fn position(curve: usize, t: f64) -> f64 {
    match curve {
        0 => t * t,
        1 => 0.5 * t * t * t,
        _ => 2.0 * t.sin(),
    }
}

/// The slope each curve has by the rules of differentiation.
fn exact_slope(curve: usize, t: f64) -> f64 {
    match curve {
        0 => 2.0 * t,
        1 => 1.5 * t * t,
        _ => 2.0 * t.cos(),
    }
}

/// One second divided by ten `divisions` times. Whole numbers of divisions
/// give the exact decimal step, such as 0.01.
fn step_size(divisions: f64) -> f64 {
    let whole = divisions.floor();
    10f64.powi(-(whole as i32)) * 10f64.powf(whole - divisions)
}

/// Rise over run from `t` to `t + step`, computed the way a program would.
fn estimate(curve: usize, t: f64, step: f64) -> f64 {
    (position(curve, t + step) - position(curve, t)) / step
}

/// Scene point for time `t` and position `x` on the graph.
fn on_graph(t: f64, x: f64) -> Vector3<f64> {
    Vector3::new(TIME_SCALE * t, x, 0.0)
}

/// The stretch of the straight line through `(t, x)` with the given slope
/// that lies inside the graph, running from `back` scene metres behind the
/// point to `ahead` scene metres in front of it.
fn straight(t: f64, x: f64, slope: f64, back: f64, ahead: f64) -> (Vector3<f64>, Vector3<f64>) {
    let direction = Vector3::new(TIME_SCALE, slope, 0.0).normalize();
    let through = on_graph(t, x);
    // Keep the ends inside the frame of the graph.
    let reach = |wanted: f64, sign: f64| {
        let mut length = wanted;
        let step = direction * sign;
        for (component, low, high) in [
            (0, -0.2, TIME_SCALE * LAST_TIME + 0.3),
            (1, -0.2, TOP + 0.3),
        ] {
            let (from, along) = (through[component], step[component]);
            if along > 0.0 {
                length = length.min((high - from) / along);
            } else if along < 0.0 {
                length = length.min((low - from) / along);
            }
        }
        through + step * length.max(0.0)
    };
    (reach(back, -1.0), reach(ahead, 1.0))
}

impl SlopeLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .choice("curve", "Position curve", &CURVES, 0)
            .range("moment", "Moment t", "s", (0.0, 1.0, 0.1), 1.0, false)
            .range(
                "divisions",
                "Starting n, for step h = 10⁻ⁿ s",
                "",
                (0.0, MOST_DIVISIONS, 0.25),
                0.0,
                true,
            );
        Self { panel, time: 0.0 }
    }

    fn curve(&self) -> usize {
        (self.panel.get("curve") as usize).min(CURVES.len() - 1)
    }

    /// How many times the step has been divided by ten so far.
    fn divisions(&self) -> f64 {
        (self.panel.get("divisions") + SHRINK_RATE * self.time).min(MOST_DIVISIONS)
    }

    /// Seconds of Play left before the step reaches its smallest size.
    fn last_time(&self) -> f64 {
        (MOST_DIVISIONS - self.panel.get("divisions")) / SHRINK_RATE
    }
}

impl Lab for SlopeLab {
    fn describe(&self) -> Description {
        Description {
            name: "slope".into(),
            title: "Slope from a shrinking step".into(),
            summary: "The curve is the position of a hand against time. The short arrow is \
                      the secant through the curve at t and at t + h; its slope is rise ÷ step. \
                      The long arrow is the tangent, whose slope is the exact rate of change. \
                      Press Play and the step is divided by ten every second. The arithmetic \
                      is done with the 16 digits an ordinary program keeps, so very small \
                      steps go wrong."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                PlotSpec {
                    name: "estimate".into(),
                    title: "Slope estimate as the step shrinks".into(),
                    x_label: "n (the step is h = 10⁻ⁿ s)".into(),
                    y_label: "slope (m/s)".into(),
                },
                PlotSpec {
                    name: "difference".into(),
                    title: "Distance of the estimate from the exact slope".into(),
                    x_label: "n (the step is h = 10⁻ⁿ s)".into(),
                    y_label: "distance: power of ten".into(),
                },
            ],
            sources: vec![
                Source {
                    id: "strang-herman-calculus-1".into(),
                    used_for: "The slope of the tangent as the limit of secant slopes \
                               (section 3.1) and the rules that give the exact slopes \
                               (sections 3.3 and 3.5)."
                        .into(),
                },
                Source {
                    id: "driscoll-braun-fnc".into(),
                    used_for: "Why a very small step makes the estimate worse on a computer \
                               (sections 1.1 and 5.5)."
                        .into(),
                },
            ],
            camera: Camera {
                target: [2.25, 1.95, 0.0],
                extent: [6.6, 5.3],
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
        self.time = (self.time + seconds.max(0.0)).min(self.last_time());
        Ok(())
    }

    fn frame(&self) -> Frame {
        let curve = self.curve();
        let t = self.panel.get("moment");
        let divisions = self.divisions();
        let step = step_size(divisions);
        let here = position(curve, t);
        let rise = position(curve, t + step) - here;
        let estimated = estimate(curve, t, step);
        let exact = exact_slope(curve, t);

        let samples: Vec<[f64; 2]> = (0..=80)
            .map(|i| {
                let at = LAST_TIME * f64::from(i) / 80.0;
                [TIME_SCALE * at, position(curve, at)]
            })
            .collect();
        let (tangent_from, tangent_to) = straight(t, here, exact, 1.6, 6.0);
        let chord = (on_graph(t + step, here + rise) - on_graph(t, here)).norm();
        let (secant_from, secant_to) = straight(t, here, estimated, 0.45, chord + 0.45);
        let p = on_graph(t, here);
        let mut scene = vec![Item::Ruler {
            from: [0.0, 0.0, 0.0],
            to: [TIME_SCALE * LAST_TIME, 0.0, 0.0],
            ticks: 8,
            major: 2,
            value_from: 0.0,
            value_to: LAST_TIME,
            unit: "s".into(),
        }];
        scene.extend(
            Scale {
                from: Vector3::zeros(),
                to: Vector3::new(0.0, TOP, 0.0),
                across: -Vector3::x(),
                ticks: 8,
                major: 2,
                value_from: 0.0,
                value_to: TOP,
                unit: "m",
                number_gap: 0.3,
            }
            .items(),
        );
        scene.extend([
            label(
                &Vector3::new(TIME_SCALE * LAST_TIME * 0.5, -0.62, 0.0),
                "time",
            ),
            label(&Vector3::new(0.0, TOP + 0.4, 0.0), "position"),
            ribbon(&samples, 0.022, 0.0, Role::Load),
            label(
                &Vector3::new(0.95, 0.75, 0.0),
                format!("position {}", CURVES[curve]),
            ),
            arrow(
                &tangent_from,
                &tangent_to,
                Role::Velocity,
                format!("tangent: {} m/s", number(exact)),
            ),
            arrow(
                &(secant_from + Vector3::new(0.0, 0.0, 0.02)),
                &(secant_to + Vector3::new(0.0, 0.0, 0.02)),
                Role::Accent,
                format!("secant: {} m/s", number(estimated)),
            ),
            sphere(&p, 0.05, Role::Load),
            label(
                &(p + Vector3::new(-0.5, 0.14, 0.0)),
                format!("t = {} s", number(t)),
            ),
        ]);
        if step >= SMALLEST_DRAWN_STEP {
            let q = on_graph(t + step, here + rise);
            let corner = Vector3::new(q.x, p.y, 0.0);
            scene.extend([
                line(&[p, corner, q], Role::Guide),
                sphere(&q, 0.05, Role::Load),
                label(
                    &((p + corner) * 0.5 - Vector3::new(0.0, 0.24, 0.0)),
                    format!("step h = {} s", number(step)),
                ),
                label(
                    &((corner + q) * 0.5 + Vector3::new(0.62, -0.25, 0.0)),
                    format!("rise = {} m", number(rise)),
                ),
            ]);
        }

        let sweep = (0..=(MOST_DIVISIONS / PLOT_STEP) as u32).map(|i| PLOT_STEP * f64::from(i));
        let estimates = sweep
            .clone()
            .map(|n| [n, estimate(curve, t, step_size(n))])
            .collect();
        let power = |distance: f64| distance.abs().log10().max(PLOT_FLOOR);
        let distances = sweep
            .map(|n| [n, power(estimate(curve, t, step_size(n)) - exact)])
            .collect();
        let notice = if self.time > 0.0 && self.time >= self.last_time() {
            "The step is now 10⁻¹⁷ s, the smallest this lab uses. Press Reset to start again."
                .to_string()
        } else {
            String::new()
        };
        let plain = |label: &str, value: f64, unit: &str| Readout {
            label: label.into(),
            value,
            unit: unit.into(),
        };
        Frame {
            time: self.time,
            readouts: vec![
                plain("Step h", step, "s"),
                plain("Rise over the step", rise, "m"),
                plain("Estimate: rise ÷ step", estimated, "m/s"),
                plain("Exact slope", exact, "m/s"),
                plain("Estimate minus exact", estimated - exact, "m/s"),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "estimate".into(),
                    series: vec![
                        Series {
                            label: "exact slope".into(),
                            points: vec![[0.0, exact], [MOST_DIVISIONS, exact]],
                            kind: SeriesKind::Exact,
                            source: None,
                        },
                        Series {
                            label: "rise ÷ step".into(),
                            points: estimates,
                            kind: SeriesKind::Model,
                            source: None,
                        },
                    ],
                    cursor: Some([divisions, estimated]),
                },
                PlotData {
                    name: "difference".into(),
                    series: vec![Series {
                        label: "size of (estimate − exact)".into(),
                        points: distances,
                        kind: SeriesKind::Model,
                        source: None,
                    }],
                    cursor: Some([divisions, power(estimated - exact)]),
                },
            ],
            notice,
        }
    }
}
