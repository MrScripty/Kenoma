//! The contact patch test: two blocks on meshes that do not match, pressed
//! together by a uniform pressure, with contact read at nodes, at Gauss
//! points or over the pieces where one edge faces another.

use biomech::interfaces::patch_test::{nodal_forces, Method, Patch, Pressed, Tested};
use biomech::interfaces::plane::{Elastic, Grid, PlaneState};
use nalgebra::Vector3;

use super::super::joints::kit::{
    label, line, model_error, plot, readout, ruler, series, source, sphere, stopped, trimmed,
};
use crate::labs::Panel;
use crate::view::{Camera, ColourMap, Description, Frame, Item, PlotData, Role, SeriesKind};
use crate::{Lab, LabError};

/// Width and height of each block, in metres.
const WIDTH: f64 = 0.04;
const HEIGHT: f64 = 0.01;
/// Quadrilaterals up each block.
const ROWS: usize = 4;
/// Depth of the slice, in metres.
const DEPTH: f64 = 0.01;
/// A soft, compressible block (not tissue: the test is of the contact).
const YOUNG: f64 = 1.0e5;
const POISSON: f64 = 0.3;
/// Penalty: 0.05 mm of overlap at 1 kPa.
const PENALTY: f64 = 2.0e7;
/// The colour scale runs over ±this share of the pressure.
const SCALE: f64 = 0.2;

const METHODS: [&str; 4] = [
    "one pass: at the tested surface's nodes",
    "two passes: at the nodes of both surfaces",
    "Gauss points: two on each edge of the tested surface",
    "segments: two on each piece where one edge faces one edge",
];

pub(crate) struct ContactPatchLab {
    panel: Panel,
    /// Seconds run; the model itself does not change with time.
    time: f64,
    result: Result<(Patch, Pressed), LabError>,
}

impl ContactPatchLab {
    pub(crate) fn new() -> Self {
        let panel = Panel::new()
            .choice("method", "Where contact is read", &METHODS, 0)
            .choice(
                "tested",
                "Which surface is tested against the other",
                &["the upper block's underside", "the lower block's top"],
                0,
            )
            .range(
                "upper",
                "Edges across the upper block",
                "",
                (2.0, 12.0, 1.0),
                7.0,
                true,
            )
            .range(
                "lower",
                "Edges across the lower block",
                "",
                (2.0, 12.0, 1.0),
                4.0,
                true,
            )
            .range(
                "pressure",
                "Pressure on the upper block's top",
                "kPa",
                (0.2, 5.0, 0.1),
                1.0,
                true,
            );
        let mut lab = Self {
            panel,
            time: 0.0,
            result: Err(LabError::Model("not yet solved".into())),
        };
        lab.solve();
        lab
    }

    fn method(&self) -> Method {
        match self.panel.get("method") as usize {
            1 => Method::TwoPass,
            2 => Method::GaussPoints,
            3 => Method::Segments,
            _ => Method::OnePass,
        }
    }

    fn tested(&self) -> Tested {
        if self.panel.get("tested") as usize == 1 {
            Tested::Lower
        } else {
            Tested::Upper
        }
    }

    fn solve(&mut self) {
        let material = Elastic {
            young: YOUNG,
            poisson: POISSON,
            thickness: DEPTH,
            state: PlaneState::Strain,
        };
        let columns = (
            self.panel.get("lower").round() as usize,
            self.panel.get("upper").round() as usize,
        );
        let (method, tested) = (self.method(), self.tested());
        self.result = Patch::new(
            WIDTH,
            HEIGHT,
            columns,
            ROWS,
            material,
            self.panel.get("pressure") * 1e3,
            PENALTY,
        )
        .and_then(|patch| patch.press(method, tested).map(|pressed| (patch, pressed)))
        .map_err(model_error);
    }

    /// Every quadrilateral of a block as its own square of colour: `σ_yy`
    /// against the exact `−p`.
    fn field(patch: &Patch, grid: &Grid, pressed: &Pressed) -> Vec<Item> {
        let mut vertices = Vec::new();
        let mut triangles = Vec::new();
        let mut colours = Vec::new();
        for (i, j, sigma) in Self::stresses(patch, grid, &pressed.displacements) {
            let corners = grid.corners(i, j);
            let base = vertices.len() as u32;
            let t = 0.5 + 0.5 * ((-sigma / patch.pressure - 1.0) / SCALE);
            for [x, y] in corners {
                vertices.push([x, y, 0.0]);
                colours.push(ColourMap::CoolWarm.colour(t));
            }
            triangles.push([base, base + 1, base + 2]);
            triangles.push([base, base + 2, base + 3]);
        }
        vec![Item::Field {
            vertices,
            triangles,
            colours,
        }]
    }

