//! A muscle from a few numbers: sections cut square to a straight axis,
//! each fitted with a short Fourier series, the coefficients carried along
//! the length by cubic B-splines, and the swept shape set against the
//! surface it was fitted to.

use biomech::geometry::mesh::TriangleMesh;
use biomech::shape::fourier::FourierSection;
use biomech::shape::sweep::{ring_surface, root_mean_square, slice_along_x, Slices, SweptShape};
use nalgebra::Vector3;

use super::super::tissue::surfaces::{asset, atlas_muscle_along_x};
use super::{label, line, percentile, plot_spec, readout, ruler, series, shape_error, source};
use crate::labs::Panel;
use crate::view::{
    Camera, ColourMap, Description, Frame, Item, MeshAsset, PlotData, Role, SeriesKind,
};
use crate::{Lab, LabError};

/// Thickness of the slabs the surface is cut into, in metres.
const SLAB: f64 = 0.005;
/// Rays cast from the centre of each section.
const RAYS: usize = 72;
/// Error at the top of the colour scale, in millimetres.
const SCALE_TOP_MM: f64 = 3.0;

/// The test body of the worked example: a straight prism 120 mm long whose
/// section is `r(θ) = 12 + 3 cos 2θ` mm.
pub(crate) const TEST_LENGTH: f64 = 0.12;
pub(crate) const TEST_MEAN: f64 = 0.012;
pub(crate) const TEST_SECOND_HARMONIC: f64 = 0.003;

/// The section of the test body.
pub(crate) fn test_section() -> FourierSection {
    FourierSection {
        mean: TEST_MEAN,
        cosines: vec![0.0, TEST_SECOND_HARMONIC],
        sines: vec![0.0, 0.0],
    }
}

/// The test body's surface: a prism through 360 points of its outline,
/// centred on the origin.
fn test_body() -> Result<TriangleMesh, LabError> {
    let half = 0.5 * TEST_LENGTH;
    let section = test_section();
    ring_surface(
        &[
            (-half, [0.0, 0.0], section.clone()),
            (half, [0.0, 0.0], section),
        ],
        360,
        [Vector3::new(-half, 0.0, 0.0), Vector3::new(half, 0.0, 0.0)],
    )
    .map_err(shape_error)
}

/// A body the lab fits.
struct Body {
    name: &'static str,
    mesh: TriangleMesh,
    slices: Slices,
    /// Factor by which the body is drawn smaller than life.
    drawn: f64,
    /// Distance between the ruler's ticks, in true metres.
    tick: f64,
    /// Whether the section is known exactly (the test body).
    exact: Option<FourierSection>,
}

fn bodies() -> Result<Vec<Body>, LabError> {
    let mut list = Vec::new();
    let atlas = [
        (
            "biceps-long-head",
            include_str!("../../../assets/muscles/FJ1478.obj"),
            0.3,
        ),
        (
            "brachioradialis",
            include_str!("../../../assets/muscles/FJ1487.obj"),
            0.3,
        ),
        (
            "brachialis",
            include_str!("../../../assets/muscles/FJ1486.obj"),
            0.45,
        ),
    ];
    let test = test_body()?;
    list.push(Body {
        name: "test-body",
        slices: slice_along_x(&test, SLAB, RAYS).map_err(shape_error)?,
        mesh: test,
        drawn: 0.8,
        tick: 0.01,
        exact: Some(test_section()),
    });
    for (name, text, drawn) in atlas {
        let mesh = atlas_muscle_along_x(text)?;
        list.push(Body {
            name,
            slices: slice_along_x(&mesh, SLAB, RAYS).map_err(shape_error)?,
            mesh,
            drawn,
            tick: 0.05,
            exact: None,
        });
    }
    Ok(list)
}

pub(crate) struct SectionFitLab {
    panel: Panel,
    /// Simulated time: nothing here moves with it, the scene is fixed by
    /// the controls.
    time: f64,
    bodies: Vec<Body>,
    fitted: SweptShape,
}

impl SectionFitLab {
    pub(crate) fn new() -> Result<Self, LabError> {
        let panel = Panel::new()
            .choice(
                "body",
                "Body",
                &[
                    "test body: section 12 + 3 cos 2θ mm, 120 mm long",
                    "long head of the biceps",
                    "brachioradialis",
                    "brachialis",
                ],
                0,
            )
            .range(
                "harmonics",
                "Harmonics in each section, K",
                "",
                (0.0, 12.0, 1.0),
                2.0,
                true,
            )
            .range(
                "controls",
                "Spline control values along the length, n",
                "",
                (4.0, 20.0, 1.0),
                10.0,
                true,
            );
        let bodies = bodies()?;
        let first = bodies
            .first()
            .ok_or_else(|| LabError::Model("the lab has no bodies".into()))?;
        let fitted = SweptShape::fit(&first.slices, 2, 10).map_err(shape_error)?;
        Ok(Self {
            panel,
            time: 0.0,
            bodies,
            fitted,
        })
    }

