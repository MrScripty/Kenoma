//! Fitting a circle whose centre lies on a known axis to a few measured
//! points: the outline of a ball centred on that axis.

use biomech::fit::{circle_on_axis, line as fit_line, root_mean_square, Circle};
use nalgebra::Vector3;

use super::kit::{
    label, line, model_error, plot, readout, ruler, series, source, sphere, stopped,
    there_and_back, trimmed,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Radius of the circle the points are measured on, in millimetres.
const TRUE_RADIUS: f64 = 10.0;
/// Seconds Play takes to narrow the arc to its smallest and widen it again.
const CYCLE: f64 = 8.0;
/// Narrowest and widest arc, in degrees.
const SPAN: (f64, f64) = (20.0, 180.0);
/// Millimetres to the scene's metres.
const MM: f64 = 1e-3;

/// A repeatable number between −1 and 1 for point `index` of error set `set`.
fn error_of(set: u32, index: u32) -> f64 {
    // The mixing steps of the SplitMix64 generator, applied to the pair.
    let mut x = (u64::from(set) + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ (u64::from(index) + 1).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    (x >> 11) as f64 / (1_u64 << 53) as f64 * 2.0 - 1.0
}

/// `count` points spread evenly over an arc of `span` degrees on top of the
/// true circle, each moved towards or away from the centre by up to
/// `scatter` millimetres and then recorded to a tenth of a millimetre:
/// `[position along the axis, distance from the axis]`.
fn measured_points(count: u32, span: f64, scatter: f64, set: u32) -> Vec<[f64; 2]> {
    let tenth = |value: f64| (10.0 * value).round() / 10.0;
    (0..count)
        .map(|i| {
            let fraction = if count > 1 {
                f64::from(i) / f64::from(count - 1)
            } else {
                0.5
            };
            // From the far end of the arc to the near end, so that the
            // points come in order along the axis.
            let angle = (90.0 + span * (0.5 - fraction)).to_radians();
            let radius = TRUE_RADIUS + scatter * error_of(set, i);
            [tenth(radius * angle.cos()), tenth(radius * angle.sin())]
        })
        .collect()
}

pub(crate) struct CircleFitLab {
    panel: Panel,
    time: f64,
}

impl CircleFitLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .range("count", "Number of points", "", (3.0, 40.0, 1.0), 4.0, true)
            .range(
                "span",
                "Arc of the circle that the points cover",
                "°",
                (SPAN.0, SPAN.1, 5.0),
                120.0,
                true,
            )
            .range(
                "scatter",
                "Largest error of a point, towards or away from the centre",
                "mm",
                (0.0, 1.0, 0.05),
                0.3,
                true,
            )
            .choice(
                "set",
                "Set of errors",
                &["first set", "second set", "third set", "fourth set"],
                0,
            );
        Self { panel, time: 0.0 }
    }

    /// The arc covered now, in degrees: the slider value, narrowed to the
    /// smallest arc and widened again by Play.
    fn span(&self) -> f64 {
        let chosen = self.panel.get("span");
        chosen + (SPAN.0 - chosen) * there_and_back(self.time / CYCLE)
    }

    fn points(&self, span: f64) -> Vec<[f64; 2]> {
        measured_points(
            self.panel.get("count") as u32,
            span,
            self.panel.get("scatter"),
            self.panel.get("set") as u32,
        )
    }

    fn build(&self) -> Result<Frame, LabError> {
        let span = self.span();
        let points = self.points(span);
        let fitted = circle_on_axis(&points).map_err(model_error)?;
        // The straight line behind the fit: s² + ρ² against s.
        let squared: Vec<[f64; 2]> = points
            .iter()
            .map(|[s, rho]| [*s, s * s + rho * rho])
            .collect();
        let straight = fit_line(&squared).map_err(model_error)?;
        let misfits: Vec<f64> = points.iter().map(|p| fitted.misfit(p)).collect();
        let largest = misfits.iter().fold(0.0_f64, |most, m| most.max(m.abs()));

        // The radius found for every arc from the narrowest to the widest.
        let mut by_span = Vec::new();
        let mut arc = SPAN.0;
        while arc <= SPAN.1 + 1e-9 {
            if let Ok(found) = circle_on_axis(&self.points(arc)) {
                by_span.push([arc, found.radius]);
            }
            arc += 2.0;
        }
        let (low, high) = squared
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), p| {
                (low.min(p[0]), high.max(p[0]))
            });

        let notice = if self.time >= CYCLE {
            "The arc has been narrowed and widened again. Press Reset to repeat.".to_string()
        } else {
            String::new()
        };
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout("Points", points.len() as f64, ""),
                readout("Arc covered", span, "°"),
                readout("Line through the points: slope", straight.slope, "mm"),
                readout(
                    "Line through the points: value where it crosses zero",
                    straight.intercept,
                    "mm²",
                ),
                readout("Fitted centre, along the axis", fitted.centre[0], "mm"),
                readout("Fitted radius", fitted.radius, "mm"),
                readout("True radius", TRUE_RADIUS, "mm"),
                readout(
                    "Misfit of the points (root mean square)",
                    root_mean_square(&misfits),
                    "mm",
                ),
                readout("Largest misfit of a point", largest, "mm"),
            ],
            scene: Self::scene(&points, &fitted, &misfits),
            plots: vec![
                PlotData {
                    name: "line".into(),
                    series: vec![
                        series(
                            "the points, joined in order along the axis",
                            squared,
                            SeriesKind::Model,
                        ),
                        series(
                            "the straight line that fits them best",
                            vec![
                                [low, straight.slope * low + straight.intercept],
                                [high, straight.slope * high + straight.intercept],
                            ],
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: None,
                },
                PlotData {
                    name: "radius".into(),
                    series: vec![
                        series("fitted radius", by_span, SeriesKind::Model),
                        series(
                            "true radius",
                            vec![[SPAN.0, TRUE_RADIUS], [SPAN.1, TRUE_RADIUS]],
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: Some([span, fitted.radius]),
                },
            ],
            notice,
        })
    }

    fn scene(points: &[[f64; 2]], fitted: &Circle, misfits: &[f64]) -> Vec<Item> {
        let at = |s: f64, rho: f64, depth: f64| Vector3::new(s * MM, rho * MM, depth);
        let half_circle = |centre: f64, radius: f64| -> Vec<Vector3<f64>> {
            (0..=90)
                .map(|i| {
                    let angle = std::f64::consts::PI * f64::from(i) / 90.0;
                    at(centre + radius * angle.cos(), radius * angle.sin(), 0.0)
                })
                .collect()
        };
        let centre = fitted.centre[0];
        let mut scene = vec![
            ruler(
                (-14.0 * MM, 0.0),
                (14.0 * MM, 0.0),
                (28, 2),
                (-14.0, 14.0),
                "mm",
            ),
            label(&at(15.5, -1.2, 0.0), "the axis"),
            line(&half_circle(0.0, TRUE_RADIUS), Role::Reference),
            label(
                &at(-11.5, 5.5, 0.0),
                format!("true circle, radius {} mm", trimmed(TRUE_RADIUS, 0)),
            ),
            line(&half_circle(centre, fitted.radius), Role::Load),
            sphere(&at(centre, 0.0, 0.0), 0.25 * MM, Role::Load),
            line(
                &[at(centre, 0.0, 0.0), at(centre, fitted.radius, 0.0)],
                Role::Load,
            ),
            label(
                &at(centre + 3.4, 0.45 * fitted.radius, 0.0),
                format!("fitted radius {} mm", trimmed(fitted.radius, 3)),
            ),
            label(
                &at(centre, -2.6, 0.0),
                format!("fitted centre at {} mm", trimmed(centre, 3)),
            ),
        ];
        for (point, misfit) in points.iter().zip(misfits) {
            let [s, rho] = *point;
            scene.push(sphere(&at(s, rho, 0.0), 0.28 * MM, Role::Accent));
            // The point's misfit: the gap between it and the fitted circle,
            // measured along the line to the fitted centre.
            let distance = (s - centre).hypot(rho);
            if distance > 0.0 {
                let scale = fitted.radius / distance;
                let foot = at(centre + (s - centre) * scale, rho * scale, 0.0);
                scene.push(line(&[at(s, rho, 0.0), foot], Role::Force));
            }
            if points.len() <= 6 {
                let outward = 1.0 + 1.7 / distance.max(1.0);
                scene.push(label(
                    &at(centre + (s - centre) * outward, rho * outward, 0.0),
                    format!(
                        "({}, {}) misfit {} mm",
                        trimmed(s, 1),
                        trimmed(rho, 1),
                        trimmed(*misfit, 3)
                    ),
                ));
            }
        }
        scene
    }
}

