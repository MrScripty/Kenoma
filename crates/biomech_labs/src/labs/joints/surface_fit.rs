//! The joint surfaces of the humerus as fitted shapes: the trochlea's
//! profile and the capitellum's ball against the bone points they were
//! fitted to.

use biomech::fit::{circle_on_axis, polynomial, polynomial_value, root_mean_square};
use nalgebra::Vector3;

use super::elbow::Definitions;
use super::kit::{
    label, line, model_error, plot, readout, ruler, series, source, sphere, stopped, trimmed,
    Upright,
};
use crate::labs::Panel;
use crate::view::{Camera, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// The surface points of the atlas humerus that the elbow model's joint
/// surfaces were fitted to, as positions along the fitted axis and distances
/// from it, in millimetres. Written by `tools/meshes/joint_surface_points.py`,
/// which checks them against the counts and misfits in `models/arm/elbow.json`.
const POINTS: &str = include_str!("../../../assets/joints/humeral_surface_points.csv");
/// Cartilage thickness on the trochlea and on the capitellum, in
/// millimetres (Miyamura et al. 2019; `models/arm/elbow-spec.toml`).
const TROCHLEA_CARTILAGE: f64 = 0.96;
const CAPITELLUM_CARTILAGE: f64 = 1.08;
/// Highest degree of the profile the lab offers.
const HIGHEST_DEGREE: usize = 8;
/// Simulated seconds Play shows each degree for: one press of Step.
const STEP_SECONDS: f64 = 1.0;
/// Millimetres to the scene's metres.
const MM: f64 = 1e-3;

/// The trochlea's profile fitted with one degree.
struct Fitted {
    /// Coefficients of the radius in millimetres as a polynomial of the
    /// position scaled to run from −1 at the medial edge to 1 at the lateral.
    coefficients: Vec<f64>,
    misfits: Vec<f64>,
}

pub(crate) struct SurfaceFitLab {
    panel: Panel,
    /// `[position along the axis, distance from it]`, millimetres.
    trochlea: Vec<[f64; 2]>,
    capitellum: Vec<[f64; 2]>,
    /// Middle of the trochlea's joint surface along the axis and half its
    /// width, in millimetres.
    middle: f64,
    half_width: f64,
    time: f64,
}

impl SurfaceFitLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let malformed = || LabError::Model("the list of surface points is malformed".into());
        let (mut trochlea, mut capitellum) = (Vec::new(), Vec::new());
        for row in POINTS
            .lines()
            .filter(|row| !row.starts_with('#') && !row.starts_with("surface"))
        {
            let mut fields = row.split(',');
            let surface = fields.next().ok_or_else(malformed)?;
            let mut number = || -> Result<f64, LabError> {
                fields
                    .next()
                    .and_then(|field| field.trim().parse().ok())
                    .ok_or_else(malformed)
            };
            let point = [number()?, number()?];
            match surface {
                "trochlea" => trochlea.push(point),
                "capitellum" => capitellum.push(point),
                _ => return Err(malformed()),
            }
        }
        let pair = Definitions::load()?.elbow.humeroulnar;
        let panel = Panel::new().range(
            "degree",
            "Degree of the polynomial that gives the trochlea's radius",
            "",
            (0.0, HIGHEST_DEGREE as f64, 1.0),
            6.0,
            true,
        );
        Ok(Self {
            panel,
            trochlea,
            capitellum,
            middle: pair.profile_centre / MM,
            half_width: pair.profile_half_width / MM,
            time: 0.0,
        })
    }

    /// The degree shown: the slider's, or each degree in turn while Play runs.
    fn degree(&self) -> usize {
        if self.time <= 0.0 {
            self.panel.get("degree") as usize
        } else {
            (((self.time - 1e-9) / STEP_SECONDS).floor() as usize).min(HIGHEST_DEGREE)
        }
    }

    fn scaled(&self, along: f64) -> f64 {
        (along - self.middle) / self.half_width
    }

    fn fit(&self, degree: usize) -> Result<Fitted, LabError> {
        let samples: Vec<[f64; 2]> = self
            .trochlea
            .iter()
            .map(|[along, radius]| [self.scaled(*along), *radius])
            .collect();
        let coefficients = polynomial(&samples, degree).map_err(model_error)?;
        let misfits = samples
            .iter()
            .map(|[u, radius]| radius - polynomial_value(&coefficients, *u))
            .collect();
        Ok(Fitted {
            coefficients,
            misfits,
        })
    }

    fn build(&self) -> Result<Frame, LabError> {
        let degree = self.degree();
        let fitted = self.fit(degree)?;
        let rms = root_mean_square(&fitted.misfits);
        let largest = fitted
            .misfits
            .iter()
            .fold(0.0_f64, |most, m| most.max(m.abs()));
        let radius_at = |u: f64| polynomial_value(&fitted.coefficients, u);
        let groove = (0..=400)
            .map(|i| radius_at(-1.0 + f64::from(i) / 200.0))
            .fold(f64::INFINITY, f64::min);
        let ball = circle_on_axis(&self.capitellum).map_err(model_error)?;
        let ball_misfits: Vec<f64> = self.capitellum.iter().map(|p| ball.misfit(p)).collect();

        let mut by_degree = Vec::new();
        for d in 0..=HIGHEST_DEGREE {
            by_degree.push([d as f64, root_mean_square(&self.fit(d)?.misfits)]);
        }
        let residuals: Vec<[f64; 2]> = self
            .trochlea
            .iter()
            .zip(&fitted.misfits)
            .map(|(point, misfit)| [point[0], *misfit])
            .collect();
        let (first, last) = (self.middle - self.half_width, self.middle + self.half_width);

        let notice = if self.time >= (HIGHEST_DEGREE + 1) as f64 * STEP_SECONDS {
            "Every degree from 0 to 8 has been shown. Press Reset to return to the chosen degree."
                .to_string()
        } else {
            String::new()
        };
        Ok(Frame {
            time: self.time,
            readouts: vec![
                readout("Degree of the profile", degree as f64, ""),
                readout("Trochlea: points", self.trochlea.len() as f64, ""),
                readout(
                    "Trochlea: misfit of the points (root mean square)",
                    rms,
                    "mm",
                ),
                readout("Trochlea: largest misfit of a point", largest, "mm"),
                readout("Trochlea: radius at its medial edge", radius_at(-1.0), "mm"),
                readout("Trochlea: radius at the bottom of the groove", groove, "mm"),
                readout("Trochlea: radius at its lateral edge", radius_at(1.0), "mm"),
                readout(
                    "Trochlea: width of the joint surface",
                    2.0 * self.half_width,
                    "mm",
                ),
                readout("Capitellum: points", self.capitellum.len() as f64, ""),
                readout("Capitellum: radius of the fitted ball", ball.radius, "mm"),
                readout(
                    "Capitellum: misfit of the points (root mean square)",
                    root_mean_square(&ball_misfits),
                    "mm",
                ),
                readout(
                    "Capitellum: centre of the ball, along the axis",
                    ball.centre[0],
                    "mm",
                ),
            ],
            scene: self.scene(&fitted, ball.centre[0], ball.radius),
            plots: vec![
                PlotData {
                    name: "misfit".into(),
                    series: vec![series(
                        "root-mean-square misfit of the trochlea's points",
                        by_degree,
                        SeriesKind::Model,
                    )],
                    cursor: Some([degree as f64, rms]),
                },
                PlotData {
                    name: "residuals".into(),
                    series: vec![
                        series(
                            "misfit of each point, joined in order along the axis",
                            residuals,
                            SeriesKind::Model,
                        ),
                        series(
                            "a perfect fit",
                            vec![[first, 0.0], [last, 0.0]],
                            SeriesKind::Exact,
                        ),
                    ],
                    cursor: None,
                },
            ],
            notice,
        })
    }

    fn scene(&self, fitted: &Fitted, ball_at: f64, ball_radius: f64) -> Vec<Item> {
        let at = |along: f64, from_axis: f64| Vector3::new(along * MM, from_axis * MM, 0.0);
        let mut scene = vec![
            ruler(
                (-24.0 * MM, 0.0),
                (28.0 * MM, 0.0),
                (26, 2),
                (-24.0, 28.0),
                "mm",
            ),
            label(&at(-25.0, -3.2), "medial"),
            label(&at(28.5, -3.2), "lateral"),
            label(
                &at(2.0, -4.6),
                "axis of the joint surfaces: position along it",
            ),
            label(&at(-27.5, 15.6), "distance from the axis"),
        ];
        scene.extend(
            Upright {
                at: (-26.0 * MM, 0.0),
                height: 14.0 * MM,
                ticks: 14,
                major: 2,
                value_from: 0.0,
                value_to: 14.0,
                unit: "mm",
                number_gap: -2.2 * MM,
            }
            .items(),
        );
        for point in self.trochlea.iter().chain(&self.capitellum) {
            scene.push(sphere(&at(point[0], point[1]), 0.17 * MM, Role::Accent));
        }
        // The fitted profile over the stretch it was fitted to, and the
        // cartilage surface one layer outside it; both mirrored below the
        // axis to show the solid that turning the profile sweeps out.
        let (first, last) = (self.middle - self.half_width, self.middle + self.half_width);
        let profile = |extra: f64, sign: f64| -> Vec<Vector3<f64>> {
            (0..=100)
                .map(|i| {
                    let along = first + (last - first) * f64::from(i) / 100.0;
                    let radius = polynomial_value(&fitted.coefficients, self.scaled(along));
                    at(along, sign * (radius + extra))
                })
                .collect()
        };
        // The ball over the part of it the points cover.
        let (low, high) = self
            .capitellum
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), point| {
                (low.min(point[0]), high.max(point[0]))
            });
        let arc = |extra: f64, sign: f64| -> Vec<Vector3<f64>> {
            let radius = ball_radius + extra;
            (0..=60)
                .filter_map(|i| {
                    let along = low + (high - low) * f64::from(i) / 60.0;
                    let inside = radius * radius - (along - ball_at).powi(2);
                    (inside >= 0.0).then(|| at(along, sign * inside.sqrt()))
                })
                .collect()
        };
        scene.push(line(&profile(0.0, 1.0), Role::Load));
        scene.push(line(&profile(TROCHLEA_CARTILAGE, 1.0), Role::Cartilage));
        scene.push(line(&profile(0.0, -1.0), Role::Reference));
        scene.push(line(&arc(0.0, 1.0), Role::Load));
        scene.push(line(&arc(CAPITELLUM_CARTILAGE, 1.0), Role::Cartilage));
        scene.push(line(&arc(0.0, -1.0), Role::Reference));
        scene.push(sphere(&at(ball_at, 0.0), 0.3 * MM, Role::Load));
        scene.push(label(
            &at(self.middle, 16.4),
            format!(
                "trochlea: {} bone points, fitted profile (blue), cartilage surface {} mm outside it",
                self.trochlea.len(),
                trimmed(TROCHLEA_CARTILAGE, 2)
            ),
        ));
        scene.push(label(
            &at(ball_at + 3.0, 14.2),
            format!(
                "capitellum: {} bone points, ball of radius {} mm",
                self.capitellum.len(),
                trimmed(ball_radius, 2)
            ),
        ));
        scene.push(label(&at(ball_at, 1.6), "centre of the ball"));
        scene.push(label(
            &at(self.middle, -11.5),
            "the same profile below the axis: turning it about the axis sweeps out the solid",
        ));
        scene
    }
}