    fn body(&self) -> Option<&Body> {
        self.bodies.get(self.panel.get("body") as usize)
    }

    fn refit(&mut self) -> Result<(), LabError> {
        let harmonics = self.panel.get("harmonics") as usize;
        let controls = self.panel.get("controls") as usize;
        let body = self
            .body()
            .ok_or_else(|| LabError::Model("no such body".into()))?;
        self.fitted = SweptShape::fit(&body.slices, harmonics, controls).map_err(shape_error)?;
        Ok(())
    }
}

impl Lab for SectionFitLab {
    fn describe(&self) -> Description {
        Description {
            name: "section-fit".into(),
            title: "A muscle from a few numbers".into(),
            summary:
                "A closed surface is cut every 5 mm square to a straight axis. From the centre \
                      of each section 72 rays are cast, and the radius along each ray is fitted \
                      with K harmonics of a Fourier series; each coefficient, and the centre, is \
                      then carried along the length by a cubic B-spline with n control values. \
                      The coloured surface is the fitted shape, coloured by the distance from each \
                      measured point of the outline to the fitted one; the pale surface is the \
                      one fitted to. Sections that a ray crosses more than once, or not at all, \
                      are not star-shaped about their centre and are drawn as orange outlines: a \
                      radius cannot describe them. The axis is straight, so the bent ends of a \
                      muscle are cut obliquely; the muscles' surfaces come from an anatomy atlas \
                      and include their tendons. Nothing is deformed: the laboratory only fits. \
                      The muscles are drawn at three tenths of their size (brachialis at 0.45), \
                      the test body at eight tenths; the rulers are in true millimetres."
                    .into(),
            controls: self.panel.controls(),
            plots: vec![
                plot_spec(
                    "area",
                    "Cross-section along the body",
                    "distance along the axis (mm)",
                    "area (mm²)",
                ),
                plot_spec(
                    "error",
                    "Error of the fitted outline along the body",
                    "distance along the axis (mm)",
                    "root mean square over the rays (mm)",
                ),
            ],
            sources: vec![
                source(
                    "ngthowhing2002",
                    "Muscle shapes as a centre line with a cross-section contour at each place \
                     along it, fitted to stacks of contours.",
                ),
                source(
                    "gilles2010",
                    "A medial-axis description with radii stores a muscle about 14 times more \
                     compactly than its surface.",
                ),
                source(
                    "bodyparts3d-2009",
                    "Surfaces of the long head of the right biceps (FJ1478), the right \
                     brachioradialis (FJ1487) and the right brachialis (FJ1486), the latter two \
                     reduced to 500 triangles; see the laboratories' asset notes.",
                ),
            ],
            camera: Camera {
                target: [0.0, 0.0, 0.0],
                extent: [0.13, 0.085],
                azimuth: 20.0,
                elevation: 15.0,
            },
            frame_seconds: 1.0 / 30.0,
        }
    }

    fn assets(&self) -> Vec<MeshAsset> {
        self.bodies
            .iter()
            .map(|body| asset(body.name, &body.mesh))
            .collect()
    }