    fn stresses(patch: &Patch, grid: &Grid, u: &[f64]) -> Vec<(usize, usize, f64)> {
        let mut out = Vec::new();
        for i in 0..grid.columns {
            for j in 0..grid.rows {
                if let Ok(s) = grid.stress_at_centre(&patch.material, u, i, j) {
                    out.push((i, j, s[1]));
                }
            }
        }
        out
    }

    /// The loads a uniform pressure hands the nodes of the surface that is
    /// not tested, through the readings, against the loads it should give
    /// them (`p` times each node's share of the face times the depth): the
    /// largest difference, as a share of the largest of those loads. For
    /// two passes, the tested surface's own pass.
    fn handed_error(patch: &Patch, method: Method, tested: Tested) -> f64 {
        let method = if method == Method::TwoPass {
            Method::OnePass
        } else {
            method
        };
        let readings = patch.readings(method, tested);
        let (other, upper, j) = match tested {
            Tested::Upper => (&patch.lower, false, patch.lower.rows),
            Tested::Lower => (&patch.upper, true, 0),
        };
        let p = patch.pressure;
        let h = other.size[0] / other.columns as f64;
        let mut largest: f64 = 0.0;
        for (node, force) in nodal_forces(&readings, p, upper) {
            let i = (0..=other.columns).find(|&i| other.node(i, j) == node);
            let share = match i {
                Some(i) if i == 0 || i == other.columns => h / 2.0,
                Some(_) => h,
                None => 0.0,
            };
            largest = largest.max((force - p * share * patch.material.thickness).abs());
        }
        largest / (p * h * patch.material.thickness)
    }

    fn build(&self, patch: &Patch, pressed: &Pressed) -> Frame {
        let p = patch.pressure;
        let applied = p * WIDTH * DEPTH;
        let readings = &pressed.readings;
        let (low, high) = readings
            .iter()
            .fold((f64::INFINITY, 0.0_f64), |(lo, hi), (_, q)| {
                (lo.min(*q), hi.max(*q))
            });
        let handed = Self::handed_error(patch, self.method(), self.tested());

        let mut scene = Vec::new();
        scene.extend(Self::field(patch, &patch.lower, pressed));
        scene.extend(Self::field(patch, &patch.upper, pressed));
        scene.push(Item::Legend {
            title: "σ_yy against the exact −p".into(),
            unit: "% of p".into(),
            min: -100.0 * SCALE,
            max: 100.0 * SCALE,
            colours: ColourMap::CoolWarm.samples(9),
        });
        for grid in [&patch.lower, &patch.upper] {
            for i in 0..=grid.columns {
                let top = grid.position(i, grid.rows);
                let bottom = grid.position(i, 0);
                scene.push(line(
                    &[
                        Vector3::new(bottom[0], bottom[1], 0.001),
                        Vector3::new(top[0], top[1], 0.001),
                    ],
                    Role::Guide,
                ));
            }
            for j in 0..=grid.rows {
                let left = grid.position(0, j);
                let right = grid.position(grid.columns, j);
                scene.push(line(
                    &[
                        Vector3::new(left[0], left[1], 0.001),
                        Vector3::new(right[0], right[1], 0.001),
                    ],
                    Role::Guide,
                ));
            }
        }
        for (r, _) in readings {
            scene.push(sphere(&Vector3::new(r.x, 0.0, 0.002), 0.0005, Role::Accent));
        }
        scene.push(ruler(
            (0.0, -HEIGHT - 0.003),
            (WIDTH, -HEIGHT - 0.003),
            (8, 2),
            (0.0, 1e3 * WIDTH),
            "mm",
        ));
        scene.push(label(
            &Vector3::new(0.0, HEIGHT + 0.004, 0.0),
            format!("pressure {} kPa on the top", trimmed(p / 1e3, 2)),
        ));
        scene.push(label(
            &Vector3::new(0.0, -0.0015, 0.003),
            format!("{} readings (dots)", readings.len()),
        ));

        let pressure_points: Vec<[f64; 2]> =
            readings.iter().map(|(r, q)| [1e3 * r.x, q / 1e3]).collect();
        let exact_line = vec![[0.0, p / 1e3], [1e3 * WIDTH, p / 1e3]];
        let row = |points: &[(f64, f64)]| -> Vec<[f64; 2]> {
            points.iter().map(|(x, s)| [1e3 * x, -s / 1e3]).collect()
        };
        Frame {
            time: self.time,
            readouts: vec![
                readout("Readings", readings.len() as f64, ""),
                readout("Force pressed on the top", applied, "N"),
                readout("Force carried across the face", pressed.carried, "N"),
                readout("Lowest pressure at a reading", low / 1e3, "kPa"),
                readout("Highest pressure at a reading", high / 1e3, "kPa"),
                readout(
                    "Largest error of the stress in any quadrilateral",
                    100.0 * pressed.largest_error,
                    "% of p",
                ),
                readout("Deepest overlap", 1e3 * pressed.deepest, "mm"),
                readout("Overlap the penalty allows at p", 1e3 * p / PENALTY, "mm"),
                readout(
                    "Largest error of the loads a uniform p hands the other surface's nodes",
                    100.0 * handed,
                    "%",
                ),
            ],
            scene,
            plots: vec![
                PlotData {
                    name: "pressure".into(),
                    series: vec![
                        series(
                            "pressure at each reading",
                            pressure_points,
                            SeriesKind::Model,
                        ),
                        series("exact: p everywhere", exact_line.clone(), SeriesKind::Exact),
                    ],
                    cursor: None,
                },
                PlotData {
                    name: "stress".into(),
                    series: vec![
                        series(
                            "lower block, top row",
                            row(&pressed.lower_row),
                            SeriesKind::Model,
                        ),
                        series(
                            "upper block, bottom row",
                            row(&pressed.upper_row),
                            SeriesKind::Model,
                        ),
                        series("exact: p everywhere", exact_line, SeriesKind::Exact),
                    ],
                    cursor: None,
                },
            ],
            notice: String::new(),
        }
    }
}