impl Lab for SurfaceFitLab {
    fn describe(&self) -> Description {
        Description {
            name: "joint-surface-fit".into(),
            title: "The joint surfaces of the humerus as fitted shapes".into(),
            summary: "Points of the scanned humerus (purple) drawn by their position along \
                      the axis of the joint surfaces and their distance from it, so that a \
                      surface made by turning a curve about the axis appears as that curve. \
                      The trochlea is fitted by a polynomial whose degree you choose; the \
                      capitellum by a ball centred on the axis. Press Play to see every \
                      degree from 0 to 8 in turn. The axis is taken as found: the lab does \
                      not fit it, and it shows only the humerus, because the joint surfaces \
                      of the ulna and radius in the model are built to match these two and \
                      are not fitted to bone."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "misfit",
                    "Misfit against the degree of the profile",
                    "degree",
                    "root-mean-square misfit (mm)",
                ),
                plot(
                    "residuals",
                    "Misfit of each point of the trochlea",
                    "position along the axis (mm)",
                    "distance outside the fitted profile (mm)",
                ),
            ],
            sources: vec![
                source(
                    "bodyparts3d-2009",
                    "The surface of the humerus from which the points are taken.",
                ),
                source(
                    "miyamura2019",
                    "Cartilage thickness: 0.96 mm on the trochlea and 1.08 mm on the \
                     capitellum (Results).",
                ),
                source(
                    "driscoll-braun-fnc",
                    "Fitting a polynomial by least squares (section 3.1).",
                ),
            ],
            camera: Camera {
                target: [0.002, 0.003, 0.0],
                extent: [0.066, 0.036],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: STEP_SECONDS / 6.0,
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
        self.time = (self.time + seconds.max(0.0)).min((HIGHEST_DEGREE + 1) as f64 * STEP_SECONDS);
        Ok(())
    }

    fn frame(&self) -> Frame {
        self.build()
            .unwrap_or_else(|error| stopped(self.time, &error))
    }
}