    fn set(&mut self, control: &str, value: f64) -> Result<(), LabError> {
        if self.panel.set(control, value)? {
            self.refit()?;
        }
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
        let Some(body) = self.body() else {
            return Frame {
                time: 0.0,
                readouts: Vec::new(),
                scene: Vec::new(),
                plots: Vec::new(),
                notice: "No such body.".into(),
            };
        };
        let slices = &body.slices;
        let fitted = &self.fitted;
        let errors = fitted.errors(slices);
        let rms = root_mean_square(&errors);
        let largest = errors.iter().flatten().fold(0.0_f64, |m, e| m.max(*e));
        let all: Vec<f64> = errors.iter().flatten().copied().collect();
        let surface_volume = body.mesh.signed_volume();
        let middle = slices.start + 0.5 * slices.length;
        let (_, middle_section) = fitted.section_at(middle);
        let biggest = slices
            .sections
            .iter()
            .map(|s| s.cut_area)
            .fold(0.0_f64, f64::max);
        let mut readouts = vec![
            readout(
                "Numbers that fix the fitted shape",
                fitted.numbers() as f64,
                "",
            ),
            readout(
                "Coordinates stored by the surface (three per corner)",
                3.0 * body.mesh.vertices().len() as f64,
                "",
            ),
            readout("Sections", slices.sections.len() as f64, ""),
            readout(
                "Sections not star-shaped about their centre",
                slices.not_star_shaped() as f64,
                "",
            ),
            readout("Root mean square error", 1e3 * rms, "mm"),
            readout(
                "95th percentile of the error",
                1e3 * percentile(&all, 0.95),
                "mm",
            ),
            readout("Largest error", 1e3 * largest, "mm"),
            readout("Volume inside the surface", 1e6 * surface_volume, "cm³"),
            readout(
                "Cavalieri's sum of the surface's sections",
                1e6 * slices.midpoint_volume(),
                "cm³",
            ),
            readout(
                "Cavalieri's sum of the fitted sections",
                1e6 * fitted.midpoint_volume(slices),
                "cm³",
            ),
            readout(
                "Fitted section at the middle of the length: area",
                1e6 * middle_section.area(),
                "mm²",
            ),
            readout("Largest section of the surface", 1e6 * biggest, "mm²"),
            readout(
                "Place of the largest section, from the upper end",
                100.0 * slices.place_of_largest(),
                "% of length",
            ),
        ];
        if let Some(exact) = &body.exact {
            readouts.push(readout(
                "Exact area of the test body's section",
                1e6 * exact.area(),
                "mm²",
            ));
        }

        let drawn = body.drawn;
        let mut scene = vec![Item::Asset {
            name: body.name.into(),
            origin: [0.0; 3],
            axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            scale: drawn,
            role: Role::Reference,
        }];
        if let Ok(mesh) = fitted.surface(slices) {
            let mut colours: Vec<[f64; 3]> = errors
                .iter()
                .flatten()
                .map(|e| ColourMap::Viridis.colour(1e3 * e / SCALE_TOP_MM))
                .collect();
            colours.resize(mesh.vertices().len(), ColourMap::Viridis.colour(0.0));
            scene.push(Item::Field {
                vertices: mesh
                    .vertices()
                    .iter()
                    .map(|v| [drawn * v.x, drawn * v.y, drawn * v.z])
                    .collect(),
                triangles: mesh.triangles().to_vec(),
                colours,
            });
        }
        scene.push(Item::Legend {
            title: "distance from the measured outline".into(),
            unit: "mm".into(),
            min: 0.0,
            max: SCALE_TOP_MM,
            colours: ColourMap::Viridis.samples(9),
        });
        for section in slices.sections.iter().filter(|s| !s.star_shaped) {
            let mut points: Vec<[f64; 3]> = section
                .outline
                .iter()
                .map(|p| [drawn * section.at, drawn * p[0], drawn * p[1]])
                .collect();
            if let Some(first) = points.first().copied() {
                points.push(first);
            }
            scene.push(line(points, Role::Accent));
        }
        let bounds = body.mesh.bounds();
        let (low_y, front) = bounds.as_ref().map_or((0.0, 0.0), |b| (b.min.y, b.max.z));
        scene.push(ruler(
            slices.start,
            slices.start + slices.length,
            drawn,
            drawn * low_y - 0.008,
            drawn * front,
            body.tick,
        ));
        scene.push(label(
            [
                0.0,
                bounds.as_ref().map_or(0.0, |b| drawn * b.max.y) + 0.012,
                0.0,
            ],
            format!(
                "K = {}, n = {}: {} numbers, {:.2} mm RMS",
                fitted.harmonics(),
                fitted.controls(),
                fitted.numbers(),
                1e3 * rms
            ),
        ));

        let along = |s: f64| 1e3 * (s - slices.start);
        let area_measured: Vec<[f64; 2]> = slices
            .sections
            .iter()
            .map(|s| [along(s.at), 1e6 * s.outline_area])
            .collect();
        let area_fitted: Vec<[f64; 2]> = slices
            .sections
            .iter()
            .map(|s| [along(s.at), 1e6 * fitted.section_at(s.at).1.area()])
            .collect();
        let mut area_series = vec![
            series(
                "surface: area inside the largest outline",
                area_measured,
                SeriesKind::Model,
            ),
            series(
                "fitted: π a₀² + (π/2) Σ (aₖ² + bₖ²)",
                area_fitted,
                SeriesKind::Model,
            ),
        ];
        if let Some(exact) = &body.exact {
            let a = 1e6 * exact.area();
            area_series.push(series(
                "exact: π 12² + (π/2) 3² mm²",
                vec![[0.0, a], [1e3 * slices.length, a]],
                SeriesKind::Exact,
            ));
        }
        let error_series = vec![series(
            "root mean square over the 72 rays",
            slices
                .sections
                .iter()
                .zip(&errors)
                .map(|(s, e)| [along(s.at), 1e3 * root_mean_square(std::slice::from_ref(e))])
                .collect(),
            SeriesKind::Model,
        )];
        let notice = if slices.not_star_shaped() > slices.sections.len() / 4 {
            format!(
                "{} of the {} sections are not star-shaped: a radius about one centre cannot \
                 describe this body's section, and the error stays large however many numbers \
                 are used.",
                slices.not_star_shaped(),
                slices.sections.len()
            )
        } else {
            String::new()
        };
        Frame {
            time: self.time,
            readouts,
            scene,
            plots: vec![
                PlotData {
                    name: "area".into(),
                    series: area_series,
                    cursor: None,
                },
                PlotData {
                    name: "error".into(),
                    series: error_series,
                    cursor: None,
                },
            ],
            notice,
        }
    }
}