impl Lab for ContactPatchLab {
    fn describe(&self) -> Description {
        Description {
            name: "contact-patch-test".into(),
            title: "The contact patch test".into(),
            summary: "Two blocks of one soft, compressible material, each 40 mm wide and 10 mm \
                      tall, one on the other, on meshes that need not match, pressed by a \
                      uniform pressure on a frictionless floor and free to widen. The exact \
                      answer is the same stress everywhere. Contact is read by a penalty at \
                      the dots: choose where. Each square is coloured by how far its vertical \
                      stress is from the exact one. The model is linear and two-dimensional; \
                      friction, sliding and curved surfaces are left out."
                .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot(
                    "pressure",
                    "Contact pressure along the face",
                    "position along the face (mm)",
                    "pressure (kPa)",
                ),
                plot(
                    "stress",
                    "Vertical stress beside the face (compression positive)",
                    "position along the face (mm)",
                    "−σ_yy (kPa)",
                ),
            ],
            sources: vec![
                source(
                    "puso2004eccomas",
                    "The case for testing surfaces rather than points: mortar integration \
                     passes the patch test when the segments are affine; node-to-segment \
                     contact fails it on meshes that do not match.",
                ),
                source(
                    "popp2009",
                    "Mortar contact: the gap integrated over the pieces where the two \
                     surfaces' segments overlap.",
                ),
                source(
                    "bower-solids",
                    "The four-node quadrilateral and the plane-strain law of the blocks.",
                ),
            ],
            camera: Camera {
                target: [0.5 * WIDTH, 0.002, 0.0],
                extent: [0.05, 0.034],
                azimuth: 0.0,
                elevation: 0.0,
            },
            frame_seconds: 1.0 / 60.0,
        }
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        self.panel.set(control, value)?;
        self.solve();
        Ok(())
    }

    fn reset(&mut self) {
        self.time = 0.0;
    }

    fn advance(&mut self, seconds: f64) -> Result<(), LabError> {
        self.time += seconds.max(0.0);
        Ok(())
    }

    fn frame(&self) -> Frame {
        match &self.result {
            Ok((patch, pressed)) => self.build(patch, pressed),
            Err(error) => stopped(self.time, error),
        }
    }
}