impl Lab for CircleFitLab {
    fn describe(&self) -> Description {
        Description {
            name: "circle-fit".into(),
            title: "Fitting a circle to measured points".into(),
            summary: "Points measured on the outline of a ball whose centre lies somewhere on \
                      a known axis. Each point is recorded to a tenth of a millimetre as its \
                      position along the axis and its distance from it, with a small error. \
                      The blue circle is the one that fits them best, found by fitting a \
                      straight line. Press Play to narrow the arc the points cover and widen \
                      it again. The errors here are made up; they stand for the roughness of \
                      a scanned surface, which need not be random."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "line",
                    "The fit as a straight line",
                    "position along the axis, s (mm)",
                    "s² + (distance from the axis)² (mm²)",
                ),
                plot(
                    "radius",
                    "Fitted radius against the arc covered",
                    "arc covered (°)",
                    "fitted radius (mm)",
                ),
            ],
            sources: vec![source(
                "driscoll-braun-fnc",
                "Fitting by least squares: the best line is the one for which the squared \
                 misfits of the points add up to the least (section 3.1).",
            )],
            camera: Camera {
                target: [0.0, 0.0045, 0.0],
                extent: [0.04, 0.02],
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_are_repeatable_and_stay_within_bounds() {
        for set in 0..4 {
            for index in 0..40 {
                let error = error_of(set, index);
                assert!((-1.0..=1.0).contains(&error));
                assert_eq!(error, error_of(set, index));
            }
        }
        assert!(error_of(0, 0) != error_of(1, 0) && error_of(0, 0) != error_of(0, 1));
        // With no scatter the points lie on the true circle, to the tenth of
        // a millimetre they are recorded to.
        for [s, rho] in measured_points(9, 150.0, 0.0, 2) {
            assert!((s.hypot(rho) - TRUE_RADIUS).abs() < 0.08);
        }
    }
}
